//! 内核中各模块共用的常量。
//!
//! 批处理系统把这些常量散落在 `batch.rs` 与 `trap` 模块里；进入多道程序之后，
//! `loader`、`task`、`trap` 三个模块都要用到它们，集中到一个文件可以避免
//! 同一份数值在多处重复定义。

/// 每个应用的用户栈大小。
pub const USER_STACK_SIZE: usize = 4096 * 2;
/// 每个任务在内核中使用的栈大小。
pub const KERNEL_STACK_SIZE: usize = 4096 * 2;
/// 内核同时支持的最大应用数，决定任务控制块数组与内核栈数组的长度。
pub const MAX_APP_NUM: usize = 4;
/// 第一个应用的装载基址，后续应用依次向后错开 `APP_SIZE_LIMIT`。
pub const APP_BASE_ADDRESS: usize = 0x80400000;
/// 单个应用可占用的地址区间长度，也是相邻两个应用基址之间的间隔。
pub const APP_SIZE_LIMIT: usize = 0x20000;
/// QEMU 所在平台的时钟频率，单位是赫兹。
///
/// 该数值随平台变化，virt 机器上为 12.5 MHz。它只用来把周期数换算成
/// 时间，以及决定一个时间片对应多少个周期。
pub const CLOCK_FREQ: usize = 12500000;
/// 内核堆空间大小，供伙伴分配器使用。
pub const KERNEL_HEAP_SIZE: usize = 0x30_0000;
/// 物理页大小与页内偏移位数。
pub const PAGE_SIZE: usize = 0x1000;
pub const PAGE_SIZE_BITS: usize = 0xc;
/// 物理内存上界，`ekernel` 之后、该地址以下的内存都交给帧分配器管理。
pub const MEMORY_END: usize = 0x80800000;
/// 跳板页虚拟地址，位于用户地址空间最高一页；Trap 上下文放在它前一页。
pub const TRAMPOLINE: usize = usize::MAX - PAGE_SIZE + 1;
pub const TRAP_CONTEXT: usize = TRAMPOLINE - PAGE_SIZE;

/// 返回第 `app_id` 个任务的内核栈在虚拟地址空间中的区间。
///
/// 栈区自 `TRAMPOLINE` 向下依次排列，每个任务占一个内核栈加一个保护页。
pub fn kernel_stack_position(app_id: usize) -> (usize, usize) {
    let top = TRAMPOLINE - app_id * (KERNEL_STACK_SIZE + PAGE_SIZE);
    let bottom = top - KERNEL_STACK_SIZE;
    (bottom, top)
}
