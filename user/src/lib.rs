#![no_std]
#![feature(linkage)]

#[macro_use]
pub mod console;
mod lang_items;
mod syscall;

use syscall::{sys_exit, sys_get_time, sys_yield};

#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start() -> ! {
    sys_exit(main());
    panic!("unreachable after sys_exit!");
}

/// 让出 CPU。
pub fn yield_() -> isize {
    sys_yield()
}

/// 读取当前时刻，单位毫秒。
pub fn get_time() -> isize {
    sys_get_time()
}

#[linkage = "weak"]
#[no_mangle]
fn main() -> i32 {
    panic!("Cannot find main!");
}
