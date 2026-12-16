//! `__switch` 的 Rust 侧声明。

use core::arch::global_asm;

global_asm!(include_str!("switch.S"));

use super::TaskContext;

extern "C" {
    /// 保存当前任务的上下文并恢复到下一个任务的上下文。
    pub fn __switch(current_task_cx_ptr: *mut TaskContext, next_task_cx_ptr: *const TaskContext);
}
