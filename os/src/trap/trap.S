# 汇编层的 Trap 入口与出口。
#
# 保存/恢复 34 个「槽位」：x0~x31 共 32 个，加上 sstatus 和 sepc，
# 与 Rust 侧 #[repr(C)] 的 TrapContext 完全对应。

.altmacro
.macro SAVE_GP n
    sd x\n, \n*8(sp)
.endm
.macro LOAD_GP n
    ld x\n, \n*8(sp)
.endm

    .section .text
    .globl __alltraps
    .globl __restore
    .align 2
__alltraps:
    # sscratch 里存着用户栈指针，它与 sp（内核栈）互换，
    # 这样下面的 sd 全部落在内核栈上，用户栈内容不会被破坏。
    csrrw sp, sscratch, sp
    # 分配 TrapContext 的空间（34 * 8 = 272 字节）。
    addi sp, sp, -34*8

    # x0 恒为 0，无需保存；x2(sp) 稍后单独处理。
    sd x1, 1*8(sp)
    .set n, 3
    .rept 29
        SAVE_GP %n
        .set n, n+1
    .endr

    # 保存两个 CSR：它们决定 sret 之后的特权级与返回地址。
    csrr t0, sstatus
    csrr t1, sepc
    sd t0, 32*8(sp)
    sd t1, 33*8(sp)

    # 用户栈指针此刻在 sscratch 中，补存到 x2 的位置。
    csrr t2, sscratch
    sd t2, 2*8(sp)

    # a0 = &mut TrapContext，作为 trap_handler 的唯一参数。
    mv a0, sp
    call trap_handler

__restore:
    # 进入这里时 sp 已经指向要恢复的 TrapContext，因此不需要再从 a0 取地址。
    #
    # 这一行在批处理系统里是 mv sp, a0，那时 __restore 由 Rust 以函数调用
    # 的形式传入上下文地址；引入任务切换之后，__restore 是 task 上下文里
    # 的 ra，靠 __switch 的 ret 跳进来，此时 sp 恰好就是上下文所在位置。
    #
    # 先恢复 CSR：sstatus 决定 sret 的特权级，sepc 决定跳转目标。
    ld t0, 32*8(sp)
    ld t1, 33*8(sp)
    csrw sstatus, t0
    csrw sepc, t1

    # 用户栈指针回填到 sscratch，等 sp 换回来之后再取用。
    ld t2, 2*8(sp)
    csrw sscratch, t2

    ld x1, 1*8(sp)
    .set n, 3
    .rept 29
        LOAD_GP %n
        .set n, n+1
    .endr

    # 释放上下文空间，并把 sp 与 sscratch 换回：
    # 此后 sp 是用户栈，sscratch 保存内核栈，供下一次 Trap 使用。
    addi sp, sp, 34*8
    csrrw sp, sscratch, sp
    sret
