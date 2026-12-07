# bench-sigs

Single-core benchmark suite, interactive trade-off map, and printable PDF report comparing modern post-quantum signature schemes across **7 desktop, server, and ARM64 hosts** plus **ARM Cortex-M4F / M33 and Cortex-M55 (Helium MVE)** microcontrollers — giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- **Printable PDF report (with full BLAKE3 provenance appendix):** **[https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf](https://devonjonte.github.io/bench-sigs/bench-sigs-report.pdf)**
- Built on [`servil-software-factory/bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating).

## Contenders (10 modern schemes)

| Scheme | Parameterization | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---:|---:|---:|---:|---|
| **BLINCS-128-0x5F** | `BLINCS-BLAKE3-q1e10-128-hc8-f16a10-soa-t3-7-7-7-14` (`PID = 0x5F`, 128-bit HC8) | 6,480 B | **32 B** | 6,512 B | **32 B** | Hash-only (BLAKE3, $N = 16$ B, $q \le 10^{10}$) |
| **Bonsai (Regular)** | `ZPQ-B2SB-160` Regular (BLAKE2s/2b + WOTS+C, 512 top leaves, `zpq-blake2-160 0.4.0` unreleased) | 7,812 B | 40 B | 7,852 B | 60 B | Hash-only (BLAKE2s-256 + BLAKE2b-512, $q \le 2^{21}$) |
| **Bonsai (Custody)** | `ZPQ-B2SB-160` Custody (BLAKE2s/2b + WOTS+C, 65,536 top leaves, `zpq-blake2-160 0.4.0` unreleased) | 7,812 B | 40 B | 7,852 B | 60 B | Hash-only (BLAKE2s-256 + BLAKE2b-512, $q \le 2^{28}$) |
| **leanSPHINCS** | leanSPHINCS as EthLib specifies it (Keccak-256, hypertree 10+8+8, FORS 24×10, WOTS+C; reference Rust port) | 7,740 B | **32 B** | 7,772 B | **32 B** | Hash-only (Keccak-256, $N = 16$ B, $q \le 2^{30}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1, small) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **SLH-DSA-128f** | FIPS 205 SHA2-128f (Cat. 1, fast) | 17,088 B | **32 B** | 17,120 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **FN-DSA-512** | Falcon-padded-512 (Cat. 1, fixed 666 B) | **666 B** | 897 B | **1,563 B** | 1,281 B | NTRU lattices (floating-point FFT sampler) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (`mldsa-native` v2.1.0, Cat. 2) | 2,420 B | 1,312 B | 3,732 B | 2,560 B | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (`pyca/verified-garbage`, Cat. 2) | 2,420 B | 1,312 B | 3,732 B | 2,560 B | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | 3,466 B | **32 B** | 3,498 B | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

### Pre-quantum baselines (for scale)

These four are what most signatures on the internet use today. A large quantum computer breaks all of them; they are here to show what the post-quantum schemes cost beside them.

On the page each scheme carries the symbol and colour range of its family: a solid circle for hash-based (violet, greens and teals), an open diamond for lattice-based (reds and oranges), an open square for other post-quantum (gold), and an open triangle for pre-quantum (greys). The first three symbols match [blincs.shieldedlabs.net](https://blincs.shieldedlabs.net/).

| Scheme | Parameterization | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---:|---:|---:|---:|---|
| **Ed25519** | EdDSA over Curve25519 (RFC 8032), `ring` 0.17.14 | 64 B | 32 B | 96 B | 32 B | Elliptic-curve discrete log (pre-quantum) |
| **ECDSA P-256** | NIST P-256 with SHA-256, `ring` 0.17.14 (uncompressed key, fixed-width signature) | 64 B | 65 B | 129 B | 32 B | Elliptic-curve discrete log (pre-quantum) |
| **ECDSA secp256k1** | Bitcoin Core's libsecp256k1 via `secp256k1` 0.33.1 (compressed key, compact signature) | 64 B | 33 B | 97 B | 32 B | Elliptic-curve discrete log (pre-quantum) |
| **RSA-2048** | PKCS#1 v1.5 with SHA-256, $e = 65537$, OpenSSL 3.6.3 | 256 B | 270 B | 526 B | ≈1,218 B | Integer factoring (pre-quantum) |

## Headline 7-Host Results (2026-12-07, Single Core)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, 2 rounds for Bonsai Custody, multi-key pools, self-verified before timing).

### Hash-only signatures head-to-head (64 B & 1 MiB)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** *(bare metal)* | **BLINCS-128-0x5F** | 47.32 ms | **1.47 ms** | **12.85 µs** | **1.88 ms** | **150.40 µs** |
|    | Bonsai (Regular) | 13.84 ms | 11.55 ms | 43.35 µs | 152.54 ms | 625.04 µs |
|    | Bonsai (Custody) | 1.77 s | 17.71 ms | 43.34 µs | 19.41 ms | 625.16 µs |
|    | leanSPHINCS | 34.84 ms | 34.70 ms | 75.82 µs | 35.89 ms | 1.11 ms |
|    | SLH-DSA-128f | 506.97 µs | 11.87 ms | 713.48 µs | 15.02 ms | 2.29 ms |
|    | SLH-DSA-128s | 32.48 ms | 246.35 ms | 246.81 µs | 249.53 ms | 1.81 ms |
| **Apple M4** *(bare metal)* | **BLINCS-128-0x5F** | 52.61 ms | **1.67 ms** | **14.61 µs** | **2.14 ms** | **171.17 µs** |
|    | Bonsai (Regular) | 15.05 ms | 12.47 ms | 47.62 µs | 166.55 ms | 690.73 µs |
|    | Bonsai (Custody) | 1.91 s | 19.06 ms | 47.37 µs | 20.93 ms | 685.77 µs |
|    | leanSPHINCS | 39.42 ms | 39.10 ms | 84.93 µs | 40.82 ms | 1.22 ms |
|    | SLH-DSA-128f | 590.01 µs | 13.82 ms | 826.45 µs | 17.30 ms | 2.53 ms |
|    | SLH-DSA-128s | 37.10 ms | 282.50 ms | 280.94 µs | 287.62 ms | 1.97 ms |
| **Ryzen 7 9700X** *(Zen 5 AVX-512)* | **BLINCS-128-0x5F** | 17.90 ms | **557.85 µs** | **8.03 µs** | **744.01 µs** | **68.54 µs** |
|    | Bonsai (Regular) | 13.94 ms | 11.78 ms | 43.95 µs | 139.29 ms | 568.89 µs |
|    | Bonsai (Custody) | 1.83 s | 17.97 ms | 44.05 µs | 19.58 ms | 568.43 µs |
|    | leanSPHINCS | 51.75 ms | 52.82 ms | 110.71 µs | 54.52 ms | 1.64 ms |
|    | SLH-DSA-128f | 159.69 µs | 3.76 ms | 316.00 µs | 6.99 ms | 1.92 ms |
|    | SLH-DSA-128s | 10.13 ms | 77.13 ms | 118.45 µs | 80.39 ms | 1.72 ms |
| **EPYC 9255** *(Zen 5 AVX-512)* | **BLINCS-128-0x5F** | 22.43 ms | **698.37 µs** | **10.11 µs** | **928.13 µs** | **85.10 µs** |
|    | Bonsai (Regular) | 17.63 ms | 14.85 ms | 55.52 µs | 174.79 ms | 715.45 µs |
|    | Bonsai (Custody) | 2.26 s | 22.65 ms | 55.52 µs | 24.68 ms | 714.89 µs |
|    | leanSPHINCS | 65.40 ms | 66.42 ms | 140.29 µs | 69.00 ms | 2.07 ms |
|    | SLH-DSA-128f | 200.32 µs | 4.72 ms | 396.19 µs | 8.77 ms | 2.43 ms |
|    | SLH-DSA-128s | 12.83 ms | 97.55 ms | 150.48 µs | 101.50 ms | 2.18 ms |
| **Xeon Gold 6330** *(Ice Lake AVX-512)* | **BLINCS-128-0x5F** | 76.83 ms | **2.37 ms** | **23.11 µs** | **3.16 ms** | **282.68 µs** |
|    | Bonsai (Regular) | 52.82 ms | 43.38 ms | 163.15 µs | 638.45 ms | 2.31 ms |
|    | Bonsai (Custody) | 6.58 s | 66.26 ms | 163.04 µs | 72.57 ms | 2.31 ms |
|    | leanSPHINCS | 170.70 ms | 172.61 ms | 368.56 µs | 180.81 ms | 5.53 ms |
|    | SLH-DSA-128f | 454.31 µs | 10.68 ms | 952.39 µs | 22.60 ms | 6.91 ms |
|    | SLH-DSA-128s | 28.83 ms | 219.05 ms | 372.76 µs | 231.10 ms | 6.32 ms |
| **2× EPYC 7443** *(Zen 3 AVX2)* | **BLINCS-128-0x5F** | 77.80 ms | **2.39 ms** | **17.54 µs** | **3.01 ms** | **226.73 µs** |
|    | Bonsai (Regular) | 23.18 ms | 19.54 ms | 74.19 µs | 263.48 ms | 952.30 µs |
|    | Bonsai (Custody) | 2.97 s | 29.75 ms | 74.64 µs | 32.66 ms | 955.61 µs |
|    | leanSPHINCS | 81.79 ms | 83.77 ms | 175.09 µs | 86.30 ms | 2.61 ms |
|    | SLH-DSA-128f | 283.08 µs | 6.68 ms | 551.52 µs | 11.93 ms | 3.17 ms |
|    | SLH-DSA-128s | 18.03 ms | 136.69 ms | 207.65 µs | 142.24 ms | 2.82 ms |
| **AmpereOne (VM)** *(ARM64 VM)* | **BLINCS-128-0x5F** | 206.67 ms | **6.39 ms** | **35.85 µs** | **8.51 ms** | **715.38 µs** |
|    | Bonsai (Regular) | 27.59 ms | 23.42 ms | 90.37 µs | 328.57 ms | 1.18 ms |
|    | Bonsai (Custody) | 3.53 s | 35.76 ms | 90.25 µs | 39.04 ms | 1.17 ms |
|    | leanSPHINCS | 107.21 ms | 103.71 ms | 215.95 µs | 107.44 ms | 2.98 ms |
|    | SLH-DSA-128f | 1.21 ms | 28.47 ms | 1.70 ms | 35.14 ms | 5.00 ms |
|    | SLH-DSA-128s | 77.57 ms | 590.09 ms | 585.99 µs | 596.95 ms | 3.86 ms |

### Lattice & AES/VOLE baselines (64 B & 1 MiB, same 7 hosts)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 2.59 ms / 12.4 µs / 10.3 µs / 0.0 µs | 81.0 µs / 38.2 µs / 29.3 µs / 1.82 ms | 11.8 µs / 12.7 µs / 9.2 µs / 1.49 ms | 2.25 ms / 1.28 ms / 867.5 µs / 2.57 ms | 2.19 ms / 1.26 ms / 846.5 µs / 2.21 ms |
| **Ryzen 7 9700X** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 3.48 ms / 9.9 µs / 16.8 µs / 0.0 µs | 100.8 µs / 37.0 µs / 38.7 µs / 1.34 ms | 20.4 µs / 11.4 µs / 11.1 µs / 1.12 ms | 1.86 ms / 1.49 ms / 1.39 ms / 2.79 ms | 1.78 ms / 1.48 ms / 1.36 ms / 2.56 ms |
| **EPYC 9255** | FN-DSA-512 / ML-DSA-44 / ML-DSA-44 (VG) / FAEST-EM-128s | 4.45 ms / 12.5 µs / 21.2 µs / 0.0 µs | 127.3 µs / 46.7 µs / 48.9 µs / 1.68 ms | 25.7 µs / 14.4 µs / 13.9 µs / 1.41 ms | 2.34 ms / 1.89 ms / 1.75 ms / 3.51 ms | 2.24 ms / 1.86 ms / 1.71 ms / 3.23 ms |

### Pre-quantum baselines beside BLINCS-128-0x5F (64 B & 1 MiB, same 7 hosts)

| Machine | Scheme | KeyGen | Sign 64 B | Verify 64 B | Sign 1 MiB | Verify 1 MiB |
|---|---|---:|---:|---:|---:|---:|
| **Apple M6** | **BLINCS-128-0x5F** | 47.32 ms | 1.47 ms | 12.85 µs | 1.88 ms | 150.40 µs |
|   | Ed25519 | 5.68 µs | 5.92 µs | 16.52 µs | 1.01 ms | 518.04 µs |
|   | ECDSA P-256 | 6.02 µs | 9.12 µs | 24.26 µs | 293.39 µs | 308.48 µs |
|   | ECDSA secp256k1 | 16.79 µs | 20.43 µs | 12.25 µs | 304.68 µs | 296.64 µs |
|   | RSA-2048 | 19.18 ms | 283.70 µs | 12.73 µs | 567.70 µs | 297.21 µs |
| **Apple M4** | **BLINCS-128-0x5F** | 52.61 ms | 1.67 ms | 14.61 µs | 2.14 ms | 171.17 µs |
|   | Ed25519 | 6.38 µs | 6.67 µs | 18.61 µs | 1.10 ms | 567.23 µs |
|   | ECDSA P-256 | 6.66 µs | 9.98 µs | 26.92 µs | 318.43 µs | 334.83 µs |
|   | ECDSA secp256k1 | 18.96 µs | 23.00 µs | 13.60 µs | 330.88 µs | 321.62 µs |
|   | RSA-2048 | 24.51 ms | 326.06 µs | 15.26 µs | 615.56 µs | 323.46 µs |
| **Ryzen 7 9700X** | **BLINCS-128-0x5F** | 17.90 ms | 557.85 µs | 8.03 µs | 744.01 µs | 68.54 µs |
|   | Ed25519 | 12.17 µs | 12.56 µs | 24.14 µs | 1.85 ms | 940.85 µs |
|   | ECDSA P-256 | 5.71 µs | 9.15 µs | 27.95 µs | 398.34 µs | 417.32 µs |
|   | ECDSA secp256k1 | 20.31 µs | 23.59 µs | 19.06 µs | 412.60 µs | 408.51 µs |
|   | RSA-2048 | 22.20 ms | 163.81 µs | 15.54 µs | 551.75 µs | 404.44 µs |
| **EPYC 9255** | **BLINCS-128-0x5F** | 22.43 ms | 698.37 µs | 10.11 µs | 928.13 µs | 85.10 µs |
|   | Ed25519 | 15.39 µs | 15.89 µs | 30.47 µs | 2.33 ms | 1.19 ms |
|   | ECDSA P-256 | 7.24 µs | 11.65 µs | 35.52 µs | 504.25 µs | 528.02 µs |
|   | ECDSA secp256k1 | 25.66 µs | 29.76 µs | 24.07 µs | 521.99 µs | 516.83 µs |
|   | RSA-2048 | 30.42 ms | 204.83 µs | 19.57 µs | 698.12 µs | 512.73 µs |
| **Xeon Gold 6330** | **BLINCS-128-0x5F** | 76.83 ms | 2.37 ms | 23.11 µs | 3.16 ms | 282.68 µs |
|   | Ed25519 | 41.06 µs | 42.43 µs | 83.63 µs | 6.23 ms | 3.18 ms |
|   | ECDSA P-256 | 21.90 µs | 33.16 µs | 101.97 µs | 1.42 ms | 1.48 ms |
|   | ECDSA secp256k1 | 82.09 µs | 98.58 µs | 63.64 µs | 1.47 ms | 1.44 ms |
|   | RSA-2048 | 83.71 ms | 523.77 µs | 50.34 µs | 1.91 ms | 1.43 ms |
| **2× EPYC 7443** | **BLINCS-128-0x5F** | 77.80 ms | 2.39 ms | 17.54 µs | 3.01 ms | 226.73 µs |
|   | Ed25519 | 21.81 µs | 22.56 µs | 41.98 µs | 3.25 ms | 1.66 ms |
|   | ECDSA P-256 | 10.79 µs | 16.32 µs | 50.02 µs | 564.47 µs | 597.79 µs |
|   | ECDSA secp256k1 | 39.27 µs | 45.55 µs | 32.95 µs | 593.83 µs | 581.23 µs |
|   | RSA-2048 | 38.19 ms | 552.02 µs | 25.72 µs | 1.10 ms | 574.66 µs |
| **AmpereOne (VM)** | **BLINCS-128-0x5F** | 206.67 ms | 6.39 ms | 35.85 µs | 8.51 ms | 715.38 µs |
|   | Ed25519 | 19.44 µs | 20.07 µs | 50.14 µs | 2.22 ms | 1.15 ms |
|   | ECDSA P-256 | 14.87 µs | 22.20 µs | 62.26 µs | 471.22 µs | 504.05 µs |
|   | ECDSA secp256k1 | 47.64 µs | 55.91 µs | 37.56 µs | 495.04 µs | 479.82 µs |
|   | RSA-2048 | 72.41 ms | 948.40 µs | 39.33 µs | 1.41 ms | 490.92 µs |

`ECDSA secp256k1` signs a 32-byte digest, so the harness takes SHA-256 of the message (with the CPU's SHA instructions where present) inside its timed sign and verify. `RSA-2048` key generation searches for primes, so single runs vary widely; the table gives the median.

### Key takeaways
- **`BLINCS-128-0x5F` vs the pre-quantum baselines:** verifying a 64 B message, `BLINCS-128-0x5F` is **1.3×–3.6× faster than `Ed25519`** and **1.7×–4.4× faster than `ECDSA P-256`** on all 7 machines; against `ECDSA secp256k1` it ranges from 0.93× to 2.8× (behind on the two Macs) and against `RSA-2048` from 0.99× to 2.2× (level on Apple M6, ahead on the other six). The pre-quantum schemes are far ahead on signing and on size: they sign 64 B **23×–318× faster** (elliptic curves) or 3.4×–6.7× faster (`RSA-2048`), and their key plus signature is `96 B`–`526 B` against `6,512 B`.
- **`BLINCS-128-0x5F` vs `Bonsai` (`zpq-blake2-160 0.4.0` unreleased `main` @ `55798ebb147b`):** `BLINCS-128-0x5F` (`6,480 B` sig, `6,512 B` VK+Sig) is **1,340 B smaller on the wire** (`-17.1%`), signs 64 B **3.7×–21.3× faster** than Bonsai Regular and **5.6×–32.4× faster** than Bonsai Custody, verifies 64 B **2.5×–7.1× faster**, verifies 1 MiB **1.6×–8.4× faster** (`68.54 µs` vs `568.89 µs` on Ryzen 7 9700X), and supports **$10^{10}$ signatures** (vs $2^{21}$ Regular / $2^{28}$ Custody).
- **`BLINCS-128-0x5F` vs `leanSPHINCS` (EthLib's layered 10+8+8 set, `partylikeits1983/leanSPHINCS` @ `8c06e0dd19b6`):** `leanSPHINCS` is `7,740 B` per signature (`7,772 B` VK+Sig), so `BLINCS-128-0x5F` is **1,260 B smaller on the wire** (`-16.2%`). In these runs `BLINCS-128-0x5F` signs 64 B **16×–95× faster** and verifies 64 B **5.8×–16× faster**. Two things shape those timings: the `leanSPHINCS` code measured is a port of its Python reference over scalar Keccak-256, written for clarity, whose `sign` also verifies its own signature before returning, while `BLINCS-128-0x5F` runs tuned kernels; and `leanSPHINCS` signs a 32-byte message, so this harness hashes each message with Keccak-256 inside the timed sign and verify, which is most of its 1 MiB verify time. `leanSPHINCS` is designed for cheap verification by Ethereum contracts, a cost this benchmark leaves unmeasured; it supports $2^{30}$ signatures per key.
- **`BLINCS-128-0x5F` vs `SLH-DSA-128s` & `SLH-DSA-128f`:** `BLINCS-128-0x5F` is **17.4% smaller than `128s`** and **62.0% smaller than `128f`**, signs 64 B **57×–169× faster than `128s`** and **2.8×–8.3× faster than `128f`**, and verifies 64 B **11.8×–19.2× faster than `128s`** and **31×–57× faster than `128f`**.
- **Beating lattices on Verify & large messages:** On Zen 5 (`Ryzen 7 9700X`), hash-only `BLINCS-128-0x5F` verifies 64 B in **`8.03 µs`** (**1.43× faster than `ML-DSA-44`** `11.5 µs` and **2.54× faster than `FN-DSA-512`** `20.4 µs`!) and signs 64 B in **`557.85 µs`**; on Apple M6 it verifies 64 B in **`12.85 µs`** (virtually tied with `ML-DSA-44` `12.7 µs`). At 1 MiB, `BLINCS-128-0x5F` is the **fastest post-quantum verifier on all 7 machines**, and the fastest of all 14 schemes on six (on the AmpereOne VM, `RSA-2048` and both ECDSAs are ahead) (**21.5× faster than `ML-DSA-44`** and **19.9× faster than `ML-DSA-44 (VG)`** on Ryzen 7 9700X).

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
for c in signet bonsai_regular bonsai_custody leansphincs slh_dsa_sha2_128s slh_dsa_sha2_128f fndsa512 mldsa44 mldsa44_vg faest_em_128s ed25519 ecdsa_p256 ecdsa_secp256k1 rsa2048; do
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
| **leanSPHINCS** | `leansphincs-layered 0.1.0` (`main`; EthLib PR #152 parameters; `default-features=false`) | [`github.com/partylikeits1983/leanSPHINCS`](https://github.com/partylikeits1983/leanSPHINCS/commit/8c06e0dd19b6025b3a98ad159099a4dd7d089905) · `8c06e0dd19b6025b3a98ad159099a4dd7d089905` | `4c65a79ae9126046e2475fa6e60090420293e392783207684f39b5576311df0b` |
| **SLH-DSA-128s & 128f** | `sphincsplus` master | [`github.com/sphincs/sphincsplus`](https://github.com/sphincs/sphincsplus/tree/7ec789ace6874d875f4bb84cb61b81155398167e) · `7ec789ace6874d875f4bb84cb61b81155398167e` | `752d4a6809ac304e53a3a34dc8629c1fe08d178e453c445487d23aafa77c03ec` |
| **FN-DSA-512 (Falcon-512)** | `PQClean` master | [`github.com/PQClean/PQClean`](https://github.com/PQClean/PQClean/tree/0586a824fc0d49df0b6b6e9179d8d15d06d0974f) · `0586a824fc0d49df0b6b6e9179d8d15d06d0974f` | `963e93b5b270a26d310a51315b9004498a1c820ed756b00392672f437a6d45ba` |
| **ML-DSA-44 (`mldsa-native`)** | `v2.1.0` | [`github.com/pq-code-package/mldsa-native`](https://github.com/pq-code-package/mldsa-native/tree/c9999d77599a9f0f0281ad745ad59a83f177b22c) · `c9999d77599a9f0f0281ad745ad59a83f177b22c` | `1ecc48438eab906b00f808196fb90400ff9a4435d251b5a417f14f9f4bd09985` |
| **ML-DSA-44 (`verified-garbage`)** | `main` | [`github.com/pyca/verified-garbage`](https://github.com/pyca/verified-garbage/tree/4d377d816f6d2920de6ba09db61921c40b7a46cc) · `4d377d816f6d2920de6ba09db61921c40b7a46cc` | `91077fb389111f59b08a4bd450ac21be901092401b88f927422063abf081827e` |
| **FAEST-EM-128s** | `v3.0.0` | [`github.com/faest-sign/faest-arch-opt`](https://github.com/faest-sign/faest-arch-opt/tree/1d8330979cb467c54edac43ffe695da249fa3417) · `1d8330979cb467c54edac43ffe695da249fa3417` | `ef2e8417736ffa62c2d6652e82a495d8ffe69c46a206572c59169939e53311e5` |
| **Ed25519, ECDSA P-256 (`ring`)** | `ring 0.17.14` from crates.io (`.crate` SHA-256 `a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7`) | [`github.com/briansmith/ring`](https://github.com/briansmith/ring/commit/2723abbca9e83347d82b056d5b239c6604f786df) · `2723abbca9e83347d82b056d5b239c6604f786df` | `32243fdb313430f742b18c45e0c69ff0601865bc6389d5d2340fb132599f4d5f` |
| **RSA-2048 (OpenSSL)** | `OpenSSL 3.6.3`, built from openssl-src 300.6.1+3.6.3 (crates.io .crate SHA-256 46eb8fb9fb3b61ce1c0f8a026c4c1a0714d3a9e138e7fbde78753ce2babc3846) through openssl 0.10.82 | [`github.com/openssl/openssl`](https://github.com/openssl/openssl/commit/aae016bfd52fcad2bc9657c2c782cfdf73b1ed5f) · `aae016bfd52fcad2bc9657c2c782cfdf73b1ed5f` | `747634333050a661f01efeb4b4bad4758e75886aeb6357cd7fe74f230fdb253a` |
| **ECDSA secp256k1 (`secp256k1`)** | `secp256k1 0.33.1` from crates.io (`.crate` SHA-256 `d7f404a8dab7a7a5a631e741d8699aa9c8e1d689fc26ccf897c7187565490b69`; libsecp256k1 `6e2c8bc4ecdc` via `secp256k1-sys 0.14.1`) | [`github.com/rust-bitcoin/rust-secp256k1`](https://github.com/rust-bitcoin/rust-secp256k1/commit/8820a6e310be639d27ded9e3cc9bf3895fde545a) · `8820a6e310be639d27ded9e3cc9bf3895fde545a` | `f41c99abc14a746965d8909596ec7152fb53439819a5f656d913d441e6ab4f59` |
| **XKCP (Keccak)** | pinned by `faest-arch-opt` | [`github.com/XKCP/XKCP`](https://github.com/XKCP/XKCP/tree/eb5244d6b95fb1c434b211bac293093e18aa8fd1) · `eb5244d6b95fb1c434b211bac293093e18aa8fd1` | `430c85df9b5eb1527193a467d6ff5724e36b771e481c699fdb5a672b016689e5` |
| **`bench-hashes` `clocks` crate** | `next` | [`github.com/servil-software-factory/bench-hashes`](https://github.com/servil-software-factory/bench-hashes/tree/523e5c96126cf9cc2767e50095bf9e2abbf27abf) · `523e5c96126cf9cc2767e50095bf9e2abbf27abf` | `42d059ccfc582d5372f642e692cb0d322135703d1012dc3f03f373015f9ceeca` |
| **`mupq/pqm4` `benchmarks.csv`** | master (fetched 2026-12-04) | [`github.com/mupq/pqm4`](https://github.com/mupq/pqm4) · `benchmarks.csv` | `f8be8dbe43e42b1d6e9e53647db61ac1f69b8645a366ca78ed014f71359186c6` |

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
