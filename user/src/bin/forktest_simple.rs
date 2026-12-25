#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{fork, getpid, waitpid};

#[no_mangle]
fn main() -> i32 {
    println!("forktest_simple: pid = {}", getpid());
    let pid = fork();
    if pid == 0 {
        println!("forktest_simple: child pid = {}", getpid());
        42
    } else {
        let mut exit_code = 0;
        let waited = waitpid(pid as usize, &mut exit_code);
        println!(
            "forktest_simple: parent wait pid = {}, exit_code = {}",
            waited, exit_code
        );
        0
    }
}
