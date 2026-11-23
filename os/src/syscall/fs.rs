//! 文件相关的系统调用。本实验只实现「写标准输出」这一个。

use core::slice::from_raw_parts;
use core::str::from_utf8;

const FD_STDOUT: usize = 1;

/// 把用户态的一段字节写到指定文件描述符。
///
/// 内核借助裸指针与长度重建一个切片，再用 `from_utf8` 校验合法性；
/// 校验失败说明应用传进来的地址或长度有问题，直接 `expect` 暴露。
pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    match fd {
        FD_STDOUT => {
            let slice = unsafe { from_raw_parts(buf, len) };
            let str = from_utf8(slice).expect("invalid utf8 string");
            print!("{}", str);
            len as isize
        }
        _ => {
            panic!("Unsupported fd in sys_write!");
        }
    }
}
