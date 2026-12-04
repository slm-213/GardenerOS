//! 进程相关的系统调用。

use crate::task::{exit_current_and_run_next, suspend_current_and_run_next};

/// 应用的 `main` 返回后调用 `exit`，内核打印退出码并把该任务标记为已结束。
///
/// 返回值类型是 `!`：这条调用链不能回到用户态，因为该任务已经不会再被调度。
pub fn sys_exit(exit_code: i32) -> ! {
    println!("[kernel] Application exited with code {}", exit_code);
    exit_current_and_run_next();
    panic!("Unreachable in sys_exit!");
}

/// 应用主动让出 CPU：当前任务转为就绪，内核切换到下一个就绪任务。
///
/// 与批处理系统的关键差别在于这里会返回：被让出的任务之后还会被重新调度，
/// 从 `__switch` 返回到本函数，再沿 `sret` 回到用户态的下一条指令。
pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}
