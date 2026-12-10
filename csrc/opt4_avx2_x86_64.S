.intel_syntax noprefix
.section .rodata
.p2align 5
.Lopt4_a2_iv:
    .long 0x6a09e667
    .long 0xbb67ae85
    .long 0x3c6ef372
    .long 0xa54ff53a
.Lopt4_a2_b8:
    .long 8
.Lopt4_a2_b24:
    .long 24
.Lopt4_a2_b40:
    .long 40
.Lopt4_a2_flags:
    .long 27
.Lopt4_a2_one:
    .long 1
.p2align 5
.Lopt4_a2_rot16:
    .byte 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13, 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13
.Lopt4_a2_rot8:
    .byte 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12, 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12
.text
.globl opt4_avx2_prf8_8
.type opt4_avx2_prf8_8, @function
.p2align 4
opt4_avx2_prf8_8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 128
    test r8, r8
    jz .La2_prf8_done
.La2_prf8_loop:
    vmovdqu ymm2, [rsi]
    vmovdqu ymm3, [rsi + 32]
    vperm2i128 ymm4, ymm2, ymm3, 0x20
    vperm2i128 ymm5, ymm2, ymm3, 0x31
    vpunpckldq ymm6, ymm4, ymm5
    vpunpckhdq ymm7, ymm4, ymm5
    vperm2i128 ymm2, ymm6, ymm7, 0x20
    vperm2i128 ymm3, ymm6, ymm7, 0x31
    vpunpcklqdq ymm0, ymm2, ymm3
    vpunpckhqdq ymm1, ymm2, ymm3
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lopt4_a2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lopt4_a2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lopt4_a2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lopt4_a2_iv + 12]
    vpxor ymm12, ymm12, ymm12
    vpxor ymm13, ymm13, ymm13
    vpbroadcastd ymm14, dword ptr [rip + .Lopt4_a2_b8]
    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 64], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 64]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm1, ymm1, ymm9
    vpxor ymm2, ymm2, ymm10
    vpxor ymm3, ymm3, ymm11
    vpxor ymm4, ymm4, ymm12
    vpxor ymm5, ymm5, ymm13
    vpxor ymm6, ymm6, ymm14
    vpxor ymm7, ymm7, ymm15
    vpunpckldq ymm8, ymm0, ymm1
    vpunpckhdq ymm9, ymm0, ymm1
    vpunpckldq ymm10, ymm2, ymm3
    vpunpckhdq ymm11, ymm2, ymm3
    vpunpcklqdq ymm0, ymm8, ymm10
    vpunpckhqdq ymm1, ymm8, ymm10
    vpunpcklqdq ymm2, ymm9, ymm11
    vpunpckhqdq ymm3, ymm9, ymm11
    vmovdqu [rdx], ymm0
    vmovdqu [rdx + 32], ymm1
    vmovdqu [rdx + 64], ymm2
    vmovdqu [rdx + 96], ymm3
    vpunpckldq ymm8, ymm4, ymm5
    vpunpckhdq ymm9, ymm4, ymm5
    vpunpckldq ymm10, ymm6, ymm7
    vpunpckhdq ymm11, ymm6, ymm7
    vpunpcklqdq ymm4, ymm8, ymm10
    vpunpckhqdq ymm5, ymm8, ymm10
    vpunpcklqdq ymm6, ymm9, ymm11
    vpunpckhqdq ymm7, ymm9, ymm11
    vmovdqu [rcx], ymm4
    vmovdqu [rcx + 32], ymm5
    vmovdqu [rcx + 64], ymm6
    vmovdqu [rcx + 96], ymm7
    add rsi, 64
    add rdx, 128
    add rcx, 128
    dec r8
    jnz .La2_prf8_loop
.La2_prf8_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl opt4_avx2_c1_batch8
.type opt4_avx2_c1_batch8, @function
.p2align 4
opt4_avx2_c1_batch8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 256
    test r8, r8
    jz .La2_c1b_done
.La2_c1b_loop:
    vmovdqu ymm0, [rsi]
    vmovdqu ymm1, [rsi + 32]
    vmovdqu ymm2, [rsi + 64]
    vmovdqu ymm3, [rsi + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vmovdqa ymmword ptr [rsp + 64], ymm2
    vmovdqa ymmword ptr [rsp + 96], ymm3
    vmovdqu ymm2, [rdx]
    vmovdqu ymm3, [rdx + 32]
    vperm2i128 ymm4, ymm2, ymm3, 0x20
    vperm2i128 ymm5, ymm2, ymm3, 0x31
    vpunpckldq ymm6, ymm4, ymm5
    vpunpckhdq ymm7, ymm4, ymm5
    vperm2i128 ymm2, ymm6, ymm7, 0x20
    vperm2i128 ymm3, ymm6, ymm7, 0x31
    vpunpcklqdq ymm0, ymm2, ymm3
    vpunpckhqdq ymm1, ymm2, ymm3
    vmovdqa ymmword ptr [rsp + 128], ymm0
    vmovdqa ymmword ptr [rsp + 160], ymm1
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lopt4_a2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lopt4_a2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lopt4_a2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lopt4_a2_iv + 12]
    vpxor ymm12, ymm12, ymm12
    vpxor ymm13, ymm13, ymm13
    vpbroadcastd ymm14, dword ptr [rip + .Lopt4_a2_b24]
    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 160]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm1, ymm1, ymm9
    vpxor ymm2, ymm2, ymm10
    vpxor ymm3, ymm3, ymm11
    vpunpckldq ymm8, ymm0, ymm1
    vpunpckhdq ymm9, ymm0, ymm1
    vpunpckldq ymm10, ymm2, ymm3
    vpunpckhdq ymm11, ymm2, ymm3
    vpunpcklqdq ymm0, ymm8, ymm10
    vpunpckhqdq ymm1, ymm8, ymm10
    vpunpcklqdq ymm2, ymm9, ymm11
    vpunpckhqdq ymm3, ymm9, ymm11
    vmovdqu [rcx], ymm0
    vmovdqu [rcx + 32], ymm1
    vmovdqu [rcx + 64], ymm2
    vmovdqu [rcx + 96], ymm3
    add rsi, 128
    add rdx, 64
    add rcx, 128
    dec r8
    jnz .La2_c1b_loop
.La2_c1b_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl opt4_avx2_c1_chain8
.type opt4_avx2_c1_chain8, @function
.p2align 4
opt4_avx2_c1_chain8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 256
    test rcx, rcx
    jz .La2_c1c_done
    test r8, r8
    jz .La2_c1c_done
.La2_c1c_grp:
    vmovdqu ymm0, [rsi]
    vmovdqu ymm1, [rsi + 32]
    vmovdqu ymm2, [rsi + 64]
    vmovdqu ymm3, [rsi + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vmovdqa ymmword ptr [rsp + 64], ymm2
    vmovdqa ymmword ptr [rsp + 96], ymm3
    vmovdqu ymm2, [rdx]
    vmovdqu ymm3, [rdx + 32]
    vperm2i128 ymm4, ymm2, ymm3, 0x20
    vperm2i128 ymm5, ymm2, ymm3, 0x31
    vpunpckldq ymm6, ymm4, ymm5
    vpunpckhdq ymm7, ymm4, ymm5
    vperm2i128 ymm2, ymm6, ymm7, 0x20
    vperm2i128 ymm3, ymm6, ymm7, 0x31
    vpunpcklqdq ymm0, ymm2, ymm3
    vpunpckhqdq ymm1, ymm2, ymm3
    vmovdqa ymmword ptr [rsp + 128], ymm0
    vmovdqa ymmword ptr [rsp + 160], ymm1
    mov r9, r8
.La2_c1c_step:
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lopt4_a2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lopt4_a2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lopt4_a2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lopt4_a2_iv + 12]
    vpxor ymm12, ymm12, ymm12
    vpxor ymm13, ymm13, ymm13
    vpbroadcastd ymm14, dword ptr [rip + .Lopt4_a2_b24]
    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 160]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vpxor ymm0, ymm0, ymm8
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vpxor ymm1, ymm1, ymm9
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vpxor ymm2, ymm2, ymm10
    vmovdqa ymmword ptr [rsp + 64], ymm2
    vpxor ymm3, ymm3, ymm11
    vmovdqa ymmword ptr [rsp + 96], ymm3
    vmovdqa ymm0, ymmword ptr [rsp + 128]
    vpbroadcastd ymm1, dword ptr [rip + .Lopt4_a2_one]
    vpaddd ymm0, ymm0, ymm1
    vmovdqa ymmword ptr [rsp + 128], ymm0
    dec r9
    jnz .La2_c1c_step
    vmovdqa ymm0, ymmword ptr [rsp + 0]
    vmovdqa ymm1, ymmword ptr [rsp + 32]
    vmovdqa ymm2, ymmword ptr [rsp + 64]
    vmovdqa ymm3, ymmword ptr [rsp + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqu [rsi], ymm0
    vmovdqu [rsi + 32], ymm1
    vmovdqu [rsi + 64], ymm2
    vmovdqu [rsi + 96], ymm3
    add rsi, 128
    add rdx, 64
    dec rcx
    jnz .La2_c1c_grp
.La2_c1c_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl opt4_avx2_c1_chain8_x2
.type opt4_avx2_c1_chain8_x2, @function
.p2align 4
opt4_avx2_c1_chain8_x2:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 448
    test rcx, rcx
    jz .La2_c1x2_done
    test r8, r8
    jz .La2_c1x2_done
.La2_c1x2_pair:
    vmovdqu ymm0, [rsi]
    vmovdqu ymm1, [rsi + 32]
    vmovdqu ymm2, [rsi + 64]
    vmovdqu ymm3, [rsi + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vmovdqa ymmword ptr [rsp + 64], ymm2
    vmovdqa ymmword ptr [rsp + 96], ymm3
    vmovdqu ymm2, [rdx]
    vmovdqu ymm3, [rdx + 32]
    vperm2i128 ymm4, ymm2, ymm3, 0x20
    vperm2i128 ymm5, ymm2, ymm3, 0x31
    vpunpckldq ymm6, ymm4, ymm5
    vpunpckhdq ymm7, ymm4, ymm5
    vperm2i128 ymm2, ymm6, ymm7, 0x20
    vperm2i128 ymm3, ymm6, ymm7, 0x31
    vpunpcklqdq ymm0, ymm2, ymm3
    vpunpckhqdq ymm1, ymm2, ymm3
    vmovdqa ymmword ptr [rsp + 128], ymm0
    vmovdqa ymmword ptr [rsp + 160], ymm1
    lea r10, [rsi + 128]
    vmovdqu ymm0, [r10]
    vmovdqu ymm1, [r10 + 32]
    vmovdqu ymm2, [r10 + 64]
    vmovdqu ymm3, [r10 + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vmovdqa ymmword ptr [rsp + 224], ymm1
    vmovdqa ymmword ptr [rsp + 256], ymm2
    vmovdqa ymmword ptr [rsp + 288], ymm3
    lea r10, [rdx + 64]
    vmovdqu ymm2, [r10]
    vmovdqu ymm3, [r10 + 32]
    vperm2i128 ymm4, ymm2, ymm3, 0x20
    vperm2i128 ymm5, ymm2, ymm3, 0x31
    vpunpckldq ymm6, ymm4, ymm5
    vpunpckhdq ymm7, ymm4, ymm5
    vperm2i128 ymm2, ymm6, ymm7, 0x20
    vperm2i128 ymm3, ymm6, ymm7, 0x31
    vpunpcklqdq ymm0, ymm2, ymm3
    vpunpckhqdq ymm1, ymm2, ymm3
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vmovdqa ymmword ptr [rsp + 352], ymm1
    mov r9, r8
.La2_c1x2_step:
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lopt4_a2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lopt4_a2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lopt4_a2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lopt4_a2_iv + 12]
    vpxor ymm12, ymm12, ymm12
    vpxor ymm13, ymm13, ymm13
    vpbroadcastd ymm14, dword ptr [rip + .Lopt4_a2_b24]
    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 160]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpxor ymm0, ymm0, ymm8
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vpxor ymm1, ymm1, ymm9
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vpxor ymm2, ymm2, ymm10
    vmovdqa ymmword ptr [rsp + 64], ymm2
    vpxor ymm3, ymm3, ymm11
    vmovdqa ymmword ptr [rsp + 96], ymm3
    vmovdqa ymm0, ymmword ptr [rsp + 128]
    vpbroadcastd ymm1, dword ptr [rip + .Lopt4_a2_one]
    vpaddd ymm0, ymm0, ymm1
    vmovdqa ymmword ptr [rsp + 128], ymm0
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lopt4_a2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lopt4_a2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lopt4_a2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lopt4_a2_iv + 12]
    vpxor ymm12, ymm12, ymm12
    vpxor ymm13, ymm13, ymm13
    vpbroadcastd ymm14, dword ptr [rip + .Lopt4_a2_b24]
    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 256]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 320]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 224]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 288]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 352]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 256]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 288]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 320]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 192]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 224]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 352]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 288]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 256]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 352]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 192]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 288]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 352]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 256]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 352]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 192]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 256]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 288]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 224]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 320]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 352]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 192]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 256]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 320]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 288]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 352]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 224]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 192]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 256]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 288]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 320]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 384], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 384]
    vpxor ymm0, ymm0, ymm8
    vmovdqa ymmword ptr [rsp + 192], ymm0
    vpxor ymm1, ymm1, ymm9
    vmovdqa ymmword ptr [rsp + 224], ymm1
    vpxor ymm2, ymm2, ymm10
    vmovdqa ymmword ptr [rsp + 256], ymm2
    vpxor ymm3, ymm3, ymm11
    vmovdqa ymmword ptr [rsp + 288], ymm3
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpbroadcastd ymm1, dword ptr [rip + .Lopt4_a2_one]
    vpaddd ymm0, ymm0, ymm1
    vmovdqa ymmword ptr [rsp + 320], ymm0
    dec r9
    jnz .La2_c1x2_step
    vmovdqa ymm0, ymmword ptr [rsp + 0]
    vmovdqa ymm1, ymmword ptr [rsp + 32]
    vmovdqa ymm2, ymmword ptr [rsp + 64]
    vmovdqa ymm3, ymmword ptr [rsp + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqu [rsi], ymm0
    vmovdqu [rsi + 32], ymm1
    vmovdqu [rsi + 64], ymm2
    vmovdqu [rsi + 96], ymm3
    lea r10, [rsi + 128]
    vmovdqa ymm0, ymmword ptr [rsp + 192]
    vmovdqa ymm1, ymmword ptr [rsp + 224]
    vmovdqa ymm2, ymmword ptr [rsp + 256]
    vmovdqa ymm3, ymmword ptr [rsp + 288]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqu [r10], ymm0
    vmovdqu [r10 + 32], ymm1
    vmovdqu [r10 + 64], ymm2
    vmovdqu [r10 + 96], ymm3
    add rsi, 256
    add rdx, 128
    dec rcx
    jnz .La2_c1x2_pair
.La2_c1x2_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl opt4_avx2_c2_batch8
.type opt4_avx2_c2_batch8, @function
.p2align 4
opt4_avx2_c2_batch8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 384
    test r9, r9
    jz .La2_c2b_done
.La2_c2b_loop:
    vmovdqu ymm0, [rsi]
    vmovdqu ymm1, [rsi + 32]
    vmovdqu ymm2, [rsi + 64]
    vmovdqu ymm3, [rsi + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqa ymmword ptr [rsp + 0], ymm0
    vmovdqa ymmword ptr [rsp + 32], ymm1
    vmovdqa ymmword ptr [rsp + 64], ymm2
    vmovdqa ymmword ptr [rsp + 96], ymm3
    vmovdqu ymm0, [rdx]
    vmovdqu ymm1, [rdx + 32]
    vmovdqu ymm2, [rdx + 64]
    vmovdqu ymm3, [rdx + 96]
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqa ymmword ptr [rsp + 128], ymm0
    vmovdqa ymmword ptr [rsp + 160], ymm1
    vmovdqa ymmword ptr [rsp + 192], ymm2
    vmovdqa ymmword ptr [rsp + 224], ymm3
    vmovdqu ymm2, [rcx]
    vmovdqu ymm3, [rcx + 32]
    vperm2i128 ymm4, ymm2, ymm3, 0x20
    vperm2i128 ymm5, ymm2, ymm3, 0x31
    vpunpckldq ymm6, ymm4, ymm5
    vpunpckhdq ymm7, ymm4, ymm5
    vperm2i128 ymm2, ymm6, ymm7, 0x20
    vperm2i128 ymm3, ymm6, ymm7, 0x31
    vpunpcklqdq ymm0, ymm2, ymm3
    vpunpckhqdq ymm1, ymm2, ymm3
    vmovdqa ymmword ptr [rsp + 256], ymm0
    vmovdqa ymmword ptr [rsp + 288], ymm1
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lopt4_a2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lopt4_a2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lopt4_a2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lopt4_a2_iv + 12]
    vpxor ymm12, ymm12, ymm12
    vpxor ymm13, ymm13, ymm13
    vpbroadcastd ymm14, dword ptr [rip + .Lopt4_a2_b40]
    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 192]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 256]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 288]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 224]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 32]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 288]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 256]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 192]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 288]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 256]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 160]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 224]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 288]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 128]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 0]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 256]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 192]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 288]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 256]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 224]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 0]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 192]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 64]
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 288]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 256]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 32]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 64]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm0, ymm0, ymmword ptr [rsp + 96]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 192]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 160]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 32]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 256]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 0]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 288]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 192]
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm1, ymm1, ymmword ptr [rsp + 64]
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 96]
    vpaddd ymm3, ymm3, ymmword ptr [rsp + 224]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpaddd ymm2, ymm2, ymmword ptr [rsp + 128]
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm12, ymm12, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm13, ymm13, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpshufb ymm14, ymm14, ymmword ptr [rip + .Lopt4_a2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa ymmword ptr [rsp + 320], ymm0
    vpsrld ymm0, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm0
    vpsrld ymm0, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm0
    vpsrld ymm0, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm0
    vpsrld ymm0, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm0
    vmovdqa ymm0, ymmword ptr [rsp + 320]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm1, ymm1, ymm9
    vpxor ymm2, ymm2, ymm10
    vpxor ymm3, ymm3, ymm11
    vpunpckldq ymm8, ymm0, ymm1
    vpunpckhdq ymm9, ymm0, ymm1
    vpunpckldq ymm10, ymm2, ymm3
    vpunpckhdq ymm11, ymm2, ymm3
    vpunpcklqdq ymm0, ymm8, ymm10
    vpunpckhqdq ymm1, ymm8, ymm10
    vpunpcklqdq ymm2, ymm9, ymm11
    vpunpckhqdq ymm3, ymm9, ymm11
    vmovdqu [r8], ymm0
    vmovdqu [r8 + 32], ymm1
    vmovdqu [r8 + 64], ymm2
    vmovdqu [r8 + 96], ymm3
    add rsi, 128
    add rdx, 128
    add rcx, 64
    add r8, 128
    dec r9
    jnz .La2_c2b_loop
.La2_c2b_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.section .note.GNU-stack,"",@progbits
