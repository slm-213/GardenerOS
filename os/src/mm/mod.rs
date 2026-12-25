//! 内核内存管理子系统。
//!
//! 启动时先初始化伙伴堆分配器，再把内核镜像末尾到 `MEMORY_END` 之间的物理帧
//! 交给帧分配器，最后建立内核自己的多级页表并激活。此后内核以虚拟地址运行，
//! 用户程序则各自拥有独立的地址空间。

pub mod address;

mod frame_allocator;
mod heap_allocator;
mod memory_set;
mod page_table;

use address::{StepByOne, VPNRange};
pub use address::{PhysAddr, PhysPageNum, VirtAddr, VirtPageNum};
pub use frame_allocator::{frame_alloc, FrameTracker};
pub use memory_set::{remap_test, MapPermission, MemorySet, KERNEL_SPACE};
pub use page_table::{
    translated_byte_buffer, translated_refmut, translated_str, PageTable, PageTableEntry, PTEFlags,
};

/// 初始化堆、物理帧分配器，并切换到内核地址空间。
pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();
    KERNEL_SPACE.exclusive_access().activate();
}
