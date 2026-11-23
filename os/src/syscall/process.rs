//! 进程相关的系统调用。本实验只实现「退出」这一个。

use crate::batch::run_next_app;

/// 应用的 `main` 返回后调用 `exit`，内核打印退出码并直接切到下一个应用。
///
/// 返回值类型是 `!`：这条调用链不能回到用户态，因为该应用已经被认为结束。
pub fn sys_exit(exit_code: i32) -> ! {
    println!("[kernel] Application exited with code {}", exit_code);
    run_next_app()
}
