//! 任务上下文。
//!
//! 任务切换发生在内核里，需要保存的是当前内核执行流的返回地址、内核栈指针
//! 以及被调用者保存寄存器 s0~s11。

use crate::trap::trap_return;

/// 与 `switch.S` 中的保存顺序严格一致的任务上下文。
#[repr(C)]
pub struct TaskContext {
    /// 返回地址。任务第一次被调度时指向 trap_return。
    ra: usize,
    /// 内核栈指针。
    sp: usize,
    /// s0~s11 共 12 个被调用者保存寄存器。
    s: [usize; 12],
}

impl TaskContext {
    pub fn zero_init() -> Self {
        Self {
            ra: 0,
            sp: 0,
            s: [0; 12],
        }
    }

    /// 构造第一次切到该任务时使用的上下文。
    ///
    /// `ra` 指向 trap_return，第一次 `ret` 后由它完成从内核态回到用户态的准备。
    pub fn goto_trap_return(kstack_ptr: usize) -> Self {
        Self {
            ra: trap_return as *const () as usize,
            sp: kstack_ptr,
            s: [0; 12],
        }
    }
}
