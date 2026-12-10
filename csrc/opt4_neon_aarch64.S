.section .rodata
.p2align 4
.Lopt4_neon_rot8:
    .byte 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12
.Lopt4_neon_iv:
    .word 0x6a09e667
    .word 0xbb67ae85
    .word 0x3c6ef372
    .word 0xa54ff53a
.text
.globl opt4_neon_prf8_4
.type opt4_neon_prf8_4, %function
.p2align 4
opt4_neon_prf8_4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lopt4_neon_rot8
    add x9, x9, :lo12:.Lopt4_neon_rot8
    ldr q20, [x9]
    cbz x4, .Lneon_prf8_done
.Lneon_prf8_loop:
    ld2 {v21.4s, v22.4s}, [x1], #32
    mov x9, x0
    ld1r {v0.4s}, [x9], #4
    ld1r {v1.4s}, [x9], #4
    ld1r {v2.4s}, [x9], #4
    ld1r {v3.4s}, [x9], #4
    ld1r {v4.4s}, [x9], #4
    ld1r {v5.4s}, [x9], #4
    ld1r {v6.4s}, [x9], #4
    ld1r {v7.4s}, [x9], #4
    adrp x9, .Lopt4_neon_iv
    add x9, x9, :lo12:.Lopt4_neon_iv
    ld1r {v8.4s}, [x9], #4
    ld1r {v9.4s}, [x9], #4
    ld1r {v10.4s}, [x9], #4
    ld1r {v11.4s}, [x9], #4
    movi v12.4s, #0
    movi v13.4s, #0
    movi v14.4s, #8
    movi v15.4s, #27
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    add v0.4s, v0.4s, v21.4s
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
    add v0.4s, v0.4s, v22.4s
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
    add v2.4s, v2.4s, v21.4s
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
    add v0.4s, v0.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
    add v3.4s, v3.4s, v22.4s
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
    add v3.4s, v3.4s, v22.4s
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
    add v0.4s, v0.4s, v21.4s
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
    add v2.4s, v2.4s, v21.4s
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
    add v2.4s, v2.4s, v22.4s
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
    add v3.4s, v3.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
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
    add v2.4s, v2.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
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
    eor v23.16b, v0.16b, v8.16b
    eor v27.16b, v4.16b, v12.16b
    eor v24.16b, v1.16b, v9.16b
    eor v28.16b, v5.16b, v13.16b
    eor v25.16b, v2.16b, v10.16b
    eor v29.16b, v6.16b, v14.16b
    eor v26.16b, v3.16b, v11.16b
    eor v30.16b, v7.16b, v15.16b
    st4 {v23.4s, v24.4s, v25.4s, v26.4s}, [x2], #64
    st4 {v27.4s, v28.4s, v29.4s, v30.4s}, [x3], #64
    subs x4, x4, #1
    b.ne .Lneon_prf8_loop
.Lneon_prf8_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl opt4_neon_c1_batch4
.type opt4_neon_c1_batch4, %function
.p2align 4
opt4_neon_c1_batch4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lopt4_neon_rot8
    add x9, x9, :lo12:.Lopt4_neon_rot8
    ldr q20, [x9]
    cbz x4, .Lneon_c1b_done
.Lneon_c1b_loop:
    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64
    ld2 {v25.4s, v26.4s}, [x2], #32
    mov x9, x0
    ld1r {v0.4s}, [x9], #4
    ld1r {v1.4s}, [x9], #4
    ld1r {v2.4s}, [x9], #4
    ld1r {v3.4s}, [x9], #4
    ld1r {v4.4s}, [x9], #4
    ld1r {v5.4s}, [x9], #4
    ld1r {v6.4s}, [x9], #4
    ld1r {v7.4s}, [x9], #4
    adrp x9, .Lopt4_neon_iv
    add x9, x9, :lo12:.Lopt4_neon_iv
    ld1r {v8.4s}, [x9], #4
    ld1r {v9.4s}, [x9], #4
    ld1r {v10.4s}, [x9], #4
    ld1r {v11.4s}, [x9], #4
    movi v12.4s, #0
    movi v13.4s, #0
    movi v14.4s, #24
    movi v15.4s, #27
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    add v0.4s, v0.4s, v21.4s
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v25.4s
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
    add v0.4s, v0.4s, v22.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v26.4s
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
    add v0.4s, v0.4s, v23.4s
    add v1.4s, v1.4s, v24.4s
    add v3.4s, v3.4s, v25.4s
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
    add v2.4s, v2.4s, v21.4s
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
    add v0.4s, v0.4s, v22.4s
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
    add v1.4s, v1.4s, v26.4s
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
    add v0.4s, v0.4s, v24.4s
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
    add v0.4s, v0.4s, v25.4s
    add v2.4s, v2.4s, v23.4s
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
    add v0.4s, v0.4s, v26.4s
    add v1.4s, v1.4s, v21.4s
    add v3.4s, v3.4s, v22.4s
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
    add v2.4s, v2.4s, v24.4s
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
    add v0.4s, v0.4s, v25.4s
    add v2.4s, v2.4s, v26.4s
    add v3.4s, v3.4s, v22.4s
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
    add v0.4s, v0.4s, v21.4s
    add v1.4s, v1.4s, v23.4s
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
    add v1.4s, v1.4s, v26.4s
    add v2.4s, v2.4s, v21.4s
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
    add v0.4s, v0.4s, v23.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v22.4s
    add v3.4s, v3.4s, v25.4s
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
    add v1.4s, v1.4s, v26.4s
    add v3.4s, v3.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
    add v2.4s, v2.4s, v23.4s
    add v3.4s, v3.4s, v25.4s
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
    add v0.4s, v0.4s, v24.4s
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
    add v1.4s, v1.4s, v26.4s
    add v2.4s, v2.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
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
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v24.4s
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
    add v2.4s, v2.4s, v25.4s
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
    eor v27.16b, v0.16b, v8.16b
    eor v28.16b, v1.16b, v9.16b
    eor v29.16b, v2.16b, v10.16b
    eor v30.16b, v3.16b, v11.16b
    st4 {v27.4s, v28.4s, v29.4s, v30.4s}, [x3], #64
    subs x4, x4, #1
    b.ne .Lneon_c1b_loop
.Lneon_c1b_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl opt4_neon_c1_chain4
.type opt4_neon_c1_chain4, %function
.p2align 4
opt4_neon_c1_chain4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lopt4_neon_rot8
    add x9, x9, :lo12:.Lopt4_neon_rot8
    ldr q20, [x9]
    cbz x3, .Lneon_c1c_done
    cbz x4, .Lneon_c1c_done
    movi v31.4s, #1
.Lneon_c1c_grp:
    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1]
    ld2 {v25.4s, v26.4s}, [x2], #32
    mov x10, x4
.Lneon_c1c_step:
    mov x9, x0
    ld1r {v0.4s}, [x9], #4
    ld1r {v1.4s}, [x9], #4
    ld1r {v2.4s}, [x9], #4
    ld1r {v3.4s}, [x9], #4
    ld1r {v4.4s}, [x9], #4
    ld1r {v5.4s}, [x9], #4
    ld1r {v6.4s}, [x9], #4
    ld1r {v7.4s}, [x9], #4
    adrp x9, .Lopt4_neon_iv
    add x9, x9, :lo12:.Lopt4_neon_iv
    ld1r {v8.4s}, [x9], #4
    ld1r {v9.4s}, [x9], #4
    ld1r {v10.4s}, [x9], #4
    ld1r {v11.4s}, [x9], #4
    movi v12.4s, #0
    movi v13.4s, #0
    movi v14.4s, #24
    movi v15.4s, #27
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    add v0.4s, v0.4s, v21.4s
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v25.4s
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
    add v0.4s, v0.4s, v22.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v26.4s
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
    add v0.4s, v0.4s, v23.4s
    add v1.4s, v1.4s, v24.4s
    add v3.4s, v3.4s, v25.4s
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
    add v2.4s, v2.4s, v21.4s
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
    add v0.4s, v0.4s, v22.4s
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
    add v1.4s, v1.4s, v26.4s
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
    add v0.4s, v0.4s, v24.4s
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
    add v0.4s, v0.4s, v25.4s
    add v2.4s, v2.4s, v23.4s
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
    add v0.4s, v0.4s, v26.4s
    add v1.4s, v1.4s, v21.4s
    add v3.4s, v3.4s, v22.4s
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
    add v2.4s, v2.4s, v24.4s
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
    add v0.4s, v0.4s, v25.4s
    add v2.4s, v2.4s, v26.4s
    add v3.4s, v3.4s, v22.4s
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
    add v0.4s, v0.4s, v21.4s
    add v1.4s, v1.4s, v23.4s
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
    add v1.4s, v1.4s, v26.4s
    add v2.4s, v2.4s, v21.4s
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
    add v0.4s, v0.4s, v23.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v22.4s
    add v3.4s, v3.4s, v25.4s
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
    add v1.4s, v1.4s, v26.4s
    add v3.4s, v3.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
    add v2.4s, v2.4s, v23.4s
    add v3.4s, v3.4s, v25.4s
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
    add v0.4s, v0.4s, v24.4s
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
    add v1.4s, v1.4s, v26.4s
    add v2.4s, v2.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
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
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v24.4s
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
    add v2.4s, v2.4s, v25.4s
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
    eor v21.16b, v0.16b, v8.16b
    eor v22.16b, v1.16b, v9.16b
    eor v23.16b, v2.16b, v10.16b
    eor v24.16b, v3.16b, v11.16b
    add v25.4s, v25.4s, v31.4s
    subs x10, x10, #1
    b.ne .Lneon_c1c_step
    st4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64
    subs x3, x3, #1
    b.ne .Lneon_c1c_grp
.Lneon_c1c_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.globl opt4_neon_c2_batch4
.type opt4_neon_c2_batch4, %function
.p2align 4
opt4_neon_c2_batch4:
    stp d8, d9, [sp, #-64]!
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    adrp x9, .Lopt4_neon_rot8
    add x9, x9, :lo12:.Lopt4_neon_rot8
    ldr q20, [x9]
    cbz x5, .Lneon_c2b_done
.Lneon_c2b_loop:
    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64
    ld4 {v25.4s, v26.4s, v27.4s, v28.4s}, [x2], #64
    ld2 {v29.4s, v30.4s}, [x3], #32
    mov x9, x0
    ld1r {v0.4s}, [x9], #4
    ld1r {v1.4s}, [x9], #4
    ld1r {v2.4s}, [x9], #4
    ld1r {v3.4s}, [x9], #4
    ld1r {v4.4s}, [x9], #4
    ld1r {v5.4s}, [x9], #4
    ld1r {v6.4s}, [x9], #4
    ld1r {v7.4s}, [x9], #4
    adrp x9, .Lopt4_neon_iv
    add x9, x9, :lo12:.Lopt4_neon_iv
    ld1r {v8.4s}, [x9], #4
    ld1r {v9.4s}, [x9], #4
    ld1r {v10.4s}, [x9], #4
    ld1r {v11.4s}, [x9], #4
    movi v12.4s, #0
    movi v13.4s, #0
    movi v14.4s, #40
    movi v15.4s, #27
    add v0.4s, v0.4s, v4.4s
    add v1.4s, v1.4s, v5.4s
    add v2.4s, v2.4s, v6.4s
    add v3.4s, v3.4s, v7.4s
    add v0.4s, v0.4s, v21.4s
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v25.4s
    add v3.4s, v3.4s, v27.4s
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
    add v0.4s, v0.4s, v22.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v26.4s
    add v3.4s, v3.4s, v28.4s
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
    add v0.4s, v0.4s, v29.4s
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
    add v0.4s, v0.4s, v30.4s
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
    add v0.4s, v0.4s, v23.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v28.4s
    add v3.4s, v3.4s, v25.4s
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
    add v0.4s, v0.4s, v27.4s
    add v2.4s, v2.4s, v21.4s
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
    add v0.4s, v0.4s, v22.4s
    add v2.4s, v2.4s, v30.4s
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
    add v1.4s, v1.4s, v26.4s
    add v3.4s, v3.4s, v29.4s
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
    add v0.4s, v0.4s, v24.4s
    add v3.4s, v3.4s, v28.4s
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
    add v0.4s, v0.4s, v25.4s
    add v2.4s, v2.4s, v23.4s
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
    add v0.4s, v0.4s, v27.4s
    add v1.4s, v1.4s, v30.4s
    add v3.4s, v3.4s, v29.4s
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
    add v0.4s, v0.4s, v26.4s
    add v1.4s, v1.4s, v21.4s
    add v3.4s, v3.4s, v22.4s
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
    add v0.4s, v0.4s, v28.4s
    add v1.4s, v1.4s, v30.4s
    add v2.4s, v2.4s, v24.4s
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
    add v0.4s, v0.4s, v25.4s
    add v2.4s, v2.4s, v26.4s
    add v3.4s, v3.4s, v22.4s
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
    add v0.4s, v0.4s, v21.4s
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v29.4s
    add v3.4s, v3.4s, v27.4s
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
    add v1.4s, v1.4s, v30.4s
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
    add v3.4s, v3.4s, v29.4s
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
    add v0.4s, v0.4s, v28.4s
    add v1.4s, v1.4s, v26.4s
    add v2.4s, v2.4s, v21.4s
    add v3.4s, v3.4s, v27.4s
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
    add v0.4s, v0.4s, v23.4s
    add v1.4s, v1.4s, v24.4s
    add v2.4s, v2.4s, v22.4s
    add v3.4s, v3.4s, v25.4s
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
    add v0.4s, v0.4s, v30.4s
    add v2.4s, v2.4s, v29.4s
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
    add v1.4s, v1.4s, v26.4s
    add v3.4s, v3.4s, v22.4s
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
    add v1.4s, v1.4s, v21.4s
    add v2.4s, v2.4s, v23.4s
    add v3.4s, v3.4s, v25.4s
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
    add v0.4s, v0.4s, v24.4s
    add v2.4s, v2.4s, v27.4s
    add v3.4s, v3.4s, v28.4s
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
    add v1.4s, v1.4s, v26.4s
    add v2.4s, v2.4s, v22.4s
    add v3.4s, v3.4s, v29.4s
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
    add v1.4s, v1.4s, v21.4s
    add v2.4s, v2.4s, v30.4s
    add v3.4s, v3.4s, v27.4s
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
    add v1.4s, v1.4s, v23.4s
    add v2.4s, v2.4s, v24.4s
    add v3.4s, v3.4s, v28.4s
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
    add v2.4s, v2.4s, v25.4s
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
    eor v21.16b, v0.16b, v8.16b
    eor v22.16b, v1.16b, v9.16b
    eor v23.16b, v2.16b, v10.16b
    eor v24.16b, v3.16b, v11.16b
    st4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x4], #64
    subs x5, x5, #1
    b.ne .Lneon_c2b_loop
.Lneon_c2b_done:
    ldp d14, d15, [sp, #48]
    ldp d12, d13, [sp, #32]
    ldp d10, d11, [sp, #16]
    ldp d8, d9, [sp], #64
    ret
.section .note.GNU-stack,"",@progbits
