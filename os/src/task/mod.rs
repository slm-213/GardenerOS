//! 任务管理与协作式调度。
//!
//! 与批处理系统的 `batch` 模块相比，本模块不再「运行完一个就把下一个装到
//! 同一地址」，而是维护一张固定的任务表，靠任务的 `Ready` 状态决定下一个
//! 该跑谁。调度是协作式的：只有当前任务主动 `yield` 或退出时才会发生切换。

mod context;
mod switch;
mod task;

use crate::config::MAX_APP_NUM;
use crate::loader::{get_num_app, init_app_cx};
use core::cell::RefCell;
use lazy_static::*;
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

pub use context::TaskContext;

/// 全局任务管理器。
pub struct TaskManager {
    /// 任务表中的有效任务个数，来自 `link_app.S`。
    num_app: usize,
    /// 内部可变部分：任务表与当前任务的下标。
    inner: RefCell<TaskManagerInner>,
}

struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current_task: usize,
}

// 任务管理器会被多个上下文通过全局静态变量访问，而 `RefCell` 本身不是 `Sync`。
// 单核环境下不存在真正的并发访问，因此手动声明为 `Sync`。
unsafe impl Sync for TaskManager {}

lazy_static! {
    pub static ref TASK_MANAGER: TaskManager = {
        let num_app = get_num_app();
        let mut tasks = [TaskControlBlock {
            task_cx_ptr: 0,
            task_status: TaskStatus::UnInit,
        }; MAX_APP_NUM];
        // 为每个应用准备好内核栈上的上下文，并把状态置为就绪。
        for i in 0..num_app {
            tasks[i].task_cx_ptr = init_app_cx(i) as *const _ as usize;
            tasks[i].task_status = TaskStatus::Ready;
        }
        TaskManager {
            num_app,
            inner: RefCell::new(TaskManagerInner {
                tasks,
                current_task: 0,
            }),
        }
    };
}

impl TaskManager {
    /// 从第一个任务开始执行。
    ///
    /// 当前还没有任何任务在运行，因此 `__switch` 的第一个参数没有实际意义，
    /// 传一个占位值即可，它的上下文会被丢弃。
    fn run_first_task(&self) {
        self.inner.borrow_mut().tasks[0].task_status = TaskStatus::Running;
        let next_task_cx_ptr2 = self.inner.borrow().tasks[0].get_task_cx_ptr2();
        let _unused: usize = 0;
        unsafe {
            __switch(&_unused as *const _, next_task_cx_ptr2);
        }
    }

    /// 把当前任务标记为就绪，它之后还会被再次调度。
    fn mark_current_suspended(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = TaskStatus::Ready;
    }

    /// 把当前任务标记为已结束，它不会再被调度。
    fn mark_current_exited(&self) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = TaskStatus::Exited;
    }

    /// 从当前任务的下一个开始环状扫描，找到第一个就绪的任务。
    ///
    /// 扫描范围是 `current + 1` 到 `current + num_app`，取模之后正好覆盖
    /// 所有任务各一次，从而保证不会一直选中自己，也保证不会漏掉任何一个。
    fn find_next_task(&self) -> Option<usize> {
        let inner = self.inner.borrow();
        let current = inner.current_task;
        (current + 1..current + self.num_app + 1)
            .map(|id| id % self.num_app)
            .find(|id| inner.tasks[*id].task_status == TaskStatus::Ready)
    }

    /// 切换到下一个就绪任务；若已无就绪任务则说明所有应用都跑完了。
    fn run_next_task(&self) {
        if let Some(next) = self.find_next_task() {
            let mut inner = self.inner.borrow_mut();
            let current = inner.current_task;
            inner.tasks[next].task_status = TaskStatus::Running;
            inner.current_task = next;
            let current_task_cx_ptr2 = inner.tasks[current].get_task_cx_ptr2();
            let next_task_cx_ptr2 = inner.tasks[next].get_task_cx_ptr2();
            // 必须在调用 __switch 之前释放借用，否则切换回来之后
            // 再次借用同一份 RefCell 会触发运行时错误。
            core::mem::drop(inner);
            unsafe {
                __switch(current_task_cx_ptr2, next_task_cx_ptr2);
            }
        } else {
            panic!("All applications completed!");
        }
    }
}

/// 从第一个任务开始执行，不返回。
pub fn run_first_task() {
    TASK_MANAGER.run_first_task();
}

/// 让出 CPU：当前任务转为就绪，然后切换到下一个就绪任务。
pub fn suspend_current_and_run_next() {
    TASK_MANAGER.mark_current_suspended();
    TASK_MANAGER.run_next_task();
}

/// 结束当前任务：标记为已结束，然后切换到下一个就绪任务。
pub fn exit_current_and_run_next() {
    TASK_MANAGER.mark_current_exited();
    TASK_MANAGER.run_next_task();
}
