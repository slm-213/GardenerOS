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
