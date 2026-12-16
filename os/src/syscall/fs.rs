//! 文件相关的系统调用。

use crate::mm::translated_byte_buffer;
use crate::task::current_user_token;

const FD_STDOUT: usize = 1;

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
