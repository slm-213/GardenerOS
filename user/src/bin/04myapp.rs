#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, yield_};

/// 实验6 的新应用。它打印局部数组的虚拟地址、计算校验和，并等待一段时间。
/// 任务拥有独立地址空间，因此虚拟地址在应用内部稳定，同时可由内核映射到物理帧。
#[no_mangle]
fn main() -> i32 {
    let arr = [11usize; 8];
    let va = arr.as_ptr() as usize;
    println!("myapp: stack array va = {:#x}", va);

    let mut sum = 0usize;
    for i in 0..8 {
        sum += arr[i] * (i + 1);
    }
    println!("myapp: sum = {}", sum);

    let t0 = get_time();
    while get_time() - t0 < 50 {
        yield_();
    }
    println!("myapp: stack array va = {:#x}", arr.as_ptr() as usize);
    println!("myapp: elapsed = {} ms", get_time() - t0);
    println!("Test myapp OK!");
    0
}
