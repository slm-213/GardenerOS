#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{fork, getpid, sleep, wait, yield_};

const N: usize = 8;

#[no_mangle]
fn main() -> i32 {
    println!("forktest2: parent pid = {}", getpid());
    for i in 0..N {
        let pid = fork();
        if pid == 0 {
            println!("forktest2: child {} pid = {}", i, getpid());
            for _ in 0..50 {
                yield_();
            }
            println!("forktest2: child {} done", i);
            return i as i32;
        }
    }
    sleep(200);
    for _ in 0..N {
        let mut code = 0;
        let pid = wait(&mut code);
        println!("forktest2: released pid = {}, exit_code = {}", pid, code);
    }
    println!("forktest2 passed!");
    0
}
