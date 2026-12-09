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
.section .note.GNU-stack,"",@progbits
