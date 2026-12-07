//! Trap 上下文与内核栈的定义。
//!
//! 所谓「Trap 上下文」就是发生 Trap 时被打断的那条执行流所依赖的全部寄存器
//! 状态的快照。对批处理系统而言，它只需要保存通用寄存器 x0~x31 以及 sstatus、
//! sepc 这两个 CSRs，前者决定计算过程能否继续，后者决定 `sret` 之后回到哪里、
//! 以什么特权级继续执行。

use riscv::register::sstatus::{self, Sstatus, SPP};

/// 与 `trap.S` 中的保存顺序严格保持一致的 Trap 上下文。
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapContext {
    /// 通用寄存器 x0~x31。x0 恒为 0，但仍占位以简化下标计算。
    pub x: [usize; 32],
    /// 发生 Trap 前的 supervisor status 寄存器值。
    pub sstatus: Sstatus,
    /// 发生 Trap 前的程序计数器，`sret` 会跳回这里。
    pub sepc: usize,
}

impl TrapContext {
    /// 把应用的用户栈指针写进上下文的 x2（sp）字段。
    pub fn set_sp(&mut self, sp: usize) {
        self.x[2] = sp;
    }

    /// 构造一个「即将进入用户态」的初始上下文。
    ///
    /// * `entry` —— 应用的入口地址，会在 `sret` 之后成为新的 pc；
    /// * `sp` —— 应用可用的用户栈栈顶。
    ///
    /// 关键一步是把 `sstatus.spp` 置为 `User`：`sret` 依据该位决定返回后的
    /// 特权级，若仍为 `Supervisor`，应用就会以 S 态运行，特权级隔离形同虚设。
    pub fn app_init_context(entry: usize, sp: usize) -> Self {
        let mut sstatus = sstatus::read();
        sstatus.set_spp(SPP::User);
        // sret 执行时 SIE 取自 SPIE，SPIE 再被置 1。若这里不显式置位，
        // 第一次 sret 之后 S 态全局中断就是关闭的，时钟中断永远进不来。
        sstatus.set_spie(true);
        let mut cx = Self {
            x: [0; 32],
            sstatus,
            sepc: entry,
        };
        cx.set_sp(sp);
        cx
    }
}
