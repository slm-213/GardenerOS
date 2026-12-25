//! 文件相关的系统调用。

use crate::mm::{translated_byte_buffer, translated_refmut};
use crate::sbi::console_getchar;
use crate::task::current_user_token;
use crate::task::suspend_current_and_run_next;

const FD_STDIN: usize = 0;
const FD_STDOUT: usize = 1;

/// 从标准输入读取一个字节，暂无输入时让出 CPU。
pub fn sys_read(fd: usize, buf: *mut u8, len: usize) -> isize {
    match fd {
        FD_STDIN => {
            if len == 0 {
                return 0;
            }
            assert_eq!(len, 1, "Only support len = 1 in sys_read!");
            loop {
                let c = console_getchar();
                if c == usize::MAX {
                    suspend_current_and_run_next();
                } else {
                    *translated_refmut(current_user_token(), buf) = c as u8;
                    return 1;
                }
            }
        }
        _ => panic!("Unsupported fd in sys_read!"),
    }
}

/// 把用户缓冲区写到标准输出。
///
/// 用户缓冲区地址属于应用自己的地址空间，内核经 `translated_byte_buffer`
/// 逐页翻译后再按顺序输出。
pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDOUT => {
            let buffers = translated_byte_buffer(current_user_token(), buf, len);
            for buffer in buffers {
                print!("{}", core::str::from_utf8(buffer).expect("invalid utf8 string"));
            }
            len as isize
        }
        _ => panic!("Unsupported fd in sys_write!"),
    }
}
