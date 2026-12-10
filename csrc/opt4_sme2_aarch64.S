// Apple M4/M6 SME2 streaming-SVE Option-4 BLAKE3 (t=0, keyed_hash, 8/24/40 B, zero spills)
.text
.p2align 4
.globl _opt4_sme2_prf8_16
.p2align 4
_opt4_sme2_prf8_16:
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    rdsvl x9, #1
    cmp x9, #64
    b.ne .Lopt4_sme2_prf8_16_fail
    smstart sm
    ptrue p0.s
    cbz x4, .Lsme_prf8_done
    ldr w9, [x0, #0]
    dup z22.s, w9
    ldr w9, [x0, #4]
    dup z23.s, w9
    ldr w9, [x0, #8]
    dup z24.s, w9
    ldr w9, [x0, #12]
    dup z25.s, w9
    ldr w9, [x0, #16]
    dup z26.s, w9
    ldr w9, [x0, #20]
    dup z27.s, w9
    ldr w9, [x0, #24]
    dup z28.s, w9
    ldr w9, [x0, #28]
    dup z29.s, w9
.Lsme_prf8_loop:
    ldr z0, [x1, #0, mul vl]
    ldr z1, [x1, #1, mul vl]
    uzp1 z16.s, z0.s, z1.s
    uzp2 z17.s, z0.s, z1.s
    mov z0.d, z22.d
    mov z1.d, z23.d
    mov z2.d, z24.d
    mov z3.d, z25.d
    mov z4.d, z26.d
    mov z5.d, z27.d
    mov z6.d, z28.d
    mov z7.d, z29.d
    movz w9, #0xe667
    movk w9, #0x6a09, lsl #16
    dup z8.s, w9
    movz w9, #0xae85
    movk w9, #0xbb67, lsl #16
    dup z9.s, w9
    movz w9, #0xf372
    movk w9, #0x3c6e, lsl #16
    dup z10.s, w9
    movz w9, #0xf53a
    movk w9, #0xa54f, lsl #16
    dup z11.s, w9
    mov z12.s, #0
    mov z13.s, #0
    mov z14.s, #8
    mov z15.s, #27
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z16.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z16.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z16.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z3.s, z3.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z17.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    eor z0.d, z0.d, z8.d
    eor z1.d, z1.d, z9.d
    eor z2.d, z2.d, z10.d
    eor z3.d, z3.d, z11.d
    eor z4.d, z4.d, z12.d
    eor z5.d, z5.d, z13.d
    eor z6.d, z6.d, z14.d
    eor z7.d, z7.d, z15.d
    zip1 z8.s, z0.s, z1.s
    zip2 z9.s, z0.s, z1.s
    zip1 z10.s, z2.s, z3.s
    zip2 z11.s, z2.s, z3.s
    zip1 z0.d, z8.d, z10.d
    zip2 z1.d, z8.d, z10.d
    zip1 z2.d, z9.d, z11.d
    zip2 z3.d, z9.d, z11.d
    str z0, [x2, #0, mul vl]
    str z1, [x2, #1, mul vl]
    str z2, [x2, #2, mul vl]
    str z3, [x2, #3, mul vl]
    zip1 z8.s, z4.s, z5.s
    zip2 z9.s, z4.s, z5.s
    zip1 z10.s, z6.s, z7.s
    zip2 z11.s, z6.s, z7.s
    zip1 z4.d, z8.d, z10.d
    zip2 z5.d, z8.d, z10.d
    zip1 z6.d, z9.d, z11.d
    zip2 z7.d, z9.d, z11.d
    str z4, [x3, #0, mul vl]
    str z5, [x3, #1, mul vl]
    str z6, [x3, #2, mul vl]
    str z7, [x3, #3, mul vl]
    add x1, x1, #128
    add x2, x2, #256
    add x3, x3, #256
    subs x4, x4, #1
    b.ne .Lsme_prf8_loop
.Lsme_prf8_done:
    smstop sm
    mov x0, #1
    b .Lopt4_sme2_prf8_16_ret
.Lopt4_sme2_prf8_16_fail:
    mov x0, #0
.Lopt4_sme2_prf8_16_ret:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ldp x29, x30, [sp], #16
    ret
.globl _opt4_sme2_c1_batch16
.p2align 4
_opt4_sme2_c1_batch16:
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    rdsvl x9, #1
    cmp x9, #64
    b.ne .Lopt4_sme2_c1_batch16_fail
    smstart sm
    ptrue p0.s
    cbz x4, .Lsme_c1b_done
    ldr w9, [x0, #0]
    dup z22.s, w9
    ldr w9, [x0, #4]
    dup z23.s, w9
    ldr w9, [x0, #8]
    dup z24.s, w9
    ldr w9, [x0, #12]
    dup z25.s, w9
    ldr w9, [x0, #16]
    dup z26.s, w9
    ldr w9, [x0, #20]
    dup z27.s, w9
    ldr w9, [x0, #24]
    dup z28.s, w9
    ldr w9, [x0, #28]
    dup z29.s, w9
.Lsme_c1b_loop:
    ldr z16, [x1, #0, mul vl]
    ldr z17, [x1, #1, mul vl]
    ldr z18, [x1, #2, mul vl]
    ldr z19, [x1, #3, mul vl]
    uzp1 z0.s, z16.s, z17.s
    uzp2 z1.s, z16.s, z17.s
    uzp1 z2.s, z18.s, z19.s
    uzp2 z3.s, z18.s, z19.s
    uzp1 z16.s, z0.s, z2.s
    uzp2 z18.s, z0.s, z2.s
    uzp1 z17.s, z1.s, z3.s
    uzp2 z19.s, z1.s, z3.s
    ldr z0, [x2, #0, mul vl]
    ldr z1, [x2, #1, mul vl]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
    mov z0.d, z22.d
    mov z1.d, z23.d
    mov z2.d, z24.d
    mov z3.d, z25.d
    mov z4.d, z26.d
    mov z5.d, z27.d
    mov z6.d, z28.d
    mov z7.d, z29.d
    movz w9, #0xe667
    movk w9, #0x6a09, lsl #16
    dup z8.s, w9
    movz w9, #0xae85
    movk w9, #0xbb67, lsl #16
    dup z9.s, w9
    movz w9, #0xf372
    movk w9, #0x3c6e, lsl #16
    dup z10.s, w9
    movz w9, #0xf53a
    movk w9, #0xa54f, lsl #16
    dup z11.s, w9
    mov z12.s, #0
    mov z13.s, #0
    mov z14.s, #24
    mov z15.s, #27
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z17.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z21.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z3.s, z3.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z19.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z18.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z21.s
    add z1.s, z1.s, z16.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z19.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z16.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z18.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z19.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z17.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z19.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    eor z0.d, z0.d, z8.d
    eor z1.d, z1.d, z9.d
    eor z2.d, z2.d, z10.d
    eor z3.d, z3.d, z11.d
    zip1 z8.s, z0.s, z1.s
    zip2 z9.s, z0.s, z1.s
    zip1 z10.s, z2.s, z3.s
    zip2 z11.s, z2.s, z3.s
    zip1 z0.d, z8.d, z10.d
    zip2 z1.d, z8.d, z10.d
    zip1 z2.d, z9.d, z11.d
    zip2 z3.d, z9.d, z11.d
    str z0, [x3, #0, mul vl]
    str z1, [x3, #1, mul vl]
    str z2, [x3, #2, mul vl]
    str z3, [x3, #3, mul vl]
    add x1, x1, #256
    add x2, x2, #128
    add x3, x3, #256
    subs x4, x4, #1
    b.ne .Lsme_c1b_loop
.Lsme_c1b_done:
    smstop sm
    mov x0, #1
    b .Lopt4_sme2_c1_batch16_ret
.Lopt4_sme2_c1_batch16_fail:
    mov x0, #0
.Lopt4_sme2_c1_batch16_ret:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ldp x29, x30, [sp], #16
    ret
.globl _opt4_sme2_c1_chain16
.p2align 4
_opt4_sme2_c1_chain16:
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    rdsvl x9, #1
    cmp x9, #64
    b.ne .Lopt4_sme2_c1_chain16_fail
    smstart sm
    ptrue p0.s
    cbz x3, .Lsme_c1c_done
    cbz x4, .Lsme_c1c_done
    ldr w9, [x0, #0]
    dup z22.s, w9
    ldr w9, [x0, #4]
    dup z23.s, w9
    ldr w9, [x0, #8]
    dup z24.s, w9
    ldr w9, [x0, #12]
    dup z25.s, w9
    ldr w9, [x0, #16]
    dup z26.s, w9
    ldr w9, [x0, #20]
    dup z27.s, w9
    ldr w9, [x0, #24]
    dup z28.s, w9
    ldr w9, [x0, #28]
    dup z29.s, w9
.Lsme_c1c_grp:
    ldr z16, [x1, #0, mul vl]
    ldr z17, [x1, #1, mul vl]
    ldr z18, [x1, #2, mul vl]
    ldr z19, [x1, #3, mul vl]
    uzp1 z0.s, z16.s, z17.s
    uzp2 z1.s, z16.s, z17.s
    uzp1 z2.s, z18.s, z19.s
    uzp2 z3.s, z18.s, z19.s
    uzp1 z16.s, z0.s, z2.s
    uzp2 z18.s, z0.s, z2.s
    uzp1 z17.s, z1.s, z3.s
    uzp2 z19.s, z1.s, z3.s
    ldr z0, [x2, #0, mul vl]
    ldr z1, [x2, #1, mul vl]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
    mov x10, x4
.Lsme_c1c_step:
    mov z0.d, z22.d
    mov z1.d, z23.d
    mov z2.d, z24.d
    mov z3.d, z25.d
    mov z4.d, z26.d
    mov z5.d, z27.d
    mov z6.d, z28.d
    mov z7.d, z29.d
    movz w9, #0xe667
    movk w9, #0x6a09, lsl #16
    dup z8.s, w9
    movz w9, #0xae85
    movk w9, #0xbb67, lsl #16
    dup z9.s, w9
    movz w9, #0xf372
    movk w9, #0x3c6e, lsl #16
    dup z10.s, w9
    movz w9, #0xf53a
    movk w9, #0xa54f, lsl #16
    dup z11.s, w9
    mov z12.s, #0
    mov z13.s, #0
    mov z14.s, #24
    mov z15.s, #27
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z17.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z21.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z3.s, z3.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z19.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z18.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z21.s
    add z1.s, z1.s, z16.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z19.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z16.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z18.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z19.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z17.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z19.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    eor z16.d, z0.d, z8.d
    eor z17.d, z1.d, z9.d
    eor z18.d, z2.d, z10.d
    eor z19.d, z3.d, z11.d
    add z20.s, z20.s, #1
    subs x10, x10, #1
    b.ne .Lsme_c1c_step
    zip1 z0.s, z16.s, z17.s
    zip2 z1.s, z16.s, z17.s
    zip1 z2.s, z18.s, z19.s
    zip2 z3.s, z18.s, z19.s
    zip1 z16.d, z0.d, z2.d
    zip2 z17.d, z0.d, z2.d
    zip1 z18.d, z1.d, z3.d
    zip2 z19.d, z1.d, z3.d
    str z16, [x1, #0, mul vl]
    str z17, [x1, #1, mul vl]
    str z18, [x1, #2, mul vl]
    str z19, [x1, #3, mul vl]
    add x1, x1, #256
    add x2, x2, #128
    subs x3, x3, #1
    b.ne .Lsme_c1c_grp
.Lsme_c1c_done:
    smstop sm
    mov x0, #1
    b .Lopt4_sme2_c1_chain16_ret
.Lopt4_sme2_c1_chain16_fail:
    mov x0, #0
.Lopt4_sme2_c1_chain16_ret:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ldp x29, x30, [sp], #16
    ret
.globl _opt4_sme2_c2_batch16
.p2align 4
_opt4_sme2_c2_batch16:
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    rdsvl x9, #1
    cmp x9, #64
    b.ne .Lopt4_sme2_c2_batch16_fail
    smstart sm
    ptrue p0.s
    cbz x5, .Lsme_c2b_done
    ldr w9, [x0, #0]
    dup z26.s, w9
    ldr w9, [x0, #4]
    dup z27.s, w9
    ldr w9, [x0, #8]
    dup z28.s, w9
    ldr w9, [x0, #12]
    dup z29.s, w9
    ldr w9, [x0, #16]
    dup z30.s, w9
    ldr w9, [x0, #20]
    dup z31.s, w9
.Lsme_c2b_loop:
    ldr z16, [x1, #0, mul vl]
    ldr z17, [x1, #1, mul vl]
    ldr z18, [x1, #2, mul vl]
    ldr z19, [x1, #3, mul vl]
    uzp1 z0.s, z16.s, z17.s
    uzp2 z1.s, z16.s, z17.s
    uzp1 z2.s, z18.s, z19.s
    uzp2 z3.s, z18.s, z19.s
    uzp1 z16.s, z0.s, z2.s
    uzp2 z18.s, z0.s, z2.s
    uzp1 z17.s, z1.s, z3.s
    uzp2 z19.s, z1.s, z3.s
    ldr z20, [x2, #0, mul vl]
    ldr z21, [x2, #1, mul vl]
    ldr z22, [x2, #2, mul vl]
    ldr z23, [x2, #3, mul vl]
    uzp1 z0.s, z20.s, z21.s
    uzp2 z1.s, z20.s, z21.s
    uzp1 z2.s, z22.s, z23.s
    uzp2 z3.s, z22.s, z23.s
    uzp1 z20.s, z0.s, z2.s
    uzp2 z22.s, z0.s, z2.s
    uzp1 z21.s, z1.s, z3.s
    uzp2 z23.s, z1.s, z3.s
    ldr z0, [x3, #0, mul vl]
    ldr z1, [x3, #1, mul vl]
    uzp1 z24.s, z0.s, z1.s
    uzp2 z25.s, z0.s, z1.s
    mov z0.d, z26.d
    mov z1.d, z27.d
    mov z2.d, z28.d
    mov z3.d, z29.d
    mov z4.d, z30.d
    mov z5.d, z31.d
    ldr w9, [x0, #24]
    dup z6.s, w9
    ldr w9, [x0, #28]
    dup z7.s, w9
    movz w9, #0xe667
    movk w9, #0x6a09, lsl #16
    dup z8.s, w9
    movz w9, #0xae85
    movk w9, #0xbb67, lsl #16
    dup z9.s, w9
    movz w9, #0xf372
    movk w9, #0x3c6e, lsl #16
    dup z10.s, w9
    movz w9, #0xf53a
    movk w9, #0xa54f, lsl #16
    dup z11.s, w9
    mov z12.s, #0
    mov z13.s, #0
    mov z14.s, #40
    mov z15.s, #27
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z20.s
    add z3.s, z3.s, z22.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z17.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z23.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z24.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z25.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z23.s
    add z3.s, z3.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z22.s
    add z2.s, z2.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z17.s
    add z2.s, z2.s, z25.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z24.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z19.s
    add z3.s, z3.s, z23.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z18.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z22.s
    add z1.s, z1.s, z25.s
    add z3.s, z3.s, z24.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z21.s
    add z1.s, z1.s, z16.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z23.s
    add z1.s, z1.s, z25.s
    add z2.s, z2.s, z19.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z24.s
    add z3.s, z3.s, z22.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z25.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z3.s, z3.s, z24.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z23.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z16.s
    add z3.s, z3.s, z22.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z25.s
    add z2.s, z2.s, z24.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z18.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z19.s
    add z2.s, z2.s, z22.s
    add z3.s, z3.s, z23.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z24.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z25.s
    add z3.s, z3.s, z22.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z19.s
    add z3.s, z3.s, z23.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    eor z0.d, z0.d, z8.d
    eor z1.d, z1.d, z9.d
    eor z2.d, z2.d, z10.d
    eor z3.d, z3.d, z11.d
    zip1 z8.s, z0.s, z1.s
    zip2 z9.s, z0.s, z1.s
    zip1 z10.s, z2.s, z3.s
    zip2 z11.s, z2.s, z3.s
    zip1 z0.d, z8.d, z10.d
    zip2 z1.d, z8.d, z10.d
    zip1 z2.d, z9.d, z11.d
    zip2 z3.d, z9.d, z11.d
    str z0, [x4, #0, mul vl]
    str z1, [x4, #1, mul vl]
    str z2, [x4, #2, mul vl]
    str z3, [x4, #3, mul vl]
    add x1, x1, #256
    add x2, x2, #256
    add x3, x3, #128
    add x4, x4, #256
    subs x5, x5, #1
    b.ne .Lsme_c2b_loop
.Lsme_c2b_done:
    smstop sm
    mov x0, #1
    b .Lopt4_sme2_c2_batch16_ret
.Lopt4_sme2_c2_batch16_fail:
    mov x0, #0
.Lopt4_sme2_c2_batch16_ret:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ldp x29, x30, [sp], #16
    ret
.globl _opt4_sme2_verify_session
.p2align 4
_opt4_sme2_verify_session:
    stp x29, x30, [sp, #-16]!
    mov x29, sp
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    stp x19, x20, [sp, #-80]!
    stp x21, x22, [sp, #16]
    stp x23, x24, [sp, #32]
    stp x25, x26, [sp, #48]
    stp x27, x28, [sp, #64]
    sub sp, sp, #768
    rdsvl x9, #1
    cmp x9, #64
    b.ne .Lopt4_sme2_verify_session_fail
    smstart sm
    ptrue p0.s
    mov x19, x0
    mov x20, x1
    ldr x21, [x20, #0]
    ldr x22, [x20, #8]
    ldr x23, [x20, #16]
    ldr x24, [x20, #24]
    cbz x24, .Lsme_vs_p2
    ldr w9, [x0, #0]
    dup z22.s, w9
    ldr w9, [x0, #4]
    dup z23.s, w9
    ldr w9, [x0, #8]
    dup z24.s, w9
    ldr w9, [x0, #12]
    dup z25.s, w9
    ldr w9, [x0, #16]
    dup z26.s, w9
    ldr w9, [x0, #20]
    dup z27.s, w9
    ldr w9, [x0, #24]
    dup z28.s, w9
    ldr w9, [x0, #28]
    dup z29.s, w9
.Lsme_vs_c1_grp:
    ldr x10, [x23], #8
    cbz x10, .Lsme_vs_c1_skip
    ldr z16, [x21, #0, mul vl]
    ldr z17, [x21, #1, mul vl]
    ldr z18, [x21, #2, mul vl]
    ldr z19, [x21, #3, mul vl]
    uzp1 z0.s, z16.s, z17.s
    uzp2 z1.s, z16.s, z17.s
    uzp1 z2.s, z18.s, z19.s
    uzp2 z3.s, z18.s, z19.s
    uzp1 z16.s, z0.s, z2.s
    uzp2 z18.s, z0.s, z2.s
    uzp1 z17.s, z1.s, z3.s
    uzp2 z19.s, z1.s, z3.s
    ldr z0, [x22, #0, mul vl]
    ldr z1, [x22, #1, mul vl]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
.Lsme_vs_c1_step:
    mov z0.d, z22.d
    mov z1.d, z23.d
    mov z2.d, z24.d
    mov z3.d, z25.d
    mov z4.d, z26.d
    mov z5.d, z27.d
    mov z6.d, z28.d
    mov z7.d, z29.d
    movz w9, #0xe667
    movk w9, #0x6a09, lsl #16
    dup z8.s, w9
    movz w9, #0xae85
    movk w9, #0xbb67, lsl #16
    dup z9.s, w9
    movz w9, #0xf372
    movk w9, #0x3c6e, lsl #16
    dup z10.s, w9
    movz w9, #0xf53a
    movk w9, #0xa54f, lsl #16
    dup z11.s, w9
    mov z12.s, #0
    mov z13.s, #0
    mov z14.s, #24
    mov z15.s, #27
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z17.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z21.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z3.s, z3.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z19.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z18.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z21.s
    add z1.s, z1.s, z16.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z2.s, z2.s, z19.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z16.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z18.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z19.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z17.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z19.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    eor z16.d, z0.d, z8.d
    eor z17.d, z1.d, z9.d
    eor z18.d, z2.d, z10.d
    eor z19.d, z3.d, z11.d
    add z20.s, z20.s, #1
    subs x10, x10, #1
    b.ne .Lsme_vs_c1_step
    zip1 z0.s, z16.s, z17.s
    zip2 z1.s, z16.s, z17.s
    zip1 z2.s, z18.s, z19.s
    zip2 z3.s, z18.s, z19.s
    zip1 z16.d, z0.d, z2.d
    zip2 z17.d, z0.d, z2.d
    zip1 z18.d, z1.d, z3.d
    zip2 z19.d, z1.d, z3.d
    str z16, [x21, #0, mul vl]
    str z17, [x21, #1, mul vl]
    str z18, [x21, #2, mul vl]
    str z19, [x21, #3, mul vl]
.Lsme_vs_c1_skip:
    add x21, x21, #256
    add x22, x22, #128
    subs x24, x24, #1
    b.ne .Lsme_vs_c1_grp
.Lsme_vs_p2:
    ldr x25, [x20, #32]
    ldr x26, [x20, #72]
    ldr x27, [x20, #80]
    cbz x26, .Lsme_vs_c2_start
    cbz x27, .Lsme_vs_c2_start
    ldr x21, [x20, #0]
.Lsme_vs_scat:
    ldrh w10, [x26], #2
    ldp x11, x12, [x21], #16
    add x13, x25, x10, lsl #4
    stp x11, x12, [x13]
    subs x27, x27, #1
    b.ne .Lsme_vs_scat
.Lsme_vs_c2_start:
    ldr x26, [x20, #40]
    ldr x27, [x20, #48]
    ldr x28, [x20, #56]
    ldr x24, [x20, #64]
    cbz x24, .Lsme_vs_done
    mov x0, x19
    ldr w9, [x0, #0]
    dup z26.s, w9
    ldr w9, [x0, #4]
    dup z27.s, w9
    ldr w9, [x0, #8]
    dup z28.s, w9
    ldr w9, [x0, #12]
    dup z29.s, w9
    ldr w9, [x0, #16]
    dup z30.s, w9
    ldr w9, [x0, #20]
    dup z31.s, w9
.Lsme_vs_wloop:
    ldr x10, [x28], #8
    mov x11, #0
    mov x14, sp
    add x15, sp, #256
    mov x21, x26
.Lsme_vs_gath:
    ldrh w12, [x26, #2]
    ldrh w13, [x26, #4]
    add x26, x26, #8
    add x12, x25, x12, lsl #4
    ldp x16, x17, [x12]
    stp x16, x17, [x14], #16
    add x13, x25, x13, lsl #4
    ldp x16, x17, [x13]
    stp x16, x17, [x15], #16
    add x11, x11, #1
    cmp x11, x10
    b.lt .Lsme_vs_gath
    mov x14, sp
    add x15, sp, #256
    ldr z16, [x14, #0, mul vl]
    ldr z17, [x14, #1, mul vl]
    ldr z18, [x14, #2, mul vl]
    ldr z19, [x14, #3, mul vl]
    uzp1 z0.s, z16.s, z17.s
    uzp2 z1.s, z16.s, z17.s
    uzp1 z2.s, z18.s, z19.s
    uzp2 z3.s, z18.s, z19.s
    uzp1 z16.s, z0.s, z2.s
    uzp2 z18.s, z0.s, z2.s
    uzp1 z17.s, z1.s, z3.s
    uzp2 z19.s, z1.s, z3.s
    ldr z20, [x15, #0, mul vl]
    ldr z21, [x15, #1, mul vl]
    ldr z22, [x15, #2, mul vl]
    ldr z23, [x15, #3, mul vl]
    uzp1 z0.s, z20.s, z21.s
    uzp2 z1.s, z20.s, z21.s
    uzp1 z2.s, z22.s, z23.s
    uzp2 z3.s, z22.s, z23.s
    uzp1 z20.s, z0.s, z2.s
    uzp2 z22.s, z0.s, z2.s
    uzp1 z21.s, z1.s, z3.s
    uzp2 z23.s, z1.s, z3.s
    ldr z0, [x27, #0, mul vl]
    ldr z1, [x27, #1, mul vl]
    uzp1 z24.s, z0.s, z1.s
    uzp2 z25.s, z0.s, z1.s
    mov z0.d, z26.d
    mov z1.d, z27.d
    mov z2.d, z28.d
    mov z3.d, z29.d
    mov z4.d, z30.d
    mov z5.d, z31.d
    ldr w9, [x0, #24]
    dup z6.s, w9
    ldr w9, [x0, #28]
    dup z7.s, w9
    movz w9, #0xe667
    movk w9, #0x6a09, lsl #16
    dup z8.s, w9
    movz w9, #0xae85
    movk w9, #0xbb67, lsl #16
    dup z9.s, w9
    movz w9, #0xf372
    movk w9, #0x3c6e, lsl #16
    dup z10.s, w9
    movz w9, #0xf53a
    movk w9, #0xa54f, lsl #16
    dup z11.s, w9
    mov z12.s, #0
    mov z13.s, #0
    mov z14.s, #40
    mov z15.s, #27
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z20.s
    add z3.s, z3.s, z22.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z17.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z23.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z24.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z25.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z23.s
    add z3.s, z3.s, z20.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z22.s
    add z2.s, z2.s, z16.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z17.s
    add z2.s, z2.s, z25.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z24.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z19.s
    add z3.s, z3.s, z23.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z18.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z22.s
    add z1.s, z1.s, z25.s
    add z3.s, z3.s, z24.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z21.s
    add z1.s, z1.s, z16.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z23.s
    add z1.s, z1.s, z25.s
    add z2.s, z2.s, z19.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z20.s
    add z2.s, z2.s, z21.s
    add z3.s, z3.s, z17.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z16.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z24.s
    add z3.s, z3.s, z22.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z25.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z3.s, z3.s, z24.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z23.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z16.s
    add z3.s, z3.s, z22.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z18.s
    add z1.s, z1.s, z19.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z0.s, z0.s, z25.s
    add z2.s, z2.s, z24.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z3.s, z3.s, z17.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z18.s
    add z3.s, z3.s, z20.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z0.s, z0.s, z19.s
    add z2.s, z2.s, z22.s
    add z3.s, z3.s, z23.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z21.s
    add z2.s, z2.s, z17.s
    add z3.s, z3.s, z24.s
    xar z12.s, z12.s, z0.s, #16
    xar z13.s, z13.s, z1.s, #16
    xar z14.s, z14.s, z2.s, #16
    xar z15.s, z15.s, z3.s, #16
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #12
    xar z5.s, z5.s, z9.s, #12
    xar z6.s, z6.s, z10.s, #12
    xar z7.s, z7.s, z11.s, #12
    add z0.s, z0.s, z4.s
    add z1.s, z1.s, z5.s
    add z2.s, z2.s, z6.s
    add z3.s, z3.s, z7.s
    add z1.s, z1.s, z16.s
    add z2.s, z2.s, z25.s
    add z3.s, z3.s, z22.s
    xar z12.s, z12.s, z0.s, #8
    xar z13.s, z13.s, z1.s, #8
    xar z14.s, z14.s, z2.s, #8
    xar z15.s, z15.s, z3.s, #8
    add z8.s, z8.s, z12.s
    add z9.s, z9.s, z13.s
    add z10.s, z10.s, z14.s
    add z11.s, z11.s, z15.s
    xar z4.s, z4.s, z8.s, #7
    xar z5.s, z5.s, z9.s, #7
    xar z6.s, z6.s, z10.s, #7
    xar z7.s, z7.s, z11.s, #7
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z1.s, z1.s, z18.s
    add z2.s, z2.s, z19.s
    add z3.s, z3.s, z23.s
    xar z15.s, z15.s, z0.s, #16
    xar z12.s, z12.s, z1.s, #16
    xar z13.s, z13.s, z2.s, #16
    xar z14.s, z14.s, z3.s, #16
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #12
    xar z6.s, z6.s, z11.s, #12
    xar z7.s, z7.s, z8.s, #12
    xar z4.s, z4.s, z9.s, #12
    add z0.s, z0.s, z5.s
    add z1.s, z1.s, z6.s
    add z2.s, z2.s, z7.s
    add z3.s, z3.s, z4.s
    add z2.s, z2.s, z20.s
    xar z15.s, z15.s, z0.s, #8
    xar z12.s, z12.s, z1.s, #8
    xar z13.s, z13.s, z2.s, #8
    xar z14.s, z14.s, z3.s, #8
    add z10.s, z10.s, z15.s
    add z11.s, z11.s, z12.s
    add z8.s, z8.s, z13.s
    add z9.s, z9.s, z14.s
    xar z5.s, z5.s, z10.s, #7
    xar z6.s, z6.s, z11.s, #7
    xar z7.s, z7.s, z8.s, #7
    xar z4.s, z4.s, z9.s, #7
    eor z0.d, z0.d, z8.d
    eor z1.d, z1.d, z9.d
    eor z2.d, z2.d, z10.d
    eor z3.d, z3.d, z11.d
    add x14, sp, #512
    zip1 z8.s, z0.s, z1.s
    zip2 z9.s, z0.s, z1.s
    zip1 z10.s, z2.s, z3.s
    zip2 z11.s, z2.s, z3.s
    zip1 z0.d, z8.d, z10.d
    zip2 z1.d, z8.d, z10.d
    zip1 z2.d, z9.d, z11.d
    zip2 z3.d, z9.d, z11.d
    str z0, [x14, #0, mul vl]
    str z1, [x14, #1, mul vl]
    str z2, [x14, #2, mul vl]
    str z3, [x14, #3, mul vl]
    mov x11, #0
    add x14, sp, #512
.Lsme_vs_c2scat:
    ldrh w12, [x21]
    add x21, x21, #8
    ldp x16, x17, [x14], #16
    add x12, x25, x12, lsl #4
    stp x16, x17, [x12]
    add x11, x11, #1
    cmp x11, x10
    b.lt .Lsme_vs_c2scat
    add x27, x27, #128
    subs x24, x24, #1
    b.ne .Lsme_vs_wloop
.Lsme_vs_done:
    smstop sm
    mov x0, #1
    b .Lopt4_sme2_verify_session_ret
.Lopt4_sme2_verify_session_fail:
    mov x0, #0
.Lopt4_sme2_verify_session_ret:
    add sp, sp, #768
    ldp x27, x28, [sp, #64]
    ldp x25, x26, [sp, #48]
    ldp x23, x24, [sp, #32]
    ldp x21, x22, [sp, #16]
    ldp x19, x20, [sp], #80
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ldp x29, x30, [sp], #16
    ret
