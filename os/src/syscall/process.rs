//! 进程相关的系统调用。

use crate::loader::get_app_data_by_name;
use crate::mm::{translated_refmut, translated_str};
use crate::task::{
    add_task, current_task, current_user_token, exit_current_and_run_next,
    suspend_current_and_run_next,
};
use crate::timer::get_time_ms;

/// 结束当前进程，保存退出码并把子进程交给初始进程。
pub fn sys_exit(exit_code: i32) -> isize {
    println!("[kernel] Application exited with code {}", exit_code);
    exit_current_and_run_next(exit_code);
    0
}

/// 应用主动让出 CPU：当前任务转为就绪，内核切换到下一个就绪任务。
pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}

/// 返回当前时刻，单位是毫秒。
pub fn sys_get_time() -> isize {
    get_time_ms() as isize
}

pub fn sys_getpid() -> isize {
    current_task().unwrap().getpid() as isize
}

pub fn sys_fork() -> isize {
    let current_task = current_task().unwrap();
    let child_task = current_task.fork();
    let child_pid = child_task.getpid();
    add_task(child_task);
    child_pid as isize
}

pub fn sys_exec(path: *const u8, _args: *const usize, _len: usize) -> isize {
    let token = current_user_token();
    let path = translated_str(token, path);
    if let Some(data) = get_app_data_by_name(path.as_str()) {
        let task = current_task().unwrap();
        task.exec(data);
        0
    } else {
        -1
    }
}

pub fn sys_waitpid(pid: isize, exit_code_ptr: *mut i32) -> isize {
    let task = current_task().unwrap();
    let token = current_user_token();
    let mut inner = task.inner_exclusive_access();
    if let Some((idx, _)) = inner
        .children
        .iter()
        .enumerate()
        .find(|(_, child)| pid == -1 || child.getpid() as isize == pid)
    {
        let child = inner.children[idx].clone();
        if child.is_zombie() {
            inner.children.remove(idx);
            let child_pid = child.getpid();
            let exit_code = child.inner_exclusive_access().exit_code;
            *translated_refmut(token, exit_code_ptr) = exit_code;
            return child_pid as isize;
        } else {
            return -2;
        }
    }
    -1
}
