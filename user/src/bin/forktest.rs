#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{fork, getpid, wait};

const N: usize = 16;

#[no_mangle]
fn main() -> i32 {
    println!("forktest: parent pid = {}", getpid());
    for i in 0..N {
        let pid = fork();
        if pid == 0 {
            println!("forktest: child {} pid = {}", i, getpid());
            return i as i32;
        }
    }
    let mut code = 0;
    for _ in 0..N {
        let pid = wait(&mut code);
        println!("forktest: released pid = {}, exit_code = {}", pid, code);
    }
    println!("forktest passed!");
    0
}
