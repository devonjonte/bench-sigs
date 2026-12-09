.intel_syntax noprefix
.section .rodata
.p2align 5
.Lm0_avx2_iv:
    .long 0x6a09e667
    .long 0xbb67ae85
    .long 0x3c6ef372
    .long 0xa54ff53a
.Lm0_avx2_flags:
    .long 27
.Lm0_avx2_one:
    .long 1
.p2align 5
.Lm0_avx2_rot16:
    .byte 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13, 2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13
.Lm0_avx2_rot8:
    .byte 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12, 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12
.text
.globl m0_avx2_p16_chain8
.type m0_avx2_p16_chain8, @function
.p2align 5
m0_avx2_p16_chain8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 128
    test rcx, rcx
    jz .Lavx2_ch8_done
    test r8, r8
    jz .Lavx2_ch8_done
.Lavx2_ch8_grp:
    vmovdqu ymm0, [rsi + 0]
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
    vmovdqu ymm4, [rdx]
    vmovdqu ymm5, [rdx + 32]
    vperm2i128 ymm6, ymm4, ymm5, 0x20
    vperm2i128 ymm7, ymm4, ymm5, 0x31
    vpunpckldq ymm8, ymm6, ymm7
    vpunpckhdq ymm9, ymm6, ymm7
    vperm2i128 ymm4, ymm8, ymm9, 0x20
    vperm2i128 ymm5, ymm8, ymm9, 0x31
    vpunpcklqdq ymm12, ymm4, ymm5
    vpunpckhqdq ymm13, ymm4, ymm5
    vmovdqa [rsp + 32], ymm12
    vmovdqa [rsp + 64], ymm13
    mov r9, r8
.Lavx2_ch8_step:
    vpbroadcastd ymm4, dword ptr [rdi + 0]
    vpbroadcastd ymm8, dword ptr [rip + .Lm0_avx2_iv + 0]
    vpbroadcastd ymm5, dword ptr [rdi + 4]
    vpbroadcastd ymm9, dword ptr [rip + .Lm0_avx2_iv + 4]
    vpbroadcastd ymm6, dword ptr [rdi + 8]
    vpbroadcastd ymm10, dword ptr [rip + .Lm0_avx2_iv + 8]
    vpbroadcastd ymm7, dword ptr [rdi + 12]
    vpbroadcastd ymm11, dword ptr [rip + .Lm0_avx2_iv + 12]
    vmovdqa ymm12, [rsp + 32]
    vmovdqa ymm13, [rsp + 64]
    vpxor ymm14, ymm14, ymm14
    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm1, ymm1, ymm9
    vpxor ymm2, ymm2, ymm10
    vpxor ymm3, ymm3, ymm11
    dec r9
    jz .Lavx2_ch8_store
    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_one]
    vpaddd ymm12, ymm15, [rsp + 32]
    vmovdqa [rsp + 32], ymm12
    jmp .Lavx2_ch8_step
.Lavx2_ch8_store:
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqu [rsi + 0], ymm0
    vmovdqu [rsi + 32], ymm1
    vmovdqu [rsi + 64], ymm2
    vmovdqu [rsi + 96], ymm3
    add rsi, 128
    add rdx, 64
    dec rcx
    jnz .Lavx2_ch8_grp
.Lavx2_ch8_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl m0_avx2_p16_batch8
.type m0_avx2_p16_batch8, @function
.p2align 5
m0_avx2_p16_batch8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 64
    test r8, r8
    jz .Lavx2_b8_done
.Lavx2_b8_grp:
    vmovdqu ymm0, [rsi + 0]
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
    vmovdqu ymm4, [rdx]
    vmovdqu ymm5, [rdx + 32]
    vperm2i128 ymm6, ymm4, ymm5, 0x20
    vperm2i128 ymm7, ymm4, ymm5, 0x31
    vpunpckldq ymm8, ymm6, ymm7
    vpunpckhdq ymm9, ymm6, ymm7
    vperm2i128 ymm4, ymm8, ymm9, 0x20
    vperm2i128 ymm5, ymm8, ymm9, 0x31
    vpunpcklqdq ymm12, ymm4, ymm5
    vpunpckhqdq ymm13, ymm4, ymm5
    vpbroadcastd ymm4, dword ptr [rdi + 0]
    vpbroadcastd ymm8, dword ptr [rip + .Lm0_avx2_iv + 0]
    vpbroadcastd ymm5, dword ptr [rdi + 4]
    vpbroadcastd ymm9, dword ptr [rip + .Lm0_avx2_iv + 4]
    vpbroadcastd ymm6, dword ptr [rdi + 8]
    vpbroadcastd ymm10, dword ptr [rip + .Lm0_avx2_iv + 8]
    vpbroadcastd ymm7, dword ptr [rdi + 12]
    vpbroadcastd ymm11, dword ptr [rip + .Lm0_avx2_iv + 12]
    vpxor ymm14, ymm14, ymm14
    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm1, ymm1, ymm9
    vpxor ymm2, ymm2, ymm10
    vpxor ymm3, ymm3, ymm11
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqu [rcx + 0], ymm0
    vmovdqu [rcx + 32], ymm1
    vmovdqu [rcx + 64], ymm2
    vmovdqu [rcx + 96], ymm3
    add rsi, 128
    add rdx, 64
    add rcx, 128
    dec r8
    jnz .Lavx2_b8_grp
.Lavx2_b8_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl m0_avx2_merge_batch8
.type m0_avx2_merge_batch8, @function
.p2align 5
m0_avx2_merge_batch8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 128
    test r9, r9
    jz .Lavx2_m8_done
.Lavx2_m8_grp:
    vmovdqu ymm0, [rsi + 0]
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
    vmovdqu ymm4, [rcx]
    vmovdqu ymm5, [rcx + 32]
    vperm2i128 ymm6, ymm4, ymm5, 0x20
    vperm2i128 ymm7, ymm4, ymm5, 0x31
    vpunpckldq ymm8, ymm6, ymm7
    vpunpckhdq ymm9, ymm6, ymm7
    vperm2i128 ymm4, ymm8, ymm9, 0x20
    vperm2i128 ymm5, ymm8, ymm9, 0x31
    vpunpcklqdq ymm12, ymm4, ymm5
    vpunpckhqdq ymm13, ymm4, ymm5
    vmovdqa [rsp + 32], ymm12
    vmovdqa [rsp + 64], ymm13
    vpbroadcastd ymm4, dword ptr [rdi + 0]
    vpbroadcastd ymm8, dword ptr [rip + .Lm0_avx2_iv + 0]
    vpbroadcastd ymm5, dword ptr [rdi + 4]
    vpbroadcastd ymm9, dword ptr [rip + .Lm0_avx2_iv + 4]
    vpbroadcastd ymm6, dword ptr [rdi + 8]
    vpbroadcastd ymm10, dword ptr [rip + .Lm0_avx2_iv + 8]
    vpbroadcastd ymm7, dword ptr [rdi + 12]
    vpbroadcastd ymm11, dword ptr [rip + .Lm0_avx2_iv + 12]
    vpxor ymm14, ymm14, ymm14
    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpxor ymm4, ymm0, ymm8
    vpxor ymm5, ymm1, ymm9
    vpxor ymm6, ymm2, ymm10
    vpxor ymm7, ymm3, ymm11
    vmovdqu ymm0, [rdx + 0]
    vmovdqu ymm1, [rdx + 32]
    vmovdqu ymm2, [rdx + 64]
    vmovdqu ymm3, [rdx + 96]
    vpunpckldq ymm8, ymm0, ymm1
    vpunpckhdq ymm9, ymm0, ymm1
    vpunpckldq ymm10, ymm2, ymm3
    vpunpckhdq ymm11, ymm2, ymm3
    vpunpcklqdq ymm0, ymm8, ymm10
    vpunpckhqdq ymm1, ymm8, ymm10
    vpunpcklqdq ymm2, ymm9, ymm11
    vpunpckhqdq ymm3, ymm9, ymm11
    vpbroadcastd ymm8, dword ptr [rip + .Lm0_avx2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lm0_avx2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lm0_avx2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lm0_avx2_iv + 12]
    vpbroadcastd ymm14, dword ptr [rip + .Lm0_avx2_one]
    vpor ymm12, ymm14, [rsp + 32]
    vmovdqa ymm13, [rsp + 64]
    vpxor ymm14, ymm14, ymm14
    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm1, ymm1, ymm9
    vpxor ymm2, ymm2, ymm10
    vpxor ymm3, ymm3, ymm11
    vpunpckldq ymm4, ymm0, ymm1
    vpunpckhdq ymm5, ymm0, ymm1
    vpunpckldq ymm6, ymm2, ymm3
    vpunpckhdq ymm7, ymm2, ymm3
    vpunpcklqdq ymm0, ymm4, ymm6
    vpunpckhqdq ymm1, ymm4, ymm6
    vpunpcklqdq ymm2, ymm5, ymm7
    vpunpckhqdq ymm3, ymm5, ymm7
    vmovdqu [r8 + 0], ymm0
    vmovdqu [r8 + 32], ymm1
    vmovdqu [r8 + 64], ymm2
    vmovdqu [r8 + 96], ymm3
    add rsi, 128
    add rdx, 128
    add rcx, 64
    add r8, 128
    dec r9
    jnz .Lavx2_m8_grp
.Lavx2_m8_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.globl m0_avx2_prf32_batch8
.type m0_avx2_prf32_batch8, @function
.p2align 5
m0_avx2_prf32_batch8:
    push rbp
    mov rbp, rsp
    and rsp, -32
    sub rsp, 64
    test r8, r8
    jz .Lavx2_p8_done
.Lavx2_p8_grp:
    vmovdqu ymm4, [rsi]
    vmovdqu ymm5, [rsi + 32]
    vperm2i128 ymm6, ymm4, ymm5, 0x20
    vperm2i128 ymm7, ymm4, ymm5, 0x31
    vpunpckldq ymm8, ymm6, ymm7
    vpunpckhdq ymm9, ymm6, ymm7
    vperm2i128 ymm4, ymm8, ymm9, 0x20
    vperm2i128 ymm5, ymm8, ymm9, 0x31
    vpunpcklqdq ymm12, ymm4, ymm5
    vpunpckhqdq ymm13, ymm4, ymm5
    vpbroadcastd ymm0, dword ptr [rdi + 0]
    vpbroadcastd ymm1, dword ptr [rdi + 4]
    vpbroadcastd ymm2, dword ptr [rdi + 8]
    vpbroadcastd ymm3, dword ptr [rdi + 12]
    vpbroadcastd ymm4, dword ptr [rdi + 16]
    vpbroadcastd ymm5, dword ptr [rdi + 20]
    vpbroadcastd ymm6, dword ptr [rdi + 24]
    vpbroadcastd ymm7, dword ptr [rdi + 28]
    vpbroadcastd ymm8, dword ptr [rip + .Lm0_avx2_iv + 0]
    vpbroadcastd ymm9, dword ptr [rip + .Lm0_avx2_iv + 4]
    vpbroadcastd ymm10, dword ptr [rip + .Lm0_avx2_iv + 8]
    vpbroadcastd ymm11, dword ptr [rip + .Lm0_avx2_iv + 12]
    vpxor ymm14, ymm14, ymm14
    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm4
    vpaddd ymm1, ymm1, ymm5
    vpaddd ymm2, ymm2, ymm6
    vpaddd ymm3, ymm3, ymm7
    vpxor ymm12, ymm12, ymm0
    vpxor ymm13, ymm13, ymm1
    vpxor ymm14, ymm14, ymm2
    vpxor ymm15, ymm15, ymm3
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpaddd ymm8, ymm8, ymm12
    vpaddd ymm9, ymm9, ymm13
    vpaddd ymm10, ymm10, ymm14
    vpaddd ymm11, ymm11, ymm15
    vpxor ymm4, ymm4, ymm8
    vpxor ymm5, ymm5, ymm9
    vpxor ymm6, ymm6, ymm10
    vpxor ymm7, ymm7, ymm11
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot16]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot16]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot16]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot16]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 12
    vpslld ymm5, ymm5, 20
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 12
    vpslld ymm6, ymm6, 20
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 12
    vpslld ymm7, ymm7, 20
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 12
    vpslld ymm4, ymm4, 20
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpaddd ymm0, ymm0, ymm5
    vpaddd ymm1, ymm1, ymm6
    vpaddd ymm2, ymm2, ymm7
    vpaddd ymm3, ymm3, ymm4
    vpxor ymm15, ymm15, ymm0
    vpxor ymm12, ymm12, ymm1
    vpxor ymm13, ymm13, ymm2
    vpxor ymm14, ymm14, ymm3
    vpshufb ymm15, ymm15, [rip + .Lm0_avx2_rot8]
    vpshufb ymm12, ymm12, [rip + .Lm0_avx2_rot8]
    vpshufb ymm13, ymm13, [rip + .Lm0_avx2_rot8]
    vpshufb ymm14, ymm14, [rip + .Lm0_avx2_rot8]
    vpaddd ymm10, ymm10, ymm15
    vpaddd ymm11, ymm11, ymm12
    vpaddd ymm8, ymm8, ymm13
    vpaddd ymm9, ymm9, ymm14
    vpxor ymm5, ymm5, ymm10
    vpxor ymm6, ymm6, ymm11
    vpxor ymm7, ymm7, ymm8
    vpxor ymm4, ymm4, ymm9
    vmovdqa [rsp + 0], ymm15
    vpsrld ymm15, ymm5, 7
    vpslld ymm5, ymm5, 25
    vpor ymm5, ymm5, ymm15
    vpsrld ymm15, ymm6, 7
    vpslld ymm6, ymm6, 25
    vpor ymm6, ymm6, ymm15
    vpsrld ymm15, ymm7, 7
    vpslld ymm7, ymm7, 25
    vpor ymm7, ymm7, ymm15
    vpsrld ymm15, ymm4, 7
    vpslld ymm4, ymm4, 25
    vpor ymm4, ymm4, ymm15
    vmovdqa ymm15, [rsp + 0]
    vpxor ymm0, ymm0, ymm8
    vpxor ymm4, ymm4, ymm12
    vpxor ymm1, ymm1, ymm9
    vpxor ymm5, ymm5, ymm13
    vpxor ymm2, ymm2, ymm10
    vpxor ymm6, ymm6, ymm14
    vpxor ymm3, ymm3, ymm11
    vpxor ymm7, ymm7, ymm15
    vpunpckldq ymm8, ymm0, ymm1
    vpunpckhdq ymm9, ymm0, ymm1
    vpunpckldq ymm10, ymm2, ymm3
    vpunpckhdq ymm11, ymm2, ymm3
    vpunpcklqdq ymm0, ymm8, ymm10
    vpunpckhqdq ymm1, ymm8, ymm10
    vpunpcklqdq ymm2, ymm9, ymm11
    vpunpckhqdq ymm3, ymm9, ymm11
    vmovdqu [rdx + 0], ymm0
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
    vmovdqu [rcx + 0], ymm4
    vmovdqu [rcx + 32], ymm5
    vmovdqu [rcx + 64], ymm6
    vmovdqu [rcx + 96], ymm7
    add rsi, 64
    add rdx, 128
    add rcx, 128
    dec r8
    jnz .Lavx2_p8_grp
.Lavx2_p8_done:
    vzeroupper
    mov rsp, rbp
    pop rbp
    ret
.section .note.GNU-stack,"",@progbits
