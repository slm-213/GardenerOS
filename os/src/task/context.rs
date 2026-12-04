//! 任务上下文。
//!
//! 任务切换发生在内核里，不涉及特权级的变化，因此需要保存的东西比 Trap
//! 上下文少得多：只需要保存 `ra` 与 `s0`~`s11` 这 12 个被调用者保存寄存器。
//! `sp` 由 `__switch` 自己交换，不需要放进结构体里。

/// 与 `switch.S` 中的保存顺序严格一致的任务上下文。
#[repr(C)]
pub struct TaskContext {
    /// 返回地址。任务第一次被调度时指向 `__restore`。
    ra: usize,
    /// s0~s11 这 12 个被调用者保存寄存器。
    s: [usize; 12],
}

impl TaskContext {
    /// 构造一个指向 `__restore` 的初始任务上下文。
    ///
    /// 第一次切换到该任务时 `__switch` 会 `ret` 到 `__restore`，而此时
    /// `sp` 正好指向同一块内核栈上紧邻的 Trap 上下文，于是 `__restore`
    /// 直接从那块上下文恢复并 `sret`，任务就从它的入口地址开始执行。
    pub fn goto_restore() -> Self {
        extern "C" {
            fn __restore();
        }
        Self {
            ra: __restore as *const () as usize,
            s: [0; 12],
        }
    }
}
