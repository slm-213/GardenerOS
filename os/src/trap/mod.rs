//! Trap 处理与特权级切换。
//!
//! 模块分三块：
//! * `trap.S` 提供汇编层的 `__alltraps` / `__restore`，负责寄存器的保存与恢复；
//! * `context` 定义与汇编严格对应的 `TrapContext`；
//! * 本文件提供 `trap_handler` 这个 Rust 侧的 Trap 分发器。
//!
//! 与批处理系统相比有两处关键变化：
//! * 内核栈与用户栈不再只有一份，而是每个任务各一份，因此相关定义搬到了
//!   `loader` 模块；
//! * 应用出错时不再直接装载下一个应用，而是交给任务管理器做任务切换，
//!   所以这里不再需要 `run_next_app`。

use crate::syscall::syscall;
use core::arch::global_asm;
use riscv::register::{
    scause::{self, Exception, Trap},
    stval, stvec,
};

global_asm!(include_str!("trap.S"));

pub mod context;

pub use context::TrapContext;

// 汇编层 `__restore`：从当前 sp 指向的 TrapContext 恢复现场并 `sret`。
// 注意它不再接收上下文地址作为参数，sp 由调用者保证已经指向那块上下文。
extern "C" {
    pub fn __restore();
}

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
        // 应用访问了非法地址。
        //
        // 批处理系统在这里直接调用 run_next_app 装载下一个应用；进入多道程序
        // 之后切换由任务管理器负责，按实验指导书的要求把这条调用注释掉，
        // 本实验的三个应用也不会触发这条分支。
        Trap::Exception(Exception::StoreFault) | Trap::Exception(Exception::StorePageFault) => {
            println!("[kernel] PageFault in application, core dumped.");
            // crate::batch::run_next_app();
        }
        // 应用执行了特权指令。
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            // crate::batch::run_next_app();
        }
        other => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", other, stval);
        }
    }
    cx
}
