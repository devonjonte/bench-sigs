// Auto-generated 16-lane Apple M4/M6 SME2 streaming-SVE m=0 BLAKE3 kernels (zero ZA, zero spills)
.arch armv9-a+sme2
.text

.globl _m0_sme2_p16_chain
.p2align 4
_m0_sme2_p16_chain:
    cbz x3, L_m0_sme2_p16_chain_ret0
    rdsvl x8, #1
    cmp x8, #64
    b.ne L_m0_sme2_p16_chain_ret0
    sub sp, sp, #64
    stp d8, d9, [sp, #0]
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    smstart sm
    ptrue p0.s
    cbz x4, L_m0_sme2_p16_chain_done
    ldr w8, [x0, #0]
    dup z22.s, w8
    ldr w8, [x0, #4]
    dup z23.s, w8
    ldr w8, [x0, #8]
    dup z24.s, w8
    ldr w8, [x0, #12]
    dup z25.s, w8
    mov w8, #58983
    movk w8, #27145, lsl #16
    dup z26.s, w8
    mov w8, #44677
    movk w8, #47975, lsl #16
    dup z27.s, w8
    mov w8, #62322
    movk w8, #15470, lsl #16
    dup z28.s, w8
    mov w8, #62778
    movk w8, #42319, lsl #16
    dup z29.s, w8
    mov z30.s, #1
    mov z31.s, #27
L_m0_sme2_p16_chain_grp:
    ld1w { z0.s }, p0/z, [x1]
    add x8, x1, #64
    ld1w { z1.s }, p0/z, [x8]
    add x8, x1, #128
    ld1w { z2.s }, p0/z, [x8]
    add x8, x1, #192
    ld1w { z3.s }, p0/z, [x8]
    uzp1 z4.s, z0.s, z1.s
    uzp2 z5.s, z0.s, z1.s
    uzp1 z6.s, z2.s, z3.s
    uzp2 z7.s, z2.s, z3.s
    uzp1 z16.s, z4.s, z6.s
    uzp2 z18.s, z4.s, z6.s
    uzp1 z17.s, z5.s, z7.s
    uzp2 z19.s, z5.s, z7.s
    ld1w { z0.s }, p0/z, [x2]
    add x8, x2, #64
    ld1w { z1.s }, p0/z, [x8]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
    add x2, x2, #128
    mov x7, x4
L_m0_sme2_p16_chain_step:
    mov z0.d, z16.d
    mov z1.d, z17.d
    mov z2.d, z18.d
    mov z3.d, z19.d
    mov z4.d, z22.d
    mov z5.d, z23.d
    mov z6.d, z24.d
    mov z7.d, z25.d
    mov z8.d, z26.d
    mov z9.d, z27.d
    mov z10.d, z28.d
    mov z11.d, z29.d
    mov z12.d, z20.d
    mov z13.d, z21.d
    mov z14.s, #0
    mov z15.d, z31.d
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
    add z20.s, z20.s, z30.s
    subs x7, x7, #1
    b.ne L_m0_sme2_p16_chain_step
    zip1 z4.s, z16.s, z17.s
    zip2 z5.s, z16.s, z17.s
    zip1 z6.s, z18.s, z19.s
    zip2 z7.s, z18.s, z19.s
    zip1 z0.d, z4.d, z6.d
    zip2 z1.d, z4.d, z6.d
    zip1 z2.d, z5.d, z7.d
    zip2 z3.d, z5.d, z7.d
    st1w { z0.s }, p0, [x1]
    add x8, x1, #64
    st1w { z1.s }, p0, [x8]
    add x8, x1, #128
    st1w { z2.s }, p0, [x8]
    add x8, x1, #192
    st1w { z3.s }, p0, [x8]
    add x1, x1, #256
    subs x3, x3, #1
    b.ne L_m0_sme2_p16_chain_grp
L_m0_sme2_p16_chain_done:
    smstop sm
    ldp d8, d9, [sp, #0]
    ldp d10, d11, [sp, #16]
    ldp d12, d13, [sp, #32]
    ldp d14, d15, [sp, #48]
    add sp, sp, #64
    mov x0, #1
    ret
L_m0_sme2_p16_chain_ret0:
    mov x0, #0
    ret

.globl _m0_sme2_p16_batch
.p2align 4
_m0_sme2_p16_batch:
    cbz x4, L_m0_sme2_p16_batch_ret0
    rdsvl x8, #1
    cmp x8, #64
    b.ne L_m0_sme2_p16_batch_ret0
    sub sp, sp, #64
    stp d8, d9, [sp, #0]
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    smstart sm
    ptrue p0.s
    ldr w8, [x0, #0]
    dup z22.s, w8
    ldr w8, [x0, #4]
    dup z23.s, w8
    ldr w8, [x0, #8]
    dup z24.s, w8
    ldr w8, [x0, #12]
    dup z25.s, w8
    mov w8, #58983
    movk w8, #27145, lsl #16
    dup z26.s, w8
    mov w8, #44677
    movk w8, #47975, lsl #16
    dup z27.s, w8
    mov w8, #62322
    movk w8, #15470, lsl #16
    dup z28.s, w8
    mov w8, #62778
    movk w8, #42319, lsl #16
    dup z29.s, w8
    mov z30.s, #1
    mov z31.s, #27
L_m0_sme2_p16_batch_grp:
    ld1w { z0.s }, p0/z, [x1]
    add x8, x1, #64
    ld1w { z1.s }, p0/z, [x8]
    add x8, x1, #128
    ld1w { z2.s }, p0/z, [x8]
    add x8, x1, #192
    ld1w { z3.s }, p0/z, [x8]
    uzp1 z4.s, z0.s, z1.s
    uzp2 z5.s, z0.s, z1.s
    uzp1 z6.s, z2.s, z3.s
    uzp2 z7.s, z2.s, z3.s
    uzp1 z16.s, z4.s, z6.s
    uzp2 z18.s, z4.s, z6.s
    uzp1 z17.s, z5.s, z7.s
    uzp2 z19.s, z5.s, z7.s
    add x1, x1, #256
    ld1w { z0.s }, p0/z, [x2]
    add x8, x2, #64
    ld1w { z1.s }, p0/z, [x8]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
    add x2, x2, #128
    mov z0.d, z16.d
    mov z1.d, z17.d
    mov z2.d, z18.d
    mov z3.d, z19.d
    mov z4.d, z22.d
    mov z5.d, z23.d
    mov z6.d, z24.d
    mov z7.d, z25.d
    mov z8.d, z26.d
    mov z9.d, z27.d
    mov z10.d, z28.d
    mov z11.d, z29.d
    mov z12.d, z20.d
    mov z13.d, z21.d
    mov z14.s, #0
    mov z15.d, z31.d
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
    zip1 z4.s, z16.s, z17.s
    zip2 z5.s, z16.s, z17.s
    zip1 z6.s, z18.s, z19.s
    zip2 z7.s, z18.s, z19.s
    zip1 z0.d, z4.d, z6.d
    zip2 z1.d, z4.d, z6.d
    zip1 z2.d, z5.d, z7.d
    zip2 z3.d, z5.d, z7.d
    st1w { z0.s }, p0, [x3]
    add x8, x3, #64
    st1w { z1.s }, p0, [x8]
    add x8, x3, #128
    st1w { z2.s }, p0, [x8]
    add x8, x3, #192
    st1w { z3.s }, p0, [x8]
    add x3, x3, #256
    subs x4, x4, #1
    b.ne L_m0_sme2_p16_batch_grp
    smstop sm
    ldp d8, d9, [sp, #0]
    ldp d10, d11, [sp, #16]
    ldp d12, d13, [sp, #32]
    ldp d14, d15, [sp, #48]
    add sp, sp, #64
    mov x0, #1
    ret
L_m0_sme2_p16_batch_ret0:
    mov x0, #0
    ret

.globl _m0_sme2_merge_batch
.p2align 4
_m0_sme2_merge_batch:
    cbz x5, L_m0_sme2_merge_batch_ret0
    rdsvl x8, #1
    cmp x8, #64
    b.ne L_m0_sme2_merge_batch_ret0
    sub sp, sp, #64
    stp d8, d9, [sp, #0]
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    smstart sm
    ptrue p0.s
    ldr w8, [x0, #0]
    dup z22.s, w8
    ldr w8, [x0, #4]
    dup z23.s, w8
    ldr w8, [x0, #8]
    dup z24.s, w8
    ldr w8, [x0, #12]
    dup z25.s, w8
    mov w8, #58983
    movk w8, #27145, lsl #16
    dup z26.s, w8
    mov w8, #44677
    movk w8, #47975, lsl #16
    dup z27.s, w8
    mov w8, #62322
    movk w8, #15470, lsl #16
    dup z28.s, w8
    mov w8, #62778
    movk w8, #42319, lsl #16
    dup z29.s, w8
    mov z30.s, #1
    mov z31.s, #27
L_m0_sme2_merge_grp:
    ld1w { z0.s }, p0/z, [x1]
    add x8, x1, #64
    ld1w { z1.s }, p0/z, [x8]
    add x8, x1, #128
    ld1w { z2.s }, p0/z, [x8]
    add x8, x1, #192
    ld1w { z3.s }, p0/z, [x8]
    uzp1 z4.s, z0.s, z1.s
    uzp2 z5.s, z0.s, z1.s
    uzp1 z6.s, z2.s, z3.s
    uzp2 z7.s, z2.s, z3.s
    uzp1 z16.s, z4.s, z6.s
    uzp2 z18.s, z4.s, z6.s
    uzp1 z17.s, z5.s, z7.s
    uzp2 z19.s, z5.s, z7.s
    add x1, x1, #256
    ld1w { z0.s }, p0/z, [x3]
    add x8, x3, #64
    ld1w { z1.s }, p0/z, [x8]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
    add x3, x3, #128
    mov z0.d, z16.d
    mov z1.d, z17.d
    mov z2.d, z18.d
    mov z3.d, z19.d
    mov z4.d, z22.d
    mov z5.d, z23.d
    mov z6.d, z24.d
    mov z7.d, z25.d
    mov z8.d, z26.d
    mov z9.d, z27.d
    mov z10.d, z28.d
    mov z11.d, z29.d
    mov z12.d, z20.d
    mov z13.d, z21.d
    mov z14.s, #0
    mov z15.d, z31.d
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
    ld1w { z8.s }, p0/z, [x2]
    add x8, x2, #64
    ld1w { z9.s }, p0/z, [x8]
    add x8, x2, #128
    ld1w { z10.s }, p0/z, [x8]
    add x8, x2, #192
    ld1w { z11.s }, p0/z, [x8]
    uzp1 z4.s, z8.s, z9.s
    uzp2 z5.s, z8.s, z9.s
    uzp1 z6.s, z10.s, z11.s
    uzp2 z7.s, z10.s, z11.s
    uzp1 z0.s, z4.s, z6.s
    uzp2 z2.s, z4.s, z6.s
    uzp1 z1.s, z5.s, z7.s
    uzp2 z3.s, z5.s, z7.s
    add x2, x2, #256
    mov z4.d, z16.d
    mov z5.d, z17.d
    mov z6.d, z18.d
    mov z7.d, z19.d
    mov z8.d, z26.d
    mov z9.d, z27.d
    mov z10.d, z28.d
    mov z11.d, z29.d
    orr z12.d, z20.d, z30.d
    mov z13.d, z21.d
    mov z14.s, #0
    mov z15.d, z31.d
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
    zip1 z4.s, z16.s, z17.s
    zip2 z5.s, z16.s, z17.s
    zip1 z6.s, z18.s, z19.s
    zip2 z7.s, z18.s, z19.s
    zip1 z0.d, z4.d, z6.d
    zip2 z1.d, z4.d, z6.d
    zip1 z2.d, z5.d, z7.d
    zip2 z3.d, z5.d, z7.d
    st1w { z0.s }, p0, [x4]
    add x8, x4, #64
    st1w { z1.s }, p0, [x8]
    add x8, x4, #128
    st1w { z2.s }, p0, [x8]
    add x8, x4, #192
    st1w { z3.s }, p0, [x8]
    add x4, x4, #256
    subs x5, x5, #1
    b.ne L_m0_sme2_merge_grp
    smstop sm
    ldp d8, d9, [sp, #0]
    ldp d10, d11, [sp, #16]
    ldp d12, d13, [sp, #32]
    ldp d14, d15, [sp, #48]
    add sp, sp, #64
    mov x0, #1
    ret
L_m0_sme2_merge_batch_ret0:
    mov x0, #0
    ret

.globl _m0_sme2_gen_batch
.p2align 4
_m0_sme2_gen_batch:
    cbz x4, L_m0_sme2_gen_batch_ret0
    rdsvl x8, #1
    cmp x8, #64
    b.ne L_m0_sme2_gen_batch_ret0
    sub sp, sp, #64
    stp d8, d9, [sp, #0]
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    smstart sm
    ptrue p0.s
    mov w8, #58983
    movk w8, #27145, lsl #16
    dup z26.s, w8
    mov w8, #44677
    movk w8, #47975, lsl #16
    dup z27.s, w8
    mov w8, #62322
    movk w8, #15470, lsl #16
    dup z28.s, w8
    mov w8, #62778
    movk w8, #42319, lsl #16
    dup z29.s, w8
    mov z30.s, #1
    mov z31.s, #27
L_m0_sme2_gen_grp:
    ld1w { z0.s }, p0/z, [x0]
    add x8, x0, #64
    ld1w { z1.s }, p0/z, [x8]
    add x8, x0, #128
    ld1w { z2.s }, p0/z, [x8]
    add x8, x0, #192
    ld1w { z3.s }, p0/z, [x8]
    uzp1 z4.s, z0.s, z1.s
    uzp2 z5.s, z0.s, z1.s
    uzp1 z6.s, z2.s, z3.s
    uzp2 z7.s, z2.s, z3.s
    uzp1 z16.s, z4.s, z6.s
    uzp2 z18.s, z4.s, z6.s
    uzp1 z17.s, z5.s, z7.s
    uzp2 z19.s, z5.s, z7.s
    add x0, x0, #256
    ld1w { z0.s }, p0/z, [x1]
    add x8, x1, #64
    ld1w { z1.s }, p0/z, [x8]
    add x8, x1, #128
    ld1w { z2.s }, p0/z, [x8]
    add x8, x1, #192
    ld1w { z3.s }, p0/z, [x8]
    uzp1 z4.s, z0.s, z1.s
    uzp2 z5.s, z0.s, z1.s
    uzp1 z6.s, z2.s, z3.s
    uzp2 z7.s, z2.s, z3.s
    uzp1 z22.s, z4.s, z6.s
    uzp2 z24.s, z4.s, z6.s
    uzp1 z23.s, z5.s, z7.s
    uzp2 z25.s, z5.s, z7.s
    add x1, x1, #256
    ld1w { z0.s }, p0/z, [x2]
    add x8, x2, #64
    ld1w { z1.s }, p0/z, [x8]
    uzp1 z20.s, z0.s, z1.s
    uzp2 z21.s, z0.s, z1.s
    add x2, x2, #128
    mov z0.d, z16.d
    mov z1.d, z17.d
    mov z2.d, z18.d
    mov z3.d, z19.d
    mov z4.d, z22.d
    mov z5.d, z23.d
    mov z6.d, z24.d
    mov z7.d, z25.d
    mov z8.d, z26.d
    mov z9.d, z27.d
    mov z10.d, z28.d
    mov z11.d, z29.d
    mov z12.d, z20.d
    mov z13.d, z21.d
    mov z14.s, #0
    mov z15.d, z31.d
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
    zip1 z4.s, z16.s, z17.s
    zip2 z5.s, z16.s, z17.s
    zip1 z6.s, z18.s, z19.s
    zip2 z7.s, z18.s, z19.s
    zip1 z0.d, z4.d, z6.d
    zip2 z1.d, z4.d, z6.d
    zip1 z2.d, z5.d, z7.d
    zip2 z3.d, z5.d, z7.d
    st1w { z0.s }, p0, [x3]
    add x8, x3, #64
    st1w { z1.s }, p0, [x8]
    add x8, x3, #128
    st1w { z2.s }, p0, [x8]
    add x8, x3, #192
    st1w { z3.s }, p0, [x8]
    add x3, x3, #256
    subs x4, x4, #1
    b.ne L_m0_sme2_gen_grp
    smstop sm
    ldp d8, d9, [sp, #0]
    ldp d10, d11, [sp, #16]
    ldp d12, d13, [sp, #32]
    ldp d14, d15, [sp, #48]
    add sp, sp, #64
    mov x0, #1
    ret
L_m0_sme2_gen_batch_ret0:
    mov x0, #0
    ret

.globl _m0_sme2_prf32_contig
.p2align 4
_m0_sme2_prf32_contig:
    cbz x4, L_m0_sme2_prf32_contig_ret0
    rdsvl x8, #1
    cmp x8, #64
    b.ne L_m0_sme2_prf32_contig_ret0
    sub sp, sp, #64
    stp d8, d9, [sp, #0]
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    smstart sm
    ptrue p0.s
    ldr w8, [x0, #0]
    dup z16.s, w8
    ldr w8, [x0, #4]
    dup z17.s, w8
    ldr w8, [x0, #8]
    dup z18.s, w8
    ldr w8, [x0, #12]
    dup z19.s, w8
    ldr w8, [x0, #16]
    dup z20.s, w8
    ldr w8, [x0, #20]
    dup z21.s, w8
    ldr w8, [x0, #24]
    dup z22.s, w8
    ldr w8, [x0, #28]
    dup z23.s, w8
    mov w8, #58983
    movk w8, #27145, lsl #16
    dup z26.s, w8
    mov w8, #44677
    movk w8, #47975, lsl #16
    dup z27.s, w8
    mov w8, #62322
    movk w8, #15470, lsl #16
    dup z28.s, w8
    mov w8, #62778
    movk w8, #42319, lsl #16
    dup z29.s, w8
    mov z30.s, #1
    mov z31.s, #27
    index z24.s, w1, #1
    lsr x9, x1, #32
    dup z25.s, w9
    mov z30.s, #16
L_m0_sme2_prf32_grp:
    mov z0.d, z16.d
    mov z1.d, z17.d
    mov z2.d, z18.d
    mov z3.d, z19.d
    mov z4.d, z20.d
    mov z5.d, z21.d
    mov z6.d, z22.d
    mov z7.d, z23.d
    mov z8.d, z26.d
    mov z9.d, z27.d
    mov z10.d, z28.d
    mov z11.d, z29.d
    mov z12.d, z24.d
    mov z13.d, z25.d
    mov z14.s, #0
    mov z15.d, z31.d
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
    eor z12.d, z4.d, z12.d
    eor z13.d, z5.d, z13.d
    eor z14.d, z6.d, z14.d
    eor z15.d, z7.d, z15.d
    eor z8.d, z0.d, z8.d
    eor z9.d, z1.d, z9.d
    eor z10.d, z2.d, z10.d
    eor z11.d, z3.d, z11.d
    zip1 z4.s, z8.s, z9.s
    zip2 z5.s, z8.s, z9.s
    zip1 z6.s, z10.s, z11.s
    zip2 z7.s, z10.s, z11.s
    zip1 z0.d, z4.d, z6.d
    zip2 z1.d, z4.d, z6.d
    zip1 z2.d, z5.d, z7.d
    zip2 z3.d, z5.d, z7.d
    st1w { z0.s }, p0, [x2]
    add x8, x2, #64
    st1w { z1.s }, p0, [x8]
    add x8, x2, #128
    st1w { z2.s }, p0, [x8]
    add x8, x2, #192
    st1w { z3.s }, p0, [x8]
    add x2, x2, #256
    zip1 z4.s, z12.s, z13.s
    zip2 z5.s, z12.s, z13.s
    zip1 z6.s, z14.s, z15.s
    zip2 z7.s, z14.s, z15.s
    zip1 z0.d, z4.d, z6.d
    zip2 z1.d, z4.d, z6.d
    zip1 z2.d, z5.d, z7.d
    zip2 z3.d, z5.d, z7.d
    st1w { z0.s }, p0, [x3]
    add x8, x3, #64
    st1w { z1.s }, p0, [x8]
    add x8, x3, #128
    st1w { z2.s }, p0, [x8]
    add x8, x3, #192
    st1w { z3.s }, p0, [x8]
    add x3, x3, #256
    add z24.s, z24.s, z30.s
    subs x4, x4, #1
    b.ne L_m0_sme2_prf32_grp
    smstop sm
    ldp d8, d9, [sp, #0]
    ldp d10, d11, [sp, #16]
    ldp d12, d13, [sp, #32]
    ldp d14, d15, [sp, #48]
    add sp, sp, #64
    mov x0, #1
    ret
L_m0_sme2_prf32_contig_ret0:
    mov x0, #0
    ret

