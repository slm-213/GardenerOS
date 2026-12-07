#![no_std]
#![no_main]

#[macro_use]
mod console;
mod config;
mod lang_items;
mod loader;
mod sbi;
mod syscall;
mod task;
mod timer;
mod trap;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }
    let sbss_ptr = sbss as *const () as usize;
    let ebss_ptr = ebss as *const () as usize;
    (sbss_ptr..ebss_ptr).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[no_mangle]
pub fn rust_main() -> ! {
    clear_bss();
    println!("[kernel] Hello, world!");
    trap::init();
    // 批处理系统是逐个装载、跑完再装下一个；进入多道程序后一次性把所有应用
    // 装到各自的固定地址，之后由任务管理器在它们之间切换。
    loader::load_apps();
    // 分时多任务需要两个动作才成立：先让 S 态收得到定时器中断，再设下第一个
    // 阈值。两件事都必须在第一个任务开始执行之前完成，否则第一个任务一旦
    // 进入死循环就没有任何力量能打断它。
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    task::run_first_task();
    panic!("Unreachable in rust_main!");
}
