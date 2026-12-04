//! `__switch` 的 Rust 侧声明。

use core::arch::global_asm;

global_asm!(include_str!("switch.S"));

extern "C" {
    /// 保存当前任务的上下文并恢复到下一个任务的上下文。
    ///
    /// 两个参数都是二级指针：它们指向任务控制块里的 `task_cx_ptr` 字段，
    /// 因为汇编需要把这个字段本身当作写入目标。
    pub fn __switch(current_task_cx_ptr2: *const usize, next_task_cx_ptr2: *const usize);
}
