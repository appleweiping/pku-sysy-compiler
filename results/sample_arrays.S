  .data
  .globl grid
grid:
  .word 1
  .word 2
  .word 3
  .word 4
  .word 5
  .word 0
  .word 7
  .word 0
  .word 0

  .text
  .globl sum_row
sum_row:
  addi sp, sp, -80
  mv t0, a0
  addi t1, sp, 0
  sw t0, 0(t1)
  mv t0, a1
  addi t1, sp, 8
  sw t0, 0(t1)
  li t0, 0
  addi t1, sp, 12
  sw t0, 0(t1)
  li t0, 0
  addi t1, sp, 16
  sw t0, 0(t1)
  j .L_sum_row_1
.L_sum_row_1:
  addi t0, sp, 16
  lw t0, 0(t0)
  sw t0, 20(sp)
  addi t0, sp, 8
  lw t0, 0(t0)
  sw t0, 24(sp)
  lw t0, 20(sp)
  lw t1, 24(sp)
  slt t0, t0, t1
  sw t0, 28(sp)
  lw t0, 28(sp)
  bnez t0, .L_sum_row_2
  j .L_sum_row_3
.L_sum_row_2:
  addi t0, sp, 12
  lw t0, 0(t0)
  sw t0, 32(sp)
  addi t0, sp, 0
  lw t0, 0(t0)
  sw t0, 36(sp)
  addi t0, sp, 16
  lw t0, 0(t0)
  sw t0, 40(sp)
  lw t0, 36(sp)
  lw t1, 40(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 44(sp)
  lw t0, 44(sp)
  lw t0, 0(t0)
  sw t0, 48(sp)
  lw t0, 32(sp)
  lw t1, 48(sp)
  add t0, t0, t1
  sw t0, 52(sp)
  lw t0, 52(sp)
  addi t1, sp, 12
  sw t0, 0(t1)
  addi t0, sp, 16
  lw t0, 0(t0)
  sw t0, 56(sp)
  lw t0, 56(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 60(sp)
  lw t0, 60(sp)
  addi t1, sp, 16
  sw t0, 0(t1)
  j .L_sum_row_1
.L_sum_row_3:
  addi t0, sp, 12
  lw t0, 0(t0)
  sw t0, 64(sp)
  lw a0, 64(sp)
  addi sp, sp, 80
  ret
  .globl main
main:
  addi sp, sp, -272
  sw ra, 268(sp)
  addi t0, sp, 0
  li t1, 0
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 20(sp)
  li t0, 5
  lw t1, 20(sp)
  sw t0, 0(t1)
  addi t0, sp, 0
  li t1, 1
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 24(sp)
  li t0, 3
  lw t1, 24(sp)
  sw t0, 0(t1)
  addi t0, sp, 0
  li t1, 2
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 28(sp)
  li t0, 4
  lw t1, 28(sp)
  sw t0, 0(t1)
  addi t0, sp, 0
  li t1, 3
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 32(sp)
  li t0, 1
  lw t1, 32(sp)
  sw t0, 0(t1)
  addi t0, sp, 0
  li t1, 4
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 36(sp)
  li t0, 2
  lw t1, 36(sp)
  sw t0, 0(t1)
  li t0, 0
  addi t1, sp, 40
  sw t0, 0(t1)
  j .L_main_1
.L_main_1:
  addi t0, sp, 40
  lw t0, 0(t0)
  sw t0, 44(sp)
  lw t0, 44(sp)
  li t1, 5
  slt t0, t0, t1
  sw t0, 48(sp)
  lw t0, 48(sp)
  bnez t0, .L_main_2
  j .L_main_3
.L_main_2:
  li t0, 0
  addi t1, sp, 52
  sw t0, 0(t1)
  j .L_main_4
.L_main_3:
  li t0, 0
  addi t1, sp, 40
  sw t0, 0(t1)
  j .L_main_5
.L_main_4:
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 56(sp)
  addi t0, sp, 40
  lw t0, 0(t0)
  sw t0, 60(sp)
  li t0, 4
  lw t1, 60(sp)
  sub t0, t0, t1
  sw t0, 64(sp)
  lw t0, 56(sp)
  lw t1, 64(sp)
  slt t0, t0, t1
  sw t0, 68(sp)
  lw t0, 68(sp)
  bnez t0, .L_main_6
  j .L_main_7
.L_main_5:
  addi t0, sp, 40
  lw t0, 0(t0)
  sw t0, 72(sp)
  lw t0, 72(sp)
  li t1, 5
  slt t0, t0, t1
  sw t0, 76(sp)
  lw t0, 76(sp)
  bnez t0, .L_main_8
  j .L_main_9
.L_main_6:
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 80(sp)
  addi t0, sp, 0
  lw t1, 80(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 84(sp)
  lw t0, 84(sp)
  lw t0, 0(t0)
  sw t0, 88(sp)
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 92(sp)
  lw t0, 92(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 96(sp)
  addi t0, sp, 0
  lw t1, 96(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 100(sp)
  lw t0, 100(sp)
  lw t0, 0(t0)
  sw t0, 104(sp)
  lw t0, 88(sp)
  lw t1, 104(sp)
  slt t0, t1, t0
  sw t0, 108(sp)
  lw t0, 108(sp)
  bnez t0, .L_main_10
  j .L_main_11
.L_main_7:
  addi t0, sp, 40
  lw t0, 0(t0)
  sw t0, 112(sp)
  lw t0, 112(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 116(sp)
  lw t0, 116(sp)
  addi t1, sp, 40
  sw t0, 0(t1)
  j .L_main_1
.L_main_8:
  addi t0, sp, 40
  lw t0, 0(t0)
  sw t0, 120(sp)
  addi t0, sp, 0
  lw t1, 120(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 124(sp)
  lw t0, 124(sp)
  lw t0, 0(t0)
  sw t0, 128(sp)
  lw a0, 128(sp)
  call putint
  li a0, 32
  call putch
  addi t0, sp, 40
  lw t0, 0(t0)
  sw t0, 132(sp)
  lw t0, 132(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 136(sp)
  lw t0, 136(sp)
  addi t1, sp, 40
  sw t0, 0(t1)
  j .L_main_5
.L_main_9:
  li a0, 10
  call putch
  li t0, 0
  addi t1, sp, 140
  sw t0, 0(t1)
  li t0, 0
  addi t1, sp, 144
  sw t0, 0(t1)
  j .L_main_12
.L_main_10:
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 152(sp)
  addi t0, sp, 0
  lw t1, 152(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 156(sp)
  lw t0, 156(sp)
  lw t0, 0(t0)
  sw t0, 160(sp)
  lw t0, 160(sp)
  addi t1, sp, 148
  sw t0, 0(t1)
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 164(sp)
  lw t0, 164(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 168(sp)
  addi t0, sp, 0
  lw t1, 168(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 172(sp)
  lw t0, 172(sp)
  lw t0, 0(t0)
  sw t0, 176(sp)
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 180(sp)
  addi t0, sp, 0
  lw t1, 180(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 184(sp)
  lw t0, 176(sp)
  lw t1, 184(sp)
  sw t0, 0(t1)
  addi t0, sp, 148
  lw t0, 0(t0)
  sw t0, 188(sp)
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 192(sp)
  lw t0, 192(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 196(sp)
  addi t0, sp, 0
  lw t1, 196(sp)
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 200(sp)
  lw t0, 188(sp)
  lw t1, 200(sp)
  sw t0, 0(t1)
  j .L_main_11
.L_main_11:
  addi t0, sp, 52
  lw t0, 0(t0)
  sw t0, 204(sp)
  lw t0, 204(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 208(sp)
  lw t0, 208(sp)
  addi t1, sp, 52
  sw t0, 0(t1)
  j .L_main_4
.L_main_12:
  addi t0, sp, 144
  lw t0, 0(t0)
  sw t0, 212(sp)
  lw t0, 212(sp)
  li t1, 3
  slt t0, t0, t1
  sw t0, 216(sp)
  lw t0, 216(sp)
  bnez t0, .L_main_13
  j .L_main_14
.L_main_13:
  addi t0, sp, 140
  lw t0, 0(t0)
  sw t0, 220(sp)
  addi t0, sp, 144
  lw t0, 0(t0)
  sw t0, 224(sp)
  la t0, grid
  lw t1, 224(sp)
  li t2, 12
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 228(sp)
  lw t0, 228(sp)
  li t1, 0
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 232(sp)
  lw a0, 232(sp)
  li a1, 3
  call sum_row
  sw a0, 236(sp)
  lw t0, 220(sp)
  lw t1, 236(sp)
  add t0, t0, t1
  sw t0, 240(sp)
  lw t0, 240(sp)
  addi t1, sp, 140
  sw t0, 0(t1)
  addi t0, sp, 144
  lw t0, 0(t0)
  sw t0, 244(sp)
  lw t0, 244(sp)
  li t1, 1
  add t0, t0, t1
  sw t0, 248(sp)
  lw t0, 248(sp)
  addi t1, sp, 144
  sw t0, 0(t1)
  j .L_main_12
.L_main_14:
  addi t0, sp, 140
  lw t0, 0(t0)
  sw t0, 252(sp)
  addi t0, sp, 0
  li t1, 2
  li t2, 4
  mul t1, t1, t2
  add t0, t0, t1
  sw t0, 256(sp)
  lw t0, 256(sp)
  lw t0, 0(t0)
  sw t0, 260(sp)
  lw t0, 252(sp)
  lw t1, 260(sp)
  add t0, t0, t1
  sw t0, 264(sp)
  lw a0, 264(sp)
  lw ra, 268(sp)
  addi sp, sp, 272
  ret
