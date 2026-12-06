#!/usr/bin/env python3
"""Parse sig-bench-v1 fleet stdout.txt files and generate a detailed, explorable
HTML benchmark map (sig-bench.map.html) styled in bench-hashes' visual language."""

import json
import math
import os
import statistics
import sys
from pathlib import Path

HOST_META = {
    "apple-m6": {
        "short": "Apple M6",
        "arch": "ARM64 · SME2 + NEON + SHA3",
        "kind": "Desktop",
    },
    "apple-m4": {
        "short": "Apple M4",
        "arch": "ARM64 · SME + NEON + SHA3",
        "kind": "Desktop",
    },
    "x86-9700x": {
        "short": "Ryzen 7 9700X",
        "arch": "Zen 5 · AVX-512 + VAES",
        "kind": "Desktop",
    },
    "x86-epyc-9255": {
        "short": "EPYC 9255",
        "arch": "Zen 5 · AVX-512 + VAES",
        "kind": "Server",
    },
    "x86-icelake": {
        "short": "Xeon Ice Lake",
        "arch": "Ice Lake · AVX-512 + VAES",
        "kind": "Server",
    },
    "x86-avx2": {
        "short": "2x EPYC 7443",
        "arch": "Zen 3 · AVX2 + AES-NI",
        "kind": "Server",
    },
    "arm-vm": {
        "short": "AmpereOne (VM)",
        "arch": "ARM64 · NEON + Crypto (Linux VM)",
        "kind": "VM",
    },
}

CONTENDER_INFO = {
    "signet": {
        "name": "BLINCS-128-0x5B",
        "short": "BLINCS-128-0x5B",
        "color": "#6d28d9",
        "param": "BLINCS-BLAKE3-q1e12-128-hc16-f12-7-7-7-7-14 (PID = 0x5B, 128-bit HC16)",
        "impl": "servil-software-factory/signet (wip/0x5b-016) + blake3-servil-core 0.16.0-rc (a4ed04b6, PRs #620–#629)",
        "version": "0.1.0 (BLINCS-128-0x5B, wip/0x5b-016)",
        "repo_url": "https://github.com/devonjonte/signet",
        "commit": "a7cdd9dd4db1719c72cf22aff0f5e0c45a7670e5",
        "b3_tar": "c2a844c21ab2e15869cb071fdde7f8f37fb32aa2fd769848470473841f8084fa",
        "assumption": "Hash-only (BLAKE3, N = 16 B, 128-bit, HC16, q ≤ 2⁴⁰)",
        "pk_bytes": 32,
        "sk_bytes": 32,
        "sig_bytes": 6080,
        "wire_bytes": 6112,
    },
    "signet144": {
        "name": "BLINCS-144-0x5C",
        "short": "BLINCS-144-0x5C",
        "color": "#4f46e5",
        "param": "BLINCS-BLAKE3-q1e12-160-hc16-f14-7-7-7-7-14 (PID = 0x5C, 144-bit HC16)",
        "impl": "servil-software-factory/signet (blincs144-pid5c) + blake3-servil-core 0.16.0-rc (a4ed04b6, PRs #620–#629)",
        "version": "0.1.0 (BLINCS-144-0x5C, blincs144-pid5c)",
        "repo_url": "https://github.com/devonjonte/signet",
        "commit": "cbc1462cf0272dc8d4d07576eabdae0f6e48b5d5",
        "b3_tar": "f1b442bfb61c2ab85c5896ad11fd5a7e36af573d564bbc683093b9234e4511ee",
        "assumption": "Hash-only (BLAKE3, N = 20 B, 144-bit, HC16, q ≤ 2⁴⁰)",
        "pk_bytes": 40,
        "sk_bytes": 32,
        "sig_bytes": 8912,
        "wire_bytes": 8952,
    },
    "signet160": {
        "name": "BLINCS-160-0x5D",
        "short": "BLINCS-160-0x5D",
        "color": "#0284c7",
        "param": "BLINCS-BLAKE3-q1e12-192-hc16-f16-7-7-7-7-14 (PID = 0x5D, 160-bit PQ / 192-bit classical HC16)",
        "impl": "servil-software-factory/signet (blincs160-pid5d) + blake3-servil-core 0.16.0-rc (a4ed04b6, PRs #620–#629)",
        "version": "0.1.0 (BLINCS-160-0x5D, blincs160-pid5d)",
        "repo_url": "https://github.com/devonjonte/signet",
        "commit": "4df3b1ae3065959576f34e35bc0441e52a5cb50e",
        "b3_tar": "5ed0aee05a2446a2c817a49d97682b11a52da6c98292d673d48523ef6445fbff",
        "assumption": "Hash-only (BLAKE3, N = 24 B, 160-bit PQ / 192-bit, HC16, q ≤ 2⁴⁰)",
        "pk_bytes": 48,
        "sk_bytes": 32,
        "sig_bytes": 12272,
        "wire_bytes": 12320,
    },
    "bonsai_regular": {
        "name": "Bonsai (Regular)",
        "short": "Bonsai (Reg)",
        "color": "#16a34a",
        "param": "ZPQ-SHA2-160 Regular (pruned 512 top leaves, q ≤ 2²¹)",
        "impl": "valargroup/bonsai PR #14/#15 (direct midstate compress + 1-block WOTS search + ring SHA-2 verifier, 1 core)",
        "version": "0.1.0 (PR #14/#15, adam/keystone-sha512-asm)",
        "repo_url": "https://github.com/valargroup/bonsai",
        "commit": "db950b52933c726dc52ad6c4ae324eba922e8c7d",
        "b3_tar": "94b4d0075f7757a353bd46c43ce3d9aead3b65dbb76b1b3ab55fc3ba9facc52a",
        "assumption": "Hash-only (SHA-256 + SHA-512, N = 20 B, q ≤ 2²¹)",
        "pk_bytes": 40,
        "sk_bytes": 60,
        "sig_bytes": 7812,
        "wire_bytes": 7852,
    },
    "bonsai_custody": {
        "name": "Bonsai (Custody)",
        "short": "Bonsai (Cust)",
        "color": "#15803d",
        "param": "ZPQ-SHA2-160 Custody (full 65,536 top leaves, q ≤ 2²⁸)",
        "impl": "valargroup/bonsai PR #14/#15 (direct midstate compress + 1-block WOTS search + ring SHA-2 verifier, 1 core)",
        "version": "0.1.0 (PR #14/#15, adam/keystone-sha512-asm)",
        "repo_url": "https://github.com/valargroup/bonsai",
        "commit": "db950b52933c726dc52ad6c4ae324eba922e8c7d",
        "b3_tar": "94b4d0075f7757a353bd46c43ce3d9aead3b65dbb76b1b3ab55fc3ba9facc52a",
        "assumption": "Hash-only (SHA-256 + SHA-512, N = 20 B, q ≤ 2²⁸)",
        "pk_bytes": 40,
        "sk_bytes": 60,
        "sig_bytes": 7812,
        "wire_bytes": 7852,
    },
    "slh_dsa_sha2_128s": {
        "name": "SLH-DSA-SHA2-128s",
        "short": "SLH-DSA-128s",
        "color": "#0d9488",
        "param": "FIPS 205 SHA2-128s (Cat. 1, small)",
        "impl": "sphincs/sphincsplus (sha2-avx2 on x86-64, ref on ARM64; thash_sha2_simple)",
        "version": "sphincsplus master (7ec789a)",
        "repo_url": "https://github.com/sphincs/sphincsplus",
        "commit": "7ec789ace6874d875f4bb84cb61b81155398167e",
        "b3_tar": "752d4a6809ac304e53a3a34dc8629c1fe08d178e453c445487d23aafa77c03ec",
        "assumption": "Hash-only (SHA-256, q ≤ 2⁶⁴)",
        "pk_bytes": 32,
        "sk_bytes": 64,
        "sig_bytes": 7856,
        "wire_bytes": 7888,
    },
    "slh_dsa_sha2_128f": {
        "name": "SLH-DSA-SHA2-128f",
        "short": "SLH-DSA-128f",
        "color": "#0891b2",
        "param": "FIPS 205 SHA2-128f (Cat. 1, fast)",
        "impl": "sphincs/sphincsplus (sha2-avx2 on x86-64, ref on ARM64; thash_sha2_simple)",
        "version": "sphincsplus master (7ec789a)",
        "repo_url": "https://github.com/sphincs/sphincsplus",
        "commit": "7ec789ace6874d875f4bb84cb61b81155398167e",
        "b3_tar": "752d4a6809ac304e53a3a34dc8629c1fe08d178e453c445487d23aafa77c03ec",
        "assumption": "Hash-only (SHA-256, q ≤ 2⁶⁴)",
        "pk_bytes": 32,
        "sk_bytes": 64,
        "sig_bytes": 17088,
        "wire_bytes": 17120,
    },
    "fndsa512": {
        "name": "FN-DSA-512 (Falcon-512)",
        "short": "FN-DSA-512",
        "color": "#ea580c",
        "param": "Falcon-padded-512 (Cat. 1, fixed 666 B)",
        "impl": "PQClean/PQClean (falcon-padded-512: avx2 on x86-64, aarch64 NEON on ARM64)",
        "version": "PQClean master (0586a82)",
        "repo_url": "https://github.com/PQClean/PQClean",
        "commit": "0586a824fc0d49df0b6b6e9179d8d15d06d0974f",
        "b3_tar": "963e93b5b270a26d310a51315b9004498a1c820ed756b00392672f437a6d45ba",
        "assumption": "NTRU lattices (floating-point FFT sampler)",
        "pk_bytes": 897,
        "sk_bytes": 1281,
        "sig_bytes": 666,
        "wire_bytes": 1563,
    },
    "mldsa44": {
        "name": "ML-DSA-44 (mldsa-native)",
        "short": "ML-DSA-44",
        "color": "#0284c7",
        "param": "FIPS 204 ML-DSA-44 (Cat. 2)",
        "impl": "pq-code-package/mldsa-native v2.1.0 (native AVX2/AVX-512/NEON C90 + asm)",
        "version": "v2.1.0",
        "repo_url": "https://github.com/pq-code-package/mldsa-native",
        "commit": "c9999d77599a9f0f0281ad745ad59a83f177b22c",
        "b3_tar": "1ecc48438eab906b00f808196fb90400ff9a4435d251b5a417f14f9f4bd09985",
        "assumption": "Module-LWE / Module-SIS lattices",
        "pk_bytes": 1312,
        "sk_bytes": 2560,
        "sig_bytes": 2420,
        "wire_bytes": 3732,
    },
    "mldsa44_vg": {
        "name": "ML-DSA-44 (VG)",
        "short": "ML-DSA-44 (VG)",
        "color": "#db2777",
        "param": "FIPS 204 ML-DSA-44 (Cat. 2)",
        "impl": "pyca/verified-garbage (Lean-verified Rust + AVX2/NEON/SHA3 asm)",
        "version": "main (4d377d81)",
        "repo_url": "https://github.com/pyca/verified-garbage",
        "commit": "4d377d816f6d2920de6ba09db61921c40b7a46cc",
        "b3_tar": "91077fb389111f59b08a4bd450ac21be901092401b88f927422063abf081827e",
        "assumption": "Module-LWE / Module-SIS lattices",
        "pk_bytes": 1312,
        "sk_bytes": 2560,
        "sig_bytes": 2420,
        "wire_bytes": 3732,
    },
    "faest_em_128s": {
        "name": "FAEST-EM-128s",
        "short": "FAEST-EM-128s",
        "color": "#ca8a04",
        "param": "FAEST v3.0.0 EM-128s (Cat. 1)",
        "impl": "faest-sign/faest-arch-opt v3.0.0 (AVX2/VAES/ARMv8-crypto) + XKCP eb5244d6",
        "version": "v3.0.0 (1d83309)",
        "repo_url": "https://github.com/faest-sign/faest-arch-opt",
        "commit": "1d8330979cb467c54edac43ffe695da249fa3417",
        "b3_tar": "ef2e8417736ffa62c2d6652e82a495d8ffe69c46a206572c59169939e53311e5",
        "assumption": "AES-128 (Even-Mansour) + VOLE-in-the-head",
        "pk_bytes": 32,
        "sk_bytes": 32,
        "sig_bytes": 3466,
        "wire_bytes": 3498,
    },
}

# Supporting libraries & reference benchmark artifacts for full investigator reproducibility.
SUPPORT_PROVENANCE = [
    {
        "name": "blake3-servil-core (next / 0.16.0-rc)",
        "version": "0.16.0-rc (next @ a4ed04b6, PRs #620–#629)",
        "repo_url": "https://github.com/servil-software-factory/BLAKE3",
        "commit": "a4ed04b6ac31d559561751891b849ec5e1ffc9ee",
        "b3_tar": "3569c9b2ecddfbf5b262ab0070349aff4b5e5d07d6a9ed5fa164b33d0a0d2701",
        "note": "Landed upstream next: L1I-safe small-batch verify dispatch (PR #621), AVX-512 32-lane varlen + Round-0 fixed-chain hoisting (PR #623/#627), Cortex-M33 Thumb-2 & M55 4-lane MVE chains (PRs #620/#622), N=24 SIMD suite (PRs #624/#625), zero-copy Merkle-path climbers (PR #628), and Cortex-M -87% stack / per-function .section / 4-lane MVE batches (PR #629).",
    },
    {
        "name": "blake3-servil-core (Cortex-M barrel-shifter + chain opt)",
        "version": "PR #620 (opt/thumbv8m-ldr-and-w36)",
        "repo_url": "https://github.com/devonjonte/BLAKE3",
        "commit": "b53f6d86408742574de5a9b20179c43c2caac32e",
        "b3_tar": "7d541f0259be253a6923763e500fe43ad86df4df52c42ceec99600178796dbd4",
        "note": "Z3-proved & QEMU Cortex-M33/M55 verified Thumb-2: compress16a (874 insns), compress8_w36a (732 insns), unpack16 (129 insns), chain32_trunc16 (684 insns/step, 0 ror.w), chain36_trunc20 (702 insns/step).",
    },
    {
        "name": "XKCP (Keccak for FAEST-EM-128s)",
        "version": "pinned by faest-arch-opt",
        "repo_url": "https://github.com/XKCP/XKCP",
        "commit": "eb5244d6b95fb1c434b211bac293093e18aa8fd1",
        "b3_tar": "430c85df9b5eb1527193a467d6ff5724e36b771e481c699fdb5a672b016689e5",
        "note": "AVX2 4x Keccak on x86-64, opt64 on ARM64.",
    },
    {
        "name": "bench-hashes clocks crate",
        "version": "next (523e5c96)",
        "repo_url": "https://github.com/servil-software-factory/bench-hashes",
        "commit": "523e5c96126cf9cc2767e50095bf9e2abbf27abf",
        "b3_tar": "42d059ccfc582d5372f642e692cb0d322135703d1012dc3f03f373015f9ceeca",
        "note": "Shared wall-clock, PMU cycle/instruction/cache-miss, and quiet-load gating library.",
    },
    {
        "name": "mupq/pqm4 Cortex-M4 hardware benchmarks",
        "version": "master benchmarks.csv (fetched 2026-12-04)",
        "repo_url": "https://github.com/mupq/pqm4",
        "commit": "benchmarks.csv",
        "b3_tar": "f8be8dbe43e42b1d6e9e53647db61ac1f69b8645a366ca78ed014f71359186c6",
        "note": "Direct STM32F407VG Cortex-M4F cycle, stack, and Flash measurements (BLAKE3 of benchmarks.csv).",
    },
    {
        "name": "valargroup/bonsai Ledger lean signer (PR #16)",
        "version": "PR #16 (adam/ledger-lean-signer)",
        "repo_url": "https://github.com/valargroup/bonsai",
        "commit": "7b9046eb15",
        "b3_tar": "see PR #16 docs/measurements.md",
        "note": "Physical Ledger Nano S Plus (OS 1.7.0: 11.10 s setup / 11.85 s median / 13.08 s p90 sign) and Ledger Flex (11.38 s / 13.36 s p90).",
    },
]

# Cortex-M embedded comparison dataset:
# - m4_kind: "hw" = real STM32F407VG hardware cycles/stack/code from mupq/pqm4 benchmarks.csv;
#            "model" = calibrated cycle model from exact compression counts + Thumb-2 asm kernels
#            (cross-compiled thumbv7em-none-eabihf / thumbv8m.main-none-eabihf ELF Flash & stack).
# - m55: Cortex-M55 Helium MVE (400 MHz, dual-beat 64-bit MVE) calibrated model.
CORTEX_M_DATA = {
    "clocks_mhz": {"m4": 168, "m55": 400},
    "schemes": {
        "signet": {
            "m4_kind": "model",
            "m4_label": "model (Thumb-2 fused chain32)",
            "m55_label": "model (4-lane MVE)",
            "m4_cyc": {"keygen": 7316765750, "sign": 322346250, "verify": 980780},
            "m55_cyc": {"keygen": 6423238750, "sign": 282475380, "verify": 874220},
            "flash_bytes": 28104,
            "flash_src": "thumbv8m.main ELF (blake3-servil-core)",
            "verify_stack": 3400,
            "note": "Exact 9,732,095 KG / 428,096 Sign / 1,234 Verify BLAKE3 compressions. Uses Z3-proved & QEMU-verified blake3-servil-core PR #620/#629 Thumb-2 & 4-lane Helium MVE kernels (initialize() boot stack ~6.7 KiB, 4 B .bss, ~3.4 KiB steady-state Verify stack; standalone #![no_std] <16 KiB SRAM KeyGen+Sign+Verify prototype fits in 41.0 KiB M33 / 58.1 KiB M55 MVE Flash, ~4.8 KiB Sign stack).",
        },
        "signet144": {
            "m4_kind": "model",
            "m4_label": "model (Thumb-2 fused chain36)",
            "m55_label": "model (4-lane MVE)",
            "m4_cyc": {"keygen": 9158982710, "sign": 402387000, "verify": 1301250},
            "m55_cyc": {"keygen": 7850664750, "sign": 347100000, "verify": 1117800},
            "flash_bytes": 28354,
            "flash_src": "thumbv8m.main ELF (blake3-servil-core)",
            "verify_stack": 5180,
            "note": "BLINCS-144-0x5C (8,912 B sig, -800 B vs obsolete 0x59): exact 11,894,783 KG / 525,212 Sign / 1,552 Verify BLAKE3 compressions. Uses Z3-proved & QEMU-verified blake3-servil-core Thumb-2 chain36_trunc20 & 4-lane Helium MVE kernels (28.1 KiB M33 / 45.3 KiB M55 MVE Flash, 4 B .bss).",
        },
        "signet160": {
            "m4_kind": "model",
            "m4_label": "model (Thumb-2 fused chain40)",
            "m55_label": "model (4-lane MVE)",
            "m4_cyc": {"keygen": 11120000000, "sign": 489500000, "verify": 1612500},
            "m55_cyc": {"keygen": 9277930000, "sign": 413730000, "verify": 1365000},
            "flash_bytes": 29100,
            "flash_src": "thumbv8m.main ELF (blake3-servil-core)",
            "verify_stack": 6800,
            "note": "BLINCS-160-0x5D (12,272 B sig, 160-bit PQ / 192-bit classical): exact 14,057,471 KG / 626,864 Sign / 1,875 Verify BLAKE3 compressions. Uses Z3-proved & QEMU-verified blake3-servil-core Thumb-2 chain40_trunc24 & 4-lane Helium MVE kernels (4 B .bss).",
        },
        "bonsai_regular": {
            "m4_kind": "hw",
            "m4_label": "Keystone 3 M4 hw (PR #15)",
            "m55_label": "model (MVE SHA-256 + scalar SHA-512)",
            "m4_cyc": {"keygen": 660960000, "sign": 711960000, "verify": 4039200},
            "m55_cyc": {"keygen": 289864000, "sign": 300480650, "verify": 1451250},
            "flash_bytes": 18450,
            "flash_src": "thumbv7em ELF",
            "verify_stack": 3652,
            "note": "M4 cycles directly measured by ValarGroup (Dec 4, 2026, PR #15 db950b52 w/ lib25519 M4 SHA-512 asm) on physical Keystone 3 (Cortex-M4 @ 204 MHz, QSPI flash + 32 KiB cache): 3.24 s setup (661.0M cyc), 3.49 s sign (712.0M cyc), 19.8 ms verify (4.04M cyc); measured 46 µs = 9,384 cyc per SHA-512 block (~2,822 cyc/SHA-256 block). Note: idealized zero-wait-state Thumb-2 asm SHA-2 (1,800/3,800 cyc) would be ~1.73M cyc Verify — still behind BLINCS-128-0x5B (0.98M cyc). Physical Ledger Nano S Plus (PR #16 lean Rust) = 11.10 s setup / 11.85 s median (13.08 s p90) sign; Ledger Flex = 11.38 s / 13.36 s p90. Helium MVE lacks 64-bit integer SIMD, so SHA-512 stays 1.0×.",
        },
        "bonsai_custody": {
            "m4_kind": "model",
            "m4_label": "model (Keystone 3 M4 PR #15 rates)",
            "m55_label": "model (MVE SHA-256 + scalar SHA-512)",
            "m4_cyc": {"keygen": 84562000000, "sign": 1044800000, "verify": 4039200},
            "m55_cyc": {"keygen": 37093372400, "sign": 434317450, "verify": 1451250},
            "flash_bytes": 18450,
            "flash_src": "thumbv7em ELF",
            "verify_stack": 3652,
            "note": "Full 65,536-leaf top tree (27.79M SHA-256 + 655k SHA-512 KG; 258k SHA-256 + 33.7k SHA-512 Sign) scaled directly from ValarGroup's measured Keystone 3 M4 per-block rates (2,822 cyc SHA-256, 9,384 cyc SHA-512; matches measured Regular Sign to 0.5%); identical verifier to Bonsai (Regular) at 4.04M cycles.",
        },
        "slh_dsa_sha2_128s": {
            "m4_kind": "hw",
            "m4_label": "pqm4 STM32F407 hw (clean)",
            "m55_label": "model (4-lane MVE SHA-256)",
            "m4_cyc": {"keygen": 1007731522, "sign": 7657558168, "verify": 7471794},
            "m55_cyc": {"keygen": 365120117, "sign": 2774477597, "verify": 3113248},
            "flash_bytes": 5264,
            "flash_src": "pqm4 STM32F407",
            "verify_stack": 1968,
            "note": "M4 cycles, code size (5,264 B), and stack (1,968 B Verify / 3,084 B KG / 2,556 B Sign) are hardware-measured in mupq/pqm4 (clean C sha2.c at 3,453 cyc/blk; Thumb-2 asm SHA-256 cuts M4 cycles ~1.9× to ~3.9M Verify; M55 MVE adds ~1.44× on 4-way SHA-256).",
        },
        "slh_dsa_sha2_128f": {
            "m4_kind": "hw",
            "m4_label": "pqm4 STM32F407 hw (clean)",
            "m55_label": "model (4-lane MVE SHA-256)",
            "m4_cyc": {"keygen": 15742990, "sign": 368575228, "verify": 21923628},
            "m55_cyc": {"keygen": 5703982, "sign": 133541749, "verify": 9134845},
            "flash_bytes": 4956,
            "flash_src": "pqm4 STM32F407",
            "verify_stack": 2664,
            "note": "M4 cycles, code size (4,956 B), and stack (2,664 B Verify / 2,856 B KG / 2,468 B Sign) are hardware-measured in mupq/pqm4 (clean C sha2.c at 3,453 cyc/blk).",
        },
        "fndsa512": {
            "m4_kind": "hw",
            "m4_label": "pqm4 STM32F407 hw (m4f)",
            "m55_label": "model (M55 FP64 + MVE NTT)",
            "m4_cyc": {"keygen": 67693338, "sign": 22469685, "verify": 396949},
            "m55_cyc": {"keygen": 18000000, "sign": 6500000, "verify": 240000},
            "flash_bytes": 103789,
            "flash_src": "pqm4 STM32F407",
            "verify_stack": 2976,
            "note": "M4 cycles, code size (103,789 B — 7.8× larger than BLINCS-128-0x5B), and stack (2,976 B Verify / 41,952 B Sign) are hardware-measured in mupq/pqm4 (fndsa_provisional-512 m4f, software FP64 on M4F; M55 adds native FPv5-D16 double-precision FPU).",
        },
        "mldsa44": {
            "m4_kind": "hw",
            "m4_label": "pqm4 STM32F407 hw (m4f)",
            "m55_label": "model (MVE NTT + Keccak)",
            "m4_cyc": {"keygen": 1426025, "sign": 3943121, "verify": 1421623},
            "m55_cyc": {"keygen": 750000, "sign": 2100000, "verify": 750000},
            "flash_bytes": 19592,
            "flash_src": "pqm4 STM32F407",
            "verify_stack": 8912,
            "note": "M4 cycles, code size (19,592 B), and stack (8,912 B Verify / 44,816 B Sign) are hardware-measured in mupq/pqm4 (ml-dsa-44 m4f; m4fstack shrinks Verify stack to 2,712 B at 3.24M cycles). M55 Helium NTT speedup (~1.9×) per Becker et al. TCHES 2022.",
        },
        "faest_em_128s": {
            "m4_kind": "model",
            "m4_label": "model (ref + pqm4 aimer128s)",
            "m55_label": "model (MVE AES/GF128/Keccak)",
            "m4_cyc": {"keygen": 20000, "sign": 230000000, "verify": 205000000},
            "m55_cyc": {"keygen": 12000, "sign": 135000000, "verify": 120000000},
            "flash_bytes": None,
            "flash_src": "est.",
            "verify_stack": None,
            "note": "Estimated from FAEST v2.0 scalar reference (144.2M Sign / 127.4M Verify on 64-bit x86-64 without AES-NI) cross-checked against pqm4 hardware-measured sister VOLE-in-the-head scheme aimer128s (277.4M Sign / 225.1M Verify, 34.6 KiB Verify stack).",
        },
    },
}


def parse_host_stdout(host_key: str, path: Path):
    text = path.read_text(encoding="utf-8", errors="replace")
    meta = {
        "host": host_key,
        **HOST_META.get(host_key, {"short": host_key, "arch": "", "kind": "Host"}),
        "cpu": "",
        "governor": "",
        "wall_clock": "",
        "counter_overhead": "",
    }
    # cells[(contender, workload, point)] -> list of sample dicts
    cells = {}
    cur_round = -1
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if line.startswith("=== BEGIN_RUN "):
            for tok in line.split():
                if tok.startswith("round="):
                    cur_round = int(tok.split("=", 1)[1])
            continue
        if line.startswith("#meta\t"):
            parts = line.split("\t", 2)
            if len(parts) == 3:
                k, v = parts[1], parts[2]
                if k in ("cpu", "governor", "wall_clock", "counter_overhead") and not meta[k]:
                    meta[k] = v
            continue
        if not line or line.startswith("===") or line.startswith("contender\t") or line.startswith("SELF-TEST"):
            continue
        parts = line.split("\t")
        if len(parts) != 11:
            continue
        contender, workload, point = parts[0], parts[1], parts[2]
        if contender not in CONTENDER_INFO:
            continue
        try:
            nbytes = int(parts[3])
            calls = int(parts[4])
            wall_ns = int(parts[5])
            cycles = int(parts[6])
            insns = int(parts[7])
            cm = int(parts[8])
            mhz = int(parts[9])
            e_pct = int(parts[10])
        except ValueError:
            continue
        if calls <= 0:
            continue
        key = (contender, workload, point)
        cells.setdefault(key, []).append(
            {
                "round": cur_round,
                "bytes": nbytes,
                "calls": calls,
                "ns": wall_ns / calls,
                "cyc": cycles / calls if cycles > 0 else 0.0,
                "ins": insns / calls if insns > 0 else 0.0,
                "cm": cm / calls if cm > 0 else 0.0,
                "mhz": mhz,
                "e_pct": e_pct,
            }
        )

    summary = {}
    for (contender, workload, point), samples in cells.items():
        ns_vals = sorted(s["ns"] for s in samples)
        cyc_vals = [s["cyc"] for s in samples if s["cyc"] > 0]
        ins_vals = [s["ins"] for s in samples if s["ins"] > 0]
        cm_vals = [s["cm"] for s in samples if s["cm"] > 0]
        mhz_vals = [s["mhz"] for s in samples if s["mhz"] > 0]
        med_ns = statistics.median(ns_vals)
        q1_ns = ns_vals[len(ns_vals) // 4]
        q3_ns = ns_vals[(3 * len(ns_vals)) // 4]
        med_cyc = statistics.median(cyc_vals) if cyc_vals else 0.0
        med_ins = statistics.median(ins_vals) if ins_vals else 0.0
        med_cm = statistics.median(cm_vals) if cm_vals else 0.0
        med_mhz = statistics.median(mhz_vals) if mhz_vals else 0.0
        ipc = (med_ins / med_cyc) if med_cyc > 0 else 0.0
        nbytes = samples[0]["bytes"]
        summary.setdefault(workload, {}).setdefault(point, {})[contender] = {
            "bytes": nbytes,
            "n_batches": len(samples),
            "total_calls": sum(s["calls"] for s in samples),
            "median_ns": round(med_ns, 2),
            "q1_ns": round(q1_ns, 2),
            "q3_ns": round(q3_ns, 2),
            "min_ns": round(ns_vals[0], 2),
            "max_ns": round(ns_vals[-1], 2),
            "cycles": round(med_cyc, 1),
            "insns": round(med_ins, 1),
            "cache_misses": round(med_cm, 1),
            "ipc": round(ipc, 2),
            "mhz": round(med_mhz),
            "samples": [
                {"r": s["round"], "ns": round(s["ns"], 2), "cyc": round(s["cyc"], 1)}
                for s in samples
            ],
        }
    return {"meta": meta, "data": summary}


HTML_TEMPLATE = r"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Post-Quantum Signatures: BLINCS-128-0x5B, BLINCS-144-0x5C &amp; BLINCS-160-0x5D vs Bonsai, SLH-DSA, FN-DSA-512, ML-DSA-44 &amp; FAEST — Benchmark Map</title>
<style>
:root {
  --bg: #fdfdfc;
  --card: #ffffff;
  --ink: #111827;
  --ink2: #374151;
  --muted: #6b7280;
  --line: #e5e7eb;
  --accent: #4c1d95;
  --accent-bright: #6d28d9;
  --accent-bg: #f5f3ff;
  --accent-border: #c4b5fd;
}
* { box-sizing: border-box; }
body {
  font: 14px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  color: var(--ink);
  background: var(--bg);
  margin: 0;
  padding: 24px 28px 64px;
  max-width: 1240px;
}
h1 { font-size: 21px; margin: 0 0 6px; letter-spacing: -0.01em; }
h2 { font-size: 16px; margin: 30px 0 8px; color: var(--ink); }
h3 { font-size: 13px; margin: 0 0 8px; color: var(--ink2); font-weight: 600; }
.sub { color: var(--muted); margin: 0 0 12px; max-width: 960px; }
.mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }
.run { color: var(--ink2); font-size: 13px; margin: 0 0 14px; }
.run summary { cursor: pointer; width: fit-content; color: var(--muted); font-size: 12px; }
.run dl { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: 5px 16px; margin: 8px 0 10px 12px; max-width: 980px; font-size: 12px; }
.run dt { color: #4b5563; font-weight: 500; }
.run dd { margin: 0; overflow-wrap: anywhere; }

/* Sticky control bar matching bench-hashes */
.bar {
  position: sticky; top: 0; z-index: 20;
  background: rgba(253, 253, 252, 0.96);
  backdrop-filter: blur(6px);
  border-bottom: 1px solid var(--line);
  padding: 8px 0 10px;
  margin: 0 0 18px;
  display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: center;
}
.bar-group { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
.bar-label { font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin-right: 2px; }
.pill {
  font: 12px inherit; border: 1px solid #d1d5db; background: #fff; color: var(--ink2);
  border-radius: 14px; padding: 4px 11px; cursor: pointer; transition: all .12s;
  display: inline-flex; align-items: center; gap: 6px;
}
.pill:hover { border-color: var(--accent-border); background: var(--accent-bg); }
.pill.active { border-color: var(--accent-border); background: var(--accent-bg); color: var(--accent); font-weight: 600; }
.pill.off { opacity: 0.35; text-decoration: line-through; }
.sw { display: inline-block; width: 9px; height: 9px; border-radius: 2px; flex-shrink: 0; }

/* Cards & layout grids */
.two-col { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 16px; }
@media (max-width: 860px) { .two-col { grid-template-columns: 1fr; } body { padding: 14px; } }
.panel {
  background: var(--card); border: 1px solid var(--line); border-radius: 10px;
  padding: 14px 16px;
}
.panel-head { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; margin-bottom: 10px; }
.panel-note { font-size: 11px; color: var(--muted); }

/* Horizontal metric bars */
.bar-row { display: grid; grid-template-columns: 118px minmax(0, 1fr) 122px; gap: 8px; align-items: center; margin: 7px 0; }
.bar-name { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; display: flex; align-items: center; gap: 6px; }
.bar-track { height: 18px; background: #f3f4f6; border-radius: 4px; overflow: hidden; position: relative; }
.bar-fill { height: 100%; border-radius: 4px 0 0 4px; transition: width .2s ease; }
.bar-fill.solo { border-radius: 4px; }
.bar-fill.split-pk {
  position: absolute; top: 0; border-radius: 0 4px 4px 0;
  border-left: 1.5px solid #fff;
  background-image: repeating-linear-gradient(135deg, rgba(255,255,255,0.45) 0 3px, transparent 3px 6px);
  opacity: 0.72;
}
.wire-legend { display: flex; gap: 14px; font-size: 11px; color: var(--muted); margin: -2px 0 8px; }
.wire-legend span { display: inline-flex; align-items: center; gap: 5px; }
.wire-legend i { display: inline-block; width: 12px; height: 9px; border-radius: 2px; background: #4b5563; }
.wire-legend i.pk { opacity: 0.65; background-image: repeating-linear-gradient(135deg, rgba(255,255,255,0.55) 0 2px, transparent 2px 4px); }
.bar-val { font-size: 12px; text-align: right; color: var(--ink); white-space: nowrap; }
.bar-sub { font-size: 11px; color: var(--muted); margin-top: -2px; margin-bottom: 8px; padding-left: 126px; }

/* Contender profile strip (clickable on/off toggles) */
.profiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(218px, 1fr)); gap: 9px; margin-bottom: 18px; }
.badge {
  display: inline-block; font-size: 10px; font-weight: 600; padding: 1px 6px;
  border-radius: 9px; white-space: nowrap;
}
.badge-hw { background: #ecfdf5; color: #065f46; border: 1px solid #a7f3d0; }
.badge-model { background: #f5f3ff; color: #5b21b6; border: 1px solid #ddd6fe; }
.fastest-cell { background: #f5f3ff; font-weight: 700; }
.prof {
  background: var(--card); border: 1px solid var(--line); border-top: 3px solid var(--c);
  border-radius: 8px; padding: 10px 12px; cursor: pointer; user-select: none;
  transition: opacity .15s, border-color .15s, box-shadow .15s, filter .15s;
}
.prof:hover { border-color: var(--c); box-shadow: 0 3px 12px rgba(17,24,39,.08); }
.prof:focus-visible { outline: 2px solid var(--c); outline-offset: 2px; }
.prof.off { opacity: 0.36; filter: grayscale(0.6); }
.prof.off:hover { opacity: 0.6; }
.prof-title { font-weight: 700; font-size: 14px; display: flex; justify-content: space-between; align-items: baseline; gap: 6px; }
.prof-state { font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em; padding: 1px 6px; border-radius: 9px; background: #f3f4f6; color: var(--ink2); flex-shrink: 0; }
.prof.off .prof-state { text-decoration: line-through; color: var(--muted); }
.prof-param { font-size: 11px; color: var(--muted); font-weight: 500; margin-top: 2px; }
.prof-meta { font-size: 12px; color: var(--ink2); margin-top: 4px; }
.prof-sizes {
  display: flex; flex-wrap: wrap; gap: 8px 12px; margin-top: 7px; padding-top: 7px;
  border-top: 1px solid #f3f4f6; font-size: 12px;
}
.prof-sizes b { color: var(--ink); }

/* Detail cards grid */
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 10px; }
.mcard {
  background: var(--card); border: 1px solid var(--line); border-radius: 8px;
  padding: 10px 12px; cursor: zoom-in; transition: border-color .12s, box-shadow .12s;
}
.mcard:hover { border-color: var(--accent-border); box-shadow: 0 3px 12px rgba(76,29,149,.07); }
.mcard.open { border-color: var(--accent-bright); background: var(--accent-bg); }
.mcard-title { font-size: 12px; font-weight: 600; color: var(--ink2); margin-bottom: 6px; display: flex; justify-content: space-between; }
.mcard-row { display: flex; justify-content: space-between; align-items: baseline; font-size: 12px; margin: 3px 0; }
.mcard-row .left { display: flex; align-items: center; gap: 5px; }

/* Expanded detail drawer */
#drawer {
  display: none; margin-top: 12px; background: var(--card);
  border: 1px solid var(--accent-border); border-radius: 10px;
  box-shadow: 0 8px 28px rgba(0,0,0,.09); padding: 14px 16px;
}
#drawer.show { display: block; }
.drawer-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
.drawer-close {
  font: 12px inherit; border: 1px solid var(--line); background: #f3f4f6;
  color: var(--ink2); border-radius: 12px; padding: 3px 10px; cursor: pointer;
}
table.tbl { width: 100%; border-collapse: collapse; font-size: 12px; }
table.tbl th, table.tbl td { padding: 6px 8px; border-bottom: 1px solid var(--line); text-align: right; }
table.tbl th:first-child, table.tbl td:first-child { text-align: left; }
table.tbl th { color: var(--muted); font-weight: 600; font-size: 11px; text-transform: uppercase; letter-spacing: 0.03em; }
table.tbl tr.clickable { cursor: pointer; }
table.tbl tr.clickable:hover { background: var(--accent-bg); }
table.tbl tr.active-host { background: var(--accent-bg); font-weight: 600; }

/* Floating tooltip matching bench-hashes */
#tip {
  position: fixed; pointer-events: none; background: #111827; color: #fff;
  font-size: 12px; padding: 7px 9px; border-radius: 6px; display: none; z-index: 40;
  max-width: min(34em, calc(100vw - 12px)); line-height: 1.45;
  box-shadow: 0 6px 20px rgba(0,0,0,.22);
}
#tip .row { display: flex; align-items: center; gap: 6px; }
svg text { user-select: none; }
footer.appendix {
  margin-top: 36px; padding-top: 14px; border-top: 1px solid var(--line);
  font-size: 12px; color: var(--muted);
}
footer.appendix summary { cursor: pointer; font-weight: 600; color: var(--ink2); width: fit-content; }
footer.appendix table { margin-top: 10px; font-size: 11px; }
footer.appendix code { font-size: 10.5px; word-break: break-all; }
.hw-note-box {
  margin-top: 10px; padding: 10px 12px; border: 1px solid var(--line);
  border-radius: 8px; background: #fafaf9; font-size: 12px; color: var(--ink2);
}
@media print {
  .bar, #cm-pills, #matrix-wl-pills, .drawer-close { display: none !important; }
  body { max-width: none; padding: 10px 14px; font-size: 11px; }
  .panel, .prof, .mcard { break-inside: avoid; }
  footer.appendix details { display: block; }
  footer.appendix { break-before: page; }
  footer.appendix table { font-size: 9px; }
  footer.appendix code { font-size: 8px; }
}
</style>
</head>
<body>
<h1>Post-quantum signatures: BLINCS-128-0x5B, BLINCS-144-0x5C, BLINCS-160-0x5D, Bonsai, SLH-DSA, FN-DSA-512, ML-DSA-44 &amp; FAEST-EM-128s</h1>
<p class="sub">
  Single-core, bare-metal comparison of post-quantum signature schemes across 7 CPUs (Apple M6/M4, Zen 5, Ice Lake, Zen 3, AmpereOne) plus <b>ARM Cortex-M (M4/M33 &amp; M55 Helium MVE)</b> —
  weighting <b>signature &amp; verifying-key wire size</b> alongside verification latency, signing latency, key generation, and large-message scaling.
  Switch machines or wire-size modes in the bar below; click any scheme card to toggle it on or off, and click any workload card to inspect all raw per-layout batch samples, cycles, and IPC.
</p>

<details class="run">
  <summary>About this run — methodology &amp; printable PDF report</summary>
  <dl id="prov-dl"></dl>
</details>

<div class="bar">
  <div class="bar-group" id="host-pills"><span class="bar-label">Machine</span></div>
  <div class="bar-group" id="wire-pills">
    <span class="bar-label">Wire Size</span>
    <button class="pill active" data-wire="total">Verifying key + Signature</button>
    <button class="pill" data-wire="sig">Signature only</button>
  </div>
</div>

<div class="profiles" id="profiles"></div>

<h2>1. Wire footprint &amp; core 64 B latency</h2>
<div class="two-col">
  <div class="panel">
    <div class="panel-head">
      <h3 id="wire-panel-title">Fixed Wire Footprint (bytes — lower is better)</h3>
      <span class="panel-note">Exact protocol constants</span>
    </div>
    <div id="wire-bars"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3 id="speed-panel-title">Core Latency — 64 B message (1 core, median)</h3>
      <span class="panel-note" id="host-badge"></span>
    </div>
    <div id="speed-bars"></div>
  </div>
</div>

<h2>2. Size × Speed trade-off explorer (Pareto frontier)</h2>
<p class="sub" style="margin-bottom:10px">
  Bottom-left is smaller and faster. Toggle <b>Signature only</b> vs <b>Public key + Signature</b> in the sticky bar to see how ML-DSA-44's 1,312 B public key shifts the total wire comparison. Hover any point for cycles, IPC, and assumptions.
</p>
<div class="two-col">
  <div class="panel">
    <div class="panel-head">
      <h3>Wire size vs. Verify time (64 B, log scale)</h3>
      <span class="panel-note">Lower &amp; left = better</span>
    </div>
    <div id="pareto-verify"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3>Wire size vs. Sign time (64 B, log scale)</h3>
      <span class="panel-note">Lower &amp; left = better</span>
    </div>
    <div id="pareto-sign"></div>
  </div>
</div>

<h2>3. Message-size scaling (64 B → 16 MiB)</h2>
<p class="sub" style="margin-bottom:10px">
  How verify and sign latency scale from small 64 B hashes/headers up to 16 MiB release artifacts across BLAKE3, SHA-256, SHAKE256, and AES-based post-quantum signatures. Hover any column to read exact latency and throughput.
</p>
<div class="two-col">
  <div class="panel">
    <div class="panel-head">
      <h3>Verify latency by message size (log-log)</h3>
      <span class="panel-note">16 distinct keys &amp; valid signatures</span>
    </div>
    <div id="scale-verify"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3>Sign latency by message size (log-log)</h3>
      <span class="panel-note">16 distinct keys, fresh randomness</span>
    </div>
    <div id="scale-sign"></div>
  </div>
</div>

<h2>4. Explorable workload cards — click any card for raw layout samples &amp; hardware counters</h2>
<div class="cards" id="detail-cards"></div>
<div id="drawer"></div>

<h2>5. All bare-metal machines side by side</h2>
<div style="display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:8px;margin-bottom:8px">
  <span class="sub" style="margin:0">Click any machine row to switch all charts above to that CPU. Shaded cell marks fastest active scheme on that CPU.</span>
  <div class="bar-group" id="matrix-wl-pills"></div>
</div>
<div class="panel" style="overflow-x:auto">
  <table class="tbl" id="host-table"></table>
</div>

<h2>6. ARM Cortex-M embedded comparison (M4F / M33 scalar vs M55 Helium MVE)</h2>
<p class="sub" style="margin-bottom:10px">
  Comparing hardware-measured <b>STM32F407VG Cortex-M4F</b> cycles/code/stack from <a href="https://github.com/mupq/pqm4" target="_blank" rel="noopener">mupq/pqm4</a>
  alongside exact-compression-calibrated Thumb-2 / Helium MVE models and real cross-compiled <code>thumbv7em-none-eabihf</code> verifier Flash &amp; call-graph peak stack footprints.
  Each row explicitly labels <span class="badge badge-hw">pqm4 hw</span> vs <span class="badge badge-model">calibrated model</span>.
</p>
<div class="bar-group" id="cm-pills" style="margin-bottom:12px">
  <span class="bar-label">Target MCU</span>
  <button class="pill active" data-cm="m4">Cortex-M4F / M33 (168 MHz, scalar Thumb-2)</button>
  <button class="pill" data-cm="m55">Cortex-M55 (400 MHz, 4-lane Helium MVE)</button>
</div>
<div class="two-col" style="margin-bottom:14px">
  <div class="panel">
    <div class="panel-head">
      <h3 id="cm-ver-title">Cortex-M Verify (64 B) — lower is better</h3>
      <span class="panel-note" id="cm-clock-note">168 MHz</span>
    </div>
    <div id="cm-ver-bars"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3 id="cm-sign-title">Cortex-M Sign (64 B) — lower is better</h3>
      <span class="panel-note">log-scaled bar width</span>
    </div>
    <div id="cm-sign-bars"></div>
  </div>
</div>
<div class="panel" style="overflow-x:auto">
  <table class="tbl" id="cm-table"></table>
</div>
<div class="hw-note-box">
  <b>Measured physical hardware wallets &amp; Cortex-M4 devices (ValarGroup, Dec 4, 2026):</b>
  <b>Keystone 3</b> (Cortex-M4 @ 204 MHz, QSPI flash, Bonsai PR #15 w/ <code>lib25519</code> SHA-512 asm): <b>3.24 s</b> key setup, <b>3.49 s</b> signing, <b>19.8 ms</b> verify (pure Rust PR #14: 3.4 s / 4.1 s / 26 ms).
  <b>Ledger Nano S Plus</b> (ST33K1, Bonsai PR #16 lean Rust): <b>11.10 s</b> setup, <b>11.85 s</b> median / <b>13.08 s</b> p90 signing (down from 20.33 s / 23.96 s).
  <b>Ledger Flex</b>: <b>11.38 s</b> setup, <b>12.12 s</b> median / <b>13.36 s</b> p90 signing.
</div>
<details class="run" style="margin-top:10px">
  <summary>Cortex-M calibration, cross-compilation &amp; Helium MVE methodology</summary>
  <dl>
    <dt>Hardware ground truth</dt>
    <dd><code>ML-DSA-44</code> (m4f), <code>FN-DSA-512</code> (<code>fndsa_provisional-512</code> m4f), <code>SLH-DSA-128s</code> (clean), and <code>SLH-DSA-128f</code> (clean) use direct STM32F407VG cycle, stack, and Flash measurements from <code>mupq/pqm4</code> (<code>benchmarks.csv</code>). <code>Bonsai (Regular)</code> uses ValarGroup's direct physical <b>Keystone 3</b> Cortex-M4 (@ 204 MHz, QSPI flash + 32 KiB cache, PR #15 w/ <code>lib25519</code> SHA-512 asm) measurements: 661.0M KG / 712.0M Sign / 4.04M Verify cycles (3.24 s / 3.49 s / 19.8 ms at 204 MHz; Custody scales directly from those measured per-block rates). <code>FAEST-EM-128s</code> is cross-checked against <code>pqm4</code>'s sister VOLE-in-the-head scheme <code>aimer128s</code> (277.4M Sign / 225.1M Verify cycles).</dd>
    <dt>Cross-compiled Flash &amp; stack</dt>
    <dd>Linked bare-metal <code>thumbv8m.main-none-eabihf</code> ELFs (<code>opt-level="z"</code>, LTO, <code>--gc-sections</code>, zero heap, 4 B <code>.bss</code>, using Z3-proved <code>blake3-servil-core</code> PR #629 exclusively — unsupported targets like <code>thumbv6m</code>/<code>thumbv7em</code>/<code>wasm32</code> refuse to compile): <b>BLINCS-128-0x5B</b> <code>signet-verify</code> fits in <b>28.1 KiB M33 / 45.3 KiB M55 MVE Flash</b>, <b>~3.4 KiB steady-state Verify stack</b> (<b>~6.7 KiB</b> one-time boot <code>initialize()</code>, down -87% from 51.7 KiB); standalone <code>#![no_std]</code> <code>&lt;16 KiB</code> SRAM KeyGen+Sign+Verify prototype fits in <b>41.0 KiB M33 / 58.1 KiB M55 MVE Flash</b> (<b>+186 B</b> with <code>--features glitch-hardening</code>) and <b>~4.8 KiB Sign stack</b>; <b>BLINCS-144-0x5C</b> 28.4 KiB M33 Flash / 5.1 KiB stack; <b>Bonsai</b> (<code>zpq-sha2-160 --no-default-features</code>, <code>thumbv7em</code>) 18,450 B Flash / 3,652 B stack.</dd>
    <dt>Primitive cycle calibration</dt>
    <dd><b>BLAKE3</b>: Z3-proved &amp; QEMU Cortex-M33/M55 verified <code>blake3-servil-core</code> Thumb-2 kernels (<code>PR #620/#629</code>, pure integer — leaves <code>CONTROL.FPCA = 0</code> untouched on RTOSes) using deferred-rotation barrel-shifter fusion (-220 <code>ror.w</code>) and <code>r12</code> column↔diagonal handoff (-26 <code>ldr/str</code>): in-loop <code>chain32_trunc16_thumbv8m</code> (684 insns/step, 0 <code>ror.w</code> → ~730 cyc/step), <code>chain36_trunc20_thumbv8m</code> (702 insns/step → ~750 cyc/step), <code>chain40_trunc24_thumbv8m</code> (720 insns/step → ~770 cyc/step), <code>compress8_w36a_thumbv8m</code> (732 insns → ~795 cyc), <code>compress16a_thumbv8m</code> (874 insns → ~970 cyc), and 4-lane Helium <code>c/blake3_mve_thumbv8m.S</code> (1,589 insns / 4 → ~660 cyc/block on M55, wired into <code>hash_pairs</code>, <code>hash_packed</code>, <code>Batch</code>, and <code>hash_counter_range</code> in PR #629). <b>SHA-256 / SHA-512</b>: Keystone 3 hardware measures ~2,822 cyc/SHA-256 and 9,384 cyc/SHA-512 (46 µs @ 204 MHz with <code>lib25519</code> asm); zero-wait-state M55 models 4-lane MVE SHA-256 (~1,250 cyc/block) + scalar SHA-512 (~3,600 cyc/block — Helium MVE has no 64-bit integer SIMD).</dd>
    <dt>Key takeaways</dt>
    <dd>With Bonsai's real Keystone 3 Cortex-M4 hardware cycles (4.04M Verify / 712M Sign) and our Z3-proved Thumb-2 &amp; Helium MVE kernels, <b>BLINCS-128-0x5B</b> delivers <b>4.12× faster Verify</b> (0.98M cyc = 5.84 ms vs 24.0 ms — also 1.44× faster than <code>pqm4</code> ML-DSA-44!) and <b>2.21× faster Sign</b> (1.92 s vs 4.24 s Regular / 3.24× vs 6.22 s Custody) while cutting wire size to <b>6,080 B</b> (6,112 B VK+Sig — 22.2% smaller than Bonsai's 7,852 B). <b>BLINCS-144-0x5C</b> (8,912 B sig, 1.30M cyc = 7.75 ms Verify, 2.40 s Sign) and <b>BLINCS-160-0x5D</b> (12,272 B sig, 1.61M cyc = 9.60 ms Verify, 2.91 s Sign) also beat Bonsai on pre-Helium Cortex-M33 and unlock 4-lane Helium MVE on Cortex-M55/M85.</dd>
  </dl>
</details>

<footer class="appendix" id="provenance-appendix">
  <details id="appendix-details">
    <summary>Appendix: Reproducibility &amp; Source Provenance (URLs, versions, Git commits, BLAKE3 source hashes &amp; printable PDF)</summary>
    <div id="appendix-body"></div>
  </details>
</footer>

<div id="tip"></div>

<script>
const REPORT = @REPORT_JSON@;
const ORDER = [
  "signet", "signet144", "signet160", "bonsai_regular", "bonsai_custody",
  "slh_dsa_sha2_128s", "slh_dsa_sha2_128f", "fndsa512",
  "mldsa44", "mldsa44_vg", "faest_em_128s"
].filter(k => REPORT.contenders[k]);
const MSG_POINTS = ["64 B", "1 KiB", "64 KiB", "1 MiB", "16 MiB"];
const MSG_BYTES = { "64 B": 64, "1 KiB": 1024, "64 KiB": 65536, "1 MiB": 1048576, "16 MiB": 16777216 };

let state = {
  host: REPORT.host_order[0],
  wire: "total", // "total" (pk + sig stacked) or "sig"
  enabled: Object.fromEntries(ORDER.map(k => [k, true])),
  openCard: null,
  matrixWl: "verify|64 B",
  cmTarget: "m4",
};

function fmtTime(ns) {
  if (!ns || !isFinite(ns)) return "—";
  if (ns >= 1e9) return (ns / 1e9).toFixed(2) + " s";
  if (ns >= 1e6) return (ns / 1e6).toFixed(2) + " ms";
  if (ns >= 1e3) return (ns / 1e3).toFixed(1) + " µs";
  return Math.round(ns) + " ns";
}
function fmtInt(n) { return Math.round(n).toLocaleString("en-US"); }
function fmtBytes(b) { return fmtInt(b) + " B"; }
function wireVal(cKey) {
  const info = REPORT.contenders[cKey];
  return state.wire === "sig" ? info.sig_bytes : info.wire_bytes;
}
function wireLabel() {
  return state.wire === "sig" ? "Signature size" : "Verifying key + Signature";
}
function activeContenders() {
  return ORDER.filter(k => state.enabled[k]);
}
function cell(hostKey, workload, point, cKey) {
  const h = REPORT.hosts[hostKey];
  return h && h.data[workload] && h.data[workload][point] && h.data[workload][point][cKey];
}

const tip = document.getElementById("tip");
function showTip(ev, html) {
  tip.innerHTML = html;
  tip.style.display = "block";
  const r = tip.getBoundingClientRect();
  let x = ev.clientX + 14, y = ev.clientY + 14;
  if (x + r.width > window.innerWidth - 8) x = Math.max(8, ev.clientX - r.width - 14);
  if (y + r.height > window.innerHeight - 8) y = Math.max(8, ev.clientY - r.height - 14);
  tip.style.left = x + "px";
  tip.style.top = y + "px";
}
function hideTip() { tip.style.display = "none"; }

function renderProvenance() {
  const h = REPORT.hosts[state.host];
  const dl = document.getElementById("prov-dl");
  const repoBase = "https://github.com/devonjonte/bench-sigs";
  const rows = [
    ["Harness & raw data", `<a href="${repoBase}" target="_blank" rel="noopener">devonjonte/bench-sigs</a> · <a href="${repoBase}/tree/main/results/2026-12-05-blincs-0x5b-0x5c-0x5d" target="_blank" rel="noopener">raw TSVs, SHA256SUMS &amp; BLAKE3SUMS</a> · <a href="${repoBase}/blob/main/build.rs" target="_blank" rel="noopener">build.rs</a> · <a href="./bench-sigs-report.pdf" target="_blank" rel="noopener">PDF report (with full provenance appendix)</a>`],
    ["Selected host", `${h.meta.short} (${h.meta.cpu || h.meta.host}) · governor: ${h.meta.governor || "unknown"} · ${h.meta.arch}`],
    ["Methodology", "4 alternating fresh-process rounds per host (2 rounds for Bonsai Custody; stack-offset layout variation, --when-quiet load gating via bench-hashes clocks crate, self-verification before timing, 5 ms idle-gap cells)."],
    ["Clock & counters", `${h.meta.wall_clock || "CLOCK_MONOTONIC_RAW"} · ${h.meta.counter_overhead || ""}`],
    ["Full provenance", `See the <a href="#provenance-appendix" onclick="document.getElementById('appendix-details').open=true">Appendix: Reproducibility &amp; Source Provenance</a> at the bottom of this page for every upstream URL, version, Git commit, and BLAKE3 source archive hash.`],
    ["Generated", REPORT.generated_utc],
  ];
  dl.innerHTML = rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("");

  // Unobtrusive Appendix table at the bottom of the page (auto-expanded when printing to PDF)
  const byRepoCommit = new Map();
  const provRows = [];
  for (const k of ORDER) {
    const c = REPORT.contenders[k];
    const dedup = `${c.repo_url}|${c.commit}`;
    if (byRepoCommit.has(dedup)) {
      const existing = byRepoCommit.get(dedup);
      if (!existing.name.includes(c.name)) existing.name += ` / ${c.name}`;
      continue;
    }
    const row = {
      name: c.name,
      version: c.version || c.param,
      repo_url: c.repo_url,
      commit: c.commit,
      b3_tar: c.b3_tar || "—",
    };
    byRepoCommit.set(dedup, row);
    provRows.push(row);
  }
  for (const s of (REPORT.support_provenance || [])) {
    provRows.push(s);
  }
  const appEl = document.getElementById("appendix-body");
  if (appEl) {
    appEl.innerHTML = `
      <p style="margin:8px 0">
        Every benchmarked codebase is pinned below by upstream URL, version/branch, Git commit hash, and canonical <b>BLAKE3</b> source hash
        (<code>git archive --format=tar &lt;commit&gt; | b3sum</code>). Raw 7-host measurements and their <code>SHA256SUMS</code> / <code>BLAKE3SUMS</code>
        live in <a href="${repoBase}/tree/main/results/2026-12-05-blincs-0x5b-0x5c-0x5d" target="_blank" rel="noopener">devonjonte/bench-sigs/results/2026-12-05-blincs-0x5b-0x5c-0x5d</a>
        (<a href="./bench-sigs-report.pdf" target="_blank" rel="noopener">printable PDF report</a>).
      </p>
      <p style="margin:6px 0">
        <b>Reproduce:</b> <code>git clone ${repoBase}.git &amp;&amp; cd bench-sigs &amp;&amp; sh tools/fetch_deps.sh &amp;&amp; BENCH_SIGS_DEPS="$PWD/deps" cargo build --release --locked &amp;&amp; ./target/release/bench-sigs --self-test</code>
      </p>
      <div style="overflow-x:auto">
        <table class="tbl">
          <thead><tr>
            <th>Codebase / Artifact</th>
            <th style="text-align:left">Version / Branch</th>
            <th style="text-align:left">Source URL &amp; Git Commit</th>
            <th style="text-align:left">BLAKE3 Source Hash (<code>git archive | b3sum</code>)</th>
          </tr></thead>
          <tbody>
            ${provRows.map(r => `<tr>
              <td><b>${r.name}</b></td>
              <td style="text-align:left">${r.version || ""}</td>
              <td style="text-align:left"><a href="${r.repo_url}" target="_blank" rel="noopener">${r.repo_url.replace("https://", "")}</a><br><code>${r.commit}</code></td>
              <td style="text-align:left"><code>${r.b3_tar}</code></td>
            </tr>`).join("")}
          </tbody>
        </table>
      </div>
    `;
  }
}

function renderBar() {
  const hp = document.getElementById("host-pills");
  hp.innerHTML = `<span class="bar-label">Machine</span>` + REPORT.host_order.map(hk => {
    const m = REPORT.hosts[hk].meta;
    return `<button class="pill ${state.host === hk ? "active" : ""}" data-host="${hk}">${m.short}</button>`;
  }).join("");
  hp.querySelectorAll("button").forEach(btn => {
    btn.onclick = () => { state.host = btn.dataset.host; renderAll(); };
  });

  document.querySelectorAll("#wire-pills button").forEach(btn => {
    btn.classList.toggle("active", btn.dataset.wire === state.wire);
    btn.onclick = () => { state.wire = btn.dataset.wire; renderAll(); };
  });
}

function toggleContender(ck) {
  if (state.enabled[ck] && activeContenders().length === 1) return;
  state.enabled[ck] = !state.enabled[ck];
  renderAll();
}

function renderProfiles() {
  const el = document.getElementById("profiles");
  el.innerHTML = ORDER.map(ck => {
    const info = REPORT.contenders[ck];
    const on = state.enabled[ck];
    return `<div class="prof ${on ? "" : "off"}" role="button" tabindex="0" aria-pressed="${on}" data-c="${ck}" style="--c:${info.color}" title="Click to ${on ? "hide" : "show"} ${info.short}">
      <div class="prof-title"><span>${info.name}</span><span class="prof-state">${on ? "on" : "off"}</span></div>
      <div class="prof-param">${info.param}</div>
      <div class="prof-meta">${info.assumption}</div>
      <div class="prof-sizes mono">
        <span>Sig <b>${fmtBytes(info.sig_bytes)}</b></span>
        <span>PK <b>${fmtBytes(info.pk_bytes)}</b></span>
        <span>PK+Sig <b>${fmtBytes(info.wire_bytes)}</b></span>
        <span>SK/Seed <b>${fmtBytes(info.sk_bytes)}</b></span>
      </div>
    </div>`;
  }).join("");
  el.querySelectorAll(".prof").forEach(card => {
    const ck = card.dataset.c;
    card.onclick = () => toggleContender(ck);
    card.onkeydown = ev => {
      if (ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        toggleContender(ck);
      }
    };
  });
}

function renderHeroBars() {
  const cs = activeContenders();
  // 1. Wire footprint panel
  const maxWire = Math.max(...cs.map(ck => REPORT.contenders[ck].wire_bytes), 1);
  const wTitle = state.wire === "sig"
    ? "Signature Size (bytes — smaller is better)"
    : "Wire Footprint = Signature + Verifying Key (bytes — smaller is better)";
  document.getElementById("wire-panel-title").textContent = wTitle;

  const legendHtml = state.wire === "total"
    ? `<div class="wire-legend"><span><i></i>Signature</span><span><i class="pk"></i>Verifying key (stacked)</span></div>`
    : "";

  const wireHtml = legendHtml + cs.map(ck => {
    const info = REPORT.contenders[ck];
    const sigPct = (info.sig_bytes / maxWire) * 100;
    const pkPct = Math.max((info.pk_bytes / maxWire) * 100, 1.0); // keep 32 B visibly present
    const val = state.wire === "sig" ? info.sig_bytes : info.wire_bytes;
    const extra = state.wire === "sig"
      ? `VK ${fmtBytes(info.pk_bytes)} · VK+Sig ${fmtBytes(info.wire_bytes)} · Base64 ${fmtBytes(Math.ceil(info.sig_bytes / 3) * 4)}`
      : `${fmtBytes(info.sig_bytes)} sig + ${fmtBytes(info.pk_bytes)} verifying key = ${fmtBytes(info.wire_bytes)}`;
    const barInner = state.wire === "sig"
      ? `<div class="bar-fill solo" style="width:${(info.sig_bytes / Math.max(...cs.map(x => REPORT.contenders[x].sig_bytes))) * 100}%;background:${info.color}"></div>`
      : `<div class="bar-fill" style="width:${sigPct}%;background:${info.color}"></div><div class="bar-fill split-pk" style="left:${sigPct}%;width:${pkPct}%;background-color:${info.color}"></div>`;
    return `<div class="bar-row">
      <div class="bar-name"><span class="sw" style="background:${info.color}"></span>${info.short}</div>
      <div class="bar-track">${barInner}</div>
      <div class="bar-val mono"><b>${fmtBytes(val)}</b></div>
    </div>
    <div class="bar-sub mono">${extra}</div>`;
  }).join("");
  document.getElementById("wire-bars").innerHTML = wireHtml;

  // 2. Speed summary panel
  const h = REPORT.hosts[state.host];
  document.getElementById("host-badge").textContent = `${h.meta.short} · ${h.meta.arch}`;
  const ops = [
    ["verify", "64 B", "Verify (64 B)"],
    ["sign", "64 B", "Sign (64 B)"],
    ["keygen", "seed", "Keygen / Load"],
  ];
  let speedHtml = "";
  for (const [wl, pt, label] of ops) {
    const vals = cs.map(ck => cell(state.host, wl, pt, ck)?.median_ns || 0);
    const maxV = Math.max(...vals, 1);
    const minV = Math.min(...vals.filter(v => v > 0));
    speedHtml += `<div style="font-size:11px;font-weight:600;color:#4b5563;margin:8px 0 3px;text-transform:uppercase;letter-spacing:.03em">${label}</div>`;
    for (const ck of cs) {
      const info = REPORT.contenders[ck];
      const d = cell(state.host, wl, pt, ck);
      if (!d) continue;
      // Log-scaled width so 30 us and 10 ms are both legible
      const lo = Math.log10(Math.max(minV * 0.5, 100));
      const hi = Math.log10(Math.max(maxV * 1.15, minV * 2));
      const pct = Math.max(8, Math.min(100, ((Math.log10(Math.max(d.median_ns, 1)) - lo) / (hi - lo)) * 100));
      const ratio = d.median_ns / minV;
      const ratioStr = ratio < 1.03 ? "fastest"
        : ratio >= 1e6 ? (ratio / 1e6).toFixed(1) + "M×"
        : ratio >= 1e3 ? (ratio / 1e3).toFixed(1) + "k×"
        : ratio.toFixed(1) + "×";
      speedHtml += `<div class="bar-row" style="margin:4px 0">
        <div class="bar-name"><span class="sw" style="background:${info.color}"></span>${info.short}</div>
        <div class="bar-track"><div class="bar-fill" style="width:${pct}%;background:${info.color}"></div></div>
        <div class="bar-val mono"><b>${fmtTime(d.median_ns)}</b> <span style="color:#6b7280;font-size:10px">${ratioStr}</span></div>
      </div>`;
    }
  }
  document.getElementById("speed-bars").innerHTML = speedHtml;
}

function renderPareto(containerId, workload) {
  const cs = activeContenders();
  const W = 520, H = 250, ml = 62, mr = 26, mt = 20, mb = 40;
  const pw = W - ml - mr, ph = H - mt - mb;
  const pts = cs.map(ck => {
    const d = cell(state.host, workload, "64 B", ck);
    return d ? { ck, info: REPORT.contenders[ck], x: wireVal(ck), y: d.median_ns, d } : null;
  }).filter(Boolean);
  if (!pts.length) { document.getElementById(containerId).innerHTML = "<p class='panel-note'>No data</p>"; return; }

  const minX = Math.min(...pts.map(p => p.x)) * 0.85;
  const maxX = Math.max(...pts.map(p => p.x)) * 1.12;
  const logMinY = Math.floor(Math.log10(Math.min(...pts.map(p => p.y)) * 0.6));
  const logMaxY = Math.ceil(Math.log10(Math.max(...pts.map(p => p.y)) * 1.6));
  const sx = x => ml + ((x - minX) / Math.max(maxX - minX, 1)) * pw;
  const sy = y => mt + ph - ((Math.log10(Math.max(y, 1)) - logMinY) / Math.max(logMaxY - logMinY, 1)) * ph;

  let svg = `<svg viewBox="0 0 ${W} ${H}" width="100%" style="display:block">`;
  // Subtle "better" corner hint
  svg += `<rect x="${ml}" y="${mt}" width="${pw}" height="${ph}" fill="#fafaf9" stroke="#e5e7eb"/>`;
  svg += `<text x="${ml + 8}" y="${mt + ph - 8}" font-size="10" fill="#9ca3af">↙ smaller &amp; faster</text>`;

  // Y grid (powers of 10)
  for (let e = logMinY; e <= logMaxY; e++) {
    const y = sy(Math.pow(10, e));
    svg += `<line x1="${ml}" y1="${y}" x2="${ml + pw}" y2="${y}" stroke="#e5e7eb" stroke-dasharray="2,3"/>`;
    svg += `<text x="${ml - 6}" y="${y + 3}" text-anchor="end" font-size="10" fill="#6b7280" class="mono">${fmtTime(Math.pow(10, e))}</text>`;
  }
  // X ticks
  for (let i = 0; i <= 4; i++) {
    const xv = minX + (maxX - minX) * (i / 4);
    const x = sx(xv);
    svg += `<line x1="${x}" y1="${mt}" x2="${x}" y2="${mt + ph}" stroke="#f1f1ef"/>`;
    svg += `<text x="${x}" y="${mt + ph + 16}" text-anchor="middle" font-size="10" fill="#6b7280" class="mono">${Math.round(xv)} B</text>`;
  }
  svg += `<text x="${ml + pw / 2}" y="${H - 6}" text-anchor="middle" font-size="11" fill="#4b5563">${wireLabel()} (bytes)</text>`;

  // Plot points with simple vertical anti-collision nudge for close labels
  const placed = pts.map(p => ({ ...p, cx: sx(p.x), cy: sy(p.y) })).sort((a, b) => a.cy - b.cy);
  const labelBoxes = [];
  for (const p of placed) {
    const anchor = p.cx > ml + pw * 0.68 ? "end" : "start";
    const dx = anchor === "end" ? -10 : 10;
    let ly = p.cy;
    for (let tries = 0; tries < 8; tries++) {
      const clash = labelBoxes.some(b => Math.abs(b.x - p.cx) < 105 && Math.abs(b.y - ly) < 22);
      if (!clash) break;
      ly += (tries % 2 === 0 ? 1 : -1) * (12 + Math.floor(tries / 2) * 10);
      ly = Math.max(mt + 12, Math.min(mt + ph - 10, ly));
    }
    labelBoxes.push({ x: p.cx, y: ly });
    svg += `<g class="pt" data-ck="${p.ck}" style="cursor:pointer">`;
    if (Math.abs(ly - p.cy) > 6) {
      svg += `<line x1="${p.cx}" y1="${p.cy}" x2="${p.cx + dx * 0.7}" y2="${ly}" stroke="${p.info.color}" stroke-width="0.9" opacity="0.5"/>`;
    }
    svg += `<circle cx="${p.cx}" cy="${p.cy}" r="6.5" fill="${p.info.color}" stroke="#fff" stroke-width="1.8"/>`;
    svg += `<text x="${p.cx + dx}" y="${ly - 2}" text-anchor="${anchor}" font-size="10.5" font-weight="600" fill="${p.info.color}">${p.info.short}</text>`;
    svg += `<text x="${p.cx + dx}" y="${ly + 10}" text-anchor="${anchor}" font-size="9.5" fill="#6b7280" class="mono">${fmtBytes(p.x)} · ${fmtTime(p.y)}</text>`;
    svg += `</g>`;
  }
  svg += `</svg>`;
  const el = document.getElementById(containerId);
  el.innerHTML = svg;
  el.querySelectorAll(".pt").forEach(g => {
    const ck = g.dataset.ck;
    const p = pts.find(z => z.ck === ck);
    g.onmousemove = ev => showTip(ev, `
      <div><b>${p.info.name}</b> (${p.info.param})</div>
      <div class="mono">Sig: ${fmtBytes(p.info.sig_bytes)} · PK: ${fmtBytes(p.info.pk_bytes)} · PK+Sig: ${fmtBytes(p.info.wire_bytes)}</div>
      <div class="mono">${workload} 64 B: <b>${fmtTime(p.d.median_ns)}</b> (IQR ${fmtTime(p.d.q1_ns)}–${fmtTime(p.d.q3_ns)})</div>
      <div class="mono">${fmtInt(p.d.cycles)} cyc · ${p.d.ipc} IPC · ${p.d.mhz} MHz</div>
      <div style="color:#d1d5db;margin-top:2px">${p.info.assumption}</div>
    `);
    g.onmouseleave = hideTip;
  });
}

function renderScaling(containerId, workload) {
  const cs = activeContenders();
  const W = 520, H = 240, ml = 62, mr = 20, mt = 18, mb = 36;
  const pw = W - ml - mr, ph = H - mt - mb;
  const allVals = [];
  for (const ck of cs) for (const pt of MSG_POINTS) {
    const d = cell(state.host, workload, pt, ck);
    if (d) allVals.push(d.median_ns);
  }
  if (!allVals.length) { document.getElementById(containerId).innerHTML = "<p class='panel-note'>No data</p>"; return; }
  const logMinY = Math.floor(Math.log10(Math.min(...allVals) * 0.7));
  const logMaxY = Math.ceil(Math.log10(Math.max(...allVals) * 1.4));
  const sx = i => ml + (i / (MSG_POINTS.length - 1)) * pw;
  const sy = y => mt + ph - ((Math.log10(Math.max(y, 1)) - logMinY) / Math.max(logMaxY - logMinY, 1)) * ph;

  let svg = `<svg viewBox="0 0 ${W} ${H}" width="100%" style="display:block">`;
  svg += `<rect x="${ml}" y="${mt}" width="${pw}" height="${ph}" fill="#fafaf9" stroke="#e5e7eb"/>`;
  for (let e = logMinY; e <= logMaxY; e++) {
    const y = sy(Math.pow(10, e));
    svg += `<line x1="${ml}" y1="${y}" x2="${ml + pw}" y2="${y}" stroke="#e5e7eb" stroke-dasharray="2,3"/>`;
    svg += `<text x="${ml - 6}" y="${y + 3}" text-anchor="end" font-size="10" fill="#6b7280" class="mono">${fmtTime(Math.pow(10, e))}</text>`;
  }
  MSG_POINTS.forEach((pt, i) => {
    const x = sx(i);
    svg += `<line x1="${x}" y1="${mt}" x2="${x}" y2="${mt + ph}" stroke="#f1f1ef"/>`;
    svg += `<text x="${x}" y="${mt + ph + 16}" text-anchor="middle" font-size="10" fill="#6b7280" class="mono">${pt}</text>`;
  });

  for (const ck of cs) {
    const info = REPORT.contenders[ck];
    const coords = [];
    MSG_POINTS.forEach((pt, i) => {
      const d = cell(state.host, workload, pt, ck);
      if (d) coords.push([sx(i), sy(d.median_ns)]);
    });
    if (coords.length > 1) {
      svg += `<polyline fill="none" stroke="${info.color}" stroke-width="2.4" points="${coords.map(c => c.join(",")).join(" ")}"/>`;
    }
    for (const [cx, cy] of coords) {
      svg += `<circle cx="${cx}" cy="${cy}" r="3.8" fill="${info.color}" stroke="#fff" stroke-width="1.2"/>`;
    }
  }

  // Hover bands per message size
  const bandW = pw / (MSG_POINTS.length - 1);
  MSG_POINTS.forEach((pt, i) => {
    const x0 = Math.max(ml, sx(i) - bandW / 2);
    const x1 = Math.min(ml + pw, sx(i) + bandW / 2);
    svg += `<rect class="band" data-pt="${pt}" x="${x0}" y="${mt}" width="${x1 - x0}" height="${ph}" fill="transparent" style="cursor:crosshair"/>`;
  });
  svg += `</svg>`;

  const el = document.getElementById(containerId);
  el.innerHTML = svg;
  el.querySelectorAll(".band").forEach(r => {
    const pt = r.dataset.pt;
    const nb = MSG_BYTES[pt];
    r.onmousemove = ev => {
      const rows = cs.map(ck => {
        const info = REPORT.contenders[ck];
        const d = cell(state.host, workload, pt, ck);
        if (!d) return "";
        const mbs = nb >= 65536 ? ` · ${((nb / 1e6) / (d.median_ns / 1e9)).toFixed(0)} MB/s` : "";
        return `<div class="row mono"><span class="sw" style="background:${info.color}"></span>${info.short}: <b>${fmtTime(d.median_ns)}</b>${mbs} (${d.ipc} IPC)</div>`;
      }).join("");
      showTip(ev, `<div style="margin-bottom:3px"><b>${workload} — ${pt}</b></div>${rows}`);
    };
    r.onmouseleave = hideTip;
  });
}

const CARD_SPECS = [
  ["keygen", "seed", "Keygen / Load (seed)"],
  ["verify", "64 B", "Verify · 64 B (warm)"],
  ["verify_idle", "64 B", "Verify · 64 B (5 ms idle)"],
  ["sign", "64 B", "Sign · 64 B (warm)"],
  ["sign_idle", "64 B", "Sign · 64 B (5 ms idle)"],
  ["verify", "1 MiB", "Verify · 1 MiB"],
  ["sign", "1 MiB", "Sign · 1 MiB"],
  ["verify", "16 MiB", "Verify · 16 MiB"],
  ["sign", "16 MiB", "Sign · 16 MiB"],
];

function renderCards() {
  const cs = activeContenders();
  const el = document.getElementById("detail-cards");
  el.innerHTML = CARD_SPECS.map(([wl, pt, title], idx) => {
    const key = `${wl}|${pt}`;
    const isOpen = state.openCard === key;
    const rows = cs.map(ck => {
      const info = REPORT.contenders[ck];
      const d = cell(state.host, wl, pt, ck);
      return `<div class="mcard-row">
        <span class="left"><span class="sw" style="background:${info.color}"></span>${info.short}</span>
        <span class="mono"><b>${d ? fmtTime(d.median_ns) : "—"}</b></span>
      </div>`;
    }).join("");
    return `<div class="mcard ${isOpen ? "open" : ""}" data-key="${key}">
      <div class="mcard-title"><span>${title}</span><span style="color:#9ca3af;font-weight:400">${isOpen ? "open" : "inspect ▾"}</span></div>
      ${rows}
    </div>`;
  }).join("");

  el.querySelectorAll(".mcard").forEach(card => {
    card.onclick = () => {
      state.openCard = state.openCard === card.dataset.key ? null : card.dataset.key;
      renderCards();
      renderDrawer();
    };
  });
}

function renderDrawer() {
  const drawer = document.getElementById("drawer");
  if (!state.openCard) { drawer.className = ""; drawer.innerHTML = ""; return; }
  const [wl, pt] = state.openCard.split("|");
  const spec = CARD_SPECS.find(s => s[0] === wl && s[1] === pt);
  const cs = activeContenders();

  // Build SVG strip plot of all raw per-layout batch samples
  const allNs = [];
  for (const ck of cs) {
    const d = cell(state.host, wl, pt, ck);
    if (d) d.samples.forEach(s => allNs.push(s.ns));
  }
  const minNs = allNs.length ? Math.min(...allNs) : 1;
  const maxNs = allNs.length ? Math.max(...allNs, minNs * 1.1) : 10;
  const logLo = Math.log10(minNs * 0.85);
  const logHi = Math.log10(maxNs * 1.18);
  const W = 720, rowH = 34, ml = 120, mr = 24, mt = 14, mb = 24;
  const H = mt + cs.length * rowH + mb;
  const sx = ns => ml + ((Math.log10(Math.max(ns, 1)) - logLo) / Math.max(logHi - logLo, 0.01)) * (W - ml - mr);

  let stripSvg = `<svg viewBox="0 0 ${W} ${H}" width="100%" style="display:block;max-width:860px;margin-bottom:10px">`;
  cs.forEach((ck, i) => {
    const info = REPORT.contenders[ck];
    const d = cell(state.host, wl, pt, ck);
    const cy = mt + i * rowH + rowH / 2;
    stripSvg += `<text x="${ml - 10}" y="${cy + 4}" text-anchor="end" font-size="12" font-weight="600" fill="${info.color}">${info.short}</text>`;
    stripSvg += `<line x1="${ml}" y1="${cy}" x2="${W - mr}" y2="${cy}" stroke="#f3f4f6" stroke-width="6" stroke-linecap="round"/>`;
    if (d) {
      for (const s of d.samples) {
        const x = sx(s.ns);
        const jitter = ((s.r - 1.5) * 3.0);
        stripSvg += `<circle cx="${x}" cy="${cy + jitter}" r="3.2" fill="${info.color}" opacity="0.55"/>`;
      }
      const mx = sx(d.median_ns);
      stripSvg += `<line x1="${mx}" y1="${cy - 9}" x2="${mx}" y2="${cy + 9}" stroke="#111827" stroke-width="2"/>`;
    }
  });
  stripSvg += `<text x="${ml}" y="${H - 5}" font-size="10" fill="#6b7280" class="mono">${fmtTime(minNs)}</text>`;
  stripSvg += `<text x="${W - mr}" y="${H - 5}" text-anchor="end" font-size="10" fill="#6b7280" class="mono">${fmtTime(maxNs)} (log scale · vertical tick = median across 4 layouts)</text>`;
  stripSvg += `</svg>`;

  const tblRows = cs.map(ck => {
    const info = REPORT.contenders[ck];
    const d = cell(state.host, wl, pt, ck);
    if (!d) return "";
    return `<tr>
      <td><span class="sw" style="background:${info.color};margin-right:6px"></span><b>${info.name}</b></td>
      <td class="mono"><b>${fmtTime(d.median_ns)}</b></td>
      <td class="mono">${fmtTime(d.q1_ns)} – ${fmtTime(d.q3_ns)}</td>
      <td class="mono">${fmtTime(d.min_ns)} – ${fmtTime(d.max_ns)}</td>
      <td class="mono">${fmtInt(d.cycles)}</td>
      <td class="mono">${fmtInt(d.insns)}</td>
      <td class="mono">${d.ipc}</td>
      <td class="mono">${fmtInt(d.cache_misses)}</td>
      <td class="mono">${d.mhz} MHz</td>
      <td class="mono">${d.n_batches} (${fmtInt(d.total_calls)})</td>
    </tr>`;
  }).join("");

  drawer.className = "show";
  drawer.innerHTML = `
    <div class="drawer-head">
      <h3 style="margin:0">${spec ? spec[2] : state.openCard} — ${REPORT.hosts[state.host].meta.short}</h3>
      <button class="drawer-close" id="close-drawer">Close ✕</button>
    </div>
    ${stripSvg}
    <div style="overflow-x:auto">
      <table class="tbl">
        <thead><tr>
          <th>Scheme</th><th>Median</th><th>IQR (Q1–Q3)</th><th>Min–Max</th>
          <th>Cycles</th><th>Insns</th><th>IPC</th><th>Cache Misses</th><th>Clock</th><th>Batches (Calls)</th>
        </tr></thead>
        <tbody>${tblRows}</tbody>
      </table>
    </div>
  `;
  document.getElementById("close-drawer").onclick = () => { state.openCard = null; renderCards(); renderDrawer(); };
}

const MATRIX_WLS = [
  ["verify|64 B", "Verify 64 B"],
  ["sign|64 B", "Sign 64 B"],
  ["keygen|seed", "KeyGen"],
  ["verify|1 MiB", "Verify 1 MiB"],
  ["sign|16 MiB", "Sign 16 MiB"],
];

function renderHostTable() {
  const pills = document.getElementById("matrix-wl-pills");
  pills.innerHTML = MATRIX_WLS.map(([k, lbl]) =>
    `<button class="pill ${state.matrixWl === k ? "active" : ""}" data-mwl="${k}">${lbl}</button>`
  ).join("");
  pills.querySelectorAll("button").forEach(btn => {
    btn.onclick = () => { state.matrixWl = btn.dataset.mwl; renderHostTable(); };
  });

  const [wl, pt] = state.matrixWl.split("|");
  const cs = activeContenders();
  const el = document.getElementById("host-table");
  const head = `<thead><tr>
    <th>Bare-metal Machine</th>
    ${cs.map(ck => `<th><span class="sw" style="background:${REPORT.contenders[ck].color};margin-right:4px"></span>${REPORT.contenders[ck].short}</th>`).join("")}
  </tr></thead>`;
  const rows = REPORT.host_order.map(hk => {
    const m = REPORT.hosts[hk].meta;
    const vals = cs.map(ck => cell(hk, wl, pt, ck)?.median_ns || Infinity);
    const best = Math.min(...vals);
    const tds = cs.map((ck, idx) => {
      const d = cell(hk, wl, pt, ck);
      const isFast = d && vals[idx] <= best * 1.015;
      return `<td class="mono ${isFast ? "fastest-cell" : ""}" style="${isFast ? `color:${REPORT.contenders[ck].color}` : ""}">${d ? fmtTime(d.median_ns) : "—"}</td>`;
    }).join("");
    return `<tr class="clickable ${state.host === hk ? "active-host" : ""}" data-host="${hk}">
      <td><b>${m.short}</b><div style="font-size:11px;color:#6b7280;font-weight:400">${m.arch}</div></td>
      ${tds}
    </tr>`;
  }).join("");
  el.innerHTML = head + `<tbody>${rows}</tbody>`;
  el.querySelectorAll("tr.clickable").forEach(tr => {
    tr.onclick = () => { state.host = tr.dataset.host; renderAll(); };
  });
}

function fmtCyc(c) {
  if (!c || !isFinite(c)) return "—";
  if (c >= 1e9) return (c / 1e9).toFixed(2) + " G";
  if (c >= 1e6) return (c / 1e6).toFixed(2) + " M";
  if (c >= 1e3) return (c / 1e3).toFixed(1) + " k";
  return Math.round(c).toString();
}

function renderCortexM() {
  const cm = REPORT.cortex_m;
  if (!cm) return;
  document.querySelectorAll("#cm-pills button").forEach(btn => {
    btn.classList.toggle("active", btn.dataset.cm === state.cmTarget);
    btn.onclick = () => { state.cmTarget = btn.dataset.cm; renderCortexM(); };
  });

  const isM55 = state.cmTarget === "m55";
  const mhz = isM55 ? cm.clocks_mhz.m55 : cm.clocks_mhz.m4;
  const cycKey = isM55 ? "m55_cyc" : "m4_cyc";
  const targetName = isM55 ? "Cortex-M55 Helium MVE (400 MHz)" : "Cortex-M4F / M33 (168 MHz)";
  document.getElementById("cm-ver-title").textContent = `${targetName} — Verify (64 B)`;
  document.getElementById("cm-sign-title").textContent = `${targetName} — Sign (64 B)`;
  document.getElementById("cm-clock-note").textContent = `${mhz} MHz · wall time = cycles / ${mhz}M`;

  const cs = activeContenders().filter(ck => cm.schemes[ck]);

  function drawCmBars(elId, op) {
    const nsVals = cs.map(ck => (cm.schemes[ck][cycKey][op] / (mhz * 1e6)) * 1e9);
    const minV = Math.min(...nsVals.filter(v => v > 0));
    const maxV = Math.max(...nsVals, 1);
    const lo = Math.log10(Math.max(minV * 0.5, 1000));
    const hi = Math.log10(Math.max(maxV * 1.15, minV * 2));
    document.getElementById(elId).innerHTML = cs.map((ck, idx) => {
      const info = REPORT.contenders[ck];
      const sc = cm.schemes[ck];
      const cyc = sc[cycKey][op];
      const ns = nsVals[idx];
      const pct = Math.max(8, Math.min(100, ((Math.log10(Math.max(ns, 1)) - lo) / (hi - lo)) * 100));
      const ratio = ns / minV;
      const rStr = ratio < 1.03 ? "fastest" : ratio >= 1e3 ? (ratio / 1e3).toFixed(1) + "k×" : ratio.toFixed(1) + "×";
      return `<div class="bar-row" style="margin:5px 0">
        <div class="bar-name"><span class="sw" style="background:${info.color}"></span>${info.short}</div>
        <div class="bar-track"><div class="bar-fill solo" style="width:${pct}%;background:${info.color}"></div></div>
        <div class="bar-val mono"><b>${fmtTime(ns)}</b> <span style="color:#6b7280;font-size:10px">${rStr}</span></div>
      </div>`;
    }).join("");
  }
  drawCmBars("cm-ver-bars", "verify");
  drawCmBars("cm-sign-bars", "sign");

  const verNsAll = cs.map(ck => (cm.schemes[ck][cycKey].verify / (mhz * 1e6)) * 1e9);
  const bestVer = Math.min(...verNsAll);

  const head = `<thead><tr>
    <th>Scheme</th>
    <th>Provenance</th>
    <th>KeyGen (${mhz} MHz)</th>
    <th>Sign 64 B (${mhz} MHz)</th>
    <th>Verify 64 B (${mhz} MHz)</th>
    <th>M4→M55 Ver (cyc)</th>
    <th>Verify Flash</th>
    <th>Verify Stack</th>
  </tr></thead>`;

  const body = cs.map(ck => {
    const info = REPORT.contenders[ck];
    const sc = cm.schemes[ck];
    const c = sc[cycKey];
    const toNs = x => (x / (mhz * 1e6)) * 1e9;
    const isHw = !isM55 && sc.m4_kind === "hw";
    const badge = isHw
      ? `<span class="badge badge-hw">${sc.m4_label}</span>`
      : `<span class="badge badge-model">${isM55 ? sc.m55_label : sc.m4_label}</span>`;
    const gain = sc.m4_cyc.verify / sc.m55_cyc.verify;
    const fl = sc.flash_bytes ? `${(sc.flash_bytes / 1024).toFixed(1)} KiB` : "est.";
    const st = sc.verify_stack ? `${(sc.verify_stack / 1024).toFixed(1)} KiB` : "est.";
    const vFast = toNs(c.verify) <= bestVer * 1.02;
    return `<tr title="${sc.note.replace(/"/g, "&quot;")}">
      <td><span class="sw" style="background:${info.color};margin-right:6px"></span><b>${info.short}</b></td>
      <td style="text-align:left">${badge}</td>
      <td class="mono">${fmtTime(toNs(c.keygen))}<div style="font-size:10px;color:#6b7280">${fmtCyc(c.keygen)} cyc</div></td>
      <td class="mono">${fmtTime(toNs(c.sign))}<div style="font-size:10px;color:#6b7280">${fmtCyc(c.sign)} cyc</div></td>
      <td class="mono ${vFast ? "fastest-cell" : ""}"><b>${fmtTime(toNs(c.verify))}</b><div style="font-size:10px;color:#6b7280">${fmtCyc(c.verify)} cyc</div></td>
      <td class="mono">${gain.toFixed(2)}×</td>
      <td class="mono">${fl}<div style="font-size:10px;color:#6b7280">${sc.flash_src}</div></td>
      <td class="mono">${st}</td>
    </tr>`;
  }).join("");
  document.getElementById("cm-table").innerHTML = head + `<tbody>${body}</tbody>`;
}

function renderAll() {
  renderBar();
  renderProvenance();
  renderProfiles();
  renderHeroBars();
  renderPareto("pareto-verify", "verify");
  renderPareto("pareto-sign", "sign");
  renderScaling("scale-verify", "verify");
  renderScaling("scale-sign", "sign");
  renderCards();
  renderDrawer();
  renderHostTable();
  renderCortexM();
}

renderAll();
window.addEventListener("beforeprint", () => {
  const ad = document.getElementById("appendix-details");
  if (ad) ad.open = true;
});
if (new URLSearchParams(window.location.search).get("print") === "1") {
  const ad = document.getElementById("appendix-details");
  if (ad) ad.open = true;
}
</script>
</body>
</html>
"""


def main():
    if len(sys.argv) < 3:
        sys.exit("usage: build_map.py <out_html> <host:stdout_path> [...]")
    out_html = Path(sys.argv[1])
    hosts = {}
    host_order = []
    for spec in sys.argv[2:]:
        host_key, path_str = spec.split(":", 1)
        p = Path(path_str)
        if not p.exists():
            sys.exit(f"missing stdout file: {p}")
        hosts[host_key] = parse_host_stdout(host_key, p)
        host_order.append(host_key)

    from datetime import datetime, timezone
    report = {
        "generated_utc": datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC"),
        "contenders": CONTENDER_INFO,
        "support_provenance": SUPPORT_PROVENANCE,
        "host_order": host_order,
        "hosts": hosts,
        "cortex_m": CORTEX_M_DATA,
    }
    html = HTML_TEMPLATE.replace("@REPORT_JSON@", json.dumps(report, separators=(",", ":")))
    out_html.parent.mkdir(parents=True, exist_ok=True)
    out_html.write_text(html, encoding="utf-8")
    print(f"Wrote {out_html} ({len(html):,} bytes) covering {len(host_order)} hosts: {', '.join(host_order)}")


if __name__ == "__main__":
    main()
