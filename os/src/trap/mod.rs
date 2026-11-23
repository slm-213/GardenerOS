//! Trap 处理与特权级切换。
//!
//! 模块分三块：
//! * `trap.S` 提供汇编层的 `__alltraps` / `__restore`，负责寄存器的保存与恢复；
//! * `context` 定义与汇编严格对应的 `TrapContext`；
//! * 本文件提供 `trap_handler` 这个 Rust 侧的 Trap 分发器，以及内核栈、用户栈。

use crate::batch::run_next_app;
use crate::syscall::syscall;
use core::arch::global_asm;
use riscv::register::{
    scause::{self, Exception, Trap},
    stval, stvec,
};

global_asm!(include_str!("trap.S"));

pub mod context;

pub use context::TrapContext;

// 汇编层 `__restore`：把参数当作 TrapContext 的地址，恢复现场并 `sret`。
extern "C" {
    fn __restore(cx_addr: usize);
}

/// 切换用户态：把 `cx_addr` 处的上下文装载到 CPU 并 `sret`。
///
/// # Safety
/// `cx_addr` 必须指向一个已由 `KernelStack::push_context` 写入、
/// 且内容可读的 `TrapContext`。
pub unsafe fn restore(cx_addr: usize) -> ! {
    __restore(cx_addr);
    unreachable!()
}

const USER_STACK_SIZE: usize = 4096 * 2;
const KERNEL_STACK_SIZE: usize = 4096 * 2;

/// 每个任务使用独立的内核栈，页对齐以便后续实验做地址映射。
#[repr(align(4096))]
pub struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

impl KernelStack {
    /// 栈顶地址，即内核栈的最高地址。
    pub fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + KERNEL_STACK_SIZE
    }

    /// 在栈顶压入一个 `TrapContext`，返回它在新栈顶上的地址。
    pub fn push_context(&self, cx: TrapContext) -> &'static mut TrapContext {
        let cx_ptr = (self.get_sp() - core::mem::size_of::<TrapContext>()) as *mut TrapContext;
        unsafe { cx_ptr.write(cx) };
        unsafe { cx_ptr.as_mut().unwrap() }
    }
}

#[repr(align(4096))]
pub struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

impl UserStack {
    /// 用户栈栈顶，向下增长。
    pub fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + USER_STACK_SIZE
    }
}

pub static KERNEL_STACK: KernelStack = KernelStack {
    data: [0; KERNEL_STACK_SIZE],
};
pub static USER_STACK: UserStack = UserStack {
    data: [0; USER_STACK_SIZE],
};

/// 把 `stvec` 指向 `__alltraps`，模式设为 Direct。
///
/// 从此以后，任何在 S 态或 U 态发生的异常、中断都会直接跳到 `__alltraps`。
pub fn init() {
    extern "C" {
        fn __alltraps();
    }
    unsafe {
        stvec::write(__alltraps as *const () as usize, stvec::TrapMode::Direct);
    }
}

/// Trap 分发器，由 `__alltraps` 以 `a0 = &mut TrapContext` 调用。
///
/// 返回值的地址会被 `__restore` 用来恢复现场，因此可以在这里替换掉整个上下文。
#[no_mangle]
pub fn trap_handler(cx: &mut TrapContext) -> &mut TrapContext {
    let scause = scause::read();
    let stval = stval::read();
    match scause.cause() {
        // 用户态执行 ecall：系统调用入口。
        Trap::Exception(Exception::UserEnvCall) => {
            // sepc 此刻指向 ecall 自身，+4 才能让 sret 返回到下一条指令。
            cx.sepc += 4;
            // a7(x17) 是系统调用号，a0~a2(x10~x12) 是三个参数，返回值写回 a0。
            cx.x[10] = syscall(cx.x[17], [cx.x[10], cx.x[11], cx.x[12]]) as usize;
        }
        // 应用访问了非法地址：本实验没有页表，任何越界访问都会落到这里。
        Trap::Exception(Exception::StoreFault) | Trap::Exception(Exception::StorePageFault) => {
            println!("[kernel] PageFault in application, core dumped.");
            run_next_app();
        }
        // 应用执行了特权指令（例如 hello_world 里那条 sret）。
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            run_next_app();
        }
        other => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", other, stval);
        }
    }
    cx
}
