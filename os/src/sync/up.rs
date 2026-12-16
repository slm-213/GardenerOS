//! 单处理器下的内部可变包装。
//!
//! `RefCell` 本身不是 `Sync`，而全局静态变量要求 `Sync`；单核环境下同一时刻
//! 只有一条执行流，只要在切换前释放借用，就不会真的并发访问。

use core::cell::{RefCell, RefMut};

pub struct UPSafeCell<T> {
    inner: RefCell<T>,
}

unsafe impl<T> Sync for UPSafeCell<T> {}

impl<T> UPSafeCell<T> {
    pub unsafe fn new(value: T) -> Self {
        Self {
            inner: RefCell::new(value),
        }
    }

    pub fn exclusive_access(&self) -> RefMut<'_, T> {
        self.inner.borrow_mut()
    }
}
