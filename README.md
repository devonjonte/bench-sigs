# bench-sigs

Single-core benchmark suite and interactive trade-off map comparing **BLINCS-128 (`PID = 0x56`)**, **BLINCS-144 (`PID = 0x57`, 144-bit)**, **SLH-DSA-SHA2-128s** (FIPS 205), **ML-DSA-44** (`mldsa-native` and `pyca/verified-garbage`, FIPS 204), and **FAEST-EM-128s** (v3.0.0), giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **BLINCS-128** | `BLINCS-BLAKE3-q40-7-7-7-7-14` (`PID = 0x56`, Cat. 1) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/916ac81001abb13d9b3664abb6dafe19625f83c6) (`f49f09c`, pure safe Rust + `blake3-servil-core` `bc7fa8f8`) | 5,760 B | **32 B** | 5,792 B | **32 B** | Hash-only (BLAKE3, $N = 16$ B, $q \le 2^{40}$) |
| **BLINCS-144** | `BLINCS-BLAKE3-q40-160-w32-7-7-7-7-14` (`PID = 0x57`, 144-bit) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/500b9a669ee92b106d01f473c8db25f98ca25667) (`blincs144-pid57-n20` + `blake3-servil-core` `bc7fa8f8`, `N=20` PRs #618–#619) | 8,712 B | 40 B | 8,752 B | **32 B** | Hash-only (BLAKE3, $N = 20$ B, 144-bit, $q \le 2^{40}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1) | `sphincs/sphincsplus` `sha2-avx2` / `ref` (`7ec789a`, 8-way AVX2 SHA-256 on x86-64 / ref on ARM64) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512/NEON C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (Cat. 2) | `pyca/verified-garbage` (`4d377d81`, Lean-verified Rust + AVX2/NEON/SHA3 asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES/ARMv8-crypto + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Results (2026-12-04, Single Core — BLINCS-128 & BLINCS-144 on `BLAKE3` `bc7fa8f8`)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, multi-key pools, self-verified before timing).

Cell order: `BLINCS-128` / `BLINCS-144` / `SLH-DSA-128s` / `ML-DSA-44` / `ML-DSA-44 (VG)` / `FAEST-EM-128s`.

| Machine | BLINCS-128 / 144 KeyGen | Verify 64 B | Sign 64 B | Verify 1 MiB | Sign 16 MiB |
|---|---:|---|---|---|---|
| **Apple M6** *(bare metal, ARM64 SME2+NEON+SHA3)* | 161.34 / **122.62 ms** | 48.1 / 40.2 / 246.8 / 12.7 / **9.2 µs** / 1.49 ms | 6.66 / 6.04 / 246.35 ms / 38.2 / **29.3 µs** / 1.82 ms | 183.5 / **176.1 µs** / 1.81 / 1.26 ms / 846.5 µs / 2.21 ms | 13.36 / **12.77 ms** / 296.86 / 20.14 / 13.43 / 13.96 ms |
| **Apple M4** *(bare metal, ARM64 SME+NEON+SHA3)* | 180.30 / **138.52 ms** | 53.3 / 44.8 / 280.9 / 13.9 / **10.5 µs** / 1.81 ms | 7.57 / 6.84 / 282.50 ms / 42.4 / **32.9 µs** / 2.20 ms | 206.1 / **197.0 µs** / 1.97 / 1.34 ms / 965.2 µs / 2.63 ms | 15.66 / **14.97 ms** / 338.69 / 21.28 / 15.32 / 15.63 ms |
| **Ryzen 7 9700X** *(bare metal, Zen 5 AVX-512+VAES)* | 68.48 / **50.78 ms** | 27.8 / 21.7 / 118.5 / 11.4 / **11.1 µs** / 1.12 ms | 2.77 / 2.35 / 77.13 ms / **37.0** / 38.7 µs / 1.34 ms | 88.3 / **81.0 µs** / 1.72 / 1.48 / 1.36 / 2.56 ms | 5.70 / **5.21 ms** / 128.23 / 23.50 / 21.64 / 24.42 ms |
| **EPYC 9255** *(bare metal, Zen 5 AVX-512+VAES)* | 85.90 / **63.23 ms** | 35.3 / 27.4 / 150.5 / 14.4 / **13.9 µs** / 1.41 ms | 3.47 / 2.93 / 97.55 ms / **46.7** / 48.9 µs / 1.68 ms | 109.4 / **101.7 µs** / 2.18 / 1.86 / 1.71 / 3.23 ms | 7.12 / **6.47 ms** / 161.90 / 29.67 / 27.26 / 30.76 ms |
| **Xeon Gold 6330** *(bare metal, Ice Lake AVX-512+VAES)* | 297.60 / **220.49 ms** | 79.3 / 59.6 / 372.8 / **33.0** / 34.8 µs / 3.72 ms | 11.98 / 10.14 / 219.05 ms / **115.8** / 128.7 µs / 4.50 ms | 337.6 / **317.0 µs** / 6.32 / 3.75 / 4.36 / 7.30 ms | 24.66 / **22.45 ms** / 409.61 / 59.63 / 68.89 / 61.53 ms |
| **2× EPYC 7443** *(bare metal, Zen 3 AVX2+AES-NI)* | 311.61 / **226.26 ms** | 57.5 / 48.7 / 207.7 / **19.1** / **19.1 µs** / 2.44 ms | 12.10 / 10.05 / 136.69 ms / **64.2** / 65.3 µs / 3.04 ms | 267.5 / **258.2 µs** / 2.82 / 1.98 / 2.09 / 4.41 ms | 22.33 / **19.85 ms** / 220.37 / 31.45 / 33.11 / 34.14 ms |
| **AmpereOne (VM)** *(Linux ARM64 VM, NEON+Crypto)* | 826.20 / **606.99 ms** | 146.5 / 121.0 / 586.0 / 41.9 / **28.4 µs** / 5.60 ms | 31.91 / 26.08 / 590.09 ms / 126.4 / **93.1 µs** / 7.24 ms | 820.7 / **803.1 µs** / 3.86 / 3.25 / 2.06 / 9.13 ms | 69.40 / 63.56 / 698.14 / 52.77 / **32.90 ms** / 64.90 ms |

### BLINCS-144 `N = 20` Kernel Speedup (`blake3-servil-core 0.14.0` → `BLAKE3` PRs #618 & #619 `bc7fa8f8`)

*(Baseline `0.14.0` measured on `devonjonte/signet:blincs144-pid57` @ `e2c494f9865b` via `bench/`; `bc7fa8f8` measured on `blincs144-pid57-n20` @ `500b9a66` via `bench-sigs` on the same 5 Linux hosts.)*

| Machine | KeyGen | Sign 64 B | Verify 64 B |
|---|---:|---:|---:|
| **Ryzen 7 9700X (Zen 5 AVX-512)** | `145.10 → 50.78 ms` (**`-65.0%` faster**, `2.86×`) | `9.07 → 2.35 ms` (**`-74.1%` faster**, `3.86×`) | `40.9 → 21.7 µs` (**`-46.9%` faster**, `1.88×`) |
| **EPYC 9255 (Zen 5 AVX-512)** | `181.81 → 63.23 ms` (**`-65.2%` faster**, `2.88×`) | `11.31 → 2.93 ms` (**`-74.1%` faster**, `3.86×`) | `47.8 → 27.4 µs` (**`-42.7%` faster**, `1.74×`) |
| **Xeon Gold 6330 (Ice Lake AVX-512)** | `528.15 → 220.49 ms` (**`-58.3%` faster**, `2.40×`) | `27.99 → 10.14 ms` (**`-63.8%` faster**, `2.76×`) | `123.2 → 59.6 µs` (**`-51.6%` faster**, `2.07×`) |
| **2× EPYC 7443 (Zen 3 AVX2)** | `378.40 → 226.26 ms` (**`-40.2%` faster**, `1.67×`) | `19.06 → 10.05 ms` (**`-47.3%` faster**, `1.90×`) | `77.7 → 48.7 µs` (**`-37.3%` faster**, `1.60×`) |
| **AmpereOne (VM, ARM64 NEON)** | `964.38 → 606.99 ms` (**`-37.1%` faster**, `1.59×`) | `47.43 → 26.08 ms` (**`-45.0%` faster**, `1.82×`) | `176.5 → 121.0 µs` (**`-31.4%` faster**, `1.46×`) |

Key observations across all 7 machines:
- **BLINCS-144 vs BLINCS-128:** Because BLINCS-144 uses `w = 32` (`31` Winternitz steps vs `63` steps in `w = 64` BLINCS-128, doing `18.10M` vs `25.36M` KeyGen compressions [`0.714×`], `745k` vs `951k` Sign compressions [`0.783×`], and `3,083` vs `4,147` Verify compressions [`0.743×`]), unlocking native `N = 20` SIMD kernels (`hash_many_xof40`, `hash_many_trunc20` on `Packed<56>`, `hash_pairs_20_trunc20`, `hash_chains_36_trunc20`, `hash_chains_varlen_36_trunc20`) makes **BLINCS-144 faster than BLINCS-128 on every operation across all 7 machines** (`-23%` to `-27%` faster KeyGen, `-9%` to `-18%` faster Sign, `-15%` to `-25%` faster Verify) at the cost of `+2,960 B` wire size (`8,752 B` vs `5,792 B`) — while upgrading security from 128-bit to **144-bit**.
- **Hash-only vs hash-only (BLINCS-144 vs SLH-DSA-128s):** BLINCS-144 verifies **4.3×–6.3× faster** at 64 B (`21.7–59.6 µs` vs `118.5–372.8 µs` on bare metal), signs **13.6×–41.3× faster** at 64 B (`2.35–10.14 ms` vs `77.13–282.50 ms`), and verifies **10.0×–21.4× faster** at 1 MiB.
- **Large-message throughput:** BLINCS-144 is **#1 fastest to sign at 16 MiB on all 6 bare-metal machines** (including **Apple M6** `12.77 ms` vs `13.43 ms` ML-DSA-44 VG, **Apple M4** `14.97 ms` vs `15.32 ms` ML-DSA-44 VG, and **Ryzen 7 9700X** `5.21 ms` vs `21.64 ms` ML-DSA-44 VG) and **#1 fastest to verify at 1 MiB on all 7 machines** (`81.0 µs` on Ryzen 7 9700X, **16.8× faster than ML-DSA-44 VG**).

Raw TSV samples and dual checksums (`SHA256SUMS` + `BLAKE3SUMS`) live in [`results/2026-12-04-blincs144/`](results/2026-12-04-blincs144/) (with historical datasets preserved intact in [`results/2026-12-03-opt/`](results/2026-12-03-opt/), [`results/2026-12-03/`](results/2026-12-03/), and [`results/2026-11-29/`](results/2026-11-29/)); the standalone interactive map lives in [`docs/index.html`](docs/index.html).

## Reproducing

```sh
sh tools/fetch_deps.sh
BENCH_SIGS_DEPS="$PWD/deps" cargo build --release --locked
./target/release/bench-sigs --self-test
for c in signet signet144 slh_dsa_sha2_128s mldsa44 mldsa44_vg faest_em_128s; do
  ./target/release/bench-sigs --contender "$c" --when-quiet
done
```

Regenerate the interactive map from collected host TSVs:

```sh
python3 tools/build_map.py docs/index.html \
  apple-m6:results/2026-12-04-blincs144/raw/apple-m6.tsv \
  apple-m4:results/2026-12-04-blincs144/raw/apple-m4.tsv \
  x86-9700x:results/2026-12-04-blincs144/raw/x86-9700x.tsv \
  x86-epyc-9255:results/2026-12-04-blincs144/raw/x86-epyc-9255.tsv \
  x86-icelake:results/2026-12-04-blincs144/raw/x86-icelake.tsv \
  x86-avx2:results/2026-12-04-blincs144/raw/x86-avx2.tsv \
  arm-vm:results/2026-12-04-blincs144/raw/arm-vm.tsv
```

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
