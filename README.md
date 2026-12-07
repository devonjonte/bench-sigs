# bench-sigs

Single-core benchmark suite, interactive trade-off map, and printable PDF report comparing modern post-quantum signature schemes across **7 desktop, server, and ARM64 hosts** plus **ARM Cortex-M4F / M33 and Cortex-M55 (Helium MVE)** microcontrollers — giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- **Printable PDF report (with full BLAKE3 provenance appendix):** **[https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf](https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf)**
- Built on [`servil-software-factory/bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating).

## Contenders (9 modern schemes)

| Scheme | Parameterization | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---:|---:|---:|---:|---|
| **BLINCS-128-0x5F** | `BLINCS-BLAKE3-q1e10-128-hc8-f16a10-soa-t3-7-7-7-14` (`PID = 0x5F`, 128-bit HC8) | 6,480 B | **32 B** | 6,512 B | **32 B** | Hash-only (BLAKE3, $N = 16$ B, $q \le 10^{10}$) |
| **Bonsai (Regular)** | `ZPQ-B2SB-160` Regular (BLAKE2s/2b + WOTS+C, 512 top leaves, `zpq-blake2-160 0.4.0` unreleased) | 7,812 B | 40 B | 7,852 B | 60 B | Hash-only (BLAKE2s-256 + BLAKE2b-512, $q \le 2^{21}$) |
| **Bonsai (Custody)** | `ZPQ-B2SB-160` Custody (BLAKE2s/2b + WOTS+C, 65,536 top leaves, `zpq-blake2-160 0.4.0` unreleased) | 7,812 B | 40 B | 7,852 B | 60 B | Hash-only (BLAKE2s-256 + BLAKE2b-512, $q \le 2^{28}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1, small) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **SLH-DSA-128f** | FIPS 205 SHA2-128f (Cat. 1, fast) | 17,088 B | **32 B** | 17,120 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **FN-DSA-512** | Falcon-padded-512 (Cat. 1, fixed 666 B) | **666 B** | 897 B | **1,563 B** | 1,281 B | NTRU lattices (floating-point FFT sampler) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (`mldsa-native` v2.1.0, Cat. 2) | 2,420 B | 1,312 B | 3,732 B | 2,560 B | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (`pyca/verified-garbage`, Cat. 2) | 2,420 B | 1,312 B | 3,732 B | 2,560 B | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | 3,466 B | **32 B** | 3,498 B | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline 7-Host Results (2026-12-07, Single Core)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, 2 rounds for Bonsai Custody, multi-key pools, self-verified before timing).

### Hash-only signatures head-to-head (64 B & 1 MiB)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** *(bare metal)* | **BLINCS-128-0x5F** | 47.32 ms | **1.47 ms** | **12.85 µs** | **1.88 ms** | **150.40 µs** |
|   | Bonsai (Regular) | 13.84 ms | 11.55 ms | 43.35 µs | 152.54 ms | 625.04 µs |
|   | Bonsai (Custody) | 1.77 s | 17.71 ms | 43.34 µs | 19.41 ms | 625.16 µs |
|   | SLH-DSA-128f | 506.97 µs | 11.87 ms | 713.48 µs | 15.02 ms | 2.29 ms |
|   | SLH-DSA-128s | 32.48 ms | 246.35 ms | 246.81 µs | 249.53 ms | 1.81 ms |
| **Apple M4** *(bare metal)* | **BLINCS-128-0x5F** | 52.61 ms | **1.67 ms** | **14.61 µs** | **2.14 ms** | **171.17 µs** |
|   | Bonsai (Regular) | 15.05 ms | 12.47 ms | 47.62 µs | 166.55 ms | 690.73 µs |
|   | Bonsai (Custody) | 1.91 s | 19.06 ms | 47.37 µs | 20.93 ms | 685.77 µs |
|   | SLH-DSA-128f | 590.01 µs | 13.82 ms | 826.45 µs | 17.30 ms | 2.53 ms |
|   | SLH-DSA-128s | 37.10 ms | 282.50 ms | 280.94 µs | 287.62 ms | 1.97 ms |
| **Ryzen 7 9700X** *(Zen 5 AVX-512)* | **BLINCS-128-0x5F** | 17.97 ms | **559.69 µs** | **8.06 µs** | **744.69 µs** | **68.59 µs** |
|   | Bonsai (Regular) | 13.99 ms | 11.78 ms | 44.04 µs | 138.95 ms | 568.56 µs |
|   | Bonsai (Custody) | 1.79 s | 17.99 ms | 44.11 µs | 19.59 ms | 568.62 µs |
|   | SLH-DSA-128f | 159.69 µs | 3.76 ms | 316.00 µs | 6.99 ms | 1.92 ms |
|   | SLH-DSA-128s | 10.13 ms | 77.13 ms | 118.45 µs | 80.39 ms | 1.72 ms |
| **EPYC 9255** *(Zen 5 AVX-512)* | **BLINCS-128-0x5F** | 22.47 ms | **699.55 µs** | **10.18 µs** | **929.79 µs** | **85.47 µs** |
|   | Bonsai (Regular) | 17.65 ms | 14.87 ms | 55.53 µs | 175.46 ms | 715.94 µs |
|   | Bonsai (Custody) | 2.26 s | 22.63 ms | 55.48 µs | 24.67 ms | 714.14 µs |
|   | SLH-DSA-128f | 200.32 µs | 4.72 ms | 396.19 µs | 8.77 ms | 2.43 ms |
|   | SLH-DSA-128s | 12.83 ms | 97.55 ms | 150.48 µs | 101.50 ms | 2.18 ms |
| **Xeon Gold 6330** *(Ice Lake AVX-512)* | **BLINCS-128-0x5F** | 76.86 ms | **2.37 ms** | **23.08 µs** | **3.16 ms** | **281.67 µs** |
|   | Bonsai (Regular) | 51.36 ms | 43.36 ms | 163.62 µs | 631.59 ms | 2.29 ms |
|   | Bonsai (Custody) | 6.57 s | 66.00 ms | 163.61 µs | 72.28 ms | 2.27 ms |
|   | SLH-DSA-128f | 454.31 µs | 10.68 ms | 952.39 µs | 22.60 ms | 6.91 ms |
|   | SLH-DSA-128s | 28.83 ms | 219.05 ms | 372.76 µs | 231.10 ms | 6.32 ms |
| **2× EPYC 7443** *(Zen 3 AVX2)* | **BLINCS-128-0x5F** | 77.79 ms | **2.38 ms** | **17.55 µs** | **3.01 ms** | **227.71 µs** |
|   | Bonsai (Regular) | 23.14 ms | 19.55 ms | 75.57 µs | 263.27 ms | 952.85 µs |
|   | Bonsai (Custody) | 2.97 s | 29.80 ms | 75.67 µs | 32.47 ms | 951.99 µs |
|   | SLH-DSA-128f | 283.08 µs | 6.68 ms | 551.52 µs | 11.93 ms | 3.17 ms |
|   | SLH-DSA-128s | 18.03 ms | 136.69 ms | 207.65 µs | 142.24 ms | 2.82 ms |
| **AmpereOne (VM)** *(ARM64 VM)* | **BLINCS-128-0x5F** | 206.98 ms | **6.39 ms** | **35.99 µs** | **8.51 ms** | **709.37 µs** |
|   | Bonsai (Regular) | 27.58 ms | 23.41 ms | 90.38 µs | 329.17 ms | 1.18 ms |
|   | Bonsai (Custody) | 3.54 s | 35.95 ms | 90.90 µs | 39.09 ms | 1.17 ms |
|   | SLH-DSA-128f | 1.21 ms | 28.47 ms | 1.70 ms | 35.14 ms | 5.00 ms |
|   | SLH-DSA-128s | 77.57 ms | 590.09 ms | 585.99 µs | 596.95 ms | 3.86 ms |

### Lattice & AES/VOLE baselines (64 B & 1 MiB, same 7 hosts)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 2.59 ms / 12.4 µs / 10.3 µs / 0.0 µs | 81.0 µs / 38.2 µs / 29.3 µs / 1.82 ms | 11.8 µs / 12.7 µs / 9.2 µs / 1.49 ms | 2.25 ms / 1.28 ms / 867.5 µs / 2.57 ms | 2.19 ms / 1.26 ms / 846.5 µs / 2.21 ms |
| **Ryzen 7 9700X** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 3.48 ms / 9.9 µs / 16.8 µs / 0.0 µs | 100.8 µs / 37.0 µs / 38.7 µs / 1.34 ms | 20.4 µs / 11.4 µs / 11.1 µs / 1.12 ms | 1.86 ms / 1.49 ms / 1.39 ms / 2.79 ms | 1.78 ms / 1.48 ms / 1.36 ms / 2.56 ms |
| **EPYC 9255** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 4.45 ms / 12.5 µs / 21.2 µs / 0.0 µs | 127.3 µs / 46.7 µs / 48.9 µs / 1.68 ms | 25.7 µs / 14.4 µs / 13.9 µs / 1.41 ms | 2.34 ms / 1.89 ms / 1.75 ms / 3.51 ms | 2.24 ms / 1.86 ms / 1.71 ms / 3.23 ms |

### Key takeaways
- **`BLINCS-128-0x5F` vs `Bonsai` (`zpq-blake2-160 0.4.0` unreleased `main` @ `55798ebb147b`):** `BLINCS-128-0x5F` (`6,480 B` sig, `6,512 B` VK+Sig) is **1,340 B smaller on the wire** (`-17.1%`), signs 64 B **3.7×–21.3× faster** than Bonsai Regular and **5.6×–32.4× faster** than Bonsai Custody, verifies 64 B **2.5×–7.1× faster**, verifies 1 MiB **1.7×–8.4× faster** (`68.59 µs` vs `568.56 µs` on Ryzen 7 9700X), and supports **$10^{10}$ signatures** (vs $2^{21}$ Regular / $2^{28}$ Custody).
- **`BLINCS-128-0x5F` vs `SLH-DSA-128s` & `SLH-DSA-128f`:** `BLINCS-128-0x5F` is **17.4% smaller than `128s`** and **62.0% smaller than `128f`**, signs 64 B **57×–170× faster than `128s`** and **2.8×–8.3× faster than `128f`**, and verifies 64 B **11.8×–19.2× faster than `128s`** and **31×–56× faster than `128f`**.
- **Beating lattices on Verify & large messages:** On Zen 5 (`Ryzen 7 9700X`), hash-only `BLINCS-128-0x5F` verifies 64 B in **`8.06 µs`** (**1.42× faster than `ML-DSA-44`** `11.5 µs` and **2.53× faster than `FN-DSA-512`** `20.4 µs`!) and signs 64 B in **`559.69 µs`**; on Apple M6 it verifies 64 B in **`12.85 µs`** (virtually tied with `ML-DSA-44` `12.7 µs`). At 1 MiB, `BLINCS-128-0x5F` is the **#1 fastest verifier across all 7 machines** (**21.5× faster than `ML-DSA-44`** and **19.9× faster than `ML-DSA-44 (VG)`** on Ryzen 7 9700X).

## ARM Cortex-M Comparison (Pre-Helium M4F/M33 & Cortex-M55 Helium MVE)

Full interactive comparison in Section 6 of the [live map](https://devonjonte.github.io/bench-sigs/) and [PDF report](https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf):
- **Direct hardware ground truth (`mupq/pqm4` STM32F407VG @ 168 MHz):** `ML-DSA-44`, `FN-DSA-512`, `SLH-DSA-128s`, `SLH-DSA-128f`.
- **Direct physical hardware wallets (ValarGroup, Dec 4–6, 2026):**
  - **Ledger Nano S Plus** (ST33K1, Dec 6 BLAKE2s parents `55798ebb`): **9.56 s** median setup, **8.38 s** median / **9.46 s** p90 sign (down from historical SHA-2 PR #16: 11.10 s / 11.85 s / 13.08 s; Ledger Flex SHA-2: 11.38 s / 12.12 s / 13.36 s).
  - **Keystone 3** (Cortex-M4 @ 204 MHz, QSPI flash + 32 KiB cache, historical SHA-2 PR #15 `db950b52` w/ `lib25519` SHA-512 asm): **3.24 s** (`661.0M` cyc) setup, **3.49 s** (`712.0M` cyc) sign, **19.8 ms** (`4.04M` cyc) verify (used directly in the Cortex-M4 comparison table pending ValarGroup Keystone 3 BLAKE2 hardware data; Custody scales from those measured per-block rates: `2,822` cyc/SHA-256, `9,384` cyc/SHA-512).
- **Z3-proved & QEMU-verified Thumb-2 scalar kernels (`servil-software-factory/BLAKE3#620`):** deferred-rotation barrel-shifter fusion (`-220` `ror.w`), `r12` handoff (`-26` `ldr/str`), and in-loop `chain32_trunc16` (`684` insns/step, `0` `ror.w` → `~730` cyc) + `compress16a` (`874` insns → `~970` cyc) bring `BLINCS-128-0x5F` (`6,307,839` KG / `189,433` Sign / `752` Verify compressions) pre-Helium Cortex-M4/M33 Verify to **`0.60M` cycles (`3.56 ms` @ 168 MHz — `2.38×` faster than `pqm4` `ML-DSA-44` and `6.76×` faster than physical Keystone 3 Bonsai)** and Sign to **`142.6M` cycles (`0.85 s` sub-second @ 168 MHz — `4.99×` faster than Keystone 3 Bonsai Regular, `7.32×` faster than Custody)**.
- **Bare-metal `thumbv8m.main-none-eabihf` builds (`-C opt-level=s`, zero heap, `<16 KiB` SRAM):** `BLINCS-128-0x5F` `signet-verify` crate compiles to **9,387 B M33 / 9,405 B M55** (`~25.6 KiB` linked ELF with `blake3-servil-core`, **~2.8 KiB peak Verify stack**); standalone `#![no_std]` `CompactSignet` KeyGen+Sign+Verify crate compiles to **23,987 B M33 / 24,067 B M55** (`<16 KiB` SRAM); `Bonsai` **18,450 B Flash / 3,652 B stack**.
- **Helium MVE (Cortex-M55 @ 400 MHz):** BLAKE3 gains **~2.0×** from 4-lane 32-bit MVE (`blake3_mve_thumbv8m.S`), SHA-256 gains **~1.44×** batched, and SHA-512 stays **1.0×** (Helium MVE has no 64-bit integer SIMD), lifting `BLINCS-128-0x5F` to **1.33 ms Verify** and **0.31 s Sign** (ahead of Bonsai's 3.63 ms Verify / 0.75 s Sign).

## Reproducing

```sh
git clone https://github.com/devonjonte/bench-sigs.git && cd bench-sigs
sh tools/fetch_deps.sh
BENCH_SIGS_DEPS="$PWD/deps" cargo build --release --locked
./target/release/bench-sigs --self-test
for c in signet bonsai_regular bonsai_custody slh_dsa_sha2_128s slh_dsa_sha2_128f fndsa512 mldsa44 mldsa44_vg faest_em_128s; do
  ./target/release/bench-sigs --contender "$c" --when-quiet
done
```

Raw 7-host TSVs, `SHA256SUMS`, and `BLAKE3SUMS` live in [`results/2026-12-06-blincs-0x5f/`](results/2026-12-06-blincs-0x5f/).

---

## Appendix: Reproducibility & Source Provenance

Every benchmarked codebase and supporting artifact is pinned below by upstream URL, version/branch, 40-hex Git commit, and canonical **BLAKE3** source archive hash (`git archive --format=tar <commit> | b3sum`).

| Codebase / Artifact | Version / Branch | Upstream URL & Git Commit | BLAKE3 Source Hash (`git archive \| b3sum`) |
|---|---|---|---|
| **BLINCS-128-0x5F** | `0.1.0` (`exp/blincs-q10a`) | [`github.com/devonjonte/signet`](https://github.com/devonjonte/signet/tree/affcdefea3e8c983fa052c181da67c20663aecef) · `affcdefea3e8c983fa052c181da67c20663aecef` | `ed0837a335f5471b00e66715199102ba497fd08af0e90a648491a0300b854d61` |
| **blake3-servil-core (pure upstream `next`)** | `next` (`#635/#636/#638/#639/#641`, zero fork) | [`github.com/servil-software-factory/BLAKE3`](https://github.com/servil-software-factory/BLAKE3/tree/8288b84abcd01fe73b2d795790ec5d061ee2355a) · `8288b84abcd01fe73b2d795790ec5d061ee2355a` | `f09a925cdfef83bd3876f2deef919099a10c7c2b6ee0ea9f8d8f4e0126ed068d` |
| **blake3-servil-core (Cortex-M barrel-shifter + chain)** | `PR #620` (`opt/thumbv8m-ldr-and-w36`) | [`github.com/devonjonte/BLAKE3`](https://github.com/devonjonte/BLAKE3/tree/b53f6d86408742574de5a9b20179c43c2caac32e) · `b53f6d86408742574de5a9b20179c43c2caac32e` | `7d541f0259be253a6923763e500fe43ad86df4df52c42ceec99600178796dbd4` |
| **Bonsai (Regular & Custody)** | `zpq-blake2-160 0.4.0` (unreleased `main`, PR #40; `default-features=false, features=["sign"]`) | [`github.com/valargroup/bonsai`](https://github.com/valargroup/bonsai/commit/55798ebb147b4293c4d7708e15b458645a407941) · `55798ebb147b4293c4d7708e15b458645a407941` | `bcd833a420127b3be6b21a0c178b431898b4bef707934918aea84c5960a333ea` |
| **Bonsai (historical SHA-2 Keystone 3 M4)** | `0.1.0` (`PR #15`, `adam/keystone-sha512-asm`) | [`github.com/valargroup/bonsai`](https://github.com/valargroup/bonsai/commit/db950b52933c726dc52ad6c4ae324eba922e8c7d) · `db950b52933c726dc52ad6c4ae324eba922e8c7d` | `94b4d0075f7757a353bd46c43ce3d9aead3b65dbb76b1b3ab55fc3ba9facc52a` |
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
