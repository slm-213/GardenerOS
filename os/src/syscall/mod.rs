//! 系统调用分发。
//!
//! 用户态通过 `ecall` 陷入内核，调用号放在 a7（x17），参数放在 a0~a2。
//! `trap_handler` 识别出 `UserEnvCall` 后把这三个值交给 `syscall`，
//! 本模块再按调用号分派到具体的实现。

mod fs;
mod process;

use fs::sys_write;
use process::{sys_exit, sys_get_time, sys_yield};

const SYSCALL_WRITE: usize = 64;
const SYSCALL_EXIT: usize = 93;
const SYSCALL_YIELD: usize = 124;
const SYSCALL_GET_TIME: usize = 169;

/// 按系统调用号分发。返回值会被写回用户态的 a0。
pub fn syscall(syscall_id: usize, args: [usize; 3]) -> isize {
    match syscall_id {
        SYSCALL_WRITE => sys_write(args[0], args[1] as *const u8, args[2]),
        SYSCALL_EXIT => sys_exit(args[0] as i32),
        SYSCALL_YIELD => sys_yield(),
        SYSCALL_GET_TIME => sys_get_time(),
        _ => panic!("Unsupported syscall_id: {}", syscall_id),
    }
}
