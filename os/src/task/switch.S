# 任务切换的汇编实现。
#
# __switch(current_task_cx_ptr2, next_task_cx_ptr2)
#   a0 指向「存放当前任务上下文地址的那个单元」
#   a1 指向「存放下一个任务上下文地址的那个单元」
#
# 与 Trap 的保存恢复不同，任务切换全程停留在 S 态，不需要动 sstatus 与 sepc，
# 只需要保存 ra 与 s0~s11，sp 本身由这里的栈操作完成交换。

.altmacro
.macro SAVE_SN n
    sd s\n, (\n+1)*8(sp)
.endm
.macro LOAD_SN n
    ld s\n, (\n+1)*8(sp)
.endm

    .section .text
    .globl __switch
__switch:
    # 在当前任务的内核栈上就地分配 13 个字：ra 与 s0~s11。
    addi sp, sp, -13*8
    # 把这块空间的地址写回当前任务控制块，下次切回来时从这里恢复。
    sd sp, 0(a0)
    # 保存返回地址与被调用者保存寄存器。
    sd ra, 0(sp)
    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n + 1
    .endr
    # 换成下一个任务的内核栈：它的地址从任务控制块里取出。
    ld sp, 0(a1)
    # 恢复下一个任务的寄存器。
    ld ra, 0(sp)
    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n + 1
    .endr
    # 释放这块上下文空间并返回，返回到的是该任务当初被打断的位置。
    addi sp, sp, 13*8
    ret
