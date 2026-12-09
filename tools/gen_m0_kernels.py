#!/usr/bin/env python3
"""Generate near-optimal zero-spill m = 0 BLAKE3 assembly kernels for BLINCS-0x66:
  1. csrc/m0_avx512_x86_64.S  (Linux x86-64 AVX-512F/VL: 32-lane zmm0..zmm31 + 16-lane)
  2. csrc/m0_avx2_x86_64.S    (Linux x86-64 AVX2: 8-lane ymm0..ymm15 + vpshufb mem masks)
  3. csrc/m0_sme2_aarch64.S   (macOS Apple M4/M6 SME2: 32-lane z0..z31 + 16-lane + single-smstart verify_session)
  4. csrc/m0_neon_aarch64.S   (Linux AArch64 NEON: 4-lane zero-spill lockstep rev32/tbl/sri-rename)

All kernels implement exact BLAKE3_keyed_XOF(K, "", seek = 64 * t) (block_len = 0, flags = 27).
"""
import os

IV = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A]
FLAGS_M0 = 27
COLS = [(0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15)]
DIAGS = [(0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)]


def interleave(a, b):
    if not b:
        return list(a)
    if not a:
        return list(b)
    out, j = [], 0
    for i, ins in enumerate(a):
        out.append(ins)
        target = (i + 1) * len(b) // len(a)
        while j < target:
            out.append(b[j])
            j += 1
    out += b[j:]
    return out


def aarch64_scalar_m0_insns(p_base, x_ptr, x_off, t_reg_lo, t_reg_hi, s_regs, tmp_w="w16"):
    """Emit one complete zero-spill AArch64 scalar m=0 BLAKE3 step in s_regs[0..16] (w0..w15).
    Loads x from [x_ptr, #x_off], loads p from [p_base, #0..12], runs 7 rounds, stores x^v8 back to [x_ptr, #x_off]."""
    ins = []
    # Load x[0..3] -> s[0..3], p[0..3] -> s[4..7]
    ins.append(f"    ldp {s_regs[0]}, {s_regs[1]}, [{x_ptr}, #{x_off}]")
    ins.append(f"    ldp {s_regs[2]}, {s_regs[3]}, [{x_ptr}, #{x_off + 8}]")
    ins.append(f"    ldp {s_regs[4]}, {s_regs[5]}, [{p_base}, #0]")
    ins.append(f"    ldp {s_regs[6]}, {s_regs[7]}, [{p_base}, #8]")
    for k, iv in enumerate(IV):
        ins.append(f"    movz {s_regs[8 + k]}, #0x{iv & 0xffff:04x}")
        ins.append(f"    movk {s_regs[8 + k]}, #0x{iv >> 16:04x}, lsl #16")
    ins.append(f"    mov {s_regs[12]}, {t_reg_lo}")
    ins.append(f"    mov {s_regs[13]}, {t_reg_hi}")
    ins.append(f"    mov {s_regs[14]}, #0")
    ins.append(f"    mov {s_regs[15]}, #{FLAGS_M0}")
    for _ in range(7):
        for step in (COLS, DIAGS):
            for a, b, c, d in step:
                sa, sb, sc, sd = s_regs[a], s_regs[b], s_regs[c], s_regs[d]
                ins.append(f"    add {sa}, {sa}, {sb}")
                ins.append(f"    eor {sd}, {sd}, {sa}")
                ins.append(f"    ror {sd}, {sd}, #16")
                ins.append(f"    add {sc}, {sc}, {sd}")
                ins.append(f"    eor {sb}, {sb}, {sc}")
                ins.append(f"    ror {sb}, {sb}, #12")
                ins.append(f"    add {sa}, {sa}, {sb}")
                ins.append(f"    eor {sd}, {sd}, {sa}")
                ins.append(f"    ror {sd}, {sd}, #8")
                ins.append(f"    add {sc}, {sc}, {sd}")
                ins.append(f"    eor {sb}, {sb}, {sc}")
                ins.append(f"    ror {sb}, {sb}, #7")
    for k in range(4):
        ins.append(f"    eor {s_regs[k]}, {s_regs[k]}, {s_regs[8 + k]}")
    ins.append(f"    stp {s_regs[0]}, {s_regs[1]}, [{x_ptr}, #{x_off}]")
    ins.append(f"    stp {s_regs[2]}, {s_regs[3]}, [{x_ptr}, #{x_off + 8}]")
    return ins


# ============================================================================
# 1. x86-64 AVX-512F + AVX-512VL (32-lane zero-spill zmm0..zmm31 + 16-lane)
# ============================================================================
def gen_avx512():
    out = []
    e = out.append

    e(".intel_syntax noprefix")
    e(".section .rodata")
    e(".p2align 6")
    e(".Lm0_iv:")
    for w in IV:
        e(f"    .long 0x{w:08x}")
    e(".Lm0_flags:")
    e(f"    .long {FLAGS_M0}")
    e(".Lm0_one:")
    e("    .long 1")
    e(".p2align 6")
    # Strided lane order for 16x4 transpose: [0,4,8,12, 1,5,9,13, 2,6,10,14, 3,7,11,15]
    e(".Lm0_tlo_idx:")
    idxs = [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15]
    e("    .long " + ", ".join(str(2 * k) for k in idxs))
    e(".Lm0_thi_idx:")
    e("    .long " + ", ".join(str(2 * k + 1) for k in idxs))
    e(".text")

    def trans16_in_place(r0, r1, r2, r3, t0, t1, t2, t3):
        """16x4 strided transpose (and exact inverse!): 8 vpunpck ops, zero cross-lane shuffles."""
        e(f"    vpunpckldq {t0}, {r0}, {r1}")
        e(f"    vpunpckhdq {t1}, {r0}, {r1}")
        e(f"    vpunpckldq {t2}, {r2}, {r3}")
        e(f"    vpunpckhdq {t3}, {r2}, {r3}")
        e(f"    vpunpcklqdq {r0}, {t0}, {t2}")
        e(f"    vpunpckhqdq {r1}, {t0}, {t2}")
        e(f"    vpunpcklqdq {r2}, {t1}, {t3}")
        e(f"    vpunpckhqdq {r3}, {t1}, {t3}")

    def load_trans16(ptr, off, r0, r1, r2, r3, t0, t1, t2, t3):
        e(f"    vmovdqu32 {r0}, [{ptr} + {off}]")
        e(f"    vmovdqu32 {r1}, [{ptr} + {off + 64}]")
        e(f"    vmovdqu32 {r2}, [{ptr} + {off + 128}]")
        e(f"    vmovdqu32 {r3}, [{ptr} + {off + 192}]")
        trans16_in_place(r0, r1, r2, r3, t0, t1, t2, t3)

    def store_trans16(ptr, off, r0, r1, r2, r3, t0, t1, t2, t3):
        trans16_in_place(r0, r1, r2, r3, t0, t1, t2, t3)
        e(f"    vmovdqu32 [{ptr} + {off}], {r0}")
        e(f"    vmovdqu32 [{ptr} + {off + 64}], {r1}")
        e(f"    vmovdqu32 [{ptr} + {off + 128}], {r2}")
        e(f"    vmovdqu32 [{ptr} + {off + 192}], {r3}")

    def load_t16(tptr, off, tlo, thi, tmp_a, tmp_b):
        e(f"    vmovdqu32 {tmp_a}, [{tptr} + {off}]")
        e(f"    vmovdqu32 {tmp_b}, [{tptr} + {off + 64}]")
        e(f"    vmovdqa32 {tlo}, [rip + .Lm0_tlo_idx]")
        e(f"    vmovdqa32 {thi}, [rip + .Lm0_thi_idx]")
        e(f"    vpermi2d {tlo}, {tmp_a}, {tmp_b}")
        e(f"    vpermi2d {thi}, {tmp_a}, {tmp_b}")

    def rounds16(base=0):
        """Zero-spill 16-lane lockstep 4-column 7 rounds on zmm[base..base+15]."""
        z = lambda i: f"zmm{base + i}"
        for _ in range(7):
            for step in (COLS, DIAGS):
                for a, b, c, d in step:
                    e(f"    vpaddd {z(a)}, {z(a)}, {z(b)}")
                for a, b, c, d in step:
                    e(f"    vpxord {z(d)}, {z(d)}, {z(a)}")
                for a, b, c, d in step:
                    e(f"    vprord {z(d)}, {z(d)}, 16")
                for a, b, c, d in step:
                    e(f"    vpaddd {z(c)}, {z(c)}, {z(d)}")
                for a, b, c, d in step:
                    e(f"    vpxord {z(b)}, {z(b)}, {z(c)}")
                for a, b, c, d in step:
                    e(f"    vprord {z(b)}, {z(b)}, 12")
                for a, b, c, d in step:
                    e(f"    vpaddd {z(a)}, {z(a)}, {z(b)}")
                for a, b, c, d in step:
                    e(f"    vpxord {z(d)}, {z(d)}, {z(a)}")
                for a, b, c, d in step:
                    e(f"    vprord {z(d)}, {z(d)}, 8")
                for a, b, c, d in step:
                    e(f"    vpaddd {z(c)}, {z(c)}, {z(d)}")
                for a, b, c, d in step:
                    e(f"    vpxord {z(b)}, {z(b)}, {z(c)}")
                for a, b, c, d in step:
                    e(f"    vprord {z(b)}, {z(b)}, 7")

    def rounds32():
        """Zero-spill 32-lane lockstep 8-way 7 rounds on zmm0..zmm15 (A) + zmm16..zmm31 (B)."""
        za = lambda i: f"zmm{i}"
        zb = lambda i: f"zmm{16 + i}"
        for _ in range(7):
            for step in (COLS, DIAGS):
                for a, b, c, d in step:
                    e(f"    vpaddd {za(a)}, {za(a)}, {za(b)}")
                    e(f"    vpaddd {zb(a)}, {zb(a)}, {zb(b)}")
                for a, b, c, d in step:
                    e(f"    vpxord {za(d)}, {za(d)}, {za(a)}")
                    e(f"    vpxord {zb(d)}, {zb(d)}, {zb(a)}")
                for a, b, c, d in step:
                    e(f"    vprord {za(d)}, {za(d)}, 16")
                    e(f"    vprord {zb(d)}, {zb(d)}, 16")
                for a, b, c, d in step:
                    e(f"    vpaddd {za(c)}, {za(c)}, {za(d)}")
                    e(f"    vpaddd {zb(c)}, {zb(c)}, {zb(d)}")
                for a, b, c, d in step:
                    e(f"    vpxord {za(b)}, {za(b)}, {za(c)}")
                    e(f"    vpxord {zb(b)}, {zb(b)}, {zb(c)}")
                for a, b, c, d in step:
                    e(f"    vprord {za(b)}, {za(b)}, 12")
                    e(f"    vprord {zb(b)}, {zb(b)}, 12")
                for a, b, c, d in step:
                    e(f"    vpaddd {za(a)}, {za(a)}, {za(b)}")
                    e(f"    vpaddd {zb(a)}, {zb(a)}, {zb(b)}")
                for a, b, c, d in step:
                    e(f"    vpxord {za(d)}, {za(d)}, {za(a)}")
                    e(f"    vpxord {zb(d)}, {zb(d)}, {zb(a)}")
                for a, b, c, d in step:
                    e(f"    vprord {za(d)}, {za(d)}, 8")
                    e(f"    vprord {zb(d)}, {zb(d)}, 8")
                for a, b, c, d in step:
                    e(f"    vpaddd {za(c)}, {za(c)}, {za(d)}")
                    e(f"    vpaddd {zb(c)}, {zb(c)}, {zb(d)}")
                for a, b, c, d in step:
                    e(f"    vpxord {za(b)}, {za(b)}, {za(c)}")
                    e(f"    vpxord {zb(b)}, {zb(b)}, {zb(c)}")
                for a, b, c, d in step:
                    e(f"    vprord {za(b)}, {za(b)}, 7")
                    e(f"    vprord {zb(b)}, {zb(b)}, 7")

    def prologue(name, frame=256):
        e(f".globl {name}")
        e(f".type {name}, @function")
        e(".p2align 5")
        e(f"{name}:")
        e("    push rbp")
        e("    mov rbp, rsp")
        e("    and rsp, -64")
        if frame:
            e(f"    sub rsp, {frame}")

    def epilogue():
        e("    vzeroupper")
        e("    mov rsp, rbp")
        e("    pop rbp")
        e("    ret")

    # --- 1. m0_avx512_p16_chain32(rdi=p16, rsi=xs, rdx=ts, rcx=groups32, r8=steps) ---
    # Stack: [rsp+0]=t0l, [rsp+64]=t0h, [rsp+128]=t1l, [rsp+192]=t1h
    prologue("m0_avx512_p16_chain32", 256)
    e("    test rcx, rcx")
    e("    jz .Lavx512_ch32_done")
    e("    test r8, r8")
    e("    jz .Lavx512_ch32_done")
    e(".Lavx512_ch32_grp:")
    load_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    load_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    load_t16("rdx", 0, "zmm12", "zmm13", "zmm8", "zmm9")
    load_t16("rdx", 128, "zmm28", "zmm29", "zmm8", "zmm9")
    e("    vmovdqa32 [rsp + 0], zmm12")
    e("    vmovdqa32 [rsp + 64], zmm13")
    e("    vmovdqa32 [rsp + 128], zmm28")
    e("    vmovdqa32 [rsp + 192], zmm29")
    e("    mov r9, r8")
    e(".Lavx512_ch32_step:")
    for k in range(4):
        e(f"    vpbroadcastd zmm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vmovdqa32 zmm{20 + k}, zmm{4 + k}")
    for k in range(4):
        e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
        e(f"    vmovdqa32 zmm{24 + k}, zmm{8 + k}")
    e("    vmovdqa32 zmm12, [rsp + 0]")
    e("    vmovdqa32 zmm13, [rsp + 64]")
    e("    vmovdqa32 zmm28, [rsp + 128]")
    e("    vmovdqa32 zmm29, [rsp + 192]")
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vpxord zmm30, zmm30, zmm30")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_flags]")
    e("    vmovdqa32 zmm31, zmm15")
    rounds32()
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
        e(f"    vpxord zmm{16 + k}, zmm{16 + k}, zmm{24 + k}")
    e("    dec r9")
    e("    jz .Lavx512_ch32_store")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_one]")
    e("    vpaddd zmm12, zmm15, [rsp + 0]")
    e("    vpaddd zmm28, zmm15, [rsp + 128]")
    e("    vmovdqa32 [rsp + 0], zmm12")
    e("    vmovdqa32 [rsp + 128], zmm28")
    e("    jmp .Lavx512_ch32_step")
    e(".Lavx512_ch32_store:")
    store_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    store_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    e("    add rsi, 512")
    e("    add rdx, 256")
    e("    dec rcx")
    e("    jnz .Lavx512_ch32_grp")
    e(".Lavx512_ch32_done:")
    epilogue()

    # --- 2. m0_avx512_p16_chain16(rdi=p16, rsi=xs, rdx=ts, rcx=groups16, r8=steps) ---
    # Zero memory accesses inside the step loop! Constants live in zmm16..zmm28!
    prologue("m0_avx512_p16_chain16", 0)
    e("    test rcx, rcx")
    e("    jz .Lavx512_ch16_done")
    e("    test r8, r8")
    e("    jz .Lavx512_ch16_done")
    for k in range(4):
        e(f"    vpbroadcastd zmm{16 + k}, dword ptr [rdi + {4 * k}]")
    for k in range(4):
        e(f"    vpbroadcastd zmm{20 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
    e("    vpxord zmm24, zmm24, zmm24")
    e("    vpbroadcastd zmm25, dword ptr [rip + .Lm0_flags]")
    e("    vpbroadcastd zmm26, dword ptr [rip + .Lm0_one]")
    e(".Lavx512_ch16_grp:")
    load_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    load_t16("rdx", 0, "zmm27", "zmm28", "zmm8", "zmm9")
    e("    mov r9, r8")
    e(".Lavx512_ch16_step:")
    for k in range(4):
        e(f"    vmovdqa32 zmm{4 + k}, zmm{16 + k}")
        e(f"    vmovdqa32 zmm{8 + k}, zmm{20 + k}")
    e("    vmovdqa32 zmm12, zmm27")
    e("    vmovdqa32 zmm13, zmm28")
    e("    vmovdqa32 zmm14, zmm24")
    e("    vmovdqa32 zmm15, zmm25")
    rounds16(0)
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
    e("    vpaddd zmm27, zmm27, zmm26")
    e("    dec r9")
    e("    jnz .Lavx512_ch16_step")
    store_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    e("    add rsi, 256")
    e("    add rdx, 128")
    e("    dec rcx")
    e("    jnz .Lavx512_ch16_grp")
    e(".Lavx512_ch16_done:")
    epilogue()

    # --- 3. m0_avx512_p16_batch32(rdi=p16, rsi=xs, rdx=ts, rcx=out, r8=groups32) ---
    prologue("m0_avx512_p16_batch32", 0)
    e("    test r8, r8")
    e("    jz .Lavx512_b32_done")
    e(".Lavx512_b32_grp:")
    load_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    load_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    load_t16("rdx", 0, "zmm12", "zmm13", "zmm8", "zmm9")
    load_t16("rdx", 128, "zmm28", "zmm29", "zmm8", "zmm9")
    for k in range(4):
        e(f"    vpbroadcastd zmm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vmovdqa32 zmm{20 + k}, zmm{4 + k}")
    for k in range(4):
        e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
        e(f"    vmovdqa32 zmm{24 + k}, zmm{8 + k}")
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vpxord zmm30, zmm30, zmm30")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_flags]")
    e("    vmovdqa32 zmm31, zmm15")
    rounds32()
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
        e(f"    vpxord zmm{16 + k}, zmm{16 + k}, zmm{24 + k}")
    store_trans16("rcx", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    store_trans16("rcx", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    e("    add rsi, 512")
    e("    add rdx, 256")
    e("    add rcx, 512")
    e("    dec r8")
    e("    jnz .Lavx512_b32_grp")
    e(".Lavx512_b32_done:")
    epilogue()

    # --- 4. m0_avx512_merge_batch32(rdi=p16, rsi=ls, rdx=rs, rcx=t0s, r8=out, r9=groups32) ---
    # Stack: [rsp+0]=t0l, [rsp+64]=t0h, [rsp+128]=t1l, [rsp+192]=t1h
    prologue("m0_avx512_merge_batch32", 256)
    e("    test r9, r9")
    e("    jz .Lavx512_m32_done")
    e(".Lavx512_m32_grp:")
    load_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    load_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    load_t16("rcx", 0, "zmm12", "zmm13", "zmm8", "zmm9")
    load_t16("rcx", 128, "zmm28", "zmm29", "zmm8", "zmm9")
    e("    vmovdqa32 [rsp + 0], zmm12")
    e("    vmovdqa32 [rsp + 64], zmm13")
    e("    vmovdqa32 [rsp + 128], zmm28")
    e("    vmovdqa32 [rsp + 192], zmm29")
    for k in range(4):
        e(f"    vpbroadcastd zmm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vmovdqa32 zmm{20 + k}, zmm{4 + k}")
    for k in range(4):
        e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
        e(f"    vmovdqa32 zmm{24 + k}, zmm{8 + k}")
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vpxord zmm30, zmm30, zmm30")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_flags]")
    e("    vmovdqa32 zmm31, zmm15")
    rounds32()
    # u_A -> zmm4..7, u_B -> zmm20..23 (in registers!)
    for k in range(4):
        e(f"    vpxord zmm{4 + k}, zmm{k}, zmm{8 + k}")
        e(f"    vpxord zmm{20 + k}, zmm{16 + k}, zmm{24 + k}")
    # Load R_A -> zmm0..3 (scratch zmm8..11), R_B -> zmm16..19 (scratch zmm24..27)
    load_trans16("rdx", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm8", "zmm9", "zmm10", "zmm11")
    load_trans16("rdx", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm24", "zmm25", "zmm26", "zmm27")
    for k in range(4):
        e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
        e(f"    vmovdqa32 zmm{24 + k}, zmm{8 + k}")
    e("    vpbroadcastd zmm14, dword ptr [rip + .Lm0_one]")
    e("    vpord zmm12, zmm14, [rsp + 0]")
    e("    vpord zmm28, zmm14, [rsp + 128]")
    e("    vmovdqa32 zmm13, [rsp + 64]")
    e("    vmovdqa32 zmm29, [rsp + 192]")
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vpxord zmm30, zmm30, zmm30")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_flags]")
    e("    vmovdqa32 zmm31, zmm15")
    rounds32()
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
        e(f"    vpxord zmm{16 + k}, zmm{16 + k}, zmm{24 + k}")
    store_trans16("r8", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    store_trans16("r8", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    e("    add rsi, 512")
    e("    add rdx, 512")
    e("    add rcx, 256")
    e("    add r8, 512")
    e("    dec r9")
    e("    jnz .Lavx512_m32_grp")
    e(".Lavx512_m32_done:")
    epilogue()

    # --- 5. m0_avx512_merge_batch16(rdi=p16, rsi=ls, rdx=rs, rcx=t0s, r8=out, r9=groups16) ---
    prologue("m0_avx512_merge_batch16", 0)
    e("    test r9, r9")
    e("    jz .Lavx512_m16_done")
    for k in range(4):
        e(f"    vpbroadcastd zmm{16 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vpbroadcastd zmm{20 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
    e("    vpxord zmm24, zmm24, zmm24")
    e("    vpbroadcastd zmm25, dword ptr [rip + .Lm0_flags]")
    e("    vpbroadcastd zmm26, dword ptr [rip + .Lm0_one]")
    e(".Lavx512_m16_grp:")
    load_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    load_t16("rcx", 0, "zmm27", "zmm28", "zmm8", "zmm9")
    for k in range(4):
        e(f"    vmovdqa32 zmm{4 + k}, zmm{16 + k}")
        e(f"    vmovdqa32 zmm{8 + k}, zmm{20 + k}")
    e("    vmovdqa32 zmm12, zmm27")
    e("    vmovdqa32 zmm13, zmm28")
    e("    vmovdqa32 zmm14, zmm24")
    e("    vmovdqa32 zmm15, zmm25")
    rounds16(0)
    for k in range(4):
        e(f"    vpxord zmm{4 + k}, zmm{k}, zmm{8 + k}")
    load_trans16("rdx", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm8", "zmm9", "zmm10", "zmm11")
    for k in range(4):
        e(f"    vmovdqa32 zmm{8 + k}, zmm{20 + k}")
    e("    vpord zmm12, zmm27, zmm26")
    e("    vmovdqa32 zmm13, zmm28")
    e("    vmovdqa32 zmm14, zmm24")
    e("    vmovdqa32 zmm15, zmm25")
    rounds16(0)
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
    store_trans16("r8", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    e("    add rsi, 256")
    e("    add rdx, 256")
    e("    add rcx, 128")
    e("    add r8, 256")
    e("    dec r9")
    e("    jnz .Lavx512_m16_grp")
    e(".Lavx512_m16_done:")
    epilogue()

    # --- 6. m0_avx512_prf32_batch32(rdi=key32, rsi=ts, rdx=out_lo, rcx=out_hi, r8=groups32) ---
    prologue("m0_avx512_prf32_batch32", 0)
    e("    test r8, r8")
    e("    jz .Lavx512_p32_done")
    e(".Lavx512_p32_grp:")
    load_t16("rsi", 0, "zmm12", "zmm13", "zmm8", "zmm9")
    load_t16("rsi", 128, "zmm28", "zmm29", "zmm8", "zmm9")
    for k in range(8):
        e(f"    vpbroadcastd zmm{k}, dword ptr [rdi + {4 * k}]")
        e(f"    vmovdqa32 zmm{16 + k}, zmm{k}")
    for k in range(4):
        e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
        e(f"    vmovdqa32 zmm{24 + k}, zmm{8 + k}")
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vpxord zmm30, zmm30, zmm30")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_flags]")
    e("    vmovdqa32 zmm31, zmm15")
    rounds32()
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
        e(f"    vpxord zmm{4 + k}, zmm{4 + k}, zmm{12 + k}")
        e(f"    vpxord zmm{16 + k}, zmm{16 + k}, zmm{24 + k}")
        e(f"    vpxord zmm{20 + k}, zmm{20 + k}, zmm{28 + k}")
    store_trans16("rdx", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm8", "zmm9", "zmm10", "zmm11")
    store_trans16("rcx", 0, "zmm4", "zmm5", "zmm6", "zmm7", "zmm8", "zmm9", "zmm10", "zmm11")
    store_trans16("rdx", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm24", "zmm25", "zmm26", "zmm27")
    store_trans16("rcx", 256, "zmm20", "zmm21", "zmm22", "zmm23", "zmm24", "zmm25", "zmm26", "zmm27")
    e("    add rsi, 256")
    e("    add rdx, 512")
    e("    add rcx, 512")
    e("    dec r8")
    e("    jnz .Lavx512_p32_grp")
    e(".Lavx512_p32_done:")
    epilogue()

    # --- 7. m0_avx512_p16_varlen32(rdi=p16, rsi=xs, rdx=ts, rcx=steps_u32, r8=groups32) ---
    # Each group of 32 lanes has per-lane step counts in steps_u32[0..32] (u32 each, 0..=15).
    # Stack (960B, 64B-aligned):
    #   [rsp+0..255]:   t0l, t0h, t1l, t1h
    #   [rsp+256..383]: remA (64B), remB (64B)
    #   [rsp+384..895]: saved old xA0..3 (256B), xB0..3 (256B)
    prologue("m0_avx512_p16_varlen32", 960)
    e("    test r8, r8")
    e("    jz .Lavx512_vl32_done")
    e(".Lavx512_vl32_grp:")
    e("    vmovdqa32 zmm10, [rip + .Lm0_tlo_idx]")
    e("    vpsrld zmm10, zmm10, 1")
    e("    vmovdqu32 zmm11, [rcx + 0]")
    e("    vpermd zmm12, zmm10, zmm11")
    e("    vmovdqu32 zmm11, [rcx + 64]")
    e("    vpermd zmm13, zmm10, zmm11")
    e("    vmovdqa32 [rsp + 256], zmm12")
    e("    vmovdqa32 [rsp + 320], zmm13")
    e("    vpmaxud zmm14, zmm12, zmm13")
    e("    vextracti32x8 ymm15, zmm14, 1")
    e("    vpmaxud ymm14, ymm14, ymm15")
    e("    vextracti128 xmm15, ymm14, 1")
    e("    vpmaxud xmm14, xmm14, xmm15")
    e("    vpshufd xmm15, xmm14, 0x4E")
    e("    vpmaxud xmm14, xmm14, xmm15")
    e("    vpshufd xmm15, xmm14, 0xB1")
    e("    vpmaxud xmm14, xmm14, xmm15")
    e("    vmovd eax, xmm14")
    e("    test eax, eax")
    e("    jz .Lavx512_vl32_next")
    load_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    load_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    load_t16("rdx", 0, "zmm12", "zmm13", "zmm8", "zmm9")
    load_t16("rdx", 128, "zmm28", "zmm29", "zmm8", "zmm9")
    e("    vmovdqa32 [rsp + 0], zmm12")
    e("    vmovdqa32 [rsp + 64], zmm13")
    e("    vmovdqa32 [rsp + 128], zmm28")
    e("    vmovdqa32 [rsp + 192], zmm29")
    e(".Lavx512_vl32_step:")
    for k in range(4):
        e(f"    vmovdqa32 [rsp + {384 + 64 * k}], zmm{k}")
        e(f"    vmovdqa32 [rsp + {640 + 64 * k}], zmm{16 + k}")
    for k in range(4):
        e(f"    vpbroadcastd zmm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vmovdqa32 zmm{20 + k}, zmm{4 + k}")
    for k in range(4):
        e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lm0_iv + {4 * k}]")
        e(f"    vmovdqa32 zmm{24 + k}, zmm{8 + k}")
    e("    vmovdqa32 zmm12, [rsp + 0]")
    e("    vmovdqa32 zmm13, [rsp + 64]")
    e("    vmovdqa32 zmm28, [rsp + 128]")
    e("    vmovdqa32 zmm29, [rsp + 192]")
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vpxord zmm30, zmm30, zmm30")
    e("    vpbroadcastd zmm15, dword ptr [rip + .Lm0_flags]")
    e("    vmovdqa32 zmm31, zmm15")
    rounds32()
    e("    vpxord zmm14, zmm14, zmm14")
    e("    vmovdqa32 zmm15, [rsp + 256]")
    e("    vpcmpgtd k1, zmm15, zmm14")
    e("    vmovdqa32 zmm31, [rsp + 320]")
    e("    vpcmpgtd k2, zmm31, zmm14")
    for k in range(4):
        e(f"    vpxord zmm{4 + k}, zmm{k}, zmm{8 + k}")
        e(f"    vmovdqa32 zmm{k}, [rsp + {384 + 64 * k}]")
        e(f"    vmovdqa32 zmm{k}{{k1}}, zmm{4 + k}")
        e(f"    vpxord zmm{20 + k}, zmm{16 + k}, zmm{24 + k}")
        e(f"    vmovdqa32 zmm{16 + k}, [rsp + {640 + 64 * k}]")
        e(f"    vmovdqa32 zmm{16 + k}{{k2}}, zmm{20 + k}")
    e("    dec eax")
    e("    jz .Lavx512_vl32_store")
    e("    vpbroadcastd zmm14, dword ptr [rip + .Lm0_one]")
    e("    vpsubd zmm15{k1}, zmm15, zmm14")
    e("    vpsubd zmm31{k2}, zmm31, zmm14")
    e("    vmovdqa32 [rsp + 256], zmm15")
    e("    vmovdqa32 [rsp + 320], zmm31")
    e("    vpaddd zmm12, zmm14, [rsp + 0]")
    e("    vpaddd zmm28, zmm14, [rsp + 128]")
    e("    vmovdqa32 [rsp + 0], zmm12")
    e("    vmovdqa32 [rsp + 128], zmm28")
    e("    jmp .Lavx512_vl32_step")
    e(".Lavx512_vl32_store:")
    store_trans16("rsi", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm4", "zmm5", "zmm6", "zmm7")
    store_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm20", "zmm21", "zmm22", "zmm23")
    e(".Lavx512_vl32_next:")
    e("    add rsi, 512")
    e("    add rdx, 256")
    e("    add rcx, 128")
    e("    dec r8")
    e("    jnz .Lavx512_vl32_grp")
    e(".Lavx512_vl32_done:")
    epilogue()

    e('.section .note.GNU-stack,"",@progbits')
    return "\n".join(out) + "\n"


# ============================================================================
# 2. x86-64 AVX2 (8-lane ymm0..ymm15 + 1-op memory-operand vpshufb ror16/ror8!)
# ============================================================================
def gen_avx2():
    out = []
    e = out.append

    e(".intel_syntax noprefix")
    e(".section .rodata")
    e(".p2align 5")
    e(".Lm0_avx2_iv:")
    for w in IV:
        e(f"    .long 0x{w:08x}")
    e(".Lm0_avx2_flags:")
    e(f"    .long {FLAGS_M0}")
    e(".Lm0_avx2_one:")
    e("    .long 1")
    e(".p2align 5")
    e(".Lm0_avx2_rot16:")
    rot16 = [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13]
    e("    .byte " + ", ".join(str(b) for b in rot16 * 2))
    e(".Lm0_avx2_rot8:")
    rot8 = [1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12]
    e("    .byte " + ", ".join(str(b) for b in rot8 * 2))
    e(".text")

    def trans8_in_place(r0, r1, r2, r3, t0, t1, t2, t3):
        """8x4 strided transpose (lane order [0,2,4,6, 1,3,5,7]) & exact inverse!"""
        e(f"    vpunpckldq {t0}, {r0}, {r1}")
        e(f"    vpunpckhdq {t1}, {r0}, {r1}")
        e(f"    vpunpckldq {t2}, {r2}, {r3}")
        e(f"    vpunpckhdq {t3}, {r2}, {r3}")
        e(f"    vpunpcklqdq {r0}, {t0}, {t2}")
        e(f"    vpunpckhqdq {r1}, {t0}, {t2}")
        e(f"    vpunpcklqdq {r2}, {t1}, {t3}")
        e(f"    vpunpckhqdq {r3}, {t1}, {t3}")

    def load_trans8(ptr, off, r0, r1, r2, r3, t0, t1, t2, t3):
        e(f"    vmovdqu {r0}, [{ptr} + {off}]")
        e(f"    vmovdqu {r1}, [{ptr} + {off + 32}]")
        e(f"    vmovdqu {r2}, [{ptr} + {off + 64}]")
        e(f"    vmovdqu {r3}, [{ptr} + {off + 96}]")
        trans8_in_place(r0, r1, r2, r3, t0, t1, t2, t3)

    def store_trans8(ptr, off, r0, r1, r2, r3, t0, t1, t2, t3):
        trans8_in_place(r0, r1, r2, r3, t0, t1, t2, t3)
        e(f"    vmovdqu [{ptr} + {off}], {r0}")
        e(f"    vmovdqu [{ptr} + {off + 32}], {r1}")
        e(f"    vmovdqu [{ptr} + {off + 64}], {r2}")
        e(f"    vmovdqu [{ptr} + {off + 96}], {r3}")

    def load_t8(tptr, tlo, thi, a, b, c, d, ef0, ef1):
        """Load 8 u64 tweaks into strided lane order [0,2,4,6, 1,3,5,7]."""
        e(f"    vmovdqu {a}, [{tptr}]")
        e(f"    vmovdqu {b}, [{tptr} + 32]")
        e(f"    vperm2i128 {c}, {a}, {b}, 0x20")
        e(f"    vperm2i128 {d}, {a}, {b}, 0x31")
        e(f"    vpunpckldq {ef0}, {c}, {d}")
        e(f"    vpunpckhdq {ef1}, {c}, {d}")
        e(f"    vperm2i128 {a}, {ef0}, {ef1}, 0x20")
        e(f"    vperm2i128 {b}, {ef0}, {ef1}, 0x31")
        e(f"    vpunpcklqdq {tlo}, {a}, {b}")
        e(f"    vpunpckhqdq {thi}, {a}, {b}")

    def rounds8(spill_off):
        """8-lane AVX2 7 rounds on ymm0..ymm15.
        Uses 1-instruction memory-operand vpshufb for ror16 & ror8 (0 scratch regs!),
        and spills only 1 ymm to [rsp + spill_off] per ror12/ror7 wave (minimal 4 spills/round!)."""
        y = lambda i: f"ymm{i}"
        for _ in range(7):
            for step in (COLS, DIAGS):
                # a += b; d = ror16(d ^ a); c += d; b ^= c  (ZERO spills!)
                for a, b, c, d in step:
                    e(f"    vpaddd {y(a)}, {y(a)}, {y(b)}")
                for a, b, c, d in step:
                    e(f"    vpxor {y(d)}, {y(d)}, {y(a)}")
                for a, b, c, d in step:
                    e(f"    vpshufb {y(d)}, {y(d)}, [rip + .Lm0_avx2_rot16]")
                for a, b, c, d in step:
                    e(f"    vpaddd {y(c)}, {y(c)}, {y(d)}")
                for a, b, c, d in step:
                    e(f"    vpxor {y(b)}, {y(b)}, {y(c)}")
                # ror12 on all 4 b's using ymm15 (not in b set {4,5,6,7}!) spilled once!
                e(f"    vmovdqa [rsp + {spill_off}], ymm15")
                for a, b, c, d in step:
                    e(f"    vpsrld ymm15, {y(b)}, 12")
                    e(f"    vpslld {y(b)}, {y(b)}, 20")
                    e(f"    vpor {y(b)}, {y(b)}, ymm15")
                e(f"    vmovdqa ymm15, [rsp + {spill_off}]")
                # a += b; d = ror8(d ^ a); c += d; b ^= c  (ZERO spills!)
                for a, b, c, d in step:
                    e(f"    vpaddd {y(a)}, {y(a)}, {y(b)}")
                for a, b, c, d in step:
                    e(f"    vpxor {y(d)}, {y(d)}, {y(a)}")
                for a, b, c, d in step:
                    e(f"    vpshufb {y(d)}, {y(d)}, [rip + .Lm0_avx2_rot8]")
                for a, b, c, d in step:
                    e(f"    vpaddd {y(c)}, {y(c)}, {y(d)}")
                for a, b, c, d in step:
                    e(f"    vpxor {y(b)}, {y(b)}, {y(c)}")
                # ror7 on all 4 b's using ymm15 spilled once!
                e(f"    vmovdqa [rsp + {spill_off}], ymm15")
                for a, b, c, d in step:
                    e(f"    vpsrld ymm15, {y(b)}, 7")
                    e(f"    vpslld {y(b)}, {y(b)}, 25")
                    e(f"    vpor {y(b)}, {y(b)}, ymm15")
                e(f"    vmovdqa ymm15, [rsp + {spill_off}]")

    def prologue(name, frame=128):
        e(f".globl {name}")
        e(f".type {name}, @function")
        e(".p2align 5")
        e(f"{name}:")
        e("    push rbp")
        e("    mov rbp, rsp")
        e("    and rsp, -32")
        e(f"    sub rsp, {frame}")

    def epilogue():
        e("    vzeroupper")
        e("    mov rsp, rbp")
        e("    pop rbp")
        e("    ret")

    # Stack layout: [rsp+0]=spill(32B), [rsp+32]=tlo(32B), [rsp+64]=thi(32B)
    # 1. m0_avx2_p16_chain8(rdi=p16, rsi=xs, rdx=ts, rcx=groups8, r8=steps)
    prologue("m0_avx2_p16_chain8", 128)
    e("    test rcx, rcx")
    e("    jz .Lavx2_ch8_done")
    e("    test r8, r8")
    e("    jz .Lavx2_ch8_done")
    e(".Lavx2_ch8_grp:")
    load_trans8("rsi", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    load_t8("rdx", "ymm12", "ymm13", "ymm4", "ymm5", "ymm6", "ymm7", "ymm8", "ymm9")
    e("    vmovdqa [rsp + 32], ymm12")
    e("    vmovdqa [rsp + 64], ymm13")
    e("    mov r9, r8")
    e(".Lavx2_ch8_step:")
    for k in range(4):
        e(f"    vpbroadcastd ymm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vpbroadcastd ymm{8 + k}, dword ptr [rip + .Lm0_avx2_iv + {4 * k}]")
    e("    vmovdqa ymm12, [rsp + 32]")
    e("    vmovdqa ymm13, [rsp + 64]")
    e("    vpxor ymm14, ymm14, ymm14")
    e("    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]")
    rounds8(0)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
    e("    dec r9")
    e("    jz .Lavx2_ch8_store")
    e("    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_one]")
    e("    vpaddd ymm12, ymm15, [rsp + 32]")
    e("    vmovdqa [rsp + 32], ymm12")
    e("    jmp .Lavx2_ch8_step")
    e(".Lavx2_ch8_store:")
    store_trans8("rsi", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    add rsi, 128")
    e("    add rdx, 64")
    e("    dec rcx")
    e("    jnz .Lavx2_ch8_grp")
    e(".Lavx2_ch8_done:")
    epilogue()

    # 2. m0_avx2_p16_batch8(rdi=p16, rsi=xs, rdx=ts, rcx=out, r8=groups8)
    prologue("m0_avx2_p16_batch8", 64)
    e("    test r8, r8")
    e("    jz .Lavx2_b8_done")
    e(".Lavx2_b8_grp:")
    load_trans8("rsi", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    load_t8("rdx", "ymm12", "ymm13", "ymm4", "ymm5", "ymm6", "ymm7", "ymm8", "ymm9")
    for k in range(4):
        e(f"    vpbroadcastd ymm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vpbroadcastd ymm{8 + k}, dword ptr [rip + .Lm0_avx2_iv + {4 * k}]")
    e("    vpxor ymm14, ymm14, ymm14")
    e("    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]")
    rounds8(0)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
    store_trans8("rcx", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    add rsi, 128")
    e("    add rdx, 64")
    e("    add rcx, 128")
    e("    dec r8")
    e("    jnz .Lavx2_b8_grp")
    e(".Lavx2_b8_done:")
    epilogue()

    # 3. m0_avx2_merge_batch8(rdi=p16, rsi=ls, rdx=rs, rcx=t0s, r8=out, r9=groups8)
    prologue("m0_avx2_merge_batch8", 128)
    e("    test r9, r9")
    e("    jz .Lavx2_m8_done")
    e(".Lavx2_m8_grp:")
    load_trans8("rsi", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    load_t8("rcx", "ymm12", "ymm13", "ymm4", "ymm5", "ymm6", "ymm7", "ymm8", "ymm9")
    e("    vmovdqa [rsp + 32], ymm12")
    e("    vmovdqa [rsp + 64], ymm13")
    for k in range(4):
        e(f"    vpbroadcastd ymm{4 + k}, dword ptr [rdi + {4 * k}]")
        e(f"    vpbroadcastd ymm{8 + k}, dword ptr [rip + .Lm0_avx2_iv + {4 * k}]")
    e("    vpxor ymm14, ymm14, ymm14")
    e("    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]")
    rounds8(0)
    for k in range(4):
        e(f"    vpxor ymm{4 + k}, ymm{k}, ymm{8 + k}")
    load_trans8("rdx", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm8", "ymm9", "ymm10", "ymm11")
    for k in range(4):
        e(f"    vpbroadcastd ymm{8 + k}, dword ptr [rip + .Lm0_avx2_iv + {4 * k}]")
    e("    vpbroadcastd ymm14, dword ptr [rip + .Lm0_avx2_one]")
    e("    vpor ymm12, ymm14, [rsp + 32]")
    e("    vmovdqa ymm13, [rsp + 64]")
    e("    vpxor ymm14, ymm14, ymm14")
    e("    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]")
    rounds8(0)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
    store_trans8("r8", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    add rsi, 128")
    e("    add rdx, 128")
    e("    add rcx, 64")
    e("    add r8, 128")
    e("    dec r9")
    e("    jnz .Lavx2_m8_grp")
    e(".Lavx2_m8_done:")
    epilogue()

    # 4. m0_avx2_prf32_batch8(rdi=key32, rsi=ts, rdx=out_lo, rcx=out_hi, r8=groups8)
    prologue("m0_avx2_prf32_batch8", 64)
    e("    test r8, r8")
    e("    jz .Lavx2_p8_done")
    e(".Lavx2_p8_grp:")
    load_t8("rsi", "ymm12", "ymm13", "ymm4", "ymm5", "ymm6", "ymm7", "ymm8", "ymm9")
    for k in range(8):
        e(f"    vpbroadcastd ymm{k}, dword ptr [rdi + {4 * k}]")
    for k in range(4):
        e(f"    vpbroadcastd ymm{8 + k}, dword ptr [rip + .Lm0_avx2_iv + {4 * k}]")
    e("    vpxor ymm14, ymm14, ymm14")
    e("    vpbroadcastd ymm15, dword ptr [rip + .Lm0_avx2_flags]")
    rounds8(0)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
        e(f"    vpxor ymm{4 + k}, ymm{4 + k}, ymm{12 + k}")
    store_trans8("rdx", 0, "ymm0", "ymm1", "ymm2", "ymm3", "ymm8", "ymm9", "ymm10", "ymm11")
    store_trans8("rcx", 0, "ymm4", "ymm5", "ymm6", "ymm7", "ymm8", "ymm9", "ymm10", "ymm11")
    e("    add rsi, 64")
    e("    add rdx, 128")
    e("    add rcx, 128")
    e("    dec r8")
    e("    jnz .Lavx2_p8_grp")
    e(".Lavx2_p8_done:")
    epilogue()

    e('.section .note.GNU-stack,"",@progbits')
    return "\n".join(out) + "\n"


# ============================================================================
# 3. Apple M4/M6 SME2 streaming-SVE (32-lane z0..z31 + 16-lane + single-smstart verify_session)
# ============================================================================
def gen_sme2():
    out = []
    e = out.append

    e("// Apple M4/M6 SME2 streaming-SVE m=0 BLAKE3 kernels (zero ZA, zero spills)")
    e("// Generated by tools/gen_m0_kernels.py — exact BLAKE3_keyed_XOF(K, \"\", seek=64*t)")
    e(".text")
    e(".p2align 4")

    def load_trans16(ptr, off, d0, d1, d2, d3, t0, t1, t2, t3):
        """Load 16 x 16B from [ptr + off*64] and transpose to word-striped d0..d3."""
        e(f"    ldr z{d0}, [{ptr}, #{off + 0}, mul vl]")
        e(f"    ldr z{d1}, [{ptr}, #{off + 1}, mul vl]")
        e(f"    ldr z{d2}, [{ptr}, #{off + 2}, mul vl]")
        e(f"    ldr z{d3}, [{ptr}, #{off + 3}, mul vl]")
        e(f"    uzp1 z{t0}.s, z{d0}.s, z{d1}.s")
        e(f"    uzp2 z{t1}.s, z{d0}.s, z{d1}.s")
        e(f"    uzp1 z{t2}.s, z{d2}.s, z{d3}.s")
        e(f"    uzp2 z{t3}.s, z{d2}.s, z{d3}.s")
        e(f"    uzp1 z{d0}.s, z{t0}.s, z{t2}.s")
        e(f"    uzp2 z{d2}.s, z{t0}.s, z{t2}.s")
        e(f"    uzp1 z{d1}.s, z{t1}.s, z{t3}.s")
        e(f"    uzp2 z{d3}.s, z{t1}.s, z{t3}.s")

    def store_trans16(ptr, off, s0, s1, s2, s3, t0, t1, t2, t3):
        """Transpose word-striped s0..s3 back to AoS 16 x 16B and store at [ptr + off*64]."""
        e(f"    zip1 z{t0}.s, z{s0}.s, z{s1}.s")
        e(f"    zip2 z{t1}.s, z{s0}.s, z{s1}.s")
        e(f"    zip1 z{t2}.s, z{s2}.s, z{s3}.s")
        e(f"    zip2 z{t3}.s, z{s2}.s, z{s3}.s")
        e(f"    zip1 z{s0}.d, z{t0}.d, z{t2}.d")
        e(f"    zip2 z{s1}.d, z{t0}.d, z{t2}.d")
        e(f"    zip1 z{s2}.d, z{t1}.d, z{t3}.d")
        e(f"    zip2 z{s3}.d, z{t1}.d, z{t3}.d")
        e(f"    str z{s0}, [{ptr}, #{off + 0}, mul vl]")
        e(f"    str z{s1}, [{ptr}, #{off + 1}, mul vl]")
        e(f"    str z{s2}, [{ptr}, #{off + 2}, mul vl]")
        e(f"    str z{s3}, [{ptr}, #{off + 3}, mul vl]")

    def load_t16(tptr, off, tlo, thi, tmp0, tmp1):
        """Load 16 x u64 from [tptr + off*64] and deinterleave into tlo/thi."""
        e(f"    ldr z{tmp0}, [{tptr}, #{off + 0}, mul vl]")
        e(f"    ldr z{tmp1}, [{tptr}, #{off + 1}, mul vl]")
        e(f"    uzp1 z{tlo}.s, z{tmp0}.s, z{tmp1}.s")
        e(f"    uzp2 z{thi}.s, z{tmp0}.s, z{tmp1}.s")

    def dup_iv(dst0, dst1, dst2, dst3, wtmp="w9"):
        for r, iv in zip((dst0, dst1, dst2, dst3), IV):
            e(f"    movz {wtmp}, #0x{iv & 0xffff:04x}")
            e(f"    movk {wtmp}, #0x{iv >> 16:04x}, lsl #16")
            e(f"    dup z{r}.s, {wtmp}")

    def rounds16(base=0):
        """Lockstep 4-column 7 rounds on z[base..base+15] (eliminates serial xar->add stalls!)."""
        z = lambda i: f"z{base + i}.s"
        for _ in range(7):
            for step in (COLS, DIAGS):
                for a, b, c, d in step:
                    e(f"    add {z(a)}, {z(a)}, {z(b)}")
                for a, b, c, d in step:
                    e(f"    xar {z(d)}, {z(d)}, {z(a)}, #16")
                for a, b, c, d in step:
                    e(f"    add {z(c)}, {z(c)}, {z(d)}")
                for a, b, c, d in step:
                    e(f"    xar {z(b)}, {z(b)}, {z(c)}, #12")
                for a, b, c, d in step:
                    e(f"    add {z(a)}, {z(a)}, {z(b)}")
                for a, b, c, d in step:
                    e(f"    xar {z(d)}, {z(d)}, {z(a)}, #8")
                for a, b, c, d in step:
                    e(f"    add {z(c)}, {z(c)}, {z(d)}")
                for a, b, c, d in step:
                    e(f"    xar {z(b)}, {z(b)}, {z(c)}, #7")

    def rounds32():
        """Zero-spill 32-lane lockstep 8-way 7 rounds on z0..z15 (A) + z16..z31 (B)."""
        za = lambda i: f"z{i}.s"
        zb = lambda i: f"z{16 + i}.s"
        for _ in range(7):
            for step in (COLS, DIAGS):
                for a, b, c, d in step:
                    e(f"    add {za(a)}, {za(a)}, {za(b)}")
                    e(f"    add {zb(a)}, {zb(a)}, {zb(b)}")
                for a, b, c, d in step:
                    e(f"    xar {za(d)}, {za(d)}, {za(a)}, #16")
                    e(f"    xar {zb(d)}, {zb(d)}, {zb(a)}, #16")
                for a, b, c, d in step:
                    e(f"    add {za(c)}, {za(c)}, {za(d)}")
                    e(f"    add {zb(c)}, {zb(c)}, {zb(d)}")
                for a, b, c, d in step:
                    e(f"    xar {za(b)}, {za(b)}, {za(c)}, #12")
                    e(f"    xar {zb(b)}, {zb(b)}, {zb(c)}, #12")
                for a, b, c, d in step:
                    e(f"    add {za(a)}, {za(a)}, {za(b)}")
                    e(f"    add {zb(a)}, {zb(a)}, {zb(b)}")
                for a, b, c, d in step:
                    e(f"    xar {za(d)}, {za(d)}, {za(a)}, #8")
                    e(f"    xar {zb(d)}, {zb(d)}, {zb(a)}, #8")
                for a, b, c, d in step:
                    e(f"    add {za(c)}, {za(c)}, {za(d)}")
                    e(f"    add {zb(c)}, {zb(c)}, {zb(d)}")
                for a, b, c, d in step:
                    e(f"    xar {za(b)}, {za(b)}, {za(c)}, #7")
                    e(f"    xar {zb(b)}, {zb(b)}, {zb(c)}, #7")

    def sme_prologue(sym, stack_bytes=0, save_gprs=False):
        e(f".globl _{sym}")
        e(".p2align 4")
        e(f"_{sym}:")
        e("    stp x29, x30, [sp, #-16]!")
        e("    mov x29, sp")
        e("    stp d8, d9, [sp, #-64]!")
        e("    stp d10, d11, [sp, #16]")
        e("    stp d12, d13, [sp, #32]")
        e("    stp d14, d15, [sp, #48]")
        if save_gprs:
            e("    stp x19, x20, [sp, #-80]!")
            e("    stp x21, x22, [sp, #16]")
            e("    stp x23, x24, [sp, #32]")
            e("    stp x25, x26, [sp, #48]")
            e("    stp x27, x28, [sp, #64]")
        if stack_bytes:
            e(f"    sub sp, sp, #{stack_bytes}")
        e("    rdsvl x9, #1")
        e("    cmp x9, #64")
        e(f"    b.ne .L{sym}_fail")
        e("    smstart sm")
        e("    ptrue p0.s")

    def sme_epilogue(sym, stack_bytes=0, save_gprs=False):
        e("    smstop sm")
        e("    mov x0, #1")
        e(f"    b .L{sym}_ret")
        e(f".L{sym}_fail:")
        e("    mov x0, #0")
        e(f".L{sym}_ret:")
        if stack_bytes:
            e(f"    add sp, sp, #{stack_bytes}")
        if save_gprs:
            e("    ldp x27, x28, [sp, #64]")
            e("    ldp x25, x26, [sp, #48]")
            e("    ldp x23, x24, [sp, #32]")
            e("    ldp x21, x22, [sp, #16]")
            e("    ldp x19, x20, [sp], #80")
        e("    ldp d14, d15, [sp, #48]")
        e("    ldp d12, d13, [sp, #32]")
        e("    ldp d10, d11, [sp, #16]")
        e("    ldp d8, d9, [sp], #64")
        e("    ldp x29, x30, [sp], #16")
        e("    ret")

    # Helper to load p16 words into w10..w13 once
    def load_p_gprs(ptr="x0"):
        e(f"    ldp w10, w11, [{ptr}, #0]")
        e(f"    ldp w12, w13, [{ptr}, #8]")

    def dup_p_pair():
        for k, reg in enumerate(("w10", "w11", "w12", "w13")):
            e(f"    dup z{4 + k}.s, {reg}")
            e(f"    dup z{20 + k}.s, {reg}")

    def dup_iv_pair():
        for k, iv in enumerate(IV):
            e(f"    movz w9, #0x{iv & 0xffff:04x}")
            e(f"    movk w9, #0x{iv >> 16:04x}, lsl #16")
            e(f"    dup z{8 + k}.s, w9")
            e(f"    dup z{24 + k}.s, w9")

    # --- 1. _m0_sme2_p16_chain32(x0=p16, x1=xs, x2=ts, x3=groups32, x4=steps) ---
    # Stack (256B = 4 VL): [sp, #0..3, mul vl] = t0l, t0h, t1l, t1h
    sme_prologue("m0_sme2_p16_chain32", stack_bytes=256)
    e("    cbz x3, .Lm0_sme2_p16_chain32_done")
    e("    cbz x4, .Lm0_sme2_p16_chain32_done")
    load_p_gprs("x0")
    e(".Lsme_ch32_grp:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x2", 0, 12, 13, 8, 9)
    load_t16("x2", 2, 28, 29, 8, 9)
    e("    str z12, [sp, #0, mul vl]")
    e("    str z13, [sp, #1, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    str z29, [sp, #3, mul vl]")
    e("    mov x14, x4")
    e(".Lsme_ch32_step:")
    dup_p_pair()
    dup_iv_pair()
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z13, [sp, #1, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    ldr z29, [sp, #3, mul vl]")
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
    e("    subs x14, x14, #1")
    e("    b.eq .Lsme_ch32_store")
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    add z12.s, z12.s, #1")
    e("    add z28.s, z28.s, #1")
    e("    str z12, [sp, #0, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    b .Lsme_ch32_step")
    e(".Lsme_ch32_store:")
    store_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e("    add x1, x1, #512")
    e("    add x2, x2, #256")
    e("    subs x3, x3, #1")
    e("    b.ne .Lsme_ch32_grp")
    e(".Lm0_sme2_p16_chain32_done:")
    sme_epilogue("m0_sme2_p16_chain32", stack_bytes=256)

    # --- 2. _m0_sme2_p16_chain16(x0=p16, x1=xs, x2=ts, x3=groups16, x4=steps) ---
    sme_prologue("m0_sme2_p16_chain16", stack_bytes=0)
    e("    cbz x3, .Lm0_sme2_p16_chain16_done")
    e("    cbz x4, .Lm0_sme2_p16_chain16_done")
    for k in range(4):
        e(f"    ld1rw {{z{16 + k}.s}}, p0/z, [x0, #{4 * k}]")
    dup_iv(20, 21, 22, 23)
    e("    mov z26.s, #0")
    e(f"    mov z27.s, #{FLAGS_M0}")
    e(".Lsme_ch16_grp:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_t16("x2", 0, 24, 25, 8, 9)
    e("    mov x14, x4")
    e(".Lsme_ch16_step:")
    for k in range(4):
        e(f"    mov z{4 + k}.d, z{16 + k}.d")
        e(f"    mov z{8 + k}.d, z{20 + k}.d")
    e("    mov z12.d, z24.d")
    e("    mov z13.d, z25.d")
    e("    mov z14.d, z26.d")
    e("    mov z15.d, z27.d")
    rounds16(0)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    e("    add z24.s, z24.s, #1")
    e("    subs x14, x14, #1")
    e("    b.ne .Lsme_ch16_step")
    store_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    e("    add x1, x1, #256")
    e("    add x2, x2, #128")
    e("    subs x3, x3, #1")
    e("    b.ne .Lsme_ch16_grp")
    e(".Lm0_sme2_p16_chain16_done:")
    sme_epilogue("m0_sme2_p16_chain16", stack_bytes=0)

    # --- 3. _m0_sme2_p16_batch32(x0=p16, x1=xs, x2=ts, x3=out, x4=groups32) ---
    sme_prologue("m0_sme2_p16_batch32", stack_bytes=0)
    e("    cbz x4, .Lm0_sme2_p16_batch32_done")
    load_p_gprs("x0")
    e(".Lsme_b32_grp:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x2", 0, 12, 13, 8, 9)
    load_t16("x2", 2, 28, 29, 8, 9)
    dup_p_pair()
    dup_iv_pair()
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
    store_trans16("x3", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x3", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e("    add x1, x1, #512")
    e("    add x2, x2, #256")
    e("    add x3, x3, #512")
    e("    subs x4, x4, #1")
    e("    b.ne .Lsme_b32_grp")
    e(".Lm0_sme2_p16_batch32_done:")
    sme_epilogue("m0_sme2_p16_batch32", stack_bytes=0)

    # --- 4. _m0_sme2_merge_batch32(x0=p16, x1=ls, x2=rs, x3=t0s, x4=out, x5=groups32) ---
    sme_prologue("m0_sme2_merge_batch32", stack_bytes=256)
    e("    cbz x5, .Lm0_sme2_merge_batch32_done")
    load_p_gprs("x0")
    e(".Lsme_m32_grp:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x3", 0, 12, 13, 8, 9)
    load_t16("x3", 2, 28, 29, 8, 9)
    e("    str z12, [sp, #0, mul vl]")
    e("    str z13, [sp, #1, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    str z29, [sp, #3, mul vl]")
    dup_p_pair()
    dup_iv_pair()
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{4 + k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{20 + k}.d, z{16 + k}.d, z{24 + k}.d")
    load_trans16("x2", 0, 0, 1, 2, 3, 8, 9, 10, 11)
    load_trans16("x2", 4, 16, 17, 18, 19, 24, 25, 26, 27)
    dup_iv_pair()
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z13, [sp, #1, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    ldr z29, [sp, #3, mul vl]")
    e("    orr z12.s, z12.s, #1")
    e("    orr z28.s, z28.s, #1")
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
    store_trans16("x4", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x4", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e("    add x1, x1, #512")
    e("    add x2, x2, #512")
    e("    add x3, x3, #256")
    e("    add x4, x4, #512")
    e("    subs x5, x5, #1")
    e("    b.ne .Lsme_m32_grp")
    e(".Lm0_sme2_merge_batch32_done:")
    sme_epilogue("m0_sme2_merge_batch32", stack_bytes=256)

    # --- 5. _m0_sme2_merge_batch16(x0=p16, x1=ls, x2=rs, x3=t0s, x4=out, x5=groups16) ---
    sme_prologue("m0_sme2_merge_batch16", stack_bytes=0)
    e("    cbz x5, .Lm0_sme2_merge_batch16_done")
    for k in range(4):
        e(f"    ld1rw {{z{16 + k}.s}}, p0/z, [x0, #{4 * k}]")
    dup_iv(20, 21, 22, 23)
    e("    mov z26.s, #0")
    e(f"    mov z27.s, #{FLAGS_M0}")
    e(".Lsme_m16_grp:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_t16("x3", 0, 24, 25, 8, 9)
    for k in range(4):
        e(f"    mov z{4 + k}.d, z{16 + k}.d")
        e(f"    mov z{8 + k}.d, z{20 + k}.d")
    e("    mov z12.d, z24.d")
    e("    mov z13.d, z25.d")
    e("    mov z14.d, z26.d")
    e("    mov z15.d, z27.d")
    rounds16(0)
    for k in range(4):
        e(f"    eor z{4 + k}.d, z{k}.d, z{8 + k}.d")
    load_trans16("x2", 0, 0, 1, 2, 3, 8, 9, 10, 11)
    for k in range(4):
        e(f"    mov z{8 + k}.d, z{20 + k}.d")
    e("    mov z12.d, z24.d")
    e("    orr z12.s, z12.s, #1")
    e("    mov z13.d, z25.d")
    e("    mov z14.d, z26.d")
    e("    mov z15.d, z27.d")
    rounds16(0)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    store_trans16("x4", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    e("    add x1, x1, #256")
    e("    add x2, x2, #256")
    e("    add x3, x3, #128")
    e("    add x4, x4, #256")
    e("    subs x5, x5, #1")
    e("    b.ne .Lsme_m16_grp")
    e(".Lm0_sme2_merge_batch16_done:")
    sme_epilogue("m0_sme2_merge_batch16", stack_bytes=0)

    # --- 6. _m0_sme2_prf32_batch32(x0=key32, x1=ts, x2=out_lo, x3=out_hi, x4=groups32) ---
    sme_prologue("m0_sme2_prf32_batch32", stack_bytes=0)
    e("    cbz x4, .Lm0_sme2_prf32_batch32_done")
    e(".Lsme_p32_grp:")
    load_t16("x1", 0, 12, 13, 8, 9)
    load_t16("x1", 2, 28, 29, 8, 9)
    for k in range(8):
        e(f"    ld1rw {{z{k}.s}}, p0/z, [x0, #{4 * k}]")
        e(f"    mov z{16 + k}.d, z{k}.d")
    dup_iv_pair()
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{4 + k}.d, z{4 + k}.d, z{12 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
        e(f"    eor z{20 + k}.d, z{20 + k}.d, z{28 + k}.d")
    store_trans16("x2", 0, 0, 1, 2, 3, 8, 9, 10, 11)
    store_trans16("x3", 0, 4, 5, 6, 7, 8, 9, 10, 11)
    store_trans16("x2", 4, 16, 17, 18, 19, 24, 25, 26, 27)
    store_trans16("x3", 4, 20, 21, 22, 23, 24, 25, 26, 27)
    e("    add x1, x1, #256")
    e("    add x2, x2, #512")
    e("    add x3, x3, #512")
    e("    subs x4, x4, #1")
    e("    b.ne .Lsme_p32_grp")
    e(".Lm0_sme2_prf32_batch32_done:")
    sme_epilogue("m0_sme2_prf32_batch32", stack_bytes=0)

    # --- 7. _m0_sme2_verify_chains_session(x0=p16, x1=xs, x2=ts, x3=plans_u64, x4=n_plans) ---
    # ONE smstart sm for ALL sorted WOTS+ chains + FORS leaves!
    # plans_u64[i] = (start_lane, count_padded_mult16, steps). Runs 32-lane whenever count>=32, 16-lane for remainder!
    sme_prologue("m0_sme2_verify_chains_session", stack_bytes=256, save_gprs=True)
    e("    cbz x4, .Lm0_sme2_verify_chains_session_done")
    load_p_gprs("x0")
    e("    mov x19, x1")  # xs base
    e("    mov x20, x2")  # ts base
    e("    mov x21, x3")  # plans ptr
    e("    mov x22, x4")  # n_plans
    e(".Lsme_vcs_plan:")
    e("    ldr x23, [x21, #0]")   # start_lane
    e("    ldr x24, [x21, #8]")   # count (multiple of 16, >0)
    e("    ldr x25, [x21, #16]")  # steps (>0)
    e("    add x21, x21, #24")
    e("    add x1, x19, x23, lsl #4")
    e("    add x2, x20, x23, lsl #3")
    e("    lsr x26, x24, #5")     # groups32
    e("    cbz x26, .Lsme_vcs_rem16")
    e(".Lsme_vcs_g32:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x2", 0, 12, 13, 8, 9)
    load_t16("x2", 2, 28, 29, 8, 9)
    e("    str z12, [sp, #0, mul vl]")
    e("    str z13, [sp, #1, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    str z29, [sp, #3, mul vl]")
    e("    mov x14, x25")
    e(".Lsme_vcs_g32_step:")
    dup_p_pair()
    dup_iv_pair()
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z13, [sp, #1, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    ldr z29, [sp, #3, mul vl]")
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
    e("    subs x14, x14, #1")
    e("    b.eq .Lsme_vcs_g32_store")
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    add z12.s, z12.s, #1")
    e("    add z28.s, z28.s, #1")
    e("    str z12, [sp, #0, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    b .Lsme_vcs_g32_step")
    e(".Lsme_vcs_g32_store:")
    store_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e("    add x1, x1, #512")
    e("    add x2, x2, #256")
    e("    subs x26, x26, #1")
    e("    b.ne .Lsme_vcs_g32")
    e(".Lsme_vcs_rem16:")
    e("    tst x24, #16")
    e("    b.eq .Lsme_vcs_next")
    # 16-lane remainder inside SAME smstart session!
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_t16("x2", 0, 24, 25, 8, 9)
    for k, reg in enumerate(("w10", "w11", "w12", "w13")):
        e(f"    dup z{16 + k}.s, {reg}")
    dup_iv(20, 21, 22, 23)
    e("    mov z26.s, #0")
    e(f"    mov z27.s, #{FLAGS_M0}")
    e("    mov x14, x25")
    e(".Lsme_vcs_g16_step:")
    for k in range(4):
        e(f"    mov z{4 + k}.d, z{16 + k}.d")
        e(f"    mov z{8 + k}.d, z{20 + k}.d")
    e("    mov z12.d, z24.d")
    e("    mov z13.d, z25.d")
    e("    mov z14.d, z26.d")
    e("    mov z15.d, z27.d")
    rounds16(0)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    e("    add z24.s, z24.s, #1")
    e("    subs x14, x14, #1")
    e("    b.ne .Lsme_vcs_g16_step")
    store_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    e(".Lsme_vcs_next:")
    e("    subs x22, x22, #1")
    e("    b.ne .Lsme_vcs_plan")
    e(".Lm0_sme2_verify_chains_session_done:")
    sme_epilogue("m0_sme2_verify_chains_session", stack_bytes=256, save_gprs=True)

    # --- 8. _m0_sme2_verify_waves_session(x0=p16, x1=nodes, x2=ops_u16x4, x3=t0s, x4=wave_lens, x5=n_waves) ---
    # ONE smstart sm for ALL 15 fused binary merge waves!
    # ops_u16x4[i] = (l_idx: u16, r_idx: u16, dst_idx: u16, _pad: u16) -> 8 bytes per op.
    # Stack buffers (aligned 64B):
    #   [sp + 0..255]:   t0l, t0h, t1l, t1h (4 VL)
    #   [sp + 256..767]: ls_buf[32 * 16B] (8 VL)
    #   [sp + 768..1279]: rs_buf[32 * 16B] (8 VL)
    #   [sp + 1280..1791]: out_buf[32 * 16B] (8 VL)
    #   [sp + 1792..2047]: ts_buf[32 * 8B] (4 VL)
    sme_prologue("m0_sme2_verify_waves_session", stack_bytes=2048, save_gprs=True)
    e("    cbz x5, .Lm0_sme2_verify_waves_session_done")
    load_p_gprs("x0")
    e("    mov x19, x1")  # nodes base
    e("    mov x20, x2")  # ops cursor
    e("    mov x21, x3")  # t0s cursor
    e("    mov x22, x4")  # wave_lens cursor
    e("    mov x23, x5")  # n_waves remaining
    e(".Lsme_vws_wave:")
    e("    ldr x24, [x22], #8")  # ops remaining in this wave
    e("    cbz x24, .Lsme_vws_wnext")
    e(".Lsme_vws_chunk:")
    # chunk = min(x24, 32) -> x25
    e("    mov x25, #32")
    e("    cmp x24, #32")
    e("    csel x25, x24, x25, lt")
    # Gather x25 ops into ls_buf/rs_buf/ts_buf on stack
    e("    add x1, sp, #256")   # ls_buf
    e("    add x2, sp, #768")   # rs_buf
    e("    add x3, sp, #1792")  # ts_buf
    e("    mov x26, x20")       # save ops start for scatter!
    e("    mov x27, x25")       # gather counter
    e(".Lsme_vws_gather:")
    e("    ldrh w6, [x20, #0]")
    e("    ldrh w7, [x20, #2]")
    e("    add x20, x20, #8")
    e("    add x6, x19, x6, lsl #4")
    e("    add x7, x19, x7, lsl #4")
    e("    ldp x8, x9, [x6]")
    e("    stp x8, x9, [x1], #16")
    e("    ldp x8, x9, [x7]")
    e("    stp x8, x9, [x2], #16")
    e("    ldr x8, [x21], #8")
    e("    str x8, [x3], #8")
    e("    subs x27, x27, #1")
    e("    b.ne .Lsme_vws_gather")
    # Run 32-lane if x25 > 16, else 16-lane!
    e("    add x1, sp, #256")   # ls_buf
    e("    add x2, sp, #768")   # rs_buf
    e("    add x3, sp, #1792")  # ts_buf
    e("    add x4, sp, #1280")  # out_buf
    e("    cmp x25, #16")
    e("    b.le .Lsme_vws_m16")
    # 32-lane merge!
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x3", 0, 12, 13, 8, 9)
    load_t16("x3", 2, 28, 29, 8, 9)
    e("    str z12, [sp, #0, mul vl]")
    e("    str z13, [sp, #1, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    str z29, [sp, #3, mul vl]")
    dup_p_pair()
    dup_iv_pair()
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{4 + k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{20 + k}.d, z{16 + k}.d, z{24 + k}.d")
    load_trans16("x2", 0, 0, 1, 2, 3, 8, 9, 10, 11)
    load_trans16("x2", 4, 16, 17, 18, 19, 24, 25, 26, 27)
    dup_iv_pair()
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z13, [sp, #1, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    ldr z29, [sp, #3, mul vl]")
    e("    orr z12.s, z12.s, #1")
    e("    orr z28.s, z28.s, #1")
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
    store_trans16("x4", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x4", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e("    b .Lsme_vws_scatter")
    e(".Lsme_vws_m16:")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_t16("x3", 0, 24, 25, 8, 9)
    for k, reg in enumerate(("w10", "w11", "w12", "w13")):
        e(f"    dup z{4 + k}.s, {reg}")
    dup_iv(20, 21, 22, 23)
    for k in range(4):
        e(f"    mov z{8 + k}.d, z{20 + k}.d")
    e("    mov z12.d, z24.d")
    e("    mov z13.d, z25.d")
    e("    mov z14.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    rounds16(0)
    for k in range(4):
        e(f"    eor z{4 + k}.d, z{k}.d, z{8 + k}.d")
    load_trans16("x2", 0, 0, 1, 2, 3, 8, 9, 10, 11)
    for k in range(4):
        e(f"    mov z{8 + k}.d, z{20 + k}.d")
    e("    mov z12.d, z24.d")
    e("    orr z12.s, z12.s, #1")
    e("    mov z13.d, z25.d")
    e("    mov z14.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    rounds16(0)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    store_trans16("x4", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    e(".Lsme_vws_scatter:")
    e("    add x4, sp, #1280")
    e("    mov x27, x25")
    e(".Lsme_vws_sc_lp:")
    e("    ldrh w6, [x26, #4]")
    e("    add x26, x26, #8")
    e("    add x6, x19, x6, lsl #4")
    e("    ldp x8, x9, [x4], #16")
    e("    stp x8, x9, [x6]")
    e("    subs x27, x27, #1")
    e("    b.ne .Lsme_vws_sc_lp")
    e("    subs x24, x24, x25")
    e("    b.ne .Lsme_vws_chunk")
    e(".Lsme_vws_wnext:")
    e("    subs x23, x23, #1")
    e("    b.ne .Lsme_vws_wave")
    e(".Lm0_sme2_verify_waves_session_done:")
    sme_epilogue("m0_sme2_verify_waves_session", stack_bytes=2048, save_gprs=True)

    # --- 9. _m0_sme2_p16_varlen32(x0=p16, x1=xs, x2=ts, x3=steps_u32, x4=groups32) ---
    # ONE smstart sm for ALL 118 WOTS+ chains & FORS leaves in 4 32-lane groups!
    # Stack (896B = 14 VL):
    #   [0..3 VL]:   t0l, t0h, t1l, t1h
    #   [4..5 VL]:   remA, remB
    #   [6..9 VL]:   saved old xA0..3
    #   [10..13 VL]: saved old xB0..3
    sme_prologue("m0_sme2_p16_varlen32", stack_bytes=896, save_gprs=False)
    e("    cbz x4, .Lm0_sme2_p16_varlen32_done")
    load_p_gprs("x0")
    e(".Lsme_vl32_grp:")
    e("    ldr z12, [x3, #0, mul vl]")
    e("    ldr z13, [x3, #1, mul vl]")
    e("    str z12, [sp, #4, mul vl]")
    e("    str z13, [sp, #5, mul vl]")
    # Pure GPR max over the 32 u32s in [x3..x3+128] (100% streaming-SVE-safe, zero FP regs!)
    e("    mov w14, #0")
    e("    mov x15, x3")
    e("    mov w16, #32")
    e(".Lsme_vl32_maxlp:")
    e("    ldr w9, [x15], #4")
    e("    cmp w9, w14")
    e("    csel w14, w9, w14, hi")
    e("    subs w16, w16, #1")
    e("    b.ne .Lsme_vl32_maxlp")
    e("    cbz w14, .Lsme_vl32_next")
    load_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x2", 0, 12, 13, 8, 9)
    load_t16("x2", 2, 28, 29, 8, 9)
    e("    str z12, [sp, #0, mul vl]")
    e("    str z13, [sp, #1, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    str z29, [sp, #3, mul vl]")
    e(".Lsme_vl32_step:")
    for k in range(4):
        e(f"    str z{k}, [sp, #{6 + k}, mul vl]")
        e(f"    str z{16 + k}, [sp, #{10 + k}, mul vl]")
    dup_p_pair()
    dup_iv_pair()
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z13, [sp, #1, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    ldr z29, [sp, #3, mul vl]")
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    rounds32()
    e("    ldr z14, [sp, #4, mul vl]")
    e("    ldr z30, [sp, #5, mul vl]")
    e("    cmpgt p1.s, p0/z, z14.s, #0")
    e("    cmpgt p2.s, p0/z, z30.s, #0")
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    ldr z{4 + k}, [sp, #{6 + k}, mul vl]")
        e(f"    sel z{k}.s, p1, z{k}.s, z{4 + k}.s")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
        e(f"    ldr z{20 + k}, [sp, #{10 + k}, mul vl]")
        e(f"    sel z{16 + k}.s, p2, z{16 + k}.s, z{20 + k}.s")
    e("    subs w14, w14, #1")
    e("    b.eq .Lsme_vl32_store")
    e("    uqsub z14.s, z14.s, #1")
    e("    uqsub z30.s, z30.s, #1")
    e("    str z14, [sp, #4, mul vl]")
    e("    str z30, [sp, #5, mul vl]")
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    add z12.s, z12.s, #1")
    e("    add z28.s, z28.s, #1")
    e("    str z12, [sp, #0, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    b .Lsme_vl32_step")
    e(".Lsme_vl32_store:")
    store_trans16("x1", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x1", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e(".Lsme_vl32_next:")
    e("    add x1, x1, #512")
    e("    add x2, x2, #256")
    e("    add x3, x3, #128")
    e("    subs x4, x4, #1")
    e("    b.ne .Lsme_vl32_grp")
    e(".Lm0_sme2_p16_varlen32_done:")
    sme_epilogue("m0_sme2_p16_varlen32", stack_bytes=896, save_gprs=False)

    # --- 10. _m0_sme2_p16_chain35(x0=p16, x1=xs, x2=ts, x3=groups35, x4=steps) ---
    # 35-LANE HYBRID (32 SME2 lanes in z0..z31 + 3 sequential scalar GPR lanes in w0..w15)!
    # Matches BLINCS-0x66 WOTS+ L=35 EXACTLY (zero remainder!), running 3 scalar lanes for FREE
    # on Apple M4/M6's idle 6-wide integer pipes while SME2 runs at 100% pipe utilization!
    # Preserved GPRs: x19=p16, x20=xs, x21=ts, x22=groups35, x23=steps, x24=step_ctr,
    #                 x25=t32, x26=t33, x27=t34 (u64 tweaks for lanes 32, 33, 34!).
    # Note: NEVER touches x18!
    sme_prologue("m0_sme2_p16_chain35", stack_bytes=256, save_gprs=True)
    e("    cbz x3, .Lm0_sme2_p16_chain35_done")
    e("    cbz x4, .Lm0_sme2_p16_chain35_done")
    e("    mov x19, x0")
    e("    mov x20, x1")
    e("    mov x21, x2")
    e("    mov x22, x3")
    e("    mov x23, x4")
    e(".Lsme_ch35_grp:")
    load_trans16("x20", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    load_trans16("x20", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    load_t16("x21", 0, 12, 13, 8, 9)
    load_t16("x21", 2, 28, 29, 8, 9)
    e("    str z12, [sp, #0, mul vl]")
    e("    str z13, [sp, #1, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    str z29, [sp, #3, mul vl]")
    # Load u64 tweaks for scalar lanes 32, 33, 34 into x25, x26, x27
    e("    ldr x25, [x21, #256]")
    e("    ldr x26, [x21, #264]")
    e("    ldr x27, [x21, #272]")
    e("    mov x24, x23")
    e(".Lsme_ch35_step:")
    # Load p16 into z4..7 & z20..23 and IV into z8..11 & z24..27 using w0..w3 (before scalar!)
    e("    ldp w0, w1, [x19, #0]")
    e("    ldp w2, w3, [x19, #8]")
    for k, reg in enumerate(("w0", "w1", "w2", "w3")):
        e(f"    dup z{4 + k}.s, {reg}")
        e(f"    dup z{20 + k}.s, {reg}")
    for k, iv in enumerate(IV):
        e(f"    movz w0, #0x{iv & 0xffff:04x}")
        e(f"    movk w0, #0x{iv >> 16:04x}, lsl #16")
        e(f"    dup z{8 + k}.s, w0")
        e(f"    dup z{24 + k}.s, w0")
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z13, [sp, #1, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    ldr z29, [sp, #3, mul vl]")
    e("    mov z14.s, #0")
    e("    mov z30.s, #0")
    e(f"    mov z15.s, #{FLAGS_M0}")
    e(f"    mov z31.s, #{FLAGS_M0}")
    # Build SME2 32-lane 7-round list AND 3 sequential scalar GPR lanes (lanes 32, 33, 34), then interleave!
    sme_r = []
    za = lambda i: f"z{i}.s"
    zb = lambda i: f"z{16 + i}.s"
    for _ in range(7):
        for step in (COLS, DIAGS):
            for a, b, c, d in step:
                sme_r.append(f"    add {za(a)}, {za(a)}, {za(b)}")
                sme_r.append(f"    add {zb(a)}, {zb(a)}, {zb(b)}")
            for a, b, c, d in step:
                sme_r.append(f"    xar {za(d)}, {za(d)}, {za(a)}, #16")
                sme_r.append(f"    xar {zb(d)}, {zb(d)}, {zb(a)}, #16")
            for a, b, c, d in step:
                sme_r.append(f"    add {za(c)}, {za(c)}, {za(d)}")
                sme_r.append(f"    add {zb(c)}, {zb(c)}, {zb(d)}")
            for a, b, c, d in step:
                sme_r.append(f"    xar {za(b)}, {za(b)}, {za(c)}, #12")
                sme_r.append(f"    xar {zb(b)}, {zb(b)}, {zb(c)}, #12")
            for a, b, c, d in step:
                sme_r.append(f"    add {za(a)}, {za(a)}, {za(b)}")
                sme_r.append(f"    add {zb(a)}, {zb(a)}, {zb(b)}")
            for a, b, c, d in step:
                sme_r.append(f"    xar {za(d)}, {za(d)}, {za(a)}, #8")
                sme_r.append(f"    xar {zb(d)}, {zb(d)}, {zb(a)}, #8")
            for a, b, c, d in step:
                sme_r.append(f"    add {za(c)}, {za(c)}, {za(d)}")
                sme_r.append(f"    add {zb(c)}, {zb(c)}, {zb(d)}")
            for a, b, c, d in step:
                sme_r.append(f"    xar {za(b)}, {za(b)}, {za(c)}, #7")
                sme_r.append(f"    xar {zb(b)}, {zb(b)}, {zb(c)}, #7")
    s_regs = [f"w{k}" for k in range(16)]
    int_r = ["    add x17, x20, #512"]
    for idx_rel, treg in ((0, "x25"), (1, "x26"), (2, "x27")):
        wlo = "w" + treg[1:]
        int_r.append(f"    lsr x16, {treg}, #32")
        int_r.extend(aarch64_scalar_m0_insns("x19", "x17", 16 * idx_rel, wlo, "w16", s_regs))
    for line in interleave(sme_r, int_r):
        e(line)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
        e(f"    eor z{16 + k}.d, z{16 + k}.d, z{24 + k}.d")
    e("    subs x24, x24, #1")
    e("    b.eq .Lsme_ch35_store")
    e("    add x25, x25, #1")
    e("    add x26, x26, #1")
    e("    add x27, x27, #1")
    e("    ldr z12, [sp, #0, mul vl]")
    e("    ldr z28, [sp, #2, mul vl]")
    e("    add z12.s, z12.s, #1")
    e("    add z28.s, z28.s, #1")
    e("    str z12, [sp, #0, mul vl]")
    e("    str z28, [sp, #2, mul vl]")
    e("    b .Lsme_ch35_step")
    e(".Lsme_ch35_store:")
    store_trans16("x20", 0, 0, 1, 2, 3, 4, 5, 6, 7)
    store_trans16("x20", 4, 16, 17, 18, 19, 20, 21, 22, 23)
    e("    add x20, x20, #560")  # 35 * 16 B = 560 B
    e("    add x21, x21, #280")  # 35 * 8 B  = 280 B
    e("    subs x22, x22, #1")
    e("    b.ne .Lsme_ch35_grp")
    e(".Lm0_sme2_p16_chain35_done:")
    sme_epilogue("m0_sme2_p16_chain35", stack_bytes=256, save_gprs=True)

    return "\n".join(out) + "\n"


# ============================================================================
# 4. Linux AArch64 NEON (4-lane zero-spill lockstep rev32 + tbl + shl/sri rename)
# ============================================================================
def gen_neon():
    out = []
    e = out.append

    e(".section .rodata")
    e(".p2align 4")
    e(".Lm0_neon_rot8:")
    e("    .byte 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12")
    e(".Lm0_neon_iv:")
    for w in IV:
        e(f"    .word 0x{w:08x}")
    e(".text")

    def rounds4():
        """Zero-spill 4-lane lockstep NEON 7 rounds on v0..v15; v16..v19 = 4 parallel temps; v20 = rot8 tbl.
        Uses Python register renaming on shl+sri so ror12 & ror7 cost ONLY 2 instructions!"""
        reg = list(range(16))
        tmps = [16, 17, 18, 19]

        for _ in range(7):
            for step in (COLS, DIAGS):
                for a, b, c, d in step:
                    e(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{reg[b]}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[d]}.16b, v{reg[d]}.16b, v{reg[a]}.16b")
                for a, b, c, d in step:
                    e(f"    rev32 v{reg[d]}.8h, v{reg[d]}.8h")
                for a, b, c, d in step:
                    e(f"    add v{reg[c]}.4s, v{reg[c]}.4s, v{reg[d]}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[b]}.16b, v{reg[b]}.16b, v{reg[c]}.16b")
                # ror12 via shl + sri + register swap (2 ops per column, 0 movs!)
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    shl v{tmps[idx]}.4s, v{reg[b]}.4s, #20")
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    sri v{tmps[idx]}.4s, v{reg[b]}.4s, #12")
                    reg[b], tmps[idx] = tmps[idx], reg[b]
                for a, b, c, d in step:
                    e(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{reg[b]}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[d]}.16b, v{reg[d]}.16b, v{reg[a]}.16b")
                for a, b, c, d in step:
                    e(f"    tbl v{reg[d]}.16b, {{v{reg[d]}.16b}}, v20.16b")
                for a, b, c, d in step:
                    e(f"    add v{reg[c]}.4s, v{reg[c]}.4s, v{reg[d]}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[b]}.16b, v{reg[b]}.16b, v{reg[c]}.16b")
                # ror7 via shl + sri + register swap (2 ops per column, 0 movs!)
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    shl v{tmps[idx]}.4s, v{reg[b]}.4s, #25")
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    sri v{tmps[idx]}.4s, v{reg[b]}.4s, #7")
                    reg[b], tmps[idx] = tmps[idx], reg[b]
        return reg

    def prologue(name):
        e(f".globl {name}")
        e(f".type {name}, %function")
        e(".p2align 4")
        e(f"{name}:")
        e("    stp d8, d9, [sp, #-64]!")
        e("    stp d10, d11, [sp, #16]")
        e("    stp d12, d13, [sp, #32]")
        e("    stp d14, d15, [sp, #48]")
        e("    adrp x9, .Lm0_neon_rot8")
        e("    add x9, x9, :lo12:.Lm0_neon_rot8")
        e("    ldr q20, [x9]")
        e("    adrp x9, .Lm0_neon_iv")
        e("    add x9, x9, :lo12:.Lm0_neon_iv")
        for k in range(4):
            e(f"    ld1r {{v{25 + k}.4s}}, [x9], #4")
        e(f"    movi v31.4s, #{FLAGS_M0}")

    def epilogue():
        e("    ldp d14, d15, [sp, #48]")
        e("    ldp d12, d13, [sp, #32]")
        e("    ldp d10, d11, [sp, #16]")
        e("    ldp d8, d9, [sp], #64")
        e("    ret")

    # 1. m0_neon_p16_chain4(x0=p16, x1=xs, x2=ts, x3=groups4, x4=steps)
    prologue("m0_neon_p16_chain4")
    e("    cbz x3, .Lneon_ch4_done")
    e("    cbz x4, .Lneon_ch4_done")
    for k in range(4):
        e(f"    ld1r {{v{21 + k}.4s}}, [x0], #4")
    e("    movi v30.4s, #1")
    e("    sub sp, sp, #16")
    e(".Lneon_ch4_grp:")
    e("    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1]")
    e("    ld2 {v12.4s, v13.4s}, [x2], #32")
    e("    mov v29.16b, v12.16b")
    e("    str q13, [sp]")
    e("    mov x14, x4")
    e(".Lneon_ch4_step:")
    for k in range(4):
        e(f"    mov v{4 + k}.16b, v{21 + k}.16b")
        e(f"    mov v{8 + k}.16b, v{25 + k}.16b")
    e("    mov v12.16b, v29.16b")
    e("    ldr q13, [sp]")
    e("    movi v14.4s, #0")
    e("    mov v15.16b, v31.16b")
    reg = rounds4()
    for k in range(4):
        e(f"    eor v{k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    add v29.4s, v29.4s, v30.4s")
    e("    subs x14, x14, #1")
    e("    b.ne .Lneon_ch4_step")
    e("    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1], #64")
    e("    subs x3, x3, #1")
    e("    b.ne .Lneon_ch4_grp")
    e("    add sp, sp, #16")
    e(".Lneon_ch4_done:")
    epilogue()

    # 2. m0_neon_p16_batch4(x0=p16, x1=xs, x2=ts, x3=out, x4=groups4)
    prologue("m0_neon_p16_batch4")
    e("    cbz x4, .Lneon_b4_done")
    for k in range(4):
        e(f"    ld1r {{v{21 + k}.4s}}, [x0], #4")
    e(".Lneon_b4_grp:")
    e("    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1], #64")
    e("    ld2 {v12.4s, v13.4s}, [x2], #32")
    for k in range(4):
        e(f"    mov v{4 + k}.16b, v{21 + k}.16b")
        e(f"    mov v{8 + k}.16b, v{25 + k}.16b")
    e("    movi v14.4s, #0")
    e("    mov v15.16b, v31.16b")
    reg = rounds4()
    for k in range(4):
        e(f"    eor v{k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x3], #64")
    e("    subs x4, x4, #1")
    e("    b.ne .Lneon_b4_grp")
    e(".Lneon_b4_done:")
    epilogue()

    # 3. m0_neon_merge_batch4(x0=p16, x1=ls, x2=rs, x3=t0s, x4=out, x5=groups4)
    prologue("m0_neon_merge_batch4")
    e("    cbz x5, .Lneon_m4_done")
    for k in range(4):
        e(f"    ld1r {{v{21 + k}.4s}}, [x0], #4")
    e("    movi v30.4s, #1")
    e("    sub sp, sp, #16")
    e(".Lneon_m4_grp:")
    e("    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x1], #64")
    e("    ld2 {v12.4s, v13.4s}, [x3], #32")
    e("    mov v29.16b, v12.16b")
    e("    str q13, [sp]")
    for k in range(4):
        e(f"    mov v{4 + k}.16b, v{21 + k}.16b")
        e(f"    mov v{8 + k}.16b, v{25 + k}.16b")
    e("    mov v12.16b, v29.16b")
    e("    movi v14.4s, #0")
    e("    mov v15.16b, v31.16b")
    reg = rounds4()
    # u -> v4..v7 (remember reg[4..7] may have been renamed to v16..v19, so put in v4..v7 safely via v0..3 first!)
    for k in range(4):
        e(f"    eor v{k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    for k in range(4):
        e(f"    mov v{4 + k}.16b, v{k}.16b")
    e("    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x2], #64")
    for k in range(4):
        e(f"    mov v{8 + k}.16b, v{25 + k}.16b")
    e("    orr v12.16b, v29.16b, v30.16b")
    e("    ldr q13, [sp]")
    e("    movi v14.4s, #0")
    e("    mov v15.16b, v31.16b")
    reg = rounds4()
    for k in range(4):
        e(f"    eor v{k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x4], #64")
    e("    subs x5, x5, #1")
    e("    b.ne .Lneon_m4_grp")
    e("    add sp, sp, #16")
    e(".Lneon_m4_done:")
    epilogue()

    # 4. m0_neon_prf32_batch4(x0=key32, x1=ts, x2=out_lo, x3=out_hi, x4=groups4)
    prologue("m0_neon_prf32_batch4")
    e("    cbz x4, .Lneon_p4_done")
    e(".Lneon_p4_grp:")
    e("    mov x10, x0")
    for k in range(8):
        e(f"    ld1r {{v{k}.4s}}, [x10], #4")
    for k in range(4):
        e(f"    mov v{8 + k}.16b, v{25 + k}.16b")
    e("    ld2 {v12.4s, v13.4s}, [x1], #32")
    e("    movi v14.4s, #0")
    e("    mov v15.16b, v31.16b")
    reg = rounds4()
    # Compute lo into v0..v3 (note reg[0..3] == 0..3 and reg[8..11] == 8..11 ALWAYS because only b in {4,5,6,7} is renamed!)
    for k in range(4):
        assert reg[k] == k and reg[8 + k] == 8 + k and reg[12 + k] == 12 + k
        e(f"    eor v{k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x2], #64")
    for k in range(4):
        e(f"    eor v{k}.16b, v{reg[4 + k]}.16b, v{reg[12 + k]}.16b")
    e("    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x3], #64")
    e("    subs x4, x4, #1")
    e("    b.ne .Lneon_p4_grp")
    e(".Lneon_p4_done:")
    epilogue()

    # 5. m0_neon_p16_chain5(x0=p16, x1=xs, x2=ts, x3=groups5, x4=steps)
    # 5-LANE HYBRID (4 NEON lanes in v0..v15 + 1 scalar GPR lane in w0..w15)!
    # Matches BLINCS-0x66 WOTS+ L=35 = 7 x 5 EXACTLY (+25% FREE on AmpereOne's idle integer pipes!)
    e(".globl m0_neon_p16_chain5")
    e(".type m0_neon_p16_chain5, %function")
    e(".p2align 4")
    e("m0_neon_p16_chain5:")
    e("    stp x29, x30, [sp, #-16]!")
    e("    stp d8, d9, [sp, #-64]!")
    e("    stp d10, d11, [sp, #16]")
    e("    stp d12, d13, [sp, #32]")
    e("    stp d14, d15, [sp, #48]")
    e("    stp x19, x20, [sp, #-64]!")
    e("    stp x21, x22, [sp, #16]")
    e("    stp x23, x24, [sp, #32]")
    e("    stp x25, x26, [sp, #48]")
    e("    cbz x3, .Lneon_ch5_done")
    e("    cbz x4, .Lneon_ch5_done")
    e("    mov x19, x0")
    e("    mov x20, x1")
    e("    mov x21, x2")
    e("    mov x22, x3")
    e("    mov x23, x4")
    e("    adrp x9, .Lm0_neon_rot8")
    e("    add x9, x9, :lo12:.Lm0_neon_rot8")
    e("    ldr q20, [x9]")
    e("    adrp x9, .Lm0_neon_iv")
    e("    add x9, x9, :lo12:.Lm0_neon_iv")
    for k in range(4):
        e(f"    ld1r {{v{25 + k}.4s}}, [x9], #4")
    e("    mov x9, x19")
    for k in range(4):
        e(f"    ld1r {{v{21 + k}.4s}}, [x9], #4")
    e("    movi v30.4s, #1")
    e(f"    movi v31.4s, #{FLAGS_M0}")
    e("    sub sp, sp, #16")
    e(".Lneon_ch5_grp:")
    e("    ld4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x20]")
    e("    ld2 {v12.4s, v13.4s}, [x21]")
    e("    mov v29.16b, v12.16b")
    e("    str q13, [sp]")
    e("    ldr x25, [x21, #32]")  # u64 tweak for scalar lane 4
    e("    mov x24, x23")
    e(".Lneon_ch5_step:")
    for k in range(4):
        e(f"    mov v{4 + k}.16b, v{21 + k}.16b")
        e(f"    mov v{8 + k}.16b, v{25 + k}.16b")
    e("    mov v12.16b, v29.16b")
    e("    ldr q13, [sp]")
    e("    movi v14.4s, #0")
    e("    mov v15.16b, v31.16b")
    # Build NEON 4-lane rounds list + 1 scalar GPR lane (lane 4 at [x20, #64]), then interleave!
    neon_r = []
    reg = list(range(16))
    tmps = [16, 17, 18, 19]
    for _ in range(7):
        for step in (COLS, DIAGS):
            for a, b, c, d in step:
                neon_r.append(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{reg[b]}.4s")
            for a, b, c, d in step:
                neon_r.append(f"    eor v{reg[d]}.16b, v{reg[d]}.16b, v{reg[a]}.16b")
            for a, b, c, d in step:
                neon_r.append(f"    rev32 v{reg[d]}.8h, v{reg[d]}.8h")
            for a, b, c, d in step:
                neon_r.append(f"    add v{reg[c]}.4s, v{reg[c]}.4s, v{reg[d]}.4s")
            for a, b, c, d in step:
                neon_r.append(f"    eor v{reg[b]}.16b, v{reg[b]}.16b, v{reg[c]}.16b")
            for idx, (a, b, c, d) in enumerate(step):
                neon_r.append(f"    shl v{tmps[idx]}.4s, v{reg[b]}.4s, #20")
            for idx, (a, b, c, d) in enumerate(step):
                neon_r.append(f"    sri v{tmps[idx]}.4s, v{reg[b]}.4s, #12")
                reg[b], tmps[idx] = tmps[idx], reg[b]
            for a, b, c, d in step:
                neon_r.append(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{reg[b]}.4s")
            for a, b, c, d in step:
                neon_r.append(f"    eor v{reg[d]}.16b, v{reg[d]}.16b, v{reg[a]}.16b")
            for a, b, c, d in step:
                neon_r.append(f"    tbl v{reg[d]}.16b, {{v{reg[d]}.16b}}, v20.16b")
            for a, b, c, d in step:
                neon_r.append(f"    add v{reg[c]}.4s, v{reg[c]}.4s, v{reg[d]}.4s")
            for a, b, c, d in step:
                neon_r.append(f"    eor v{reg[b]}.16b, v{reg[b]}.16b, v{reg[c]}.16b")
            for idx, (a, b, c, d) in enumerate(step):
                neon_r.append(f"    shl v{tmps[idx]}.4s, v{reg[b]}.4s, #25")
            for idx, (a, b, c, d) in enumerate(step):
                neon_r.append(f"    sri v{tmps[idx]}.4s, v{reg[b]}.4s, #7")
                reg[b], tmps[idx] = tmps[idx], reg[b]
    s_regs = [f"w{k}" for k in range(16)]
    int_r = ["    lsr x16, x25, #32"] + aarch64_scalar_m0_insns("x19", "x20", 64, "w25", "w16", s_regs)
    for line in interleave(neon_r, int_r):
        e(line)
    for k in range(4):
        e(f"    eor v{k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    add v29.4s, v29.4s, v30.4s")
    e("    add x25, x25, #1")
    e("    subs x24, x24, #1")
    e("    b.ne .Lneon_ch5_step")
    e("    st4 {v0.4s, v1.4s, v2.4s, v3.4s}, [x20]")
    e("    add x20, x20, #80")   # 5 * 16 B = 80 B
    e("    add x21, x21, #40")   # 5 * 8 B  = 40 B
    e("    subs x22, x22, #1")
    e("    b.ne .Lneon_ch5_grp")
    e("    add sp, sp, #16")
    e(".Lneon_ch5_done:")
    e("    ldp x25, x26, [sp, #48]")
    e("    ldp x23, x24, [sp, #32]")
    e("    ldp x21, x22, [sp, #16]")
    e("    ldp x19, x20, [sp], #64")
    e("    ldp d14, d15, [sp, #48]")
    e("    ldp d12, d13, [sp, #32]")
    e("    ldp d10, d11, [sp, #16]")
    e("    ldp d8, d9, [sp], #64")
    e("    ldp x29, x30, [sp], #16")
    e("    ret")

    e('.section .note.GNU-stack,"",@progbits')
    return "\n".join(out) + "\n"


def main():
    base = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    csrc = os.path.join(base, "csrc")
    os.makedirs(csrc, exist_ok=True)
    for fname, fn in [
        ("m0_avx512_x86_64.S", gen_avx512),
        ("m0_avx2_x86_64.S", gen_avx2),
        ("m0_sme2_aarch64.S", gen_sme2),
        ("m0_neon_aarch64.S", gen_neon),
    ]:
        code = fn()
        path = os.path.join(csrc, fname)
        with open(path, "w") as f:
            f.write(code)
        print(f"Generated {path}: {code.count(chr(10))} lines")


if __name__ == "__main__":
    main()
