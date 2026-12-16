//! Trap 上下文。
//!
//! 进入本实验后内核运行在自己的地址空间里，用户地址空间的 Trap 上下文无法
//! 再直接通过指针访问。每个任务仍然保存全部的通用寄存器与 sstatus、sepc，
//! 另外多出三项信息，供切换地址空间和跳回用户态使用。

use riscv::register::sstatus::{self, Sstatus, SPP};

/// 与 `trap.S` 中的保存顺序严格对应的 Trap 上下文。
#[repr(C)]
pub struct TrapContext {
    /// 通用寄存器 x0 到 x31。
    pub x: [usize; 32],
    pub sstatus: Sstatus,
    pub sepc: usize,
    /// 应用的内核态使用内核页表的 satp。
    pub kernel_satp: usize,
    /// 应用的内核栈栈顶，陷入内核后由汇编切换到这里。
    pub kernel_sp: usize,
    /// Rust 侧 Trap 分发函数 trap_handler 的地址。
    pub trap_handler: usize,
}

impl TrapContext {
    pub fn set_sp(&mut self, sp: usize) {
        self.x[2] = sp;
    }

    /// 构造即将进入用户态的初始上下文。
    pub fn app_init_context(
        entry: usize,
        sp: usize,
        kernel_satp: usize,
        kernel_sp: usize,
        trap_handler: usize,
    ) -> Self {
        let mut sstatus = sstatus::read();
        sstatus.set_spp(SPP::User);
        // sret 时 SIE 取自 SPIE，不置位的话用户态不会响应时钟中断。
        sstatus.set_spie(true);
        let mut cx = Self {
            x: [0; 32],
            sstatus,
            sepc: entry,
            kernel_satp,
            kernel_sp,
            trap_handler,
        };
        cx.set_sp(sp);
        cx
    }
}
