//! 应用镜像的加载模块。
//!
//! 进入地址空间后应用不再被拷贝到固定位置，而是以 ELF 镜像的形式内嵌在
//! 内核数据段中，任务创建时由 ELF 解析器按各加载段建立独立映射。

/// 从 `link_app.S` 生成的静态数据中读出应用个数。
pub fn get_num_app() -> usize {
    extern "C" {
        fn _num_app();
    }
    unsafe { (_num_app as *const () as *const usize).read_volatile() }
}

/// 返回第 `app_id` 个应用的完整 ELF 镜像字节切片。
pub fn get_app_data(app_id: usize) -> &'static [u8] {
    extern "C" {
        fn _num_app();
    }
    let num_app_ptr = _num_app as *const () as *const usize;
    let num_app = get_num_app();
    let app_start = unsafe { core::slice::from_raw_parts(num_app_ptr.add(1), num_app + 1) };
    assert!(app_id < num_app);
    unsafe {
        core::slice::from_raw_parts(
            app_start[app_id] as *const u8,
            app_start[app_id + 1] - app_start[app_id],
        )
    }
}
