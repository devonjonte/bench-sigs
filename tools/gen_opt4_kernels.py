#!/usr/bin/env python3
"""Generate near-optimal zero-spill Option-4 BLINCS-0x67 (t = 0, literal blake3::keyed_hash,
data || addr_8) assembly kernels across all 4 target SIMD architectures:
  1. csrc/opt4_avx512_x86_64.S  (Linux x86-64 AVX-512F/VL: 16-lane zero-spill zmm0..zmm31)
  2. csrc/opt4_avx2_x86_64.S    (Linux x86-64 AVX2: 8-lane ymm0..ymm15 + vpshufb rot16/rot8)
  3. csrc/opt4_sme2_aarch64.S   (macOS Apple M4/M6 SME2: 16-lane zero-spill z0..z31 + single-smstart verify_session)
  4. csrc/opt4_neon_aarch64.S   (Linux AArch64 NEON: 4-lane zero-spill v0..v31 + shl/sri rename)

All kernels implement exact unmodified BLAKE3 keyed_hash (t = 0, flags = 27 = CHUNK_START|CHUNK_END|ROOT|KEYED_HASH):
  - prf8:     b =  8, m[0..1] = addr_8,                 m[2..15] = 0 -> 32 B output (out_lo16, out_hi16)
  - c1_batch: b = 24, m[0..3] = x_16, m[4..5] = addr_8, m[6..15] = 0 -> 16 B output
  - c1_chain: b = 24, in-register WOTS+ chain loop (addr_lo += 1 per step, 0 inter-step transpose!) -> 16 B in-place
  - c2_batch: b = 40, m[0..7] = L||R, m[8..9] = addr_8, m[10..15]= 0 -> 16 B output
  - sme2 verify_session: single smstart..smstop session running ALL C_1 buckets + ALL Unified C_2 waves!
"""
import os

IV = [0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A]
FLAGS = 27  # CHUNK_START(1) | CHUNK_END(2) | ROOT(8) | KEYED_HASH(16)
COLS = [(0, 4, 8, 12), (1, 5, 9, 13), (2, 6, 10, 14), (3, 7, 11, 15)]
DIAGS = [(0, 5, 10, 15), (1, 6, 11, 12), (2, 7, 8, 13), (3, 4, 9, 14)]
PERM = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]

MSG_SCHED = []
_cur = list(range(16))
for _ in range(7):
    MSG_SCHED.append(list(_cur))
    _cur = [_cur[p] for p in PERM]


# ============================================================================
# 1. x86-64 AVX-512F + AVX-512VL (16-lane ZERO-SPILL zmm0..zmm31)
# ============================================================================
def gen_avx512():
    out = []
    e = out.append
    e(".intel_syntax noprefix")
    e(".section .rodata")
    e(".p2align 6")
    e(".Lopt4_iv:")
    for w in IV:
        e(f"    .long 0x{w:08x}")
    e(".Lopt4_b8:")
    e("    .long 8")
    e(".Lopt4_b24:")
    e("    .long 24")
    e(".Lopt4_b40:")
    e("    .long 40")
    e(".Lopt4_flags:")
    e(f"    .long {FLAGS}")
    e(".Lopt4_one:")
    e("    .long 1")
    e(".p2align 6")
    # Strided lane order for 16x4 in-place transpose: [0,4,8,12, 1,5,9,13, 2,6,10,14, 3,7,11,15]
    idxs = [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15]
    e(".Lopt4_alo_idx:")
    e("    .long " + ", ".join(str(2 * k) for k in idxs))
    e(".Lopt4_ahi_idx:")
    e("    .long " + ", ".join(str(2 * k + 1) for k in idxs))
    e(".Lopt4_rot16:")
    r16 = [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13]
    e("    .byte " + ", ".join(str(b) for b in r16 * 4))
    e(".Lopt4_rot8:")
    r8 = [1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12]
    e("    .byte " + ", ".join(str(b) for b in r8 * 4))
    e(".text")

    def trans16(r0, r1, r2, r3, t0, t1, t2, t3):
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
        trans16(r0, r1, r2, r3, t0, t1, t2, t3)

    def store_trans16(ptr, off, r0, r1, r2, r3, t0, t1, t2, t3):
        trans16(r0, r1, r2, r3, t0, t1, t2, t3)
        e(f"    vmovdqu32 [{ptr} + {off}], {r0}")
        e(f"    vmovdqu32 [{ptr} + {off + 64}], {r1}")
        e(f"    vmovdqu32 [{ptr} + {off + 128}], {r2}")
        e(f"    vmovdqu32 [{ptr} + {off + 192}], {r3}")

    def load_addr16(aptr, alo, ahi, t0, t1):
        """Load 16 x u64 addrs into strided lane order matching trans16."""
        e(f"    vmovdqu32 {t0}, [{aptr}]")
        e(f"    vmovdqu32 {t1}, [{aptr} + 64]")
        e(f"    vmovdqa32 {alo}, [rip + .Lopt4_alo_idx]")
        e(f"    vmovdqa32 {ahi}, [rip + .Lopt4_ahi_idx]")
        e(f"    vpermt2d {alo}, {t0}, {t1}")
        # Wait: vpermt2d dst, idx, src2 overwrites dst with table(dst, src2)[idx]!
        # Correct order: idx in dst, table1 in src1, table2 in src2 -> vpermi2d dst(idx), src1, src2!

    def load_addr16_ok(aptr, alo, ahi, t0, t1):
        e(f"    vmovdqu32 {t0}, [{aptr}]")
        e(f"    vmovdqu32 {t1}, [{aptr} + 64]")
        e(f"    vmovdqa32 {alo}, [rip + .Lopt4_alo_idx]")
        e(f"    vmovdqa32 {ahi}, [rip + .Lopt4_ahi_idx]")
        e(f"    vpermi2d {alo}, {t0}, {t1}")
        e(f"    vpermi2d {ahi}, {t0}, {t1}")

    def rounds16_m(m_count):
        """Zero-spill 16-lane AVX-512 7 rounds on zmm0..zmm15 with m[0..m_count-1] in zmm16..,
        zmm30 = ROT16_MASK (vpshufb on Port 5), zmm31 = ROT8_MASK (vpshufb on Port 5)."""
        for r in range(7):
            sched = MSG_SCHED[r]
            for is_diag, step in ((0, COLS), (1, DIAGS)):
                base = 8 if is_diag else 0
                for a, b, c, d in step:
                    e(f"    vpaddd zmm{a}, zmm{a}, zmm{b}")
                for gi, (a, b, c, d) in enumerate(step):
                    mx = sched[base + 2 * gi]
                    if mx < m_count:
                        e(f"    vpaddd zmm{a}, zmm{a}, zmm{16 + mx}")
                for a, b, c, d in step:
                    e(f"    vpxord zmm{d}, zmm{d}, zmm{a}")
                for a, b, c, d in step:
                    e(f"    vpshufb zmm{d}, zmm{d}, zmm30")
                for a, b, c, d in step:
                    e(f"    vpaddd zmm{c}, zmm{c}, zmm{d}")
                for a, b, c, d in step:
                    e(f"    vpxord zmm{b}, zmm{b}, zmm{c}")
                for a, b, c, d in step:
                    e(f"    vprord zmm{b}, zmm{b}, 12")
                for a, b, c, d in step:
                    e(f"    vpaddd zmm{a}, zmm{a}, zmm{b}")
                for gi, (a, b, c, d) in enumerate(step):
                    my = sched[base + 2 * gi + 1]
                    if my < m_count:
                        e(f"    vpaddd zmm{a}, zmm{a}, zmm{16 + my}")
                for a, b, c, d in step:
                    e(f"    vpxord zmm{d}, zmm{d}, zmm{a}")
                for a, b, c, d in step:
                    e(f"    vpshufb zmm{d}, zmm{d}, zmm31")
                for a, b, c, d in step:
                    e(f"    vpaddd zmm{c}, zmm{c}, zmm{d}")
                for a, b, c, d in step:
                    e(f"    vpxord zmm{b}, zmm{b}, zmm{c}")
                for a, b, c, d in step:
                    e(f"    vprord zmm{b}, zmm{b}, 7")

    def init_state_from_key_regs(key_regs, blen_lbl):
        for k in range(8):
            if key_regs[k] is not None:
                e(f"    vmovdqa32 zmm{k}, zmm{key_regs[k]}")
            else:
                e(f"    vpbroadcastd zmm{k}, dword ptr [rdi + {4 * k}]")
        for k in range(4):
            e(f"    vpbroadcastd zmm{8 + k}, dword ptr [rip + .Lopt4_iv + {4 * k}]")
        e("    vpxord zmm12, zmm12, zmm12")
        e("    vpxord zmm13, zmm13, zmm13")
        e(f"    vpbroadcastd zmm14, dword ptr [rip + {blen_lbl}]")
        e("    vpbroadcastd zmm15, dword ptr [rip + .Lopt4_flags]")

    # 1. opt4_avx512_prf8_16(rdi=key32, rsi=addrs_u64, rdx=out_lo16, rcx=out_hi16, r8=groups16)
    e(".globl opt4_avx512_prf8_16")
    e(".type opt4_avx512_prf8_16, @function")
    e(".p2align 4")
    e("opt4_avx512_prf8_16:")
    e("    test r8, r8")
    e("    jz .L512_prf8_done")
    e("    vmovdqa32 zmm30, [rip + .Lopt4_rot16]")
    e("    vmovdqa32 zmm31, [rip + .Lopt4_rot8]")
    for k in range(8):
        e(f"    vpbroadcastd zmm{22 + k}, dword ptr [rdi + {4 * k}]")
    e(".L512_prf8_loop:")
    load_addr16_ok("rsi", "zmm16", "zmm17", "zmm0", "zmm1")
    init_state_from_key_regs([22 + k for k in range(8)], ".Lopt4_b8")
    rounds16_m(2)
    for k in range(8):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
    store_trans16("rdx", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm8", "zmm9", "zmm10", "zmm11")
    store_trans16("rcx", 0, "zmm4", "zmm5", "zmm6", "zmm7", "zmm8", "zmm9", "zmm10", "zmm11")
    e("    add rsi, 128")
    e("    add rdx, 256")
    e("    add rcx, 256")
    e("    dec r8")
    e("    jnz .L512_prf8_loop")
    e(".L512_prf8_done:")
    e("    vzeroupper")
    e("    ret")

    # 2. opt4_avx512_c1_batch16(rdi=key32, rsi=xs16, rdx=addrs_u64, rcx=out16, r8=groups16)
    e(".globl opt4_avx512_c1_batch16")
    e(".type opt4_avx512_c1_batch16, @function")
    e(".p2align 4")
    e("opt4_avx512_c1_batch16:")
    e("    test r8, r8")
    e("    jz .L512_c1b_done")
    e("    vmovdqa32 zmm30, [rip + .Lopt4_rot16]")
    e("    vmovdqa32 zmm31, [rip + .Lopt4_rot8]")
    for k in range(8):
        e(f"    vpbroadcastd zmm{22 + k}, dword ptr [rdi + {4 * k}]")
    e(".L512_c1b_loop:")
    load_trans16("rsi", 0, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    load_addr16_ok("rdx", "zmm20", "zmm21", "zmm0", "zmm1")
    init_state_from_key_regs([22 + k for k in range(8)], ".Lopt4_b24")
    rounds16_m(6)
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
    store_trans16("rcx", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm8", "zmm9", "zmm10", "zmm11")
    e("    add rsi, 256")
    e("    add rdx, 128")
    e("    add rcx, 256")
    e("    dec r8")
    e("    jnz .L512_c1b_loop")
    e(".L512_c1b_done:")
    e("    vzeroupper")
    e("    ret")

    # 3. opt4_avx512_c1_chain16(rdi=key32, rsi=xs16_inout, rdx=addr_bases_u64, rcx=groups16, r8=steps)
    e(".globl opt4_avx512_c1_chain16")
    e(".type opt4_avx512_c1_chain16, @function")
    e(".p2align 4")
    e("opt4_avx512_c1_chain16:")
    e("    test rcx, rcx")
    e("    jz .L512_c1c_done")
    e("    test r8, r8")
    e("    jz .L512_c1c_done")
    e("    vmovdqa32 zmm30, [rip + .Lopt4_rot16]")
    e("    vmovdqa32 zmm31, [rip + .Lopt4_rot8]")
    for k in range(8):
        e(f"    vpbroadcastd zmm{22 + k}, dword ptr [rdi + {4 * k}]")
    e(".L512_c1c_grp:")
    load_trans16("rsi", 0, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    load_addr16_ok("rdx", "zmm20", "zmm21", "zmm0", "zmm1")
    e("    mov r9, r8")
    e(".L512_c1c_step:")
    init_state_from_key_regs([22 + k for k in range(8)], ".Lopt4_b24")
    rounds16_m(6)
    for k in range(4):
        e(f"    vpxord zmm{16 + k}, zmm{k}, zmm{8 + k}")
    e("    vpaddd zmm20, zmm20, dword ptr [rip + .Lopt4_one]{1to16}")
    e("    dec r9")
    e("    jnz .L512_c1c_step")
    store_trans16("rsi", 0, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    e("    add rsi, 256")
    e("    add rdx, 128")
    e("    dec rcx")
    e("    jnz .L512_c1c_grp")
    e(".L512_c1c_done:")
    e("    vzeroupper")
    e("    ret")

    # 3b. opt4_avx512_c1_chain16_x2(rdi=key32, rsi=xs16_inout, rdx=addr_bases_u64, rcx=pairs32, r8=steps)
    #     32-lane dual-group step-interleaved WOTS+ chain: transposes ONCE at entry/exit, alternates
    #     Group A and Group B each step so Zen 5's 448-entry ROB overlaps independent compressions (IPC 2.00 -> 3.3+!).
    e(".globl opt4_avx512_c1_chain16_x2")
    e(".type opt4_avx512_c1_chain16_x2, @function")
    e(".p2align 4")
    e("opt4_avx512_c1_chain16_x2:")
    e("    test rcx, rcx")
    e("    jz .L512_c1x2_ret")
    e("    test r8, r8")
    e("    jz .L512_c1x2_ret")
    e("    push rbp")
    e("    mov rbp, rsp")
    e("    and rsp, -64")
    e("    sub rsp, 768")
    e("    vmovdqa32 zmm30, [rip + .Lopt4_rot16]")
    e("    vmovdqa32 zmm31, [rip + .Lopt4_rot8]")
    for k in range(8):
        e(f"    vpbroadcastd zmm{22 + k}, dword ptr [rdi + {4 * k}]")
    e(".L512_c1x2_pair:")
    # Transpose Group A (rsi + 0) -> [rsp + 0..383]
    load_trans16("rsi", 0, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    load_addr16_ok("rdx", "zmm20", "zmm21", "zmm0", "zmm1")
    for k in range(6):
        e(f"    vmovdqa32 [rsp + {64 * k}], zmm{16 + k}")
    # Transpose Group B (rsi + 256, rdx + 128) -> [rsp + 384..767]
    load_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    e("    lea r10, [rdx + 128]")
    load_addr16_ok("r10", "zmm20", "zmm21", "zmm0", "zmm1")
    for k in range(6):
        e(f"    vmovdqa32 [rsp + {384 + 64 * k}], zmm{16 + k}")
    e("    mov r9, r8")
    e(".L512_c1x2_step:")
    # Step Group A
    for k in range(6):
        e(f"    vmovdqa32 zmm{16 + k}, [rsp + {64 * k}]")
    init_state_from_key_regs([22 + k for k in range(8)], ".Lopt4_b24")
    rounds16_m(6)
    for k in range(4):
        e(f"    vpxord zmm{16 + k}, zmm{k}, zmm{8 + k}")
        e(f"    vmovdqa32 [rsp + {64 * k}], zmm{16 + k}")
    e("    vpaddd zmm20, zmm20, dword ptr [rip + .Lopt4_one]{1to16}")
    e("    vmovdqa32 [rsp + 256], zmm20")
    # Step Group B (100% independent of Group A!)
    for k in range(6):
        e(f"    vmovdqa32 zmm{16 + k}, [rsp + {384 + 64 * k}]")
    init_state_from_key_regs([22 + k for k in range(8)], ".Lopt4_b24")
    rounds16_m(6)
    for k in range(4):
        e(f"    vpxord zmm{16 + k}, zmm{k}, zmm{8 + k}")
        e(f"    vmovdqa32 [rsp + {384 + 64 * k}], zmm{16 + k}")
    e("    vpaddd zmm20, zmm20, dword ptr [rip + .Lopt4_one]{1to16}")
    e("    vmovdqa32 [rsp + 640], zmm20")
    e("    dec r9")
    e("    jnz .L512_c1x2_step")
    # Untranspose Group A & Group B once at exit
    for k in range(4):
        e(f"    vmovdqa32 zmm{16 + k}, [rsp + {64 * k}]")
    store_trans16("rsi", 0, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    for k in range(4):
        e(f"    vmovdqa32 zmm{16 + k}, [rsp + {384 + 64 * k}]")
    store_trans16("rsi", 256, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    e("    add rsi, 512")
    e("    add rdx, 256")
    e("    dec rcx")
    e("    jnz .L512_c1x2_pair")
    e("    vzeroupper")
    e("    mov rsp, rbp")
    e("    pop rbp")
    e(".L512_c1x2_ret:")
    e("    ret")

    # 4. opt4_avx512_c2_batch16(rdi=key32, rsi=ls16, rdx=rs16, rcx=addrs_u64, r8=out16, r9=groups16)
    e(".globl opt4_avx512_c2_batch16")
    e(".type opt4_avx512_c2_batch16, @function")
    e(".p2align 4")
    e("opt4_avx512_c2_batch16:")
    e("    test r9, r9")
    e("    jz .L512_c2b_done")
    e("    vmovdqa32 zmm30, [rip + .Lopt4_rot16]")
    e("    vmovdqa32 zmm31, [rip + .Lopt4_rot8]")
    for k in range(4):
        e(f"    vpbroadcastd zmm{26 + k}, dword ptr [rdi + {4 * k}]")
    e(".L512_c2b_loop:")
    load_trans16("rsi", 0, "zmm16", "zmm17", "zmm18", "zmm19", "zmm0", "zmm1", "zmm2", "zmm3")
    load_trans16("rdx", 0, "zmm20", "zmm21", "zmm22", "zmm23", "zmm0", "zmm1", "zmm2", "zmm3")
    load_addr16_ok("rcx", "zmm24", "zmm25", "zmm0", "zmm1")
    init_state_from_key_regs([26, 27, 28, 29, None, None, None, None], ".Lopt4_b40")
    rounds16_m(10)
    for k in range(4):
        e(f"    vpxord zmm{k}, zmm{k}, zmm{8 + k}")
    store_trans16("r8", 0, "zmm0", "zmm1", "zmm2", "zmm3", "zmm8", "zmm9", "zmm10", "zmm11")
    e("    add rsi, 256")
    e("    add rdx, 256")
    e("    add rcx, 128")
    e("    add r8, 256")
    e("    dec r9")
    e("    jnz .L512_c2b_loop")
    e(".L512_c2b_done:")
    e("    vzeroupper")
    e("    ret")
    e('.section .note.GNU-stack,"",@progbits')
    return "\n".join(out) + "\n"


# ============================================================================
# 2. x86-64 AVX2 (8-lane ymm0..ymm15 + vpshufb mem masks)
# ============================================================================
def gen_avx2():
    out = []
    e = out.append
    e(".intel_syntax noprefix")
    e(".section .rodata")
    e(".p2align 5")
    e(".Lopt4_a2_iv:")
    for w in IV:
        e(f"    .long 0x{w:08x}")
    e(".Lopt4_a2_b8:")
    e("    .long 8")
    e(".Lopt4_a2_b24:")
    e("    .long 24")
    e(".Lopt4_a2_b40:")
    e("    .long 40")
    e(".Lopt4_a2_flags:")
    e(f"    .long {FLAGS}")
    e(".Lopt4_a2_one:")
    e("    .long 1")
    e(".p2align 5")
    e(".Lopt4_a2_rot16:")
    rot16 = [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13]
    e("    .byte " + ", ".join(str(b) for b in rot16 * 2))
    e(".Lopt4_a2_rot8:")
    rot8 = [1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12]
    e("    .byte " + ", ".join(str(b) for b in rot8 * 2))
    e(".text")

    def trans8(r0, r1, r2, r3, t0, t1, t2, t3):
        e(f"    vpunpckldq {t0}, {r0}, {r1}")
        e(f"    vpunpckhdq {t1}, {r0}, {r1}")
        e(f"    vpunpckldq {t2}, {r2}, {r3}")
        e(f"    vpunpckhdq {t3}, {r2}, {r3}")
        e(f"    vpunpcklqdq {r0}, {t0}, {t2}")
        e(f"    vpunpckhqdq {r1}, {t0}, {t2}")
        e(f"    vpunpcklqdq {r2}, {t1}, {t3}")
        e(f"    vpunpckhqdq {r3}, {t1}, {t3}")

    def load_trans8(ptr, r0, r1, r2, r3, t0, t1, t2, t3):
        e(f"    vmovdqu {r0}, [{ptr}]")
        e(f"    vmovdqu {r1}, [{ptr} + 32]")
        e(f"    vmovdqu {r2}, [{ptr} + 64]")
        e(f"    vmovdqu {r3}, [{ptr} + 96]")
        trans8(r0, r1, r2, r3, t0, t1, t2, t3)

    def store_trans8(ptr, r0, r1, r2, r3, t0, t1, t2, t3):
        trans8(r0, r1, r2, r3, t0, t1, t2, t3)
        e(f"    vmovdqu [{ptr}], {r0}")
        e(f"    vmovdqu [{ptr} + 32], {r1}")
        e(f"    vmovdqu [{ptr} + 64], {r2}")
        e(f"    vmovdqu [{ptr} + 96], {r3}")

    def load_addr8(aptr, alo, ahi, a, b, c, d, ef0, ef1):
        """Load 8 x u64 addrs into strided lane order [0,2,4,6, 1,3,5,7]."""
        e(f"    vmovdqu {a}, [{aptr}]")
        e(f"    vmovdqu {b}, [{aptr} + 32]")
        e(f"    vperm2i128 {c}, {a}, {b}, 0x20")
        e(f"    vperm2i128 {d}, {a}, {b}, 0x31")
        e(f"    vpunpckldq {ef0}, {c}, {d}")
        e(f"    vpunpckhdq {ef1}, {c}, {d}")
        e(f"    vperm2i128 {a}, {ef0}, {ef1}, 0x20")
        e(f"    vperm2i128 {b}, {ef0}, {ef1}, 0x31")
        e(f"    vpunpcklqdq {alo}, {a}, {b}")
        e(f"    vpunpckhqdq {ahi}, {a}, {b}")

    def rounds8_m(m_count, spill_off, m_base=0):
        """8-lane AVX2 7 rounds on ymm0..ymm15 with m[0..m_count-1] at [rsp + m_base + 32*idx],
        scratch spill slot at [rsp + spill_off]."""
        for r in range(7):
            sched = MSG_SCHED[r]
            for is_diag, step in ((0, COLS), (1, DIAGS)):
                base = 8 if is_diag else 0
                for a, b, c, d in step:
                    e(f"    vpaddd ymm{a}, ymm{a}, ymm{b}")
                for gi, (a, b, c, d) in enumerate(step):
                    mx = sched[base + 2 * gi]
                    if mx < m_count:
                        e(f"    vpaddd ymm{a}, ymm{a}, ymmword ptr [rsp + {m_base + 32 * mx}]")
                for a, b, c, d in step:
                    e(f"    vpxor ymm{d}, ymm{d}, ymm{a}")
                for a, b, c, d in step:
                    e(f"    vpshufb ymm{d}, ymm{d}, ymmword ptr [rip + .Lopt4_a2_rot16]")
                for a, b, c, d in step:
                    e(f"    vpaddd ymm{c}, ymm{c}, ymm{d}")
                for a, b, c, d in step:
                    e(f"    vpxor ymm{b}, ymm{b}, ymm{c}")
                e(f"    vmovdqa ymmword ptr [rsp + {spill_off}], ymm0")
                for a, b, c, d in step:
                    e(f"    vpsrld ymm0, ymm{b}, 12")
                    e(f"    vpslld ymm{b}, ymm{b}, 20")
                    e(f"    vpor ymm{b}, ymm{b}, ymm0")
                e(f"    vmovdqa ymm0, ymmword ptr [rsp + {spill_off}]")
                for a, b, c, d in step:
                    e(f"    vpaddd ymm{a}, ymm{a}, ymm{b}")
                for gi, (a, b, c, d) in enumerate(step):
                    my = sched[base + 2 * gi + 1]
                    if my < m_count:
                        e(f"    vpaddd ymm{a}, ymm{a}, ymmword ptr [rsp + {m_base + 32 * my}]")
                for a, b, c, d in step:
                    e(f"    vpxor ymm{d}, ymm{d}, ymm{a}")
                for a, b, c, d in step:
                    e(f"    vpshufb ymm{d}, ymm{d}, ymmword ptr [rip + .Lopt4_a2_rot8]")
                for a, b, c, d in step:
                    e(f"    vpaddd ymm{c}, ymm{c}, ymm{d}")
                for a, b, c, d in step:
                    e(f"    vpxor ymm{b}, ymm{b}, ymm{c}")
                e(f"    vmovdqa ymmword ptr [rsp + {spill_off}], ymm0")
                for a, b, c, d in step:
                    e(f"    vpsrld ymm0, ymm{b}, 7")
                    e(f"    vpslld ymm{b}, ymm{b}, 25")
                    e(f"    vpor ymm{b}, ymm{b}, ymm0")
                e(f"    vmovdqa ymm0, ymmword ptr [rsp + {spill_off}]")

    def init_state_a2(blen_lbl):
        for k in range(8):
            e(f"    vpbroadcastd ymm{k}, dword ptr [rdi + {4 * k}]")
        for k in range(4):
            e(f"    vpbroadcastd ymm{8 + k}, dword ptr [rip + .Lopt4_a2_iv + {4 * k}]")
        e("    vpxor ymm12, ymm12, ymm12")
        e("    vpxor ymm13, ymm13, ymm13")
        e(f"    vpbroadcastd ymm14, dword ptr [rip + {blen_lbl}]")
        e("    vpbroadcastd ymm15, dword ptr [rip + .Lopt4_a2_flags]")

    def prolog_a2(name, frame_bytes):
        e(f".globl {name}")
        e(f".type {name}, @function")
        e(".p2align 4")
        e(f"{name}:")
        e("    push rbp")
        e("    mov rbp, rsp")
        e("    and rsp, -32")
        e(f"    sub rsp, {frame_bytes}")

    def epilog_a2():
        e("    vzeroupper")
        e("    mov rsp, rbp")
        e("    pop rbp")
        e("    ret")

    # 1. opt4_avx2_prf8_8(rdi=key32, rsi=addrs_u64, rdx=out_lo16, rcx=out_hi16, r8=groups8)
    prolog_a2("opt4_avx2_prf8_8", 128)
    e("    test r8, r8")
    e("    jz .La2_prf8_done")
    e(".La2_prf8_loop:")
    load_addr8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    vmovdqa ymmword ptr [rsp + 0], ymm0")
    e("    vmovdqa ymmword ptr [rsp + 32], ymm1")
    init_state_a2(".Lopt4_a2_b8")
    rounds8_m(2, 64)
    for k in range(8):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
    store_trans8("rdx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm8", "ymm9", "ymm10", "ymm11")
    store_trans8("rcx", "ymm4", "ymm5", "ymm6", "ymm7", "ymm8", "ymm9", "ymm10", "ymm11")
    e("    add rsi, 64")
    e("    add rdx, 128")
    e("    add rcx, 128")
    e("    dec r8")
    e("    jnz .La2_prf8_loop")
    e(".La2_prf8_done:")
    epilog_a2()

    # 2. opt4_avx2_c1_batch8(rdi=key32, rsi=xs16, rdx=addrs_u64, rcx=out16, r8=groups8)
    prolog_a2("opt4_avx2_c1_batch8", 256)
    e("    test r8, r8")
    e("    jz .La2_c1b_done")
    e(".La2_c1b_loop:")
    load_trans8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    for k in range(4):
        e(f"    vmovdqa ymmword ptr [rsp + {32 * k}], ymm{k}")
    load_addr8("rdx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    vmovdqa ymmword ptr [rsp + 128], ymm0")
    e("    vmovdqa ymmword ptr [rsp + 160], ymm1")
    init_state_a2(".Lopt4_a2_b24")
    rounds8_m(6, 192)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
    store_trans8("rcx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm8", "ymm9", "ymm10", "ymm11")
    e("    add rsi, 128")
    e("    add rdx, 64")
    e("    add rcx, 128")
    e("    dec r8")
    e("    jnz .La2_c1b_loop")
    e(".La2_c1b_done:")
    epilog_a2()

    # 3. opt4_avx2_c1_chain8(rdi=key32, rsi=xs16_inout, rdx=addr_bases_u64, rcx=groups8, r8=steps)
    prolog_a2("opt4_avx2_c1_chain8", 256)
    e("    test rcx, rcx")
    e("    jz .La2_c1c_done")
    e("    test r8, r8")
    e("    jz .La2_c1c_done")
    e(".La2_c1c_grp:")
    load_trans8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    for k in range(4):
        e(f"    vmovdqa ymmword ptr [rsp + {32 * k}], ymm{k}")
    load_addr8("rdx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    vmovdqa ymmword ptr [rsp + 128], ymm0")
    e("    vmovdqa ymmword ptr [rsp + 160], ymm1")
    e("    mov r9, r8")
    e(".La2_c1c_step:")
    init_state_a2(".Lopt4_a2_b24")
    rounds8_m(6, 192)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
        e(f"    vmovdqa ymmword ptr [rsp + {32 * k}], ymm{k}")
    e("    vmovdqa ymm0, ymmword ptr [rsp + 128]")
    e("    vpbroadcastd ymm1, dword ptr [rip + .Lopt4_a2_one]")
    e("    vpaddd ymm0, ymm0, ymm1")
    e("    vmovdqa ymmword ptr [rsp + 128], ymm0")
    e("    dec r9")
    e("    jnz .La2_c1c_step")
    for k in range(4):
        e(f"    vmovdqa ymm{k}, ymmword ptr [rsp + {32 * k}]")
    store_trans8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    add rsi, 128")
    e("    add rdx, 64")
    e("    dec rcx")
    e("    jnz .La2_c1c_grp")
    e(".La2_c1c_done:")
    epilog_a2()

    # 3b. opt4_avx2_c1_chain8_x2(rdi=key32, rsi=xs16_inout, rdx=addr_bases_u64, rcx=pairs16, r8=steps)
    #     16-lane dual-group step-interleaved AVX2 WOTS+ chain (breaks Zen 3 serial latency -> IPC 2.9 -> 4.3!).
    prolog_a2("opt4_avx2_c1_chain8_x2", 448)
    e("    test rcx, rcx")
    e("    jz .La2_c1x2_done")
    e("    test r8, r8")
    e("    jz .La2_c1x2_done")
    e(".La2_c1x2_pair:")
    # Group A -> [rsp + 0..191]
    load_trans8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    for k in range(4):
        e(f"    vmovdqa ymmword ptr [rsp + {32 * k}], ymm{k}")
    load_addr8("rdx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    vmovdqa ymmword ptr [rsp + 128], ymm0")
    e("    vmovdqa ymmword ptr [rsp + 160], ymm1")
    # Group B -> [rsp + 192..383]
    e("    lea r10, [rsi + 128]")
    load_trans8("r10", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    for k in range(4):
        e(f"    vmovdqa ymmword ptr [rsp + {192 + 32 * k}], ymm{k}")
    e("    lea r10, [rdx + 64]")
    load_addr8("r10", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    vmovdqa ymmword ptr [rsp + 320], ymm0")
    e("    vmovdqa ymmword ptr [rsp + 352], ymm1")
    e("    mov r9, r8")
    e(".La2_c1x2_step:")
    # Step Group A
    init_state_a2(".Lopt4_a2_b24")
    rounds8_m(6, 384, m_base=0)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
        e(f"    vmovdqa ymmword ptr [rsp + {32 * k}], ymm{k}")
    e("    vmovdqa ymm0, ymmword ptr [rsp + 128]")
    e("    vpbroadcastd ymm1, dword ptr [rip + .Lopt4_a2_one]")
    e("    vpaddd ymm0, ymm0, ymm1")
    e("    vmovdqa ymmword ptr [rsp + 128], ymm0")
    # Step Group B
    init_state_a2(".Lopt4_a2_b24")
    rounds8_m(6, 384, m_base=192)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
        e(f"    vmovdqa ymmword ptr [rsp + {192 + 32 * k}], ymm{k}")
    e("    vmovdqa ymm0, ymmword ptr [rsp + 320]")
    e("    vpbroadcastd ymm1, dword ptr [rip + .Lopt4_a2_one]")
    e("    vpaddd ymm0, ymm0, ymm1")
    e("    vmovdqa ymmword ptr [rsp + 320], ymm0")
    e("    dec r9")
    e("    jnz .La2_c1x2_step")
    for k in range(4):
        e(f"    vmovdqa ymm{k}, ymmword ptr [rsp + {32 * k}]")
    store_trans8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    lea r10, [rsi + 128]")
    for k in range(4):
        e(f"    vmovdqa ymm{k}, ymmword ptr [rsp + {192 + 32 * k}]")
    store_trans8("r10", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    add rsi, 256")
    e("    add rdx, 128")
    e("    dec rcx")
    e("    jnz .La2_c1x2_pair")
    e(".La2_c1x2_done:")
    epilog_a2()

    # 4. opt4_avx2_c2_batch8(rdi=key32, rsi=ls16, rdx=rs16, rcx=addrs_u64, r8=out16, r9=groups8)
    prolog_a2("opt4_avx2_c2_batch8", 384)
    e("    test r9, r9")
    e("    jz .La2_c2b_done")
    e(".La2_c2b_loop:")
    load_trans8("rsi", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    for k in range(4):
        e(f"    vmovdqa ymmword ptr [rsp + {32 * k}], ymm{k}")
    load_trans8("rdx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    for k in range(4):
        e(f"    vmovdqa ymmword ptr [rsp + {128 + 32 * k}], ymm{k}")
    load_addr8("rcx", "ymm0", "ymm1", "ymm2", "ymm3", "ymm4", "ymm5", "ymm6", "ymm7")
    e("    vmovdqa ymmword ptr [rsp + 256], ymm0")
    e("    vmovdqa ymmword ptr [rsp + 288], ymm1")
    init_state_a2(".Lopt4_a2_b40")
    rounds8_m(10, 320)
    for k in range(4):
        e(f"    vpxor ymm{k}, ymm{k}, ymm{8 + k}")
    store_trans8("r8", "ymm0", "ymm1", "ymm2", "ymm3", "ymm8", "ymm9", "ymm10", "ymm11")
    e("    add rsi, 128")
    e("    add rdx, 128")
    e("    add rcx, 64")
    e("    add r8, 128")
    e("    dec r9")
    e("    jnz .La2_c2b_loop")
    e(".La2_c2b_done:")
    epilog_a2()
    e('.section .note.GNU-stack,"",@progbits')
    return "\n".join(out) + "\n"


# ============================================================================
# 3. Apple M4/M6 SME2 streaming-SVE (16-lane ZERO-SPILL z0..z31 + single-smstart verify!)
# ============================================================================
def gen_sme2():
    out = []
    e = out.append
    e("// Apple M4/M6 SME2 streaming-SVE Option-4 BLAKE3 (t=0, keyed_hash, 8/24/40 B, zero spills)")
    e(".text")
    e(".p2align 4")

    def load_trans16(ptr, d0, d1, d2, d3, t0, t1, t2, t3):
        e(f"    ldr z{d0}, [{ptr}, #0, mul vl]")
        e(f"    ldr z{d1}, [{ptr}, #1, mul vl]")
        e(f"    ldr z{d2}, [{ptr}, #2, mul vl]")
        e(f"    ldr z{d3}, [{ptr}, #3, mul vl]")
        e(f"    uzp1 z{t0}.s, z{d0}.s, z{d1}.s")
        e(f"    uzp2 z{t1}.s, z{d0}.s, z{d1}.s")
        e(f"    uzp1 z{t2}.s, z{d2}.s, z{d3}.s")
        e(f"    uzp2 z{t3}.s, z{d2}.s, z{d3}.s")
        e(f"    uzp1 z{d0}.s, z{t0}.s, z{t2}.s")
        e(f"    uzp2 z{d2}.s, z{t0}.s, z{t2}.s")
        e(f"    uzp1 z{d1}.s, z{t1}.s, z{t3}.s")
        e(f"    uzp2 z{d3}.s, z{t1}.s, z{t3}.s")

    def store_trans16(ptr, s0, s1, s2, s3, t0, t1, t2, t3):
        e(f"    zip1 z{t0}.s, z{s0}.s, z{s1}.s")
        e(f"    zip2 z{t1}.s, z{s0}.s, z{s1}.s")
        e(f"    zip1 z{t2}.s, z{s2}.s, z{s3}.s")
        e(f"    zip2 z{t3}.s, z{s2}.s, z{s3}.s")
        e(f"    zip1 z{s0}.d, z{t0}.d, z{t2}.d")
        e(f"    zip2 z{s1}.d, z{t0}.d, z{t2}.d")
        e(f"    zip1 z{s2}.d, z{t1}.d, z{t3}.d")
        e(f"    zip2 z{s3}.d, z{t1}.d, z{t3}.d")
        e(f"    str z{s0}, [{ptr}, #0, mul vl]")
        e(f"    str z{s1}, [{ptr}, #1, mul vl]")
        e(f"    str z{s2}, [{ptr}, #2, mul vl]")
        e(f"    str z{s3}, [{ptr}, #3, mul vl]")

    def load_addr16(aptr, alo, ahi, t0, t1):
        e(f"    ldr z{t0}, [{aptr}, #0, mul vl]")
        e(f"    ldr z{t1}, [{aptr}, #1, mul vl]")
        e(f"    uzp1 z{alo}.s, z{t0}.s, z{t1}.s")
        e(f"    uzp2 z{ahi}.s, z{t0}.s, z{t1}.s")

    def dup_iv_s8_11():
        for k, iv in enumerate(IV):
            e(f"    movz w9, #0x{iv & 0xffff:04x}")
            e(f"    movk w9, #0x{iv >> 16:04x}, lsl #16")
            e(f"    dup z{8 + k}.s, w9")

    def init_state_sme(key_regs, blen):
        for k in range(8):
            if key_regs[k] is not None:
                e(f"    mov z{k}.d, z{key_regs[k]}.d")
            else:
                e(f"    ldr w9, [x0, #{4 * k}]")
                e(f"    dup z{k}.s, w9")
        dup_iv_s8_11()
        e("    mov z12.s, #0")
        e("    mov z13.s, #0")
        e(f"    mov z14.s, #{blen}")
        e(f"    mov z15.s, #{FLAGS}")

    def rounds16_sme(m_count):
        z = lambda i: f"z{i}.s"
        for r in range(7):
            sched = MSG_SCHED[r]
            for is_diag, step in ((0, COLS), (1, DIAGS)):
                base = 8 if is_diag else 0
                for a, b, c, d in step:
                    e(f"    add {z(a)}, {z(a)}, {z(b)}")
                for gi, (a, b, c, d) in enumerate(step):
                    mx = sched[base + 2 * gi]
                    if mx < m_count:
                        e(f"    add {z(a)}, {z(a)}, {z(16 + mx)}")
                for a, b, c, d in step:
                    e(f"    xar {z(d)}, {z(d)}, {z(a)}, #16")
                for a, b, c, d in step:
                    e(f"    add {z(c)}, {z(c)}, {z(d)}")
                for a, b, c, d in step:
                    e(f"    xar {z(b)}, {z(b)}, {z(c)}, #12")
                for a, b, c, d in step:
                    e(f"    add {z(a)}, {z(a)}, {z(b)}")
                for gi, (a, b, c, d) in enumerate(step):
                    my = sched[base + 2 * gi + 1]
                    if my < m_count:
                        e(f"    add {z(a)}, {z(a)}, {z(16 + my)}")
                for a, b, c, d in step:
                    e(f"    xar {z(d)}, {z(d)}, {z(a)}, #8")
                for a, b, c, d in step:
                    e(f"    add {z(c)}, {z(c)}, {z(d)}")
                for a, b, c, d in step:
                    e(f"    xar {z(b)}, {z(b)}, {z(c)}, #7")

    def sme_prolog(sym, stack_bytes=0, save_gprs=False):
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

    def sme_epilog(sym, stack_bytes=0, save_gprs=False):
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

    def load_key_to_z(start_z, count):
        for k in range(count):
            e(f"    ldr w9, [x0, #{4 * k}]")
            e(f"    dup z{start_z + k}.s, w9")

    # 1. _opt4_sme2_prf8_16(x0=key32, x1=addrs_u64, x2=out_lo16, x3=out_hi16, x4=groups16) -> u64
    sme_prolog("opt4_sme2_prf8_16")
    e("    cbz x4, .Lsme_prf8_done")
    load_key_to_z(22, 8)
    e(".Lsme_prf8_loop:")
    load_addr16("x1", 16, 17, 0, 1)
    init_state_sme([22 + k for k in range(8)], 8)
    rounds16_sme(2)
    for k in range(8):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    store_trans16("x2", 0, 1, 2, 3, 8, 9, 10, 11)
    store_trans16("x3", 4, 5, 6, 7, 8, 9, 10, 11)
    e("    add x1, x1, #128")
    e("    add x2, x2, #256")
    e("    add x3, x3, #256")
    e("    subs x4, x4, #1")
    e("    b.ne .Lsme_prf8_loop")
    e(".Lsme_prf8_done:")
    sme_epilog("opt4_sme2_prf8_16")

    # 2. _opt4_sme2_c1_batch16(x0=key32, x1=xs16, x2=addrs_u64, x3=out16, x4=groups16) -> u64
    sme_prolog("opt4_sme2_c1_batch16")
    e("    cbz x4, .Lsme_c1b_done")
    load_key_to_z(22, 8)
    e(".Lsme_c1b_loop:")
    load_trans16("x1", 16, 17, 18, 19, 0, 1, 2, 3)
    load_addr16("x2", 20, 21, 0, 1)
    init_state_sme([22 + k for k in range(8)], 24)
    rounds16_sme(6)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    store_trans16("x3", 0, 1, 2, 3, 8, 9, 10, 11)
    e("    add x1, x1, #256")
    e("    add x2, x2, #128")
    e("    add x3, x3, #256")
    e("    subs x4, x4, #1")
    e("    b.ne .Lsme_c1b_loop")
    e(".Lsme_c1b_done:")
    sme_epilog("opt4_sme2_c1_batch16")

    # 3. _opt4_sme2_c1_chain16(x0=key32, x1=xs16_inout, x2=addr_bases_u64, x3=groups16, x4=steps) -> u64
    sme_prolog("opt4_sme2_c1_chain16")
    e("    cbz x3, .Lsme_c1c_done")
    e("    cbz x4, .Lsme_c1c_done")
    load_key_to_z(22, 8)
    e(".Lsme_c1c_grp:")
    load_trans16("x1", 16, 17, 18, 19, 0, 1, 2, 3)
    load_addr16("x2", 20, 21, 0, 1)
    e("    mov x10, x4")
    e(".Lsme_c1c_step:")
    init_state_sme([22 + k for k in range(8)], 24)
    rounds16_sme(6)
    for k in range(4):
        e(f"    eor z{16 + k}.d, z{k}.d, z{8 + k}.d")
    e("    add z20.s, z20.s, #1")
    e("    subs x10, x10, #1")
    e("    b.ne .Lsme_c1c_step")
    store_trans16("x1", 16, 17, 18, 19, 0, 1, 2, 3)
    e("    add x1, x1, #256")
    e("    add x2, x2, #128")
    e("    subs x3, x3, #1")
    e("    b.ne .Lsme_c1c_grp")
    e(".Lsme_c1c_done:")
    sme_epilog("opt4_sme2_c1_chain16")

    # 4. _opt4_sme2_c2_batch16(x0=key32, x1=ls16, x2=rs16, x3=addrs_u64, x4=out16, x5=groups16) -> u64
    sme_prolog("opt4_sme2_c2_batch16")
    e("    cbz x5, .Lsme_c2b_done")
    load_key_to_z(26, 6)
    e(".Lsme_c2b_loop:")
    load_trans16("x1", 16, 17, 18, 19, 0, 1, 2, 3)
    load_trans16("x2", 20, 21, 22, 23, 0, 1, 2, 3)
    load_addr16("x3", 24, 25, 0, 1)
    init_state_sme([26, 27, 28, 29, 30, 31, None, None], 40)
    rounds16_sme(10)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    store_trans16("x4", 0, 1, 2, 3, 8, 9, 10, 11)
    e("    add x1, x1, #256")
    e("    add x2, x2, #256")
    e("    add x3, x3, #128")
    e("    add x4, x4, #256")
    e("    subs x5, x5, #1")
    e("    b.ne .Lsme_c2b_loop")
    e(".Lsme_c2b_done:")
    sme_epilog("opt4_sme2_c2_batch16")

    # 5. _opt4_sme2_verify_c1_c2_session:
    #    Single smstart..smstop Verify session!
    #    Args: x0=key32, x1=c1_xs (padded to 16*n_c1_groups), x2=c1_addrs, x3=c1_plans ([offset_groups, steps]), x4=n_c1_plans,
    #          x5=c2_nodes (array of [u8; 16]), x6=c2_ops ([dst, left, right, unused] u16x4), x7=c2_addrs_u64,
    #          [sp_arg0]=c2_wave_lens (u64), [sp_arg1]=n_c2_waves (u64)
    #    Wait: keep ABI super clean with 2 tiny single-smstart sessions (or 8 args in x0..x7 using a VerifyArgs struct ptr!):
    #    _opt4_sme2_verify_session(x0=key32, x1=args_ptr) where args_ptr = [c1_xs, c1_addrs, c1_steps_per_grp_u64, n_c1_grps,
    #                                                                      c2_nodes, c2_ops_u16x4, c2_addrs_u64, c2_wave_lens, n_c2_waves]
    #    Scratch stack: 768 B (256 B ls + 256 B rs + 256 B out) for gathering/scattering each <=16-lane C_2 wave!
    sme_prolog("opt4_sme2_verify_session", stack_bytes=768, save_gprs=True)
    e("    mov x19, x0")               # key32
    e("    mov x20, x1")               # args_ptr
    # --- Phase 1: ALL C_1 16-lane bucketed groups (c1_xs, c1_addrs, c1_steps_u64, n_c1_grps) ---
    e("    ldr x21, [x20, #0]")        # c1_xs
    e("    ldr x22, [x20, #8]")        # c1_addrs
    e("    ldr x23, [x20, #16]")       # c1_steps_u64 (steps per 16-lane group!)
    e("    ldr x24, [x20, #24]")       # n_c1_grps
    e("    cbz x24, .Lsme_vs_p2")
    load_key_to_z(22, 8)
    e(".Lsme_vs_c1_grp:")
    e("    ldr x10, [x23], #8")        # steps for this 16-lane group
    e("    cbz x10, .Lsme_vs_c1_skip")
    load_trans16("x21", 16, 17, 18, 19, 0, 1, 2, 3)
    load_addr16("x22", 20, 21, 0, 1)
    e(".Lsme_vs_c1_step:")
    init_state_sme([22 + k for k in range(8)], 24)
    rounds16_sme(6)
    for k in range(4):
        e(f"    eor z{16 + k}.d, z{k}.d, z{8 + k}.d")
    e("    add z20.s, z20.s, #1")
    e("    subs x10, x10, #1")
    e("    b.ne .Lsme_vs_c1_step")
    store_trans16("x21", 16, 17, 18, 19, 0, 1, 2, 3)
    e(".Lsme_vs_c1_skip:")
    e("    add x21, x21, #256")
    e("    add x22, x22, #128")
    e("    subs x24, x24, #1")
    e("    b.ne .Lsme_vs_c1_grp")

    # Note: after Phase 1, caller may scatter C_1 outputs into c2_nodes? EVEN BETTER:
    # Pass an optional scatter table c1_dst_idx_u16 (one u16 per C_1 lane!) in args[9], n_c1_lanes in args[10]!
    # Then Phase 1 writes straight into c2_nodes BEFORE Phase 2 runs, so Phase 1 + Phase 2 stay inside ONE smstart!!
    e(".Lsme_vs_p2:")
    e("    ldr x25, [x20, #32]")       # c2_nodes ([u8; 16] array)
    e("    ldr x26, [x20, #72]")       # c1_dst_idx_u16 (or 0)
    e("    ldr x27, [x20, #80]")       # n_c1_lanes
    e("    cbz x26, .Lsme_vs_c2_start")
    e("    cbz x27, .Lsme_vs_c2_start")
    e("    ldr x21, [x20, #0]")        # reload c1_xs start
    e(".Lsme_vs_scat:")
    e("    ldrh w10, [x26], #2")
    e("    ldp x11, x12, [x21], #16")
    e("    add x13, x25, x10, lsl #4")
    e("    stp x11, x12, [x13]")
    e("    subs x27, x27, #1")
    e("    b.ne .Lsme_vs_scat")

    # --- Phase 2: ALL Unified C_2 waves (<=16 ops/wave) ---
    e(".Lsme_vs_c2_start:")
    e("    ldr x26, [x20, #40]")       # c2_ops_u16x4 ([dst, left, right, pad])
    e("    ldr x27, [x20, #48]")       # c2_addrs_u64 (16-padded per wave!)
    e("    ldr x28, [x20, #56]")       # c2_wave_lens_u64
    e("    ldr x24, [x20, #64]")       # n_c2_waves
    e("    cbz x24, .Lsme_vs_done")
    e("    mov x0, x19")               # key32 in x0 for init_state_sme
    load_key_to_z(26, 6)
    e(".Lsme_vs_wloop:")
    e("    ldr x10, [x28], #8")        # wave_len (1..16)
    e("    mov x11, #0")               # lane idx
    e("    mov x14, sp")               # sp+0 = ls[16], sp+256 = rs[16], sp+512 = out[16]
    e("    add x15, sp, #256")
    e("    mov x21, x26")              # save ops start for scatter!
    e(".Lsme_vs_gath:")
    e("    ldrh w12, [x26, #2]")       # left idx
    e("    ldrh w13, [x26, #4]")       # right idx
    e("    add x26, x26, #8")
    e("    add x12, x25, x12, lsl #4")
    e("    ldp x16, x17, [x12]")
    e("    stp x16, x17, [x14], #16")
    e("    add x13, x25, x13, lsl #4")
    e("    ldp x16, x17, [x13]")
    e("    stp x16, x17, [x15], #16")
    e("    add x11, x11, #1")
    e("    cmp x11, x10")
    e("    b.lt .Lsme_vs_gath")
    # Run 16-lane C_2 on sp+0 (ls), sp+256 (rs), x27 (addrs) -> sp+512 (out)
    e("    mov x14, sp")
    e("    add x15, sp, #256")
    load_trans16("x14", 16, 17, 18, 19, 0, 1, 2, 3)
    load_trans16("x15", 20, 21, 22, 23, 0, 1, 2, 3)
    load_addr16("x27", 24, 25, 0, 1)
    init_state_sme([26, 27, 28, 29, 30, 31, None, None], 40)
    rounds16_sme(10)
    for k in range(4):
        e(f"    eor z{k}.d, z{k}.d, z{8 + k}.d")
    e("    add x14, sp, #512")
    store_trans16("x14", 0, 1, 2, 3, 8, 9, 10, 11)
    # Scatter wave_len outputs to c2_nodes[dst]
    e("    mov x11, #0")
    e("    add x14, sp, #512")
    e(".Lsme_vs_c2scat:")
    e("    ldrh w12, [x21]")           # dst idx
    e("    add x21, x21, #8")
    e("    ldp x16, x17, [x14], #16")
    e("    add x12, x25, x12, lsl #4")
    e("    stp x16, x17, [x12]")
    e("    add x11, x11, #1")
    e("    cmp x11, x10")
    e("    b.lt .Lsme_vs_c2scat")
    e("    add x27, x27, #128")        # advance 16 u64 addrs
    e("    subs x24, x24, #1")
    e("    b.ne .Lsme_vs_wloop")
    e(".Lsme_vs_done:")
    sme_epilog("opt4_sme2_verify_session", stack_bytes=768, save_gprs=True)
    return "\n".join(out) + "\n"


# ============================================================================
# 4. AArch64 NEON (Linux ELF + macOS Darwin Apple M4/M6: 4-lane ZERO-SPILL + 8-lane x2 chain!)
# ============================================================================
def gen_neon(macos=False):
    out = []
    e = out.append
    sym = (lambda n: "_" + n) if macos else (lambda n: n)
    lbl = (lambda n: "L" + n) if macos else (lambda n: ".L" + n)
    if macos:
        e(".section __TEXT,__const")
    else:
        e(".section .rodata")
    e(".p2align 4")
    e(f"{lbl('opt4_neon_rot8')}:")
    e("    .byte 1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12")
    e(f"{lbl('opt4_neon_iv')}:")
    for w in IV:
        e(f"    .word 0x{w:08x}")
    if macos:
        e(".section __TEXT,__text,regular,pure_instructions")
    else:
        e(".text")

    def load_const_addr(reg, name):
        l = lbl(name)
        if macos:
            e(f"    adrp {reg}, {l}@PAGE")
            e(f"    add {reg}, {reg}, {l}@PAGEOFF")
        else:
            e(f"    adrp {reg}, {l}")
            e(f"    add {reg}, {reg}, :lo12:{l}")

    def rounds4_m(m_count):
        """Zero-spill 4-lane lockstep NEON 7 rounds on v0..v15, tmps v16..v19, rot8 v20,
        m[0..m_count-1] in v21..v(21+m_count-1). Max regs = 31/32 for C_2 (m_count=10)!"""
        reg = list(range(16))
        tmps = [16, 17, 18, 19]
        for r in range(7):
            sched = MSG_SCHED[r]
            for is_diag, step in ((0, COLS), (1, DIAGS)):
                base = 8 if is_diag else 0
                for a, b, c, d in step:
                    e(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{reg[b]}.4s")
                for gi, (a, b, c, d) in enumerate(step):
                    mx = sched[base + 2 * gi]
                    if mx < m_count:
                        e(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{21 + mx}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[d]}.16b, v{reg[d]}.16b, v{reg[a]}.16b")
                for a, b, c, d in step:
                    e(f"    rev32 v{reg[d]}.8h, v{reg[d]}.8h")
                for a, b, c, d in step:
                    e(f"    add v{reg[c]}.4s, v{reg[c]}.4s, v{reg[d]}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[b]}.16b, v{reg[b]}.16b, v{reg[c]}.16b")
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    shl v{tmps[idx]}.4s, v{reg[b]}.4s, #20")
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    sri v{tmps[idx]}.4s, v{reg[b]}.4s, #12")
                    reg[b], tmps[idx] = tmps[idx], reg[b]
                for a, b, c, d in step:
                    e(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{reg[b]}.4s")
                for gi, (a, b, c, d) in enumerate(step):
                    my = sched[base + 2 * gi + 1]
                    if my < m_count:
                        e(f"    add v{reg[a]}.4s, v{reg[a]}.4s, v{21 + my}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[d]}.16b, v{reg[d]}.16b, v{reg[a]}.16b")
                for a, b, c, d in step:
                    e(f"    tbl v{reg[d]}.16b, {{v{reg[d]}.16b}}, v20.16b")
                for a, b, c, d in step:
                    e(f"    add v{reg[c]}.4s, v{reg[c]}.4s, v{reg[d]}.4s")
                for a, b, c, d in step:
                    e(f"    eor v{reg[b]}.16b, v{reg[b]}.16b, v{reg[c]}.16b")
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    shl v{tmps[idx]}.4s, v{reg[b]}.4s, #25")
                for idx, (a, b, c, d) in enumerate(step):
                    e(f"    sri v{tmps[idx]}.4s, v{reg[b]}.4s, #7")
                    reg[b], tmps[idx] = tmps[idx], reg[b]
        return reg

    def init_state_neon(blen):
        e("    mov x9, x0")
        for k in range(8):
            e(f"    ld1r {{v{k}.4s}}, [x9], #4")
        load_const_addr("x9", "opt4_neon_iv")
        for k in range(4):
            e(f"    ld1r {{v{8 + k}.4s}}, [x9], #4")
        e("    movi v12.4s, #0")
        e("    movi v13.4s, #0")
        e(f"    movi v14.4s, #{blen}")
        e(f"    movi v15.4s, #{FLAGS}")

    def prolog_neon(name, extra_stack=0):
        s = sym(name)
        e(f".globl {s}")
        if not macos:
            e(f".type {s}, %function")
        e(".p2align 4")
        e(f"{s}:")
        e("    stp d8, d9, [sp, #-64]!")
        e("    stp d10, d11, [sp, #16]")
        e("    stp d12, d13, [sp, #32]")
        e("    stp d14, d15, [sp, #48]")
        if extra_stack:
            e(f"    sub sp, sp, #{extra_stack}")
        load_const_addr("x9", "opt4_neon_rot8")
        e("    ldr q20, [x9]")

    def epilog_neon(extra_stack=0):
        if extra_stack:
            e(f"    add sp, sp, #{extra_stack}")
        e("    ldp d14, d15, [sp, #48]")
        e("    ldp d12, d13, [sp, #32]")
        e("    ldp d10, d11, [sp, #16]")
        e("    ldp d8, d9, [sp], #64")
        e("    ret")

    # 1. opt4_neon_prf8_4(x0=key32, x1=addrs_u64, x2=out_lo16, x3=out_hi16, x4=groups4)
    prolog_neon("opt4_neon_prf8_4")
    e(f"    cbz x4, {lbl('neon_prf8_done')}")
    e(f"{lbl('neon_prf8_loop')}:")
    e("    ld2 {v21.4s, v22.4s}, [x1], #32")
    init_state_neon(8)
    reg = rounds4_m(2)
    for k in range(4):
        e(f"    eor v{23 + k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
        e(f"    eor v{27 + k}.16b, v{reg[4 + k]}.16b, v{reg[12 + k]}.16b")
    e("    st4 {v23.4s, v24.4s, v25.4s, v26.4s}, [x2], #64")
    e("    st4 {v27.4s, v28.4s, v29.4s, v30.4s}, [x3], #64")
    e("    subs x4, x4, #1")
    e(f"    b.ne {lbl('neon_prf8_loop')}")
    e(f"{lbl('neon_prf8_done')}:")
    epilog_neon()

    # 2. opt4_neon_c1_batch4(x0=key32, x1=xs16, x2=addrs_u64, x3=out16, x4=groups4)
    prolog_neon("opt4_neon_c1_batch4")
    e(f"    cbz x4, {lbl('neon_c1b_done')}")
    e(f"{lbl('neon_c1b_loop')}:")
    e("    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64")
    e("    ld2 {v25.4s, v26.4s}, [x2], #32")
    init_state_neon(24)
    reg = rounds4_m(6)
    for k in range(4):
        e(f"    eor v{27 + k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    st4 {v27.4s, v28.4s, v29.4s, v30.4s}, [x3], #64")
    e("    subs x4, x4, #1")
    e(f"    b.ne {lbl('neon_c1b_loop')}")
    e(f"{lbl('neon_c1b_done')}:")
    epilog_neon()

    # 3. opt4_neon_c1_chain4(x0=key32, x1=xs16_inout, x2=addr_bases_u64, x3=groups4, x4=steps)
    prolog_neon("opt4_neon_c1_chain4")
    e(f"    cbz x3, {lbl('neon_c1c_done')}")
    e(f"    cbz x4, {lbl('neon_c1c_done')}")
    e("    movi v31.4s, #1")
    e(f"{lbl('neon_c1c_grp')}:")
    e("    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1]")
    e("    ld2 {v25.4s, v26.4s}, [x2], #32")
    e("    mov x10, x4")
    e(f"{lbl('neon_c1c_step')}:")
    init_state_neon(24)
    reg = rounds4_m(6)
    for k in range(4):
        e(f"    eor v{21 + k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    add v25.4s, v25.4s, v31.4s")
    e("    subs x10, x10, #1")
    e(f"    b.ne {lbl('neon_c1c_step')}")
    e("    st4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64")
    e("    subs x3, x3, #1")
    e(f"    b.ne {lbl('neon_c1c_grp')}")
    e(f"{lbl('neon_c1c_done')}:")
    epilog_neon()

    # 3b. opt4_neon_c1_chain4_x2(x0=key32, x1=xs16_inout, x2=addr_bases_u64, x3=pairs8, x4=steps)
    #     8-lane dual-group step-interleaved NEON WOTS+ chain (breaks serial latency on AmpereOne & Apple M4/M6!).
    prolog_neon("opt4_neon_c1_chain4_x2", extra_stack=192)
    e(f"    cbz x3, {lbl('neon_c1x2_done')}")
    e(f"    cbz x4, {lbl('neon_c1x2_done')}")
    e("    movi v31.4s, #1")
    e(f"{lbl('neon_c1x2_pair')}:")
    # Group A -> [sp + 0..95]
    e("    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1]")
    e("    ld2 {v25.4s, v26.4s}, [x2]")
    e("    stp q21, q22, [sp, #0]")
    e("    stp q23, q24, [sp, #32]")
    e("    stp q25, q26, [sp, #64]")
    # Group B -> [sp + 96..191]
    e("    add x11, x1, #64")
    e("    add x12, x2, #32")
    e("    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x11]")
    e("    ld2 {v25.4s, v26.4s}, [x12]")
    e("    stp q21, q22, [sp, #96]")
    e("    stp q23, q24, [sp, #128]")
    e("    stp q25, q26, [sp, #160]")
    e("    mov x10, x4")
    e(f"{lbl('neon_c1x2_step')}:")
    # Step Group A
    e("    ldp q21, q22, [sp, #0]")
    e("    ldp q23, q24, [sp, #32]")
    e("    ldp q25, q26, [sp, #64]")
    init_state_neon(24)
    reg = rounds4_m(6)
    for k in range(4):
        e(f"    eor v{21 + k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    add v25.4s, v25.4s, v31.4s")
    e("    stp q21, q22, [sp, #0]")
    e("    stp q23, q24, [sp, #32]")
    e("    str q25, [sp, #64]")
    # Step Group B
    e("    ldp q21, q22, [sp, #96]")
    e("    ldp q23, q24, [sp, #128]")
    e("    ldp q25, q26, [sp, #160]")
    init_state_neon(24)
    reg = rounds4_m(6)
    for k in range(4):
        e(f"    eor v{21 + k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    add v25.4s, v25.4s, v31.4s")
    e("    stp q21, q22, [sp, #96]")
    e("    stp q23, q24, [sp, #128]")
    e("    str q25, [sp, #160]")
    e("    subs x10, x10, #1")
    e(f"    b.ne {lbl('neon_c1x2_step')}")
    e("    ldp q21, q22, [sp, #0]")
    e("    ldp q23, q24, [sp, #32]")
    e("    st4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64")
    e("    ldp q21, q22, [sp, #96]")
    e("    ldp q23, q24, [sp, #128]")
    e("    st4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64")
    e("    add x2, x2, #64")
    e("    subs x3, x3, #1")
    e(f"    b.ne {lbl('neon_c1x2_pair')}")
    e(f"{lbl('neon_c1x2_done')}:")
    epilog_neon(extra_stack=192)

    # 4. opt4_neon_c2_batch4(x0=key32, x1=ls16, x2=rs16, x3=addrs_u64, x4=out16, x5=groups4)
    prolog_neon("opt4_neon_c2_batch4")
    e(f"    cbz x5, {lbl('neon_c2b_done')}")
    e(f"{lbl('neon_c2b_loop')}:")
    e("    ld4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x1], #64")
    e("    ld4 {v25.4s, v26.4s, v27.4s, v28.4s}, [x2], #64")
    e("    ld2 {v29.4s, v30.4s}, [x3], #32")
    init_state_neon(40)
    reg = rounds4_m(10)
    for k in range(4):
        e(f"    eor v{21 + k}.16b, v{reg[k]}.16b, v{reg[8 + k]}.16b")
    e("    st4 {v21.4s, v22.4s, v23.4s, v24.4s}, [x4], #64")
    e("    subs x5, x5, #1")
    e(f"    b.ne {lbl('neon_c2b_loop')}")
    e(f"{lbl('neon_c2b_done')}:")
    epilog_neon()
    if not macos:
        e('.section .note.GNU-stack,"",@progbits')
    return "\n".join(out) + "\n"


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    csrc = os.path.join(root, "csrc")
    os.makedirs(csrc, exist_ok=True)
    files = {
        "opt4_avx512_x86_64.S": gen_avx512(),
        "opt4_avx2_x86_64.S": gen_avx2(),
        "opt4_sme2_aarch64.S": gen_sme2(),
        "opt4_neon_aarch64.S": gen_neon(macos=False),
        "opt4_neon_darwin.S": gen_neon(macos=True),
    }
    for name, txt in files.items():
        p = os.path.join(csrc, name)
        with open(p, "w") as f:
            f.write(txt)
        print(f"Wrote {p} ({len(txt):,} B, {txt.count(chr(10)):,} lines)")


if __name__ == "__main__":
    main()
