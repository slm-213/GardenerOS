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
//!
//! 进入本实验后又多了一路来源：时钟中断。它由 S 态定时器触发，与应用的
//! 主动 `yield` 走的是同一个切换函数，区别只在于是内核强行插入切换点。

use crate::syscall::syscall;
use crate::task::{exit_current_and_run_next, suspend_current_and_run_next};
use crate::timer::set_next_trigger;
use core::arch::global_asm;
use riscv::register::{
    scause::{self, Exception, Interrupt, Trap},
    sie,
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

/// 打开 S 态的定时器中断。
///
/// `sie` 是中断使能寄存器，`stimer` 这一位置位之后，`mtime` 越过 `mtimecmp`
/// 触发的中断才会被送到 S 态。只置这一位并不会立刻产生中断，真正让中断
/// 发生的是随后设置的阈值。`sstatus.sie` 这一位在 `sret` 时取自 `sstatus.spie`，
/// 所以本函数只负责打开定时器那一路，`spie` 的初值由
/// `TrapContext::app_init_context` 负责置位。
pub fn enable_timer_interrupt() {
    unsafe {
        sie::set_stimer();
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
        // 应用访问了非法地址。本实验的应用不会触发，保留分支以便排查。
        Trap::Exception(Exception::StoreFault) | Trap::Exception(Exception::StorePageFault) => {
            println!(
                "[kernel] PageFault in application, bad addr = {:#x}, bad instruction = {:#x}, core dumped.",
                stval, cx.sepc
            );
            exit_current_and_run_next();
        }
        // 应用执行了特权指令。
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next();
        }
        // 时钟中断：这是抢占式调度的入口。
        //
        // 处理分两步。先重设阈值，否则 `mtime` 一直停在 `mtimecmp` 之后，
        // 下一次中断永远不会到来；再把当前任务放回就绪队列并切走。切走时
        // 被保存的 `sepc` 正指向被中断的那条用户指令，等它被重新调度时
        // 会从同一条指令继续执行，应用完全感知不到中间发生过切换。
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            suspend_current_and_run_next();
        }
        other => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", other, stval);
        }
    }
    cx
}
