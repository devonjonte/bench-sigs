# bench-sigs

Single-core benchmark suite, interactive trade-off map, and printable PDF report comparing modern post-quantum signature schemes across **7 desktop, server, and ARM64 hosts** plus **ARM Cortex-M4F / M33 and Cortex-M55 (Helium MVE)** microcontrollers — giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- **Printable PDF report (with full BLAKE3 provenance appendix):** **[https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf](https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf)**
- Built on [`servil-software-factory/bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating).

## Contenders (11 modern schemes)

| Scheme | Parameterization | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---:|---:|---:|---:|---|
| **BLINCS-128-0x5B** | `BLINCS-BLAKE3-q1e12-128-hc16-f12-7-7-7-7-14` (`PID = 0x5B`, 128-bit HC16) | 6,080 B | **32 B** | 6,112 B | **32 B** | Hash-only (BLAKE3, $N = 16$ B, $q \le 2^{40}$) |
| **BLINCS-144-0x5C** | `BLINCS-BLAKE3-q1e12-160-hc16-f14-7-7-7-7-14` (`PID = 0x5C`, 144-bit HC16) | 8,912 B | 40 B | 8,952 B | **32 B** | Hash-only (BLAKE3, $N = 20$ B, $q \le 2^{40}$) |
| **BLINCS-160-0x5D** | `BLINCS-BLAKE3-q1e12-192-hc16-f16-7-7-7-7-14` (`PID = 0x5D`, 160-bit PQ HC16) | 12,272 B | 48 B | 12,320 B | **32 B** | Hash-only (BLAKE3, $N = 24$ B, $q \le 2^{40}$) |
| **Bonsai (Regular)** | `ZPQ-SHA2-160` Regular (512 top leaves, PR #14/#15 opt) | 7,812 B | 40 B | 7,852 B | 60 B | Hash-only (SHA-256 + SHA-512, $q \le 2^{21}$) |
| **Bonsai (Custody)** | `ZPQ-SHA2-160` Custody (65,536 top leaves, PR #14/#15 opt) | 7,812 B | 40 B | 7,852 B | 60 B | Hash-only (SHA-256 + SHA-512, $q \le 2^{28}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1, small) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **SLH-DSA-128f** | FIPS 205 SHA2-128f (Cat. 1, fast) | 17,088 B | **32 B** | 17,120 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **FN-DSA-512** | Falcon-padded-512 (Cat. 1, fixed 666 B) | **666 B** | 897 B | **1,563 B** | 1,281 B | NTRU lattices (floating-point FFT sampler) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (`mldsa-native` v2.1.0, Cat. 2) | 2,420 B | 1,312 B | 3,732 B | 2,560 B | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (`pyca/verified-garbage`, Cat. 2) | 2,420 B | 1,312 B | 3,732 B | 2,560 B | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | 3,466 B | **32 B** | 3,498 B | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline 7-Host Results (2026-12-05, Single Core)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, 2 rounds for Bonsai Custody, multi-key pools, self-verified before timing).

### Hash-only signatures head-to-head (64 B & 1 MiB)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** *(bare metal)* | **BLINCS-128-0x5B** | 67.75 ms | **3.21 ms** | **19.14 µs** | **3.62 ms** | **155.99 µs** |
|  | **BLINCS-144-0x5C** | 87.41 ms | 4.58 ms | 22.68 µs | 4.99 ms | 159.38 µs |
|  | **BLINCS-160-0x5D** | 104.33 ms | 5.30 ms | 28.56 µs | 5.71 ms | 165.17 µs |
|  | Bonsai (Regular) | 21.50 ms | 18.42 ms | 34.74 µs | 1.00 s | 536.43 µs |
|  | Bonsai (Custody) | 2.75 s | 28.44 ms | 34.81 µs | 30.18 ms | 536.46 µs |
|  | SLH-DSA-128f | 506.97 µs | 11.87 ms | 713.48 µs | 15.02 ms | 2.29 ms |
|  | SLH-DSA-128s | 32.48 ms | 246.35 ms | 246.81 µs | 249.53 ms | 1.81 ms |
| **Apple M4** *(bare metal)* | **BLINCS-128-0x5B** | 75.75 ms | **3.67 ms** | **21.57 µs** | **4.13 ms** | **176.51 µs** |
|  | **BLINCS-144-0x5C** | 98.46 ms | 5.19 ms | 25.57 µs | 5.67 ms | 179.95 µs |
|  | **BLINCS-160-0x5D** | 115.70 ms | 5.95 ms | 32.29 µs | 6.41 ms | 186.12 µs |
|  | Bonsai (Regular) | 23.17 ms | 19.87 ms | 40.13 µs | 1.08 s | 588.97 µs |
|  | Bonsai (Custody) | 3.01 s | 31.04 ms | 40.52 µs | 33.04 ms | 588.79 µs |
|  | SLH-DSA-128f | 590.01 µs | 13.82 ms | 826.45 µs | 17.30 ms | 2.53 ms |
|  | SLH-DSA-128s | 37.10 ms | 282.50 ms | 280.94 µs | 287.62 ms | 1.97 ms |
| **Ryzen 7 9700X** *(Zen 5 AVX-512)* | **BLINCS-128-0x5B** | 26.95 ms | **1.24 ms** | **12.16 µs** | **1.42 ms** | **73.00 µs** |
|  | **BLINCS-144-0x5C** | 34.16 ms | 1.59 ms | 13.45 µs | 1.78 ms | 73.51 µs |
|  | **BLINCS-160-0x5D** | 41.90 ms | 1.93 ms | 15.48 µs | 2.11 ms | 76.07 µs |
|  | Bonsai (Regular) | 7.75 ms | 8.45 ms | 58.56 µs | 885.01 ms | 977.20 µs |
|  | Bonsai (Custody) | 991.87 ms | 11.45 ms | 59.51 µs | 13.15 ms | 979.17 µs |
|  | SLH-DSA-128f | 159.69 µs | 3.76 ms | 316.00 µs | 6.99 ms | 1.92 ms |
|  | SLH-DSA-128s | 10.13 ms | 77.13 ms | 118.45 µs | 80.39 ms | 1.72 ms |
| **EPYC 9255** *(Zen 5 AVX-512)* | **BLINCS-128-0x5B** | 33.66 ms | **1.55 ms** | **15.41 µs** | **1.78 ms** | **90.54 µs** |
|  | **BLINCS-144-0x5C** | 42.68 ms | 1.99 ms | 17.00 µs | 2.22 ms | 92.81 µs |
|  | **BLINCS-160-0x5D** | 52.42 ms | 2.41 ms | 19.62 µs | 2.63 ms | 95.44 µs |
|  | Bonsai (Regular) | 9.78 ms | 10.64 ms | 73.42 µs | 1.11 s | 1.23 ms |
|  | Bonsai (Custody) | 1.25 s | 14.43 ms | 73.19 µs | 16.56 ms | 1.23 ms |
|  | SLH-DSA-128f | 200.32 µs | 4.72 ms | 396.19 µs | 8.77 ms | 2.43 ms |
|  | SLH-DSA-128s | 12.83 ms | 97.55 ms | 150.48 µs | 101.50 ms | 2.18 ms |
| **Xeon Gold 6330** *(Ice Lake AVX-512)* | **BLINCS-128-0x5B** | 116.12 ms | **5.34 ms** | **37.73 µs** | **6.12 ms** | **296.91 µs** |
|  | **BLINCS-144-0x5C** | 149.27 ms | 6.91 ms | 42.15 µs | 7.70 ms | 301.74 µs |
|  | **BLINCS-160-0x5D** | 179.94 ms | 8.29 ms | 48.93 µs | 9.08 ms | 308.29 µs |
|  | Bonsai (Regular) | 24.88 ms | 29.43 ms | 187.78 µs | 3.55 s | 3.30 ms |
|  | Bonsai (Custody) | 3.18 s | 38.73 ms | 187.92 µs | 45.63 ms | 3.30 ms |
|  | SLH-DSA-128f | 454.31 µs | 10.68 ms | 952.39 µs | 22.60 ms | 6.91 ms |
|  | SLH-DSA-128s | 28.83 ms | 219.05 ms | 372.76 µs | 231.10 ms | 6.32 ms |
| **2× EPYC 7443** *(Zen 3 AVX2)* | **BLINCS-128-0x5B** | 118.54 ms | **5.37 ms** | **26.32 µs** | **6.04 ms** | **235.97 µs** |
|  | **BLINCS-144-0x5C** | 147.09 ms | 6.65 ms | 31.25 µs | 7.28 ms | 241.31 µs |
|  | **BLINCS-160-0x5D** | 174.08 ms | 7.84 ms | 37.39 µs | 8.41 ms | 246.99 µs |
|  | Bonsai (Regular) | 10.81 ms | 13.38 ms | 97.15 µs | 1.64 s | 1.71 ms |
|  | Bonsai (Custody) | 1.38 s | 17.17 ms | 96.99 µs | 20.35 ms | 1.71 ms |
|  | SLH-DSA-128f | 283.08 µs | 6.68 ms | 551.52 µs | 11.93 ms | 3.17 ms |
|  | SLH-DSA-128s | 18.03 ms | 136.69 ms | 207.65 µs | 142.24 ms | 2.82 ms |
| **AmpereOne (VM)** *(ARM64 VM)* | **BLINCS-128-0x5B** | 318.11 ms | **14.51 ms** | **54.86 µs** | **16.68 ms** | **723.52 µs** |
|  | **BLINCS-144-0x5C** | 397.74 ms | 17.99 ms | 66.36 µs | 20.23 ms | 743.08 µs |
|  | **BLINCS-160-0x5D** | 485.58 ms | 21.69 ms | 83.99 µs | 23.97 ms | 753.93 µs |
|  | Bonsai (Regular) | 47.06 ms | 40.55 ms | 86.97 µs | 2.13 s | 1.19 ms |
|  | Bonsai (Custody) | 6.03 s | 62.11 ms | 87.24 µs | 65.94 ms | 1.18 ms |
|  | SLH-DSA-128f | 1.21 ms | 28.47 ms | 1.70 ms | 35.14 ms | 5.00 ms |
|  | SLH-DSA-128s | 77.57 ms | 590.09 ms | 585.99 µs | 596.95 ms | 3.86 ms |

### Lattice & AES/VOLE baselines (64 B & 1 MiB, same 7 hosts)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 2.59 ms / 12.4 µs / 10.3 µs / 0.05 µs | 81.0 / 38.2 / **29.3 µs** / 1.82 ms | 11.8 / 12.7 / **9.2 µs** / 1.49 ms | 2.25 / 1.28 / **0.87** / 2.57 ms | 2.19 / 1.26 / **0.85** / 2.21 ms |
| **Ryzen 7 9700X** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 3.48 ms / 9.9 µs / 16.8 µs / 0.02 µs | 100.8 / **37.0** / 38.7 µs / 1.34 ms | 20.4 / 11.5 / **11.1 µs** / 1.12 ms | 1.86 / 1.49 / **1.39** / 2.79 ms | 1.78 / 1.48 / **1.36** / 2.56 ms |
| **EPYC 9255** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 4.45 ms / 12.5 µs / 21.2 µs / 0.02 µs | 127.3 / **46.7** / 48.9 µs / 1.68 ms | 25.7 / 14.4 / **13.9 µs** / 1.41 ms | 2.34 / 1.89 / **1.75** / 3.51 ms | 2.24 / 1.86 / **1.71** / 3.23 ms |

### Key takeaways
- **`BLINCS-128-0x5B` vs latest `Bonsai` (PR #14/#15 `db950b52`):** `BLINCS-128-0x5B` (`6,080 B` sig, superseding `0x58` by `-640 B`) is **1,740 B smaller on the wire** (`6,112 B` vs `7,852 B`, `-22.2%`), signs 64 B **2.5×–6.8× faster** than Bonsai Regular and **3.1×–9.2× faster** than Bonsai Custody, verifies 64 B **1.5×–5.0× faster**, verifies 1 MiB **1.6×–13.1× faster** (`74.4 µs` vs `977 µs` on Ryzen 7 9700X), and supports **$2^{40}$ signatures** (vs $2^{21}$ Regular / $2^{28}$ Custody).
- **`BLINCS-128-0x5B` vs `SLH-DSA-128s` & `SLH-DSA-128f`:** `BLINCS-128-0x5B` is **22.5% smaller than `128s`** and **64.3% smaller than `128f`**, signs 64 B **25×–77× faster than `128s`** and **1.22×–3.7× faster than `128f`**, and verifies 64 B **7.8×–12.4× faster than `128s`** and **22×–37× faster than `128f`**.
- **Large messages (1 MiB & 16 MiB):** `BLINCS-128-0x5B` (`74.4 µs` Verify 1 MiB on 9700X, `155 µs` on M6) and `BLINCS-144-0x59` (`76.7 µs` on 9700X, `160 µs` on M6) are **#1 and #2 fastest verifiers at 1 MiB across all 7 machines** (including **18.3× faster than ML-DSA-44 VG** on Ryzen 7 9700X).

## ARM Cortex-M Comparison (Pre-Helium M4F/M33 & Cortex-M55 Helium MVE)

Full interactive comparison in Section 6 of the [live map](https://devonjonte.github.io/bench-sigs/) and [PDF report](https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf):
- **Direct hardware ground truth (`mupq/pqm4` STM32F407VG @ 168 MHz):** `ML-DSA-44`, `FN-DSA-512`, `SLH-DSA-128s`, `SLH-DSA-128f`.
- **Direct physical hardware wallets (ValarGroup, Dec 4, 2026):**
  - **Keystone 3** (Cortex-M4 @ 204 MHz, QSPI flash + 32 KiB cache, Bonsai PR #15 w/ `lib25519` SHA-512 asm): **3.24 s** (`661.0M` cyc) setup, **3.49 s** (`712.0M` cyc) sign, **19.8 ms** (`4.04M` cyc) verify (used directly in the Cortex-M4 comparison table; Custody scales from those measured per-block rates: `2,822` cyc/SHA-256, `9,384` cyc/SHA-512).
  - **Ledger Nano S Plus** (ST33K1, Bonsai PR #16 lean Rust): **11.10 s** setup, **11.85 s** median / **13.08 s** p90 sign; **Ledger Flex**: **11.38 s** setup, **12.12 s** median / **13.36 s** p90 sign.
- **Z3-proved & QEMU-verified Thumb-2 scalar kernels (`servil-software-factory/BLAKE3#620` @ `b53f6d86`):** deferred-rotation barrel-shifter fusion (`-220` `ror.w`), `r12` handoff (`-26` `ldr/str`), and in-loop `chain32_trunc16` (`684` insns/step, `0` `ror.w` → `~730` cyc) / `chain36_trunc20` (`702` insns/step → `~750` cyc) + `compress16a` (`874` insns → `~970` cyc) bring `BLINCS-128-0x5B` pre-Helium Cortex-M4/M33 Verify to **`0.98M` cycles (`5.84 ms` @ 168 MHz — `1.44×` faster than `pqm4` `ML-DSA-44` and `4.12×` faster than physical Keystone 3 Bonsai)** and Sign to **`322M` cycles (`1.92 s` @ 168 MHz — `2.21×` faster than Keystone 3 Bonsai Regular, `3.24×` faster than Custody)**. `BLINCS-144-0x59` reaches **`1.34M` cycles (`7.95 ms`) Verify** and **`2.49 s` Sign**.
- **Exact bare-metal `thumbv7em-none-eabihf` ELF verifier sizes (`opt-level="z"`, LTO, `--gc-sections`, 0 B `.data`/`.bss`):** `BLINCS-128-0x5B` **13.0 KiB Flash / 3.3 KiB peak stack** (smaller Flash AND smaller stack than Bonsai!); `BLINCS-144-0x59` **13.2 KiB Flash / 5.1 KiB peak stack**; `Bonsai` **18,450 B Flash / 3,652 B stack**.
- **Helium MVE (Cortex-M55 @ 400 MHz):** BLAKE3 gains **~2.0×** from 4-lane 32-bit MVE (`blake3_mve_thumbv8m.S`), SHA-256 gains **~1.44×** batched, and SHA-512 stays **1.0×** (Helium MVE has no 64-bit integer SIMD), lifting `BLINCS-128-0x5B` (2.19 ms verify) and `BLINCS-144-0x59` (2.87 ms verify) ahead of Bonsai (3.63 ms verify).

## Reproducing

```sh
git clone https://github.com/devonjonte/bench-sigs.git && cd bench-sigs
sh tools/fetch_deps.sh
BENCH_SIGS_DEPS="$PWD/deps" cargo build --release --locked
./target/release/bench-sigs --self-test
for c in signet signet144 bonsai_regular bonsai_custody slh_dsa_sha2_128s slh_dsa_sha2_128f fndsa512 mldsa44 mldsa44_vg faest_em_128s; do
  ./target/release/bench-sigs --contender "$c" --when-quiet
done
```

Raw 7-host TSVs, `SHA256SUMS`, and `BLAKE3SUMS` live in [`results/2026-12-05-blincs-0x5b-0x5c-0x5d/`](results/2026-12-05-blincs-0x5b-0x5c-0x5d/) (and prior archive [`results/2026-12-04-opt-bonsai-cortexm/`](results/2026-12-04-opt-bonsai-cortexm/)).

---

## Appendix: Reproducibility & Source Provenance

Every benchmarked codebase and supporting artifact is pinned below by upstream URL, version/branch, 40-hex Git commit, and canonical **BLAKE3** source archive hash (`git archive --format=tar <commit> | b3sum`).

| Codebase / Artifact | Version / Branch | Upstream URL & Git Commit | BLAKE3 Source Hash (`git archive \| b3sum`) |
|---|---|---|---|
| **BLINCS-128-0x5B** | `0.1.0` (`PR #11`, `blincs-pid5b`) | [`github.com/devonjonte/signet`](https://github.com/devonjonte/signet/tree/9c8de5645ba59dd4f6dd89cd6c02b8fa616be6d2) · `9c8de5645ba59dd4f6dd89cd6c02b8fa616be6d2` | `93d3f359b72d3dee8c2ab158216f848407b659333628689cd25012b371746d20` |
| **BLINCS-144-0x59** | `0.1.0` (`PR #9`, `blincs144-pid59`) | [`github.com/devonjonte/signet`](https://github.com/devonjonte/signet/tree/5796aaa595a57f35e51aa9bab0b2148cd5fd2183) · `5796aaa595a57f35e51aa9bab0b2148cd5fd2183` | `8379cb5994bd76490293196bfcd382f9d751737d9df90ebf1ed0196aeaf0c7ca` |
| **blake3-servil-core (0.16.0-pre)** | `next` (`PRs #620–#625`) | [`github.com/servil-software-factory/BLAKE3`](https://github.com/servil-software-factory/BLAKE3/tree/3fb7f9382ceafb10e1f26bbd0f357962970496ed) · `3fb7f9382ceafb10e1f26bbd0f357962970496ed` | `7c2c34fbbd43d07f4a3471c74acd06f31b86bd479ff934f3b67015a47badf9f8` |
| **blake3-servil-core (Cortex-M barrel-shifter + chain)** | `PR #620` (`opt/thumbv8m-ldr-and-w36`) | [`github.com/devonjonte/BLAKE3`](https://github.com/devonjonte/BLAKE3/tree/b53f6d86408742574de5a9b20179c43c2caac32e) · `b53f6d86408742574de5a9b20179c43c2caac32e` | `7d541f0259be253a6923763e500fe43ad86df4df52c42ceec99600178796dbd4` |
| **Bonsai (Regular & Custody)** | `0.1.0` (`PR #14/#15`, `adam/keystone-sha512-asm`) | [`github.com/valargroup/bonsai`](https://github.com/valargroup/bonsai/tree/db950b52933c726dc52ad6c4ae324eba922e8c7d) · `db950b52933c726dc52ad6c4ae324eba922e8c7d` | `94b4d0075f7757a353bd46c43ce3d9aead3b65dbb76b1b3ab55fc3ba9facc52a` |
| **SLH-DSA-128s & 128f** | `sphincsplus` master | [`github.com/sphincs/sphincsplus`](https://github.com/sphincs/sphincsplus/tree/7ec789ace6874d875f4bb84cb61b81155398167e) · `7ec789ace6874d875f4bb84cb61b81155398167e` | `752d4a6809ac304e53a3a34dc8629c1fe08d178e453c445487d23aafa77c03ec` |
| **FN-DSA-512 (Falcon-512)** | `PQClean` master | [`github.com/PQClean/PQClean`](https://github.com/PQClean/PQClean/tree/0586a824fc0d49df0b6b6e9179d8d15d06d0974f) · `0586a824fc0d49df0b6b6e9179d8d15d06d0974f` | `963e93b5b270a26d310a51315b9004498a1c820ed756b00392672f437a6d45ba` |
| **ML-DSA-44 (`mldsa-native`)** | `v2.1.0` | [`github.com/pq-code-package/mldsa-native`](https://github.com/pq-code-package/mldsa-native/tree/c9999d77599a9f0f0281ad745ad59a83f177b22c) · `c9999d77599a9f0f0281ad745ad59a83f177b22c` | `1ecc48438eab906b00f808196fb90400ff9a4435d251b5a417f14f9f4bd09985` |
| **ML-DSA-44 (`verified-garbage`)** | `main` | [`github.com/pyca/verified-garbage`](https://github.com/pyca/verified-garbage/tree/4d377d816f6d2920de6ba09db61921c40b7a46cc) · `4d377d816f6d2920de6ba09db61921c40b7a46cc` | `91077fb389111f59b08a4bd450ac21be901092401b88f927422063abf081827e` |
| **FAEST-EM-128s** | `v3.0.0` | [`github.com/faest-sign/faest-arch-opt`](https://github.com/faest-sign/faest-arch-opt/tree/1d8330979cb467c54edac43ffe695da249fa3417) · `1d8330979cb467c54edac43ffe695da249fa3417` | `ef2e8417736ffa62c2d6652e82a495d8ffe69c46a206572c59169939e53311e5` |
| **XKCP (Keccak)** | pinned by `faest-arch-opt` | [`github.com/XKCP/XKCP`](https://github.com/XKCP/XKCP/tree/eb5244d6b95fb1c434b211bac293093e18aa8fd1) · `eb5244d6b95fb1c434b211bac293093e18aa8fd1` | `430c85df9b5eb1527193a467d6ff5724e36b771e481c699fdb5a672b016689e5` |
| **`bench-hashes` `clocks` crate** | `next` | [`github.com/servil-software-factory/bench-hashes`](https://github.com/servil-software-factory/bench-hashes/tree/523e5c96126cf9cc2767e50095bf9e2abbf27abf) · `523e5c96126cf9cc2767e50095bf9e2abbf27abf` | `42d059ccfc582d5372f642e692cb0d322135703d1012dc3f03f373015f9ceeca` |
| **`mupq/pqm4` `benchmarks.csv`** | master (fetched 2026-12-04) | [`github.com/mupq/pqm4`](https://github.com/mupq/pqm4) · `benchmarks.csv` | `f8be8dbe43e42b1d6e9e53647db61ac1f69b8645a366ca78ed014f71359186c6` |

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
