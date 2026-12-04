//! 应用的装载模块。
//!
//! 与批处理系统的最大区别在于装载时机与装载位置：
//! * 批处理系统每运行一个应用才把它拷到同一个 `APP_BASE_ADDRESS` 上；
//! * 多道程序系统在内核初始化时一次性把所有应用拷到各自的基址上，
//!   此后这些应用常驻内存，任务切换不再需要搬运代码。
//!
//! 模块内还负责为每个任务准备内核栈与用户栈，并在内核栈上压入
//! Trap 上下文与任务上下文这一对结构。

use crate::config::*;
use crate::task::TaskContext;
use crate::trap::TrapContext;
use core::arch::asm;

/// 每个任务独立的内核栈，页对齐以便后续实验做地址映射。
#[repr(align(4096))]
#[derive(Copy, Clone)]
struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

/// 每个任务独立的用户栈，同样页对齐。
#[repr(align(4096))]
#[derive(Copy, Clone)]
struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

static KERNEL_STACK: [KernelStack; MAX_APP_NUM] = [KernelStack {
    data: [0; KERNEL_STACK_SIZE],
}; MAX_APP_NUM];

static USER_STACK: [UserStack; MAX_APP_NUM] = [UserStack {
    data: [0; USER_STACK_SIZE],
}; MAX_APP_NUM];

impl KernelStack {
    /// 栈顶地址，即该内核栈的最高地址。
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + KERNEL_STACK_SIZE
    }

    /// 在内核栈顶依次压入 Trap 上下文与任务上下文。
    ///
    /// 布局从高到低为：栈顶、`TrapContext`、`TaskContext`。返回值是
    /// `TaskContext` 的地址，也就是任务切换时 `sp` 应当指向的位置。
    /// 任务第一次被切换进来时，`__switch` 从这块上下文里取出 `ra`，
    /// 该 `ra` 指向 `__restore`，于是接着从栈上取出 Trap 上下文并 `sret`。
    pub fn push_context(
        &self,
        trap_cx: TrapContext,
        task_cx: TaskContext,
    ) -> &'static mut TaskContext {
        unsafe {
            let trap_cx_ptr =
                (self.get_sp() - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
            *trap_cx_ptr = trap_cx;
            let task_cx_ptr =
                (trap_cx_ptr as usize - core::mem::size_of::<TaskContext>()) as *mut TaskContext;
            *task_cx_ptr = task_cx;
            task_cx_ptr.as_mut().unwrap()
        }
    }
}

impl UserStack {
    /// 用户栈栈顶，向下增长。
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + USER_STACK_SIZE
    }
}

/// 第 `app_id` 个应用的装载基址。
///
/// 相邻应用间隔 `APP_SIZE_LIMIT`，这与 `user/build.py` 为每个应用
/// 定制链接脚本时使用的步长必须严格一致，否则应用会被装到错误的地址。
fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

/// 从 `link_app.S` 生成的静态数据中读出应用个数。
pub fn get_num_app() -> usize {
    extern "C" {
        fn _num_app();
    }
    unsafe { (_num_app as *const () as *const usize).read_volatile() }
}

/// 把所有应用从内核数据段拷贝到各自的装载基址。
///
/// 仅在 `rust_main` 中调用一次，此后应用常驻内存。
pub fn load_apps() {
    extern "C" {
        fn _num_app();
    }
    let num_app_ptr = _num_app as *const () as *const usize;
    let num_app = get_num_app();
    let app_start = unsafe { core::slice::from_raw_parts(num_app_ptr.add(1), num_app + 1) };
    // 先刷新指令缓存，避免之后读到搬运前的旧指令。
    unsafe {
        asm!("fence.i");
    }
    for i in 0..num_app {
        let base_i = get_base_i(i);
        // 清空该应用独占的地址区间，防止残留数据干扰本次装载。
        (base_i..base_i + APP_SIZE_LIMIT).for_each(|addr| unsafe {
            (addr as *mut u8).write_volatile(0);
        });
        let src = unsafe {
            core::slice::from_raw_parts(
                app_start[i] as *const u8,
                app_start[i + 1] - app_start[i],
            )
        };
        let dst = unsafe { core::slice::from_raw_parts_mut(base_i as *mut u8, src.len()) };
        dst.copy_from_slice(src);
    }
    // 装载过程写入了新的指令，再次刷新以保证之后取到的是新代码。
    unsafe {
        asm!("fence.i");
    }
}

/// 为第 `app_id` 个任务准备好内核栈上的两块上下文。
///
/// Trap 上下文决定第一次 `sret` 之后从哪个地址、以哪个特权级开始执行；
/// 任务上下文决定任务第一次被调度时从 `__restore` 进入。
pub fn init_app_cx(app_id: usize) -> &'static TaskContext {
    KERNEL_STACK[app_id].push_context(
        TrapContext::app_init_context(get_base_i(app_id), USER_STACK[app_id].get_sp()),
        TaskContext::goto_restore(),
    )
}
