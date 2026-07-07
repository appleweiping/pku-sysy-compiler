  .data
  .globl calls
calls:
  .zero 4

  .text
  .globl fib
fib:
  addi sp, sp, -64
  sw ra, 60(sp)
  mv t0, a0
  addi t1, sp, 0
  sw t0, 0(t1)
  la t0, calls
  lw t0, 0(t0)
  sw t0, 4(sp)
  lw t0, 4(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 8(sp)
  lw t0, 8(sp)
  la t1, calls
  sw t0, 0(t1)
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 12(sp)
  lw t0, 12(sp)
  li t1, 2
  slt t0, t0, t1
  sw t0, 16(sp)
  lw t0, 16(sp)
  bnez t0, .L_fib_1
  j .L_fib_2
.L_fib_1:
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 20(sp)
  lw a0, 20(sp)
  lw ra, 60(sp)
  addi sp, sp, 64
  ret
.L_fib_2:
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 24(sp)
  lw t0, 24(sp)
  li t1, 1
  sub t0, t0, t1
  sw t0, 28(sp)
  lw a0, 28(sp)
  call fib
  sw a0, 32(sp)
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 36(sp)
  lw t0, 36(sp)
  li t1, 2
  sub t0, t0, t1
  sw t0, 40(sp)
  lw a0, 40(sp)
  call fib
  sw a0, 44(sp)
  lw t0, 32(sp)
  lw t1, 44(sp)
  add t0, t0, t1
  sw t0, 48(sp)
  lw a0, 48(sp)
  lw ra, 60(sp)
  addi sp, sp, 64
  ret
  .globl fib_iter
fib_iter:
  addi sp, sp, -64
  mv t0, a0
  addi t1, sp, 0
  sw t0, 0(t1)
  li t0, 0
  addi t1, sp, 4
  sw t0, 0(t1)
  li t0, 1
  addi t1, sp, 8
  sw t0, 0(t1)
  li t0, 0
  addi t1, sp, 12
  sw t0, 0(t1)
  j .L_fib_iter_1
.L_fib_iter_1:
  addi t0, sp, 12
  lw t0, 0(t0)
  sw t0, 16(sp)
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 20(sp)
  lw t0, 16(sp)
  lw t1, 20(sp)
  slt t0, t0, t1
  sw t0, 24(sp)
  lw t0, 24(sp)
  bnez t0, .L_fib_iter_2
  j .L_fib_iter_3
.L_fib_iter_2:
  addi t0, sp, 4
  lw t0, 0(t0)
  sw t0, 32(sp)
  addi t0, sp, 8
  lw t0, 0(t0)
  sw t0, 36(sp)
  lw t0, 32(sp)
  lw t1, 36(sp)
  add t0, t0, t1
  sw t0, 40(sp)
  lw t0, 40(sp)
  addi t1, sp, 28
  sw t0, 0(t1)
  addi t0, sp, 8
  lw t0, 0(t0)
  sw t0, 44(sp)
  lw t0, 44(sp)
  addi t1, sp, 4
  sw t0, 0(t1)
  addi t0, sp, 28
  lw t0, 0(t0)
  sw t0, 48(sp)
  lw t0, 48(sp)
  addi t1, sp, 8
  sw t0, 0(t1)
  addi t0, sp, 12
  lw t0, 0(t0)
  sw t0, 52(sp)
  lw t0, 52(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 56(sp)
  lw t0, 56(sp)
  addi t1, sp, 12
  sw t0, 0(t1)
  j .L_fib_iter_1
.L_fib_iter_3:
  addi t0, sp, 4
  lw t0, 0(t0)
  sw t0, 60(sp)
  lw a0, 60(sp)
  addi sp, sp, 64
  ret
  .globl main
main:
  addi sp, sp, -64
  sw ra, 60(sp)
  li t0, 10
  addi t1, sp, 0
  sw t0, 0(t1)
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 8(sp)
  lw a0, 8(sp)
  call fib
  sw a0, 12(sp)
  lw t0, 12(sp)
  addi t1, sp, 4
  sw t0, 0(t1)
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 20(sp)
  lw a0, 20(sp)
  call fib_iter
  sw a0, 24(sp)
  lw t0, 24(sp)
  addi t1, sp, 16
  sw t0, 0(t1)
  addi t0, sp, 4
  lw t0, 0(t0)
  sw t0, 28(sp)
  lw a0, 28(sp)
  call putint
  li a0, 32
  call putch
  addi t0, sp, 16
  lw t0, 0(t0)
  sw t0, 32(sp)
  lw a0, 32(sp)
  call putint
  li a0, 10
  call putch
  addi t0, sp, 4
  lw t0, 0(t0)
  sw t0, 36(sp)
  addi t0, sp, 16
  lw t0, 0(t0)
  sw t0, 40(sp)
  lw t0, 36(sp)
  lw t1, 40(sp)
  xor t0, t0, t1
  seqz t0, t0
  sw t0, 44(sp)
  lw t0, 44(sp)
  bnez t0, .L_main_1
  j .L_main_2
.L_main_1:
  addi t0, sp, 4
  lw t0, 0(t0)
  sw t0, 48(sp)
  lw a0, 48(sp)
  lw ra, 60(sp)
  addi sp, sp, 64
  ret
.L_main_2:
  li t0, 0
  li t1, 1
  sub t0, t0, t1
  sw t0, 52(sp)
  lw a0, 52(sp)
  lw ra, 60(sp)
  addi sp, sp, 64
  ret
