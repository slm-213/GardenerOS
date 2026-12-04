//! 任务控制块与任务状态。

/// 任务在系统中的四种状态。
///
/// * `UnInit` —— 尚未初始化，`MAX_APP_NUM` 之外的空槽位处于该状态；
/// * `Ready` —— 已就绪，等待被调度；
/// * `Running` —— 正在 CPU 上执行；
/// * `Exited` —— 已结束，不会再被调度。
#[derive(Copy, Clone, PartialEq)]
pub enum TaskStatus {
    UnInit,
    Ready,
    Running,
    Exited,
}

/// 任务控制块。内核为每个应用维护一个。
#[derive(Copy, Clone)]
pub struct TaskControlBlock {
    /// 该任务上下文的地址。任务切换时汇编会读写这个单元。
    pub task_cx_ptr: usize,
    /// 该任务当前的状态。
    pub task_status: TaskStatus,
}

impl TaskControlBlock {
    /// 返回 `task_cx_ptr` 字段本身的地址。
    ///
    /// `__switch` 需要的是这个字段的地址而不是它的值，因为汇编在保存当前
    /// 任务时要把新的上下文地址写回这个字段。
    pub fn get_task_cx_ptr2(&self) -> *const usize {
        &self.task_cx_ptr as *const usize
    }
}
