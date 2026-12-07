//! 时钟与计时器。
//!
//! RISC-V 用一对寄存器提供计时：`mtime` 记录加电以来的时钟周期数，
//! `mtimecmp` 保存一个阈值，当 `mtime` 超过它时就产生一次时钟中断。
//! 这两个寄存器属于 M 态，S 态读不到也写不到，因此内核只能通过 SBI
//! 向上请求：读时间用 `time` 这个 CSR，设置阈值用 `SBI_SET_TIMER`。
//!
//! 有了这两件能力就能做两件事：按固定间隔重设阈值，从而等间隔地收到
//! 时钟中断，让内核可以剥夺 CPU；以及把周期数换算成毫秒，供应用查询。

use crate::config::CLOCK_FREQ;
use crate::sbi::set_timer;
use riscv::register::time;

/// 每秒的时钟中断次数。100 表示每个时间片 10 毫秒。
const TICKS_PER_SEC: usize = 100;

/// 每秒的毫秒数，用于把周期数换算成毫秒。
const MSEC_PER_SEC: usize = 1000;

/// 读出当前的时钟周期数。
pub fn get_time() -> usize {
    time::read()
}

/// 把下一次时钟中断的阈值设为当前时刻之后一个时间片。
///
/// 每进一次时钟中断都要重新调用一次，否则阈值停在过去，中断不会再来。
pub fn set_next_trigger() {
    set_timer(get_time() + CLOCK_FREQ / TICKS_PER_SEC);
}

/// 以毫秒为单位返回当前时刻。
pub fn get_time_ms() -> usize {
    time::read() / (CLOCK_FREQ / MSEC_PER_SEC)
}
