#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::read;

#[no_mangle]
fn main() -> i32 {
    println!("test_echo: type q to quit");
    let mut buf = [0u8; 1];
    loop {
        if read(0, &mut buf) <= 0 {
            break;
        }
        if buf[0] == b'q' {
            break;
        }
        print!("{}", buf[0] as char);
    }
    println!("\ntest_echo: done");
    0
}
