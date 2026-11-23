#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

/// 思考题①要求的自研应用：在用户态完成递归求斐波那契与冒泡排序，
/// 并通过 `sys_write` 把中间结果打印到内核的串口控制台。

const FIB_N: usize = 15;

fn fib(n: usize) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fib(n - 1) + fib(n - 2)
    }
}

fn bubble_sort(a: &mut [u32]) {
    let len = a.len();
    for i in 0..len {
        for j in 0..len - 1 - i {
            if a[j] > a[j + 1] {
                a.swap(j, j + 1);
            }
        }
    }
}

#[no_mangle]
pub fn main() -> i32 {
    print!("[myapp] fibonacci:");
    for i in 0..FIB_N {
        print!(" {}", fib(i));
    }
    println!("");

    let mut data: [u32; 10] = [7, 3, 9, 1, 8, 2, 6, 4, 5, 0];
    print!("[myapp] before sort:");
    for x in data.iter() {
        print!(" {}", x);
    }
    println!("");

    bubble_sort(&mut data);

    print!("[myapp] after  sort:");
    for x in data.iter() {
        print!(" {}", x);
    }
    println!("");

    println!("[myapp] done");
    0
}
