//! 任务切换的汇编实现。
#
# __switch(current_task_cx_ptr, next_task_cx_ptr)
#   a0 指向当前任务保存上下文的位置，a1 指向下一个任务保存上下文的位置。
#   全部操作在内核地址空间内完成，内核栈的虚拟地址在切换前后都有效。

.altmacro
.macro SAVE_SN n
    sd s\n, (\n+2)*8(a0)
.endm
.macro LOAD_SN n
    ld s\n, (\n+2)*8(a1)
.endm

    .section .text
    .globl __switch
__switch:
    # 保存当前任务的内核栈指针
    sd sp, 8(a0)
    # 保存 ra 与 s0~s11
    sd ra, 0(a0)
    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n + 1
    .endr
    # 恢复下一个任务的 ra 与 s0~s11
    ld ra, 0(a1)
    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n + 1
    .endr
    # 恢复下一个任务的内核栈指针
    ld sp, 8(a1)
    ret
