# 汇编层的 Trap 入口与出口，同时承担地址空间切换。
#
# __alltraps：用户态陷入时先把 sp 与 sscratch 互换，sp 指向用户地址空间里
# 当前任务的 TrapContext。保存全部寄存器与 CSR 后切到内核页表，跳到内核
# 栈，再调用 Rust 侧分发函数。整个入口位于跳板页，两个页表都映射它。
#
# __restore：从内核栈上恢复 TrapContext，切到用户页表，再 sret 回用户态。

.altmacro
.macro SAVE_GP n
    sd x\n, \n*8(sp)
.endm
.macro LOAD_GP n
    ld x\n, \n*8(sp)
.endm

    .section .text.trampoline
    .globl __alltraps
    .globl __restore
    .align 2
__alltraps:
    csrrw sp, sscratch, sp
    # sp 现在指向用户地址空间里的 TrapContext，sscratch 里是用户栈指针。
    sd x1, 1*8(sp)
    # x2 稍后从 sscratch 补存，x4 用户程序不使用。
    sd x3, 3*8(sp)
    .set n, 5
    .rept 27
        SAVE_GP %n
        .set n, n+1
    .endr
    # 保存 sstatus 与 sepc。
    csrr t0, sstatus
    csrr t1, sepc
    sd t0, 32*8(sp)
    sd t1, 33*8(sp)
    # sscratch 里是用户栈指针，补存到 x2 的位置。
    csrr t2, sscratch
    sd t2, 2*8(sp)
    # 取内核页表的 satp、内核栈顶和分发入口。
    ld t0, 34*8(sp)
    ld t1, 36*8(sp)
    ld sp, 35*8(sp)
    # 切换到内核地址空间。
    csrw satp, t0
    sfence.vma
    jr t1

__restore:
    # a0：用户地址空间中 TrapContext 的地址；a1：用户页表的 token。
    csrw satp, a1
    sfence.vma
    # 用户态时 sscratch 保存 TrapContext 的地址，供 __alltraps 进入时取用。
    csrw sscratch, a0
    mv sp, a0
    # 恢复 sstatus 与 sepc。
    ld t0, 32*8(sp)
    ld t1, 33*8(sp)
    csrw sstatus, t0
    csrw sepc, t1
    # 恢复通用寄存器。
    ld x1, 1*8(sp)
    ld x3, 3*8(sp)
    .set n, 5
    .rept 27
        LOAD_GP %n
        .set n, n+1
    .endr
    # 切回用户栈并返回用户态。
    ld sp, 2*8(sp)
    sret
