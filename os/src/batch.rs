//! 批处理系统的应用管理模块。
//!
//! 该模块负责三件事：
//! 1. 在内核初始化时从 `link_app.S` 中读出应用的数目与各应用的起止地址；
//! 2. 每次运行下一个应用之前，把该应用的二进制从内核的数据段拷贝到
//!    固定的用户地址空间 `APP_BASE_ADDRESS` 处，并刷新指令缓存；
//! 3. 构造该应用的初始 Trap 上下文，交给 `__restore` 切换到用户态执行。

#![allow(static_mut_refs)]

use crate::trap::TrapContext;
use core::arch::asm;

const MAX_APP_NUM: usize = 16;
const APP_BASE_ADDRESS: usize = 0x80400000;
const APP_SIZE_LIMIT: usize = 0x20000;

// 与 `link_app.S` 中生成的符号一一对应。
extern "C" {
    fn _num_app();
}

struct AppManager {
    num_app: usize,
    current_app: usize,
    app_start: [usize; MAX_APP_NUM + 1],
}

impl AppManager {
    /// 从 `_num_app` 处的静态数据中解析出应用数目与应用起始地址表。
    ///
    /// `link_app.S` 在 `_num_app` 处依次放置：应用个数、`num_app` 个
    /// `app_i_start`，以及最后一个 `app_{n-1}_end`，共 `num_app + 2` 个字。
    fn get_app_data() -> Self {
        let num_app_ptr = _num_app as *const () as usize as *const usize;
        let num_app = unsafe { num_app_ptr.read_volatile() };
        let mut app_start: [usize; MAX_APP_NUM + 1] = [0; MAX_APP_NUM + 1];
        let app_start_raw: &[usize] =
            unsafe { core::slice::from_raw_parts(num_app_ptr.add(1), num_app + 1) };
        app_start[..=num_app].copy_from_slice(app_start_raw);
        Self {
            num_app,
            current_app: 0,
            app_start,
        }
    }

    /// 打印应用数目与各应用被链接到的位置。
    fn print_app_info(&self) {
        println!("[kernel] num_app = {}", self.num_app);
        for i in 0..self.num_app {
            println!(
                "[kernel] app_{} [{:#x}, {:#x})",
                i,
                self.app_start[i],
                self.app_start[i + 1]
            );
        }
    }

    /// 把第 `app_id` 个应用拷贝到 `APP_BASE_ADDRESS`。
    ///
    /// # Safety
    /// 调用者必须保证 `app_id < num_app`，且 `APP_BASE_ADDRESS` 起的
    /// `APP_SIZE_LIMIT` 字节不承载内核自身的数据。
    unsafe fn load_app(&self, app_id: usize) {
        if app_id >= self.num_app {
            panic!("All applications completed!");
        }
        println!("[kernel] Loading app_{}", app_id);

        // 清空待加载区域：上界取 APP_SIZE_LIMIT 与数据段末尾的较小者，
        // 避免清掉紧随其后的内核数据。
        let clear_end = (APP_BASE_ADDRESS + APP_SIZE_LIMIT).min(self.app_start[self.num_app]);
        (APP_BASE_ADDRESS..clear_end).for_each(|addr| (addr as *mut u8).write_volatile(0));

        let app_size = self.app_start[app_id + 1] - self.app_start[app_id];
        let dst = core::slice::from_raw_parts_mut(APP_BASE_ADDRESS as *mut u8, app_size);
        let src = core::slice::from_raw_parts(self.app_start[app_id] as *const u8, app_size);
        dst.copy_from_slice(src);

        // 应用的指令刚被写入内存，需要刷新 I-Cache 才能保证取到新代码。
        asm!("fence.i");
    }

    fn move_to_next_app(&mut self) {
        self.current_app += 1;
    }
}

static mut APP_MANAGER: AppManager = AppManager {
    num_app: 0,
    current_app: 0,
    app_start: [0; MAX_APP_NUM + 1],
};

/// 内核初始化阶段调用，解析应用信息并打印。
pub fn init() {
    unsafe {
        APP_MANAGER = AppManager::get_app_data();
        APP_MANAGER.print_app_info();
    }
}

/// 切换到下一个应用：加载、更新游标、构造上下文并跳进用户态。
pub fn run_next_app() -> ! {
    unsafe {
        let current_app = APP_MANAGER.current_app;
        APP_MANAGER.load_app(current_app);
        APP_MANAGER.move_to_next_app();
        let ctx_ptr = crate::trap::KERNEL_STACK.push_context(TrapContext::app_init_context(
            APP_BASE_ADDRESS,
            crate::trap::USER_STACK.get_sp(),
        ));
        crate::trap::restore(ctx_ptr as *const _ as usize);
    }
}
