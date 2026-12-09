.section .rodata
.p2align 4
.Lm0_neon_rot8:
    .byte 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12
.Lm0_neon_iv:
    .word 0x6a09e667
    .word 0xbb67ae85
    .word 0x3c6ef372
    .word 0xa54ff53a
.text
.globl m0_neon_p16_chain4
.type m0_neon_p16_chain4, %function
.p2align 4
m0_neon_p16_chain4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lm0_neon_rot8
    add x9, x9, :lo12:.Lm0_neon_rot8
    ldr q20, [x9]
    adrp x9, .Lm0_neon_iv
    add x9, x9, :lo12:.Lm0_neon_iv
    ld1r {v25.4s}, [x9], #4
    ld1r {v26.4s}, [x9], #4
    ld1r {v27.4s}, [x9], #4
    ld1r {v28.4s}, [x9], #4
    movi v31.4s, #27
    cbz x3, .Lneon_ch4_done
    cbz x4, .Lneon_ch4_done
    ld1r {v21.4s}, [x0], #4
    ld1r {v22.4s}, [x0], #4
    ld1r {v23.4s}, [x0], #4
    ld1r {v24.4s}, [x0], #4
    movi v30.4s, #1
    sub sp, sp, #16
.Lneon_ch4_grp:
    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1]
    ld2 {v12.4s, v13.4s}, [x2], #32
    mov v29.16b, v12.16b
    str q13, [sp]
    mov x14, x4
.Lneon_ch4_step:
    mov v4.16b, v21.16b
    mov v8.16b, v25.16b
    mov v5.16b, v22.16b
    mov v9.16b, v26.16b
    mov v6.16b, v23.16b
    mov v10.16b, v27.16b
    mov v7.16b, v24.16b
    mov v11.16b, v28.16b
    mov v12.16b, v29.16b
    ldr q13, [sp]
    movi v14.4s, #0
    mov v15.16b, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    eor v0.16b, v0.16b, v8.16b
    eor v1.16b, v1.16b, v9.16b
    eor v2.16b, v2.16b, v10.16b
    eor v3.16b, v3.16b, v11.16b
    add v29.4s, v29.4s, v30.4s
    subs x14, x14, #1
    b.ne .Lneon_ch4_step
    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1], #64
    subs x3, x3, #1
    b.ne .Lneon_ch4_grp
    add sp, sp, #16
.Lneon_ch4_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl m0_neon_p16_batch4
.type m0_neon_p16_batch4, %function
.p2align 4
m0_neon_p16_batch4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lm0_neon_rot8
    add x9, x9, :lo12:.Lm0_neon_rot8
    ldr q20, [x9]
    adrp x9, .Lm0_neon_iv
    add x9, x9, :lo12:.Lm0_neon_iv
    ld1r {v25.4s}, [x9], #4
    ld1r {v26.4s}, [x9], #4
    ld1r {v27.4s}, [x9], #4
    ld1r {v28.4s}, [x9], #4
    movi v31.4s, #27
    cbz x4, .Lneon_b4_done
    ld1r {v21.4s}, [x0], #4
    ld1r {v22.4s}, [x0], #4
    ld1r {v23.4s}, [x0], #4
    ld1r {v24.4s}, [x0], #4
.Lneon_b4_grp:
    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1], #64
    ld2 {v12.4s, v13.4s}, [x2], #32
    mov v4.16b, v21.16b
    mov v8.16b, v25.16b
    mov v5.16b, v22.16b
    mov v9.16b, v26.16b
    mov v6.16b, v23.16b
    mov v10.16b, v27.16b
    mov v7.16b, v24.16b
    mov v11.16b, v28.16b
    movi v14.4s, #0
    mov v15.16b, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    eor v0.16b, v0.16b, v8.16b
    eor v1.16b, v1.16b, v9.16b
    eor v2.16b, v2.16b, v10.16b
    eor v3.16b, v3.16b, v11.16b
    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x3], #64
    subs x4, x4, #1
    b.ne .Lneon_b4_grp
.Lneon_b4_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl m0_neon_merge_batch4
.type m0_neon_merge_batch4, %function
.p2align 4
m0_neon_merge_batch4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lm0_neon_rot8
    add x9, x9, :lo12:.Lm0_neon_rot8
    ldr q20, [x9]
    adrp x9, .Lm0_neon_iv
    add x9, x9, :lo12:.Lm0_neon_iv
    ld1r {v25.4s}, [x9], #4
    ld1r {v26.4s}, [x9], #4
    ld1r {v27.4s}, [x9], #4
    ld1r {v28.4s}, [x9], #4
    movi v31.4s, #27
    cbz x5, .Lneon_m4_done
    ld1r {v21.4s}, [x0], #4
    ld1r {v22.4s}, [x0], #4
    ld1r {v23.4s}, [x0], #4
    ld1r {v24.4s}, [x0], #4
    movi v30.4s, #1
    sub sp, sp, #16
.Lneon_m4_grp:
    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1], #64
    ld2 {v12.4s, v13.4s}, [x3], #32
    mov v29.16b, v12.16b
    str q13, [sp]
    mov v4.16b, v21.16b
    mov v8.16b, v25.16b
    mov v5.16b, v22.16b
    mov v9.16b, v26.16b
    mov v6.16b, v23.16b
    mov v10.16b, v27.16b
    mov v7.16b, v24.16b
    mov v11.16b, v28.16b
    mov v12.16b, v29.16b
    movi v14.4s, #0
    mov v15.16b, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    eor v0.16b, v0.16b, v8.16b
    eor v1.16b, v1.16b, v9.16b
    eor v2.16b, v2.16b, v10.16b
    eor v3.16b, v3.16b, v11.16b
    mov v4.16b, v0.16b
    mov v5.16b, v1.16b
    mov v6.16b, v2.16b
    mov v7.16b, v3.16b
    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x2], #64
    mov v8.16b, v25.16b
    mov v9.16b, v26.16b
    mov v10.16b, v27.16b
    mov v11.16b, v28.16b
    orr v12.16b, v29.16b, v30.16b
    ldr q13, [sp]
    movi v14.4s, #0
    mov v15.16b, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    eor v0.16b, v0.16b, v8.16b
    eor v1.16b, v1.16b, v9.16b
    eor v2.16b, v2.16b, v10.16b
    eor v3.16b, v3.16b, v11.16b
    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x4], #64
    subs x5, x5, #1
    b.ne .Lneon_m4_grp
    add sp, sp, #16
.Lneon_m4_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl m0_neon_prf32_batch4
.type m0_neon_prf32_batch4, %function
.p2align 4
m0_neon_prf32_batch4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lm0_neon_rot8
    add x9, x9, :lo12:.Lm0_neon_rot8
    ldr q20, [x9]
    adrp x9, .Lm0_neon_iv
    add x9, x9, :lo12:.Lm0_neon_iv
    ld1r {v25.4s}, [x9], #4
    ld1r {v26.4s}, [x9], #4
    ld1r {v27.4s}, [x9], #4
    ld1r {v28.4s}, [x9], #4
    movi v31.4s, #27
    cbz x4, .Lneon_p4_done
.Lneon_p4_grp:
    mov x10, x0
    ld1r {v0.4s}, [x10], #4
    ld1r {v1.4s}, [x10], #4
    ld1r {v2.4s}, [x10], #4
    ld1r {v3.4s}, [x10], #4
    ld1r {v4.4s}, [x10], #4
    ld1r {v5.4s}, [x10], #4
    ld1r {v6.4s}, [x10], #4
    ld1r {v7.4s}, [x10], #4
    mov v8.16b, v25.16b
    mov v9.16b, v26.16b
    mov v10.16b, v27.16b
    mov v11.16b, v28.16b
    ld2 {v12.4s, v13.4s}, [x1], #32
    movi v14.4s, #0
    mov v15.16b, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    eor v0.16b, v0.16b, v8.16b
    eor v1.16b, v1.16b, v9.16b
    eor v2.16b, v2.16b, v10.16b
    eor v3.16b, v3.16b, v11.16b
    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x2], #64
    eor v0.16b, v4.16b, v12.16b
    eor v1.16b, v5.16b, v13.16b
    eor v2.16b, v6.16b, v14.16b
    eor v3.16b, v7.16b, v15.16b
    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x3], #64
    subs x4, x4, #1
    b.ne .Lneon_p4_grp
.Lneon_p4_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl m0_neon_p16_chain5
.type m0_neon_p16_chain5, %function
.p2align 4
m0_neon_p16_chain5:
    stp x29, x30, [sp, #-16]!
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    stp x19, x20, [sp, #-64]!
    stp x21, x22, [sp, #16]
    stp x23, x24, [sp, #32]
    stp x25, x26, [sp, #48]
    cbz x3, .Lneon_ch5_done
    cbz x4, .Lneon_ch5_done
    mov x19, x0
    mov x20, x1
    mov x21, x2
    mov x22, x3
    mov x23, x4
    adrp x9, .Lm0_neon_rot8
    add x9, x9, :lo12:.Lm0_neon_rot8
    ldr q20, [x9]
    adrp x9, .Lm0_neon_iv
    add x9, x9, :lo12:.Lm0_neon_iv
    ld1r {v25.4s}, [x9], #4
    ld1r {v26.4s}, [x9], #4
    ld1r {v27.4s}, [x9], #4
    ld1r {v28.4s}, [x9], #4
    mov x9, x19
    ld1r {v21.4s}, [x9], #4
    ld1r {v22.4s}, [x9], #4
    ld1r {v23.4s}, [x9], #4
    ld1r {v24.4s}, [x9], #4
    movi v30.4s, #1
    movi v31.4s, #27
    sub sp, sp, #16
.Lneon_ch5_grp:
    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x20]
    ld2 {v12.4s, v13.4s}, [x21]
    mov v29.16b, v12.16b
    str q13, [sp]
    ldr x25, [x21, #32]
    mov x24, x23
.Lneon_ch5_step:
    mov v4.16b, v21.16b
    mov v8.16b, v25.16b
    mov v5.16b, v22.16b
    mov v9.16b, v26.16b
    mov v6.16b, v23.16b
    mov v10.16b, v27.16b
    mov v7.16b, v24.16b
    mov v11.16b, v28.16b
    mov v12.16b, v29.16b
    ldr q13, [sp]
    movi v14.4s, #0
    mov v15.16b, v31.16b
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    lsr x16, x25, #32
    add v2.4s, v2.4s, v6.4s
    ldp w0, w1, [x20, #64]
    add v3.4s, v3.4s, v7.4s
    ldp w2, w3, [x20, #72]
    eor v12.16b, v12.16b, v0.16b
    ldp w4, w5, [x19, #0]
    eor v13.16b, v13.16b, v1.16b
    ldp w6, w7, [x19, #8]
    eor v14.16b, v14.16b, v2.16b
    movz w8, #0xe667
    eor v15.16b, v15.16b, v3.16b
    movk w8, #0x6a09, lsl #16
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    movz w9, #0xae85
    rev32 v14.8h, v14.8h
    movk w9, #0xbb67, lsl #16
    rev32 v15.8h, v15.8h
    movz w10, #0xf372
    add v8.4s, v8.4s, v12.4s
    movk w10, #0x3c6e, lsl #16
    add v9.4s, v9.4s, v13.4s
    movz w11, #0xf53a
    add v10.4s, v10.4s, v14.4s
    movk w11, #0xa54f, lsl #16
    add v11.4s, v11.4s, v15.4s
    mov w12, w25
    eor v4.16b, v4.16b, v8.16b
    mov w13, w16
    eor v5.16b, v5.16b, v9.16b
    eor v6.16b, v6.16b, v10.16b
    mov w14, #0
    eor v7.16b, v7.16b, v11.16b
    mov w15, #27
    shl v16.4s, v4.4s, #20
    add w0, w0, w4
    shl v17.4s, v5.4s, #20
    eor w12, w12, w0
    shl v18.4s, v6.4s, #20
    ror w12, w12, #16
    shl v19.4s, v7.4s, #20
    add w8, w8, w12
    sri v16.4s, v4.4s, #12
    eor w4, w4, w8
    sri v17.4s, v5.4s, #12
    ror w4, w4, #12
    sri v18.4s, v6.4s, #12
    sri v19.4s, v7.4s, #12
    add w0, w0, w4
    add v0.4s, v0.4s, v16.4s
    eor w12, w12, w0
    add v1.4s, v1.4s, v17.4s
    ror w12, w12, #8
    add v2.4s, v2.4s, v18.4s
    add w8, w8, w12
    add v3.4s, v3.4s, v19.4s
    eor w4, w4, w8
    eor v12.16b, v12.16b, v0.16b
    ror w4, w4, #7
    eor v13.16b, v13.16b, v1.16b
    add w1, w1, w5
    eor v14.16b, v14.16b, v2.16b
    eor w13, w13, w1
    eor v15.16b, v15.16b, v3.16b
    tbl v12.16b, {v12.16b}, v20.16b
    ror w13, w13, #16
    tbl v13.16b, {v13.16b}, v20.16b
    add w9, w9, w13
    tbl v14.16b, {v14.16b}, v20.16b
    eor w5, w5, w9
    tbl v15.16b, {v15.16b}, v20.16b
    ror w5, w5, #12
    add v8.4s, v8.4s, v12.4s
    add w1, w1, w5
    add v9.4s, v9.4s, v13.4s
    eor w13, w13, w1
    add v10.4s, v10.4s, v14.4s
    ror w13, w13, #8
    add v11.4s, v11.4s, v15.4s
    add w9, w9, w13
    eor v16.16b, v16.16b, v8.16b
    eor v17.16b, v17.16b, v9.16b
    eor w5, w5, w9
    eor v18.16b, v18.16b, v10.16b
    ror w5, w5, #7
    eor v19.16b, v19.16b, v11.16b
    add w2, w2, w6
    shl v4.4s, v16.4s, #25
    eor w14, w14, w2
    shl v5.4s, v17.4s, #25
    ror w14, w14, #16
    shl v6.4s, v18.4s, #25
    add w10, w10, w14
    shl v7.4s, v19.4s, #25
    eor w6, w6, w10
    sri v4.4s, v16.4s, #7
    sri v5.4s, v17.4s, #7
    ror w6, w6, #12
    sri v6.4s, v18.4s, #7
    add w2, w2, w6
    sri v7.4s, v19.4s, #7
    eor w14, w14, w2
    add v0.4s, v0.4s, v5.4s
    ror w14, w14, #8
    add v1.4s, v1.4s, v6.4s
    add w10, w10, w14
    add v2.4s, v2.4s, v7.4s
    eor w6, w6, w10
    add v3.4s, v3.4s, v4.4s
    ror w6, w6, #7
    eor v15.16b, v15.16b, v0.16b
    add w3, w3, w7
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    eor w15, w15, w3
    eor v14.16b, v14.16b, v3.16b
    ror w15, w15, #16
    rev32 v15.8h, v15.8h
    add w11, w11, w15
    rev32 v12.8h, v12.8h
    eor w7, w7, w11
    rev32 v13.8h, v13.8h
    ror w7, w7, #12
    rev32 v14.8h, v14.8h
    add w3, w3, w7
    add v10.4s, v10.4s, v15.4s
    eor w15, w15, w3
    add v11.4s, v11.4s, v12.4s
    ror w15, w15, #8
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    add w11, w11, w15
    eor v5.16b, v5.16b, v10.16b
    eor w7, w7, w11
    eor v6.16b, v6.16b, v11.16b
    ror w7, w7, #7
    eor v7.16b, v7.16b, v8.16b
    add w0, w0, w5
    eor v4.16b, v4.16b, v9.16b
    eor w15, w15, w0
    shl v16.4s, v5.4s, #20
    ror w15, w15, #16
    shl v17.4s, v6.4s, #20
    add w10, w10, w15
    shl v18.4s, v7.4s, #20
    eor w5, w5, w10
    shl v19.4s, v4.4s, #20
    sri v16.4s, v5.4s, #12
    ror w5, w5, #12
    sri v17.4s, v6.4s, #12
    add w0, w0, w5
    sri v18.4s, v7.4s, #12
    eor w15, w15, w0
    sri v19.4s, v4.4s, #12
    ror w15, w15, #8
    add v0.4s, v0.4s, v16.4s
    add w10, w10, w15
    add v1.4s, v1.4s, v17.4s
    eor w5, w5, w10
    add v2.4s, v2.4s, v18.4s
    ror w5, w5, #7
    add v3.4s, v3.4s, v19.4s
    add w1, w1, w6
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor w12, w12, w1
    eor v13.16b, v13.16b, v2.16b
    ror w12, w12, #16
    eor v14.16b, v14.16b, v3.16b
    add w11, w11, w12
    tbl v15.16b, {v15.16b}, v20.16b
    eor w6, w6, w11
    tbl v12.16b, {v12.16b}, v20.16b
    ror w6, w6, #12
    tbl v13.16b, {v13.16b}, v20.16b
    add w1, w1, w6
    tbl v14.16b, {v14.16b}, v20.16b
    eor w12, w12, w1
    add v10.4s, v10.4s, v15.4s
    add v11.4s, v11.4s, v12.4s
    ror w12, w12, #8
    add v8.4s, v8.4s, v13.4s
    add w11, w11, w12
    add v9.4s, v9.4s, v14.4s
    eor w6, w6, w11
    eor v16.16b, v16.16b, v10.16b
    ror w6, w6, #7
    eor v17.16b, v17.16b, v11.16b
    add w2, w2, w7
    eor v18.16b, v18.16b, v8.16b
    eor w13, w13, w2
    eor v19.16b, v19.16b, v9.16b
    ror w13, w13, #16
    shl v5.4s, v16.4s, #25
    add w8, w8, w13
    shl v6.4s, v17.4s, #25
    shl v7.4s, v18.4s, #25
    eor w7, w7, w8
    shl v4.4s, v19.4s, #25
    ror w7, w7, #12
    sri v5.4s, v16.4s, #7
    add w2, w2, w7
    sri v6.4s, v17.4s, #7
    eor w13, w13, w2
    sri v7.4s, v18.4s, #7
    ror w13, w13, #8
    sri v4.4s, v19.4s, #7
    add w8, w8, w13
    add v0.4s, v0.4s, v4.4s
    eor w7, w7, w8
    add v1.4s, v1.4s, v5.4s
    ror w7, w7, #7
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    add w3, w3, w4
    eor v12.16b, v12.16b, v0.16b
    eor w14, w14, w3
    eor v13.16b, v13.16b, v1.16b
    ror w14, w14, #16
    eor v14.16b, v14.16b, v2.16b
    add w9, w9, w14
    eor v15.16b, v15.16b, v3.16b
    eor w4, w4, w9
    rev32 v12.8h, v12.8h
    ror w4, w4, #12
    rev32 v13.8h, v13.8h
    add w3, w3, w4
    rev32 v14.8h, v14.8h
    eor w14, w14, w3
    rev32 v15.8h, v15.8h
    add v8.4s, v8.4s, v12.4s
    ror w14, w14, #8
    add v9.4s, v9.4s, v13.4s
    add w9, w9, w14
    add v10.4s, v10.4s, v14.4s
    eor w4, w4, w9
    add v11.4s, v11.4s, v15.4s
    ror w4, w4, #7
    eor v4.16b, v4.16b, v8.16b
    add w0, w0, w4
    eor v5.16b, v5.16b, v9.16b
    eor w12, w12, w0
    eor v6.16b, v6.16b, v10.16b
    ror w12, w12, #16
    eor v7.16b, v7.16b, v11.16b
    add w8, w8, w12
    shl v16.4s, v4.4s, #20
    shl v17.4s, v5.4s, #20
    eor w4, w4, w8
    shl v18.4s, v6.4s, #20
    ror w4, w4, #12
    shl v19.4s, v7.4s, #20
    add w0, w0, w4
    sri v16.4s, v4.4s, #12
    eor w12, w12, w0
    sri v17.4s, v5.4s, #12
    ror w12, w12, #8
    sri v18.4s, v6.4s, #12
    add w8, w8, w12
    sri v19.4s, v7.4s, #12
    eor w4, w4, w8
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    ror w4, w4, #7
    add v2.4s, v2.4s, v18.4s
    add w1, w1, w5
    add v3.4s, v3.4s, v19.4s
    eor w13, w13, w1
    eor v12.16b, v12.16b, v0.16b
    ror w13, w13, #16
    eor v13.16b, v13.16b, v1.16b
    add w9, w9, w13
    eor v14.16b, v14.16b, v2.16b
    eor w5, w5, w9
    eor v15.16b, v15.16b, v3.16b
    ror w5, w5, #12
    tbl v12.16b, {v12.16b}, v20.16b
    add w1, w1, w5
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    eor w13, w13, w1
    tbl v15.16b, {v15.16b}, v20.16b
    ror w13, w13, #8
    add v8.4s, v8.4s, v12.4s
    add w9, w9, w13
    add v9.4s, v9.4s, v13.4s
    eor w5, w5, w9
    add v10.4s, v10.4s, v14.4s
    ror w5, w5, #7
    add v11.4s, v11.4s, v15.4s
    add w2, w2, w6
    eor v16.16b, v16.16b, v8.16b
    eor w14, w14, w2
    eor v17.16b, v17.16b, v9.16b
    ror w14, w14, #16
    eor v18.16b, v18.16b, v10.16b
    eor v19.16b, v19.16b, v11.16b
    add w10, w10, w14
    shl v4.4s, v16.4s, #25
    eor w6, w6, w10
    shl v5.4s, v17.4s, #25
    ror w6, w6, #12
    shl v6.4s, v18.4s, #25
    add w2, w2, w6
    shl v7.4s, v19.4s, #25
    eor w14, w14, w2
    sri v4.4s, v16.4s, #7
    ror w14, w14, #8
    sri v5.4s, v17.4s, #7
    add w10, w10, w14
    sri v6.4s, v18.4s, #7
    eor w6, w6, w10
    sri v7.4s, v19.4s, #7
    add v0.4s, v0.4s, v5.4s
    ror w6, w6, #7
    add v1.4s, v1.4s, v6.4s
    add w3, w3, w7
    add v2.4s, v2.4s, v7.4s
    eor w15, w15, w3
    add v3.4s, v3.4s, v4.4s
    ror w15, w15, #16
    eor v15.16b, v15.16b, v0.16b
    add w11, w11, w15
    eor v12.16b, v12.16b, v1.16b
    eor w7, w7, w11
    eor v13.16b, v13.16b, v2.16b
    ror w7, w7, #12
    eor v14.16b, v14.16b, v3.16b
    add w3, w3, w7
    rev32 v15.8h, v15.8h
    rev32 v12.8h, v12.8h
    eor w15, w15, w3
    rev32 v13.8h, v13.8h
    ror w15, w15, #8
    rev32 v14.8h, v14.8h
    add w11, w11, w15
    add v10.4s, v10.4s, v15.4s
    eor w7, w7, w11
    add v11.4s, v11.4s, v12.4s
    ror w7, w7, #7
    add v8.4s, v8.4s, v13.4s
    add w0, w0, w5
    add v9.4s, v9.4s, v14.4s
    eor w15, w15, w0
    eor v5.16b, v5.16b, v10.16b
    eor v6.16b, v6.16b, v11.16b
    ror w15, w15, #16
    eor v7.16b, v7.16b, v8.16b
    add w10, w10, w15
    eor v4.16b, v4.16b, v9.16b
    eor w5, w5, w10
    shl v16.4s, v5.4s, #20
    ror w5, w5, #12
    shl v17.4s, v6.4s, #20
    add w0, w0, w5
    shl v18.4s, v7.4s, #20
    eor w15, w15, w0
    shl v19.4s, v4.4s, #20
    ror w15, w15, #8
    sri v16.4s, v5.4s, #12
    add w10, w10, w15
    sri v17.4s, v6.4s, #12
    sri v18.4s, v7.4s, #12
    eor w5, w5, w10
    sri v19.4s, v4.4s, #12
    ror w5, w5, #7
    add v0.4s, v0.4s, v16.4s
    add w1, w1, w6
    add v1.4s, v1.4s, v17.4s
    eor w12, w12, w1
    add v2.4s, v2.4s, v18.4s
    ror w12, w12, #16
    add v3.4s, v3.4s, v19.4s
    add w11, w11, w12
    eor v15.16b, v15.16b, v0.16b
    eor w6, w6, w11
    eor v12.16b, v12.16b, v1.16b
    ror w6, w6, #12
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    add w1, w1, w6
    tbl v15.16b, {v15.16b}, v20.16b
    eor w12, w12, w1
    tbl v12.16b, {v12.16b}, v20.16b
    ror w12, w12, #8
    tbl v13.16b, {v13.16b}, v20.16b
    add w11, w11, w12
    tbl v14.16b, {v14.16b}, v20.16b
    eor w6, w6, w11
    add v10.4s, v10.4s, v15.4s
    ror w6, w6, #7
    add v11.4s, v11.4s, v12.4s
    add w2, w2, w7
    add v8.4s, v8.4s, v13.4s
    eor w13, w13, w2
    add v9.4s, v9.4s, v14.4s
    eor v16.16b, v16.16b, v10.16b
    ror w13, w13, #16
    eor v17.16b, v17.16b, v11.16b
    add w8, w8, w13
    eor v18.16b, v18.16b, v8.16b
    eor w7, w7, w8
    eor v19.16b, v19.16b, v9.16b
    ror w7, w7, #12
    shl v5.4s, v16.4s, #25
    add w2, w2, w7
    shl v6.4s, v17.4s, #25
    eor w13, w13, w2
    shl v7.4s, v18.4s, #25
    ror w13, w13, #8
    shl v4.4s, v19.4s, #25
    add w8, w8, w13
    sri v5.4s, v16.4s, #7
    sri v6.4s, v17.4s, #7
    eor w7, w7, w8
    sri v7.4s, v18.4s, #7
    ror w7, w7, #7
    sri v4.4s, v19.4s, #7
    add w3, w3, w4
    add v0.4s, v0.4s, v4.4s
    eor w14, w14, w3
    add v1.4s, v1.4s, v5.4s
    ror w14, w14, #16
    add v2.4s, v2.4s, v6.4s
    add w9, w9, w14
    add v3.4s, v3.4s, v7.4s
    eor w4, w4, w9
    eor v12.16b, v12.16b, v0.16b
    ror w4, w4, #12
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    add w3, w3, w4
    eor v15.16b, v15.16b, v3.16b
    eor w14, w14, w3
    rev32 v12.8h, v12.8h
    ror w14, w14, #8
    rev32 v13.8h, v13.8h
    add w9, w9, w14
    rev32 v14.8h, v14.8h
    eor w4, w4, w9
    rev32 v15.8h, v15.8h
    ror w4, w4, #7
    add v8.4s, v8.4s, v12.4s
    add w0, w0, w4
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    eor w12, w12, w0
    add v11.4s, v11.4s, v15.4s
    ror w12, w12, #16
    eor v4.16b, v4.16b, v8.16b
    add w8, w8, w12
    eor v5.16b, v5.16b, v9.16b
    eor w4, w4, w8
    eor v6.16b, v6.16b, v10.16b
    ror w4, w4, #12
    eor v7.16b, v7.16b, v11.16b
    add w0, w0, w4
    shl v16.4s, v4.4s, #20
    eor w12, w12, w0
    shl v17.4s, v5.4s, #20
    ror w12, w12, #8
    shl v18.4s, v6.4s, #20
    shl v19.4s, v7.4s, #20
    add w8, w8, w12
    sri v16.4s, v4.4s, #12
    eor w4, w4, w8
    sri v17.4s, v5.4s, #12
    ror w4, w4, #7
    sri v18.4s, v6.4s, #12
    add w1, w1, w5
    sri v19.4s, v7.4s, #12
    eor w13, w13, w1
    add v0.4s, v0.4s, v16.4s
    ror w13, w13, #16
    add v1.4s, v1.4s, v17.4s
    add w9, w9, w13
    add v2.4s, v2.4s, v18.4s
    eor w5, w5, w9
    add v3.4s, v3.4s, v19.4s
    eor v12.16b, v12.16b, v0.16b
    ror w5, w5, #12
    eor v13.16b, v13.16b, v1.16b
    add w1, w1, w5
    eor v14.16b, v14.16b, v2.16b
    eor w13, w13, w1
    eor v15.16b, v15.16b, v3.16b
    ror w13, w13, #8
    tbl v12.16b, {v12.16b}, v20.16b
    add w9, w9, w13
    tbl v13.16b, {v13.16b}, v20.16b
    eor w5, w5, w9
    tbl v14.16b, {v14.16b}, v20.16b
    ror w5, w5, #7
    tbl v15.16b, {v15.16b}, v20.16b
    add w2, w2, w6
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    eor w14, w14, w2
    add v10.4s, v10.4s, v14.4s
    ror w14, w14, #16
    add v11.4s, v11.4s, v15.4s
    add w10, w10, w14
    eor v16.16b, v16.16b, v8.16b
    eor w6, w6, w10
    eor v17.16b, v17.16b, v9.16b
    ror w6, w6, #12
    eor v18.16b, v18.16b, v10.16b
    add w2, w2, w6
    eor v19.16b, v19.16b, v11.16b
    eor w14, w14, w2
    shl v4.4s, v16.4s, #25
    ror w14, w14, #8
    shl v5.4s, v17.4s, #25
    shl v6.4s, v18.4s, #25
    add w10, w10, w14
    shl v7.4s, v19.4s, #25
    eor w6, w6, w10
    sri v4.4s, v16.4s, #7
    ror w6, w6, #7
    sri v5.4s, v17.4s, #7
    add w3, w3, w7
    sri v6.4s, v18.4s, #7
    eor w15, w15, w3
    sri v7.4s, v19.4s, #7
    ror w15, w15, #16
    add v0.4s, v0.4s, v5.4s
    add w11, w11, w15
    add v1.4s, v1.4s, v6.4s
    add v2.4s, v2.4s, v7.4s
    eor w7, w7, w11
    add v3.4s, v3.4s, v4.4s
    ror w7, w7, #12
    eor v15.16b, v15.16b, v0.16b
    add w3, w3, w7
    eor v12.16b, v12.16b, v1.16b
    eor w15, w15, w3
    eor v13.16b, v13.16b, v2.16b
    ror w15, w15, #8
    eor v14.16b, v14.16b, v3.16b
    add w11, w11, w15
    rev32 v15.8h, v15.8h
    eor w7, w7, w11
    rev32 v12.8h, v12.8h
    ror w7, w7, #7
    rev32 v13.8h, v13.8h
    rev32 v14.8h, v14.8h
    add w0, w0, w5
    add v10.4s, v10.4s, v15.4s
    eor w15, w15, w0
    add v11.4s, v11.4s, v12.4s
    ror w15, w15, #16
    add v8.4s, v8.4s, v13.4s
    add w10, w10, w15
    add v9.4s, v9.4s, v14.4s
    eor w5, w5, w10
    eor v5.16b, v5.16b, v10.16b
    ror w5, w5, #12
    eor v6.16b, v6.16b, v11.16b
    add w0, w0, w5
    eor v7.16b, v7.16b, v8.16b
    eor w15, w15, w0
    eor v4.16b, v4.16b, v9.16b
    shl v16.4s, v5.4s, #20
    ror w15, w15, #8
    shl v17.4s, v6.4s, #20
    add w10, w10, w15
    shl v18.4s, v7.4s, #20
    eor w5, w5, w10
    shl v19.4s, v4.4s, #20
    ror w5, w5, #7
    sri v16.4s, v5.4s, #12
    add w1, w1, w6
    sri v17.4s, v6.4s, #12
    eor w12, w12, w1
    sri v18.4s, v7.4s, #12
    ror w12, w12, #16
    sri v19.4s, v4.4s, #12
    add w11, w11, w12
    add v0.4s, v0.4s, v16.4s
    add v1.4s, v1.4s, v17.4s
    eor w6, w6, w11
    add v2.4s, v2.4s, v18.4s
    ror w6, w6, #12
    add v3.4s, v3.4s, v19.4s
    add w1, w1, w6
    eor v15.16b, v15.16b, v0.16b
    eor w12, w12, w1
    eor v12.16b, v12.16b, v1.16b
    ror w12, w12, #8
    eor v13.16b, v13.16b, v2.16b
    add w11, w11, w12
    eor v14.16b, v14.16b, v3.16b
    eor w6, w6, w11
    tbl v15.16b, {v15.16b}, v20.16b
    ror w6, w6, #7
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    add w2, w2, w7
    tbl v14.16b, {v14.16b}, v20.16b
    eor w13, w13, w2
    add v10.4s, v10.4s, v15.4s
    ror w13, w13, #16
    add v11.4s, v11.4s, v12.4s
    add w8, w8, w13
    add v8.4s, v8.4s, v13.4s
    eor w7, w7, w8
    add v9.4s, v9.4s, v14.4s
    ror w7, w7, #12
    eor v16.16b, v16.16b, v10.16b
    add w2, w2, w7
    eor v17.16b, v17.16b, v11.16b
    eor v18.16b, v18.16b, v8.16b
    eor w13, w13, w2
    eor v19.16b, v19.16b, v9.16b
    ror w13, w13, #8
    shl v5.4s, v16.4s, #25
    add w8, w8, w13
    shl v6.4s, v17.4s, #25
    eor w7, w7, w8
    shl v7.4s, v18.4s, #25
    ror w7, w7, #7
    shl v4.4s, v19.4s, #25
    add w3, w3, w4
    sri v5.4s, v16.4s, #7
    eor w14, w14, w3
    sri v6.4s, v17.4s, #7
    ror w14, w14, #16
    sri v7.4s, v18.4s, #7
    sri v4.4s, v19.4s, #7
    add w9, w9, w14
    add v0.4s, v0.4s, v4.4s
    eor w4, w4, w9
    add v1.4s, v1.4s, v5.4s
    ror w4, w4, #12
    add v2.4s, v2.4s, v6.4s
    add w3, w3, w4
    add v3.4s, v3.4s, v7.4s
    eor w14, w14, w3
    eor v12.16b, v12.16b, v0.16b
    ror w14, w14, #8
    eor v13.16b, v13.16b, v1.16b
    add w9, w9, w14
    eor v14.16b, v14.16b, v2.16b
    eor w4, w4, w9
    eor v15.16b, v15.16b, v3.16b
    rev32 v12.8h, v12.8h
    ror w4, w4, #7
    rev32 v13.8h, v13.8h
    add w0, w0, w4
    rev32 v14.8h, v14.8h
    eor w12, w12, w0
    rev32 v15.8h, v15.8h
    ror w12, w12, #16
    add v8.4s, v8.4s, v12.4s
    add w8, w8, w12
    add v9.4s, v9.4s, v13.4s
    eor w4, w4, w8
    add v10.4s, v10.4s, v14.4s
    ror w4, w4, #12
    add v11.4s, v11.4s, v15.4s
    add w0, w0, w4
    eor v4.16b, v4.16b, v8.16b
    eor v5.16b, v5.16b, v9.16b
    eor w12, w12, w0
    eor v6.16b, v6.16b, v10.16b
    ror w12, w12, #8
    eor v7.16b, v7.16b, v11.16b
    add w8, w8, w12
    shl v16.4s, v4.4s, #20
    eor w4, w4, w8
    shl v17.4s, v5.4s, #20
    ror w4, w4, #7
    shl v18.4s, v6.4s, #20
    add w1, w1, w5
    shl v19.4s, v7.4s, #20
    eor w13, w13, w1
    sri v16.4s, v4.4s, #12
    ror w13, w13, #16
    sri v17.4s, v5.4s, #12
    sri v18.4s, v6.4s, #12
    add w9, w9, w13
    sri v19.4s, v7.4s, #12
    eor w5, w5, w9
    add v0.4s, v0.4s, v16.4s
    ror w5, w5, #12
    add v1.4s, v1.4s, v17.4s
    add w1, w1, w5
    add v2.4s, v2.4s, v18.4s
    eor w13, w13, w1
    add v3.4s, v3.4s, v19.4s
    ror w13, w13, #8
    eor v12.16b, v12.16b, v0.16b
    add w9, w9, w13
    eor v13.16b, v13.16b, v1.16b
    eor v14.16b, v14.16b, v2.16b
    eor w5, w5, w9
    eor v15.16b, v15.16b, v3.16b
    ror w5, w5, #7
    tbl v12.16b, {v12.16b}, v20.16b
    add w2, w2, w6
    tbl v13.16b, {v13.16b}, v20.16b
    eor w14, w14, w2
    tbl v14.16b, {v14.16b}, v20.16b
    ror w14, w14, #16
    tbl v15.16b, {v15.16b}, v20.16b
    add w10, w10, w14
    add v8.4s, v8.4s, v12.4s
    eor w6, w6, w10
    add v9.4s, v9.4s, v13.4s
    ror w6, w6, #12
    add v10.4s, v10.4s, v14.4s
    add v11.4s, v11.4s, v15.4s
    add w2, w2, w6
    eor v16.16b, v16.16b, v8.16b
    eor w14, w14, w2
    eor v17.16b, v17.16b, v9.16b
    ror w14, w14, #8
    eor v18.16b, v18.16b, v10.16b
    add w10, w10, w14
    eor v19.16b, v19.16b, v11.16b
    eor w6, w6, w10
    shl v4.4s, v16.4s, #25
    ror w6, w6, #7
    shl v5.4s, v17.4s, #25
    add w3, w3, w7
    shl v6.4s, v18.4s, #25
    eor w15, w15, w3
    shl v7.4s, v19.4s, #25
    sri v4.4s, v16.4s, #7
    ror w15, w15, #16
    sri v5.4s, v17.4s, #7
    add w11, w11, w15
    sri v6.4s, v18.4s, #7
    eor w7, w7, w11
    sri v7.4s, v19.4s, #7
    ror w7, w7, #12
    add v0.4s, v0.4s, v5.4s
    add w3, w3, w7
    add v1.4s, v1.4s, v6.4s
    eor w15, w15, w3
    add v2.4s, v2.4s, v7.4s
    ror w15, w15, #8
    add v3.4s, v3.4s, v4.4s
    add w11, w11, w15
    eor v15.16b, v15.16b, v0.16b
    eor v12.16b, v12.16b, v1.16b
    eor w7, w7, w11
    eor v13.16b, v13.16b, v2.16b
    ror w7, w7, #7
    eor v14.16b, v14.16b, v3.16b
    add w0, w0, w5
    rev32 v15.8h, v15.8h
    eor w15, w15, w0
    rev32 v12.8h, v12.8h
    ror w15, w15, #16
    rev32 v13.8h, v13.8h
    add w10, w10, w15
    rev32 v14.8h, v14.8h
    eor w5, w5, w10
    add v10.4s, v10.4s, v15.4s
    ror w5, w5, #12
    add v11.4s, v11.4s, v12.4s
    add v8.4s, v8.4s, v13.4s
    add w0, w0, w5
    add v9.4s, v9.4s, v14.4s
    eor w15, w15, w0
    eor v5.16b, v5.16b, v10.16b
    ror w15, w15, #8
    eor v6.16b, v6.16b, v11.16b
    add w10, w10, w15
    eor v7.16b, v7.16b, v8.16b
    eor w5, w5, w10
    eor v4.16b, v4.16b, v9.16b
    ror w5, w5, #7
    shl v16.4s, v5.4s, #20
    add w1, w1, w6
    shl v17.4s, v6.4s, #20
    eor w12, w12, w1
    shl v18.4s, v7.4s, #20
    shl v19.4s, v4.4s, #20
    ror w12, w12, #16
    sri v16.4s, v5.4s, #12
    add w11, w11, w12
    sri v17.4s, v6.4s, #12
    eor w6, w6, w11
    sri v18.4s, v7.4s, #12
    ror w6, w6, #12
    sri v19.4s, v4.4s, #12
    add w1, w1, w6
    add v0.4s, v0.4s, v16.4s
    eor w12, w12, w1
    add v1.4s, v1.4s, v17.4s
    ror w12, w12, #8
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    add w11, w11, w12
    eor v15.16b, v15.16b, v0.16b
    eor w6, w6, w11
    eor v12.16b, v12.16b, v1.16b
    ror w6, w6, #7
    eor v13.16b, v13.16b, v2.16b
    add w2, w2, w7
    eor v14.16b, v14.16b, v3.16b
    eor w13, w13, w2
    tbl v15.16b, {v15.16b}, v20.16b
    ror w13, w13, #16
    tbl v12.16b, {v12.16b}, v20.16b
    add w8, w8, w13
    tbl v13.16b, {v13.16b}, v20.16b
    eor w7, w7, w8
    tbl v14.16b, {v14.16b}, v20.16b
    add v10.4s, v10.4s, v15.4s
    ror w7, w7, #12
    add v11.4s, v11.4s, v12.4s
    add w2, w2, w7
    add v8.4s, v8.4s, v13.4s
    eor w13, w13, w2
    add v9.4s, v9.4s, v14.4s
    ror w13, w13, #8
    eor v16.16b, v16.16b, v10.16b
    add w8, w8, w13
    eor v17.16b, v17.16b, v11.16b
    eor w7, w7, w8
    eor v18.16b, v18.16b, v8.16b
    ror w7, w7, #7
    eor v19.16b, v19.16b, v9.16b
    add w3, w3, w4
    shl v5.4s, v16.4s, #25
    shl v6.4s, v17.4s, #25
    eor w14, w14, w3
    shl v7.4s, v18.4s, #25
    ror w14, w14, #16
    shl v4.4s, v19.4s, #25
    add w9, w9, w14
    sri v5.4s, v16.4s, #7
    eor w4, w4, w9
    sri v6.4s, v17.4s, #7
    ror w4, w4, #12
    sri v7.4s, v18.4s, #7
    add w3, w3, w4
    sri v4.4s, v19.4s, #7
    eor w14, w14, w3
    add v0.4s, v0.4s, v4.4s
    ror w14, w14, #8
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add w9, w9, w14
    add v3.4s, v3.4s, v7.4s
    eor w4, w4, w9
    eor v12.16b, v12.16b, v0.16b
    ror w4, w4, #7
    eor v13.16b, v13.16b, v1.16b
    add w0, w0, w4
    eor v14.16b, v14.16b, v2.16b
    eor w12, w12, w0
    eor v15.16b, v15.16b, v3.16b
    ror w12, w12, #16
    rev32 v12.8h, v12.8h
    add w8, w8, w12
    rev32 v13.8h, v13.8h
    eor w4, w4, w8
    rev32 v14.8h, v14.8h
    rev32 v15.8h, v15.8h
    ror w4, w4, #12
    add v8.4s, v8.4s, v12.4s
    add w0, w0, w4
    add v9.4s, v9.4s, v13.4s
    eor w12, w12, w0
    add v10.4s, v10.4s, v14.4s
    ror w12, w12, #8
    add v11.4s, v11.4s, v15.4s
    add w8, w8, w12
    eor v4.16b, v4.16b, v8.16b
    eor w4, w4, w8
    eor v5.16b, v5.16b, v9.16b
    ror w4, w4, #7
    eor v6.16b, v6.16b, v10.16b
    eor v7.16b, v7.16b, v11.16b
    add w1, w1, w5
    shl v16.4s, v4.4s, #20
    eor w13, w13, w1
    shl v17.4s, v5.4s, #20
    ror w13, w13, #16
    shl v18.4s, v6.4s, #20
    add w9, w9, w13
    shl v19.4s, v7.4s, #20
    eor w5, w5, w9
    sri v16.4s, v4.4s, #12
    ror w5, w5, #12
    sri v17.4s, v5.4s, #12
    add w1, w1, w5
    sri v18.4s, v6.4s, #12
    eor w13, w13, w1
    sri v19.4s, v7.4s, #12
    add v0.4s, v0.4s, v16.4s
    ror w13, w13, #8
    add v1.4s, v1.4s, v17.4s
    add w9, w9, w13
    add v2.4s, v2.4s, v18.4s
    eor w5, w5, w9
    add v3.4s, v3.4s, v19.4s
    ror w5, w5, #7
    eor v12.16b, v12.16b, v0.16b
    add w2, w2, w6
    eor v13.16b, v13.16b, v1.16b
    eor w14, w14, w2
    eor v14.16b, v14.16b, v2.16b
    ror w14, w14, #16
    eor v15.16b, v15.16b, v3.16b
    add w10, w10, w14
    tbl v12.16b, {v12.16b}, v20.16b
    tbl v13.16b, {v13.16b}, v20.16b
    eor w6, w6, w10
    tbl v14.16b, {v14.16b}, v20.16b
    ror w6, w6, #12
    tbl v15.16b, {v15.16b}, v20.16b
    add w2, w2, w6
    add v8.4s, v8.4s, v12.4s
    eor w14, w14, w2
    add v9.4s, v9.4s, v13.4s
    ror w14, w14, #8
    add v10.4s, v10.4s, v14.4s
    add w10, w10, w14
    add v11.4s, v11.4s, v15.4s
    eor w6, w6, w10
    eor v16.16b, v16.16b, v8.16b
    ror w6, w6, #7
    eor v17.16b, v17.16b, v9.16b
    eor v18.16b, v18.16b, v10.16b
    add w3, w3, w7
    eor v19.16b, v19.16b, v11.16b
    eor w15, w15, w3
    shl v4.4s, v16.4s, #25
    ror w15, w15, #16
    shl v5.4s, v17.4s, #25
    add w11, w11, w15
    shl v6.4s, v18.4s, #25
    eor w7, w7, w11
    shl v7.4s, v19.4s, #25
    ror w7, w7, #12
    sri v4.4s, v16.4s, #7
    add w3, w3, w7
    sri v5.4s, v17.4s, #7
    eor w15, w15, w3
    sri v6.4s, v18.4s, #7
    sri v7.4s, v19.4s, #7
    ror w15, w15, #8
    add v0.4s, v0.4s, v5.4s
    add w11, w11, w15
    add v1.4s, v1.4s, v6.4s
    eor w7, w7, w11
    add v2.4s, v2.4s, v7.4s
    ror w7, w7, #7
    add v3.4s, v3.4s, v4.4s
    add w0, w0, w5
    eor v15.16b, v15.16b, v0.16b
    eor w15, w15, w0
    eor v12.16b, v12.16b, v1.16b
    ror w15, w15, #16
    eor v13.16b, v13.16b, v2.16b
    eor v14.16b, v14.16b, v3.16b
    add w10, w10, w15
    rev32 v15.8h, v15.8h
    eor w5, w5, w10
    rev32 v12.8h, v12.8h
    ror w5, w5, #12
    rev32 v13.8h, v13.8h
    add w0, w0, w5
    rev32 v14.8h, v14.8h
    eor w15, w15, w0
    add v10.4s, v10.4s, v15.4s
    ror w15, w15, #8
    add v11.4s, v11.4s, v12.4s
    add w10, w10, w15
    add v8.4s, v8.4s, v13.4s
    eor w5, w5, w10
    add v9.4s, v9.4s, v14.4s
    eor v5.16b, v5.16b, v10.16b
    ror w5, w5, #7
    eor v6.16b, v6.16b, v11.16b
    add w1, w1, w6
    eor v7.16b, v7.16b, v8.16b
    eor w12, w12, w1
    eor v4.16b, v4.16b, v9.16b
    ror w12, w12, #16
    shl v16.4s, v5.4s, #20
    add w11, w11, w12
    shl v17.4s, v6.4s, #20
    eor w6, w6, w11
    shl v18.4s, v7.4s, #20
    ror w6, w6, #12
    shl v19.4s, v4.4s, #20
    add w1, w1, w6
    sri v16.4s, v5.4s, #12
    sri v17.4s, v6.4s, #12
    eor w12, w12, w1
    sri v18.4s, v7.4s, #12
    ror w12, w12, #8
    sri v19.4s, v4.4s, #12
    add w11, w11, w12
    add v0.4s, v0.4s, v16.4s
    eor w6, w6, w11
    add v1.4s, v1.4s, v17.4s
    ror w6, w6, #7
    add v2.4s, v2.4s, v18.4s
    add w2, w2, w7
    add v3.4s, v3.4s, v19.4s
    eor w13, w13, w2
    eor v15.16b, v15.16b, v0.16b
    ror w13, w13, #16
    eor v12.16b, v12.16b, v1.16b
    eor v13.16b, v13.16b, v2.16b
    add w8, w8, w13
    eor v14.16b, v14.16b, v3.16b
    eor w7, w7, w8
    tbl v15.16b, {v15.16b}, v20.16b
    ror w7, w7, #12
    tbl v12.16b, {v12.16b}, v20.16b
    add w2, w2, w7
    tbl v13.16b, {v13.16b}, v20.16b
    eor w13, w13, w2
    tbl v14.16b, {v14.16b}, v20.16b
    ror w13, w13, #8
    add v10.4s, v10.4s, v15.4s
    add w8, w8, w13
    add v11.4s, v11.4s, v12.4s
    eor w7, w7, w8
    add v8.4s, v8.4s, v13.4s
    add v9.4s, v9.4s, v14.4s
    ror w7, w7, #7
    eor v16.16b, v16.16b, v10.16b
    add w3, w3, w4
    eor v17.16b, v17.16b, v11.16b
    eor w14, w14, w3
    eor v18.16b, v18.16b, v8.16b
    ror w14, w14, #16
    eor v19.16b, v19.16b, v9.16b
    add w9, w9, w14
    shl v5.4s, v16.4s, #25
    eor w4, w4, w9
    shl v6.4s, v17.4s, #25
    ror w4, w4, #12
    shl v7.4s, v18.4s, #25
    shl v4.4s, v19.4s, #25
    add w3, w3, w4
    sri v5.4s, v16.4s, #7
    eor w14, w14, w3
    sri v6.4s, v17.4s, #7
    ror w14, w14, #8
    sri v7.4s, v18.4s, #7
    add w9, w9, w14
    sri v4.4s, v19.4s, #7
    eor w4, w4, w9
    add v0.4s, v0.4s, v4.4s
    ror w4, w4, #7
    add v1.4s, v1.4s, v5.4s
    add w0, w0, w4
    add v2.4s, v2.4s, v6.4s
    eor w12, w12, w0
    add v3.4s, v3.4s, v7.4s
    eor v12.16b, v12.16b, v0.16b
    ror w12, w12, #16
    eor v13.16b, v13.16b, v1.16b
    add w8, w8, w12
    eor v14.16b, v14.16b, v2.16b
    eor w4, w4, w8
    eor v15.16b, v15.16b, v3.16b
    ror w4, w4, #12
    rev32 v12.8h, v12.8h
    add w0, w0, w4
    rev32 v13.8h, v13.8h
    eor w12, w12, w0
    rev32 v14.8h, v14.8h
    ror w12, w12, #8
    rev32 v15.8h, v15.8h
    add w8, w8, w12
    add v8.4s, v8.4s, v12.4s
    add v9.4s, v9.4s, v13.4s
    eor w4, w4, w8
    add v10.4s, v10.4s, v14.4s
    ror w4, w4, #7
    add v11.4s, v11.4s, v15.4s
    add w1, w1, w5
    eor v4.16b, v4.16b, v8.16b
    eor w13, w13, w1
    eor v5.16b, v5.16b, v9.16b
    ror w13, w13, #16
    eor v6.16b, v6.16b, v10.16b
    add w9, w9, w13
    eor v7.16b, v7.16b, v11.16b
    eor w5, w5, w9
    shl v16.4s, v4.4s, #20
    ror w5, w5, #12
    shl v17.4s, v5.4s, #20
    shl v18.4s, v6.4s, #20
    add w1, w1, w5
    shl v19.4s, v7.4s, #20
    eor w13, w13, w1
    sri v16.4s, v4.4s, #12
    ror w13, w13, #8
    sri v17.4s, v5.4s, #12
    add w9, w9, w13
    sri v18.4s, v6.4s, #12
    eor w5, w5, w9
    sri v19.4s, v7.4s, #12
    ror w5, w5, #7
    add v0.4s, v0.4s, v16.4s
    add w2, w2, w6
    add v1.4s, v1.4s, v17.4s
    eor w14, w14, w2
    add v2.4s, v2.4s, v18.4s
    add v3.4s, v3.4s, v19.4s
    ror w14, w14, #16
    eor v12.16b, v12.16b, v0.16b
    add w10, w10, w14
    eor v13.16b, v13.16b, v1.16b
    eor w6, w6, w10
    eor v14.16b, v14.16b, v2.16b
    ror w6, w6, #12
    eor v15.16b, v15.16b, v3.16b
    add w2, w2, w6
    tbl v12.16b, {v12.16b}, v20.16b
    eor w14, w14, w2
    tbl v13.16b, {v13.16b}, v20.16b
    ror w14, w14, #8
    tbl v14.16b, {v14.16b}, v20.16b
    add w10, w10, w14
    tbl v15.16b, {v15.16b}, v20.16b
    add v8.4s, v8.4s, v12.4s
    eor w6, w6, w10
    add v9.4s, v9.4s, v13.4s
    ror w6, w6, #7
    add v10.4s, v10.4s, v14.4s
    add w3, w3, w7
    add v11.4s, v11.4s, v15.4s
    eor w15, w15, w3
    eor v16.16b, v16.16b, v8.16b
    ror w15, w15, #16
    eor v17.16b, v17.16b, v9.16b
    add w11, w11, w15
    eor v18.16b, v18.16b, v10.16b
    eor w7, w7, w11
    eor v19.16b, v19.16b, v11.16b
    shl v4.4s, v16.4s, #25
    ror w7, w7, #12
    shl v5.4s, v17.4s, #25
    add w3, w3, w7
    shl v6.4s, v18.4s, #25
    eor w15, w15, w3
    shl v7.4s, v19.4s, #25
    ror w15, w15, #8
    sri v4.4s, v16.4s, #7
    add w11, w11, w15
    sri v5.4s, v17.4s, #7
    eor w7, w7, w11
    sri v6.4s, v18.4s, #7
    ror w7, w7, #7
    sri v7.4s, v19.4s, #7
    add w0, w0, w5
    add v0.4s, v0.4s, v5.4s
    add v1.4s, v1.4s, v6.4s
    eor w15, w15, w0
    add v2.4s, v2.4s, v7.4s
    ror w15, w15, #16
    add v3.4s, v3.4s, v4.4s
    add w10, w10, w15
    eor v15.16b, v15.16b, v0.16b
    eor w5, w5, w10
    eor v12.16b, v12.16b, v1.16b
    ror w5, w5, #12
    eor v13.16b, v13.16b, v2.16b
    add w0, w0, w5
    eor v14.16b, v14.16b, v3.16b
    eor w15, w15, w0
    rev32 v15.8h, v15.8h
    ror w15, w15, #8
    rev32 v12.8h, v12.8h
    rev32 v13.8h, v13.8h
    add w10, w10, w15
    rev32 v14.8h, v14.8h
    eor w5, w5, w10
    add v10.4s, v10.4s, v15.4s
    ror w5, w5, #7
    add v11.4s, v11.4s, v12.4s
    add w1, w1, w6
    add v8.4s, v8.4s, v13.4s
    eor w12, w12, w1
    add v9.4s, v9.4s, v14.4s
    ror w12, w12, #16
    eor v5.16b, v5.16b, v10.16b
    add w11, w11, w12
    eor v6.16b, v6.16b, v11.16b
    eor w6, w6, w11
    eor v7.16b, v7.16b, v8.16b
    eor v4.16b, v4.16b, v9.16b
    ror w6, w6, #12
    shl v16.4s, v5.4s, #20
    add w1, w1, w6
    shl v17.4s, v6.4s, #20
    eor w12, w12, w1
    shl v18.4s, v7.4s, #20
    ror w12, w12, #8
    shl v19.4s, v4.4s, #20
    add w11, w11, w12
    sri v16.4s, v5.4s, #12
    eor w6, w6, w11
    sri v17.4s, v6.4s, #12
    ror w6, w6, #7
    sri v18.4s, v7.4s, #12
    add w2, w2, w7
    sri v19.4s, v4.4s, #12
    add v0.4s, v0.4s, v16.4s
    eor w13, w13, w2
    add v1.4s, v1.4s, v17.4s
    ror w13, w13, #16
    add v2.4s, v2.4s, v18.4s
    add w8, w8, w13
    add v3.4s, v3.4s, v19.4s
    eor w7, w7, w8
    eor v15.16b, v15.16b, v0.16b
    ror w7, w7, #12
    eor v12.16b, v12.16b, v1.16b
    add w2, w2, w7
    eor v13.16b, v13.16b, v2.16b
    eor w13, w13, w2
    eor v14.16b, v14.16b, v3.16b
    tbl v15.16b, {v15.16b}, v20.16b
    ror w13, w13, #8
    tbl v12.16b, {v12.16b}, v20.16b
    add w8, w8, w13
    tbl v13.16b, {v13.16b}, v20.16b
    eor w7, w7, w8
    tbl v14.16b, {v14.16b}, v20.16b
    ror w7, w7, #7
    add v10.4s, v10.4s, v15.4s
    add w3, w3, w4
    add v11.4s, v11.4s, v12.4s
    eor w14, w14, w3
    add v8.4s, v8.4s, v13.4s
    ror w14, w14, #16
    add v9.4s, v9.4s, v14.4s
    add w9, w9, w14
    eor v16.16b, v16.16b, v10.16b
    eor v17.16b, v17.16b, v11.16b
    eor w4, w4, w9
    eor v18.16b, v18.16b, v8.16b
    ror w4, w4, #12
    eor v19.16b, v19.16b, v9.16b
    add w3, w3, w4
    shl v5.4s, v16.4s, #25
    eor w14, w14, w3
    shl v6.4s, v17.4s, #25
    ror w14, w14, #8
    shl v7.4s, v18.4s, #25
    add w9, w9, w14
    shl v4.4s, v19.4s, #25
    eor w4, w4, w9
    sri v5.4s, v16.4s, #7
    ror w4, w4, #7
    sri v6.4s, v17.4s, #7
    sri v7.4s, v18.4s, #7
    add w0, w0, w4
    sri v4.4s, v19.4s, #7
    eor w12, w12, w0
    add v0.4s, v0.4s, v4.4s
    ror w12, w12, #16
    add v1.4s, v1.4s, v5.4s
    add w8, w8, w12
    add v2.4s, v2.4s, v6.4s
    eor w4, w4, w8
    add v3.4s, v3.4s, v7.4s
    ror w4, w4, #12
    eor v12.16b, v12.16b, v0.16b
    add w0, w0, w4
    eor v13.16b, v13.16b, v1.16b
    eor w12, w12, w0
    eor v14.16b, v14.16b, v2.16b
    eor v15.16b, v15.16b, v3.16b
    ror w12, w12, #8
    rev32 v12.8h, v12.8h
    add w8, w8, w12
    rev32 v13.8h, v13.8h
    eor w4, w4, w8
    rev32 v14.8h, v14.8h
    ror w4, w4, #7
    rev32 v15.8h, v15.8h
    add w1, w1, w5
    add v8.4s, v8.4s, v12.4s
    eor w13, w13, w1
    add v9.4s, v9.4s, v13.4s
    ror w13, w13, #16
    add v10.4s, v10.4s, v14.4s
    add w9, w9, w13
    add v11.4s, v11.4s, v15.4s
    eor v4.16b, v4.16b, v8.16b
    eor w5, w5, w9
    eor v5.16b, v5.16b, v9.16b
    ror w5, w5, #12
    eor v6.16b, v6.16b, v10.16b
    add w1, w1, w5
    eor v7.16b, v7.16b, v11.16b
    eor w13, w13, w1
    shl v16.4s, v4.4s, #20
    ror w13, w13, #8
    shl v17.4s, v5.4s, #20
    add w9, w9, w13
    shl v18.4s, v6.4s, #20
    eor w5, w5, w9
    shl v19.4s, v7.4s, #20
    sri v16.4s, v4.4s, #12
    ror w5, w5, #7
    sri v17.4s, v5.4s, #12
    add w2, w2, w6
    sri v18.4s, v6.4s, #12
    eor w14, w14, w2
    sri v19.4s, v7.4s, #12
    ror w14, w14, #16
    add v0.4s, v0.4s, v16.4s
    add w10, w10, w14
    add v1.4s, v1.4s, v17.4s
    eor w6, w6, w10
    add v2.4s, v2.4s, v18.4s
    ror w6, w6, #12
    add v3.4s, v3.4s, v19.4s
    add w2, w2, w6
    eor v12.16b, v12.16b, v0.16b
    eor v13.16b, v13.16b, v1.16b
    eor w14, w14, w2
    eor v14.16b, v14.16b, v2.16b
    ror w14, w14, #8
    eor v15.16b, v15.16b, v3.16b
    add w10, w10, w14
    tbl v12.16b, {v12.16b}, v20.16b
    eor w6, w6, w10
    tbl v13.16b, {v13.16b}, v20.16b
    ror w6, w6, #7
    tbl v14.16b, {v14.16b}, v20.16b
    add w3, w3, w7
    tbl v15.16b, {v15.16b}, v20.16b
    eor w15, w15, w3
    add v8.4s, v8.4s, v12.4s
    ror w15, w15, #16
    add v9.4s, v9.4s, v13.4s
    add v10.4s, v10.4s, v14.4s
    add w11, w11, w15
    add v11.4s, v11.4s, v15.4s
    eor w7, w7, w11
    eor v16.16b, v16.16b, v8.16b
    ror w7, w7, #12
    eor v17.16b, v17.16b, v9.16b
    add w3, w3, w7
    eor v18.16b, v18.16b, v10.16b
    eor w15, w15, w3
    eor v19.16b, v19.16b, v11.16b
    ror w15, w15, #8
    shl v4.4s, v16.4s, #25
    add w11, w11, w15
    shl v5.4s, v17.4s, #25
    eor w7, w7, w11
    shl v6.4s, v18.4s, #25
    shl v7.4s, v19.4s, #25
    ror w7, w7, #7
    sri v4.4s, v16.4s, #7
    add w0, w0, w5
    sri v5.4s, v17.4s, #7
    eor w15, w15, w0
    sri v6.4s, v18.4s, #7
    ror w15, w15, #16
    sri v7.4s, v19.4s, #7
    add w10, w10, w15
    add v0.4s, v0.4s, v5.4s
    eor w5, w5, w10
    add v1.4s, v1.4s, v6.4s
    ror w5, w5, #12
    add v2.4s, v2.4s, v7.4s
    add w0, w0, w5
    add v3.4s, v3.4s, v4.4s
    eor v15.16b, v15.16b, v0.16b
    eor w15, w15, w0
    eor v12.16b, v12.16b, v1.16b
    ror w15, w15, #8
    eor v13.16b, v13.16b, v2.16b
    add w10, w10, w15
    eor v14.16b, v14.16b, v3.16b
    eor w5, w5, w10
    rev32 v15.8h, v15.8h
    ror w5, w5, #7
    rev32 v12.8h, v12.8h
    add w1, w1, w6
    rev32 v13.8h, v13.8h
    eor w12, w12, w1
    rev32 v14.8h, v14.8h
    add v10.4s, v10.4s, v15.4s
    ror w12, w12, #16
    add v11.4s, v11.4s, v12.4s
    add w11, w11, w12
    add v8.4s, v8.4s, v13.4s
    eor w6, w6, w11
    add v9.4s, v9.4s, v14.4s
    ror w6, w6, #12
    eor v5.16b, v5.16b, v10.16b
    add w1, w1, w6
    eor v6.16b, v6.16b, v11.16b
    eor w12, w12, w1
    eor v7.16b, v7.16b, v8.16b
    ror w12, w12, #8
    eor v4.16b, v4.16b, v9.16b
    add w11, w11, w12
    shl v16.4s, v5.4s, #20
    shl v17.4s, v6.4s, #20
    eor w6, w6, w11
    shl v18.4s, v7.4s, #20
    ror w6, w6, #7
    shl v19.4s, v4.4s, #20
    add w2, w2, w7
    sri v16.4s, v5.4s, #12
    eor w13, w13, w2
    sri v17.4s, v6.4s, #12
    ror w13, w13, #16
    sri v18.4s, v7.4s, #12
    add w8, w8, w13
    sri v19.4s, v4.4s, #12
    eor w7, w7, w8
    add v0.4s, v0.4s, v16.4s
    ror w7, w7, #12
    add v1.4s, v1.4s, v17.4s
    add v2.4s, v2.4s, v18.4s
    add w2, w2, w7
    add v3.4s, v3.4s, v19.4s
    eor w13, w13, w2
    eor v15.16b, v15.16b, v0.16b
    ror w13, w13, #8
    eor v12.16b, v12.16b, v1.16b
    add w8, w8, w13
    eor v13.16b, v13.16b, v2.16b
    eor w7, w7, w8
    eor v14.16b, v14.16b, v3.16b
    ror w7, w7, #7
    tbl v15.16b, {v15.16b}, v20.16b
    add w3, w3, w4
    tbl v12.16b, {v12.16b}, v20.16b
    eor w14, w14, w3
    tbl v13.16b, {v13.16b}, v20.16b
    tbl v14.16b, {v14.16b}, v20.16b
    ror w14, w14, #16
    add v10.4s, v10.4s, v15.4s
    add w9, w9, w14
    add v11.4s, v11.4s, v12.4s
    eor w4, w4, w9
    add v8.4s, v8.4s, v13.4s
    ror w4, w4, #12
    add v9.4s, v9.4s, v14.4s
    add w3, w3, w4
    eor v16.16b, v16.16b, v10.16b
    eor w14, w14, w3
    eor v17.16b, v17.16b, v11.16b
    ror w14, w14, #8
    eor v18.16b, v18.16b, v8.16b
    add w9, w9, w14
    eor v19.16b, v19.16b, v9.16b
    shl v5.4s, v16.4s, #25
    eor w4, w4, w9
    shl v6.4s, v17.4s, #25
    ror w4, w4, #7
    shl v7.4s, v18.4s, #25
    eor w0, w0, w8
    shl v4.4s, v19.4s, #25
    eor w1, w1, w9
    sri v5.4s, v16.4s, #7
    eor w2, w2, w10
    sri v6.4s, v17.4s, #7
    eor w3, w3, w11
    sri v7.4s, v18.4s, #7
    stp w0, w1, [x20, #64]
    sri v4.4s, v19.4s, #7
    stp w2, w3, [x20, #72]
    eor v0.16b, v0.16b, v8.16b
    eor v1.16b, v1.16b, v9.16b
    eor v2.16b, v2.16b, v10.16b
    eor v3.16b, v3.16b, v11.16b
    add v29.4s, v29.4s, v30.4s
    add x25, x25, #1
    subs x24, x24, #1
    b.ne .Lneon_ch5_step
    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x20]
    add x20, x20, #80
    add x21, x21, #40
    subs x22, x22, #1
    b.ne .Lneon_ch5_grp
    add sp, sp, #16
.Lneon_ch5_done:
    ldp x25, x26, [sp, #48]
    ldp x23, x24, [sp, #32]
    ldp x21, x22, [sp, #16]
    ldp x19, x20, [sp], #64
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ldp x29, x30, [sp], #16
    ret
.section .note.GNU-stack,"",@progbits
