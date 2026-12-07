#![no_std]
#![feature(linkage)]

#[macro_use]
pub mod console;
mod lang_items;
mod syscall;

use syscall::{sys_exit, sys_get_time, sys_yield};

fn clear_bss() {
    extern "C" {
        fn start_bss();
        fn end_bss();
    }
    let start_bss_ptr = start_bss as *const () as usize;
    let end_bss_ptr = end_bss as *const () as usize;
    (start_bss_ptr..end_bss_ptr).for_each(|addr| unsafe {
        (addr as *mut u8).write_volatile(0);
    });
}

#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start() -> ! {
    clear_bss();
    sys_exit(main());
    panic!("unreachable after sys_exit!");
}

/// 用户库对外暴露的主动让出 CPU 的接口。
pub fn yield_() -> isize {
    sys_yield()
}

/// 用户库对外暴露的取当前时刻的接口，单位是毫秒。
pub fn get_time() -> isize {
    sys_get_time()
}

#[linkage = "weak"]
#[no_mangle]
fn main() -> i32 {
    panic!("Cannot find main!");
}
