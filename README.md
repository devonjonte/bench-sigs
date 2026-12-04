# bench-sigs

Single-core benchmark suite and interactive trade-off map comparing **BLINCS-128-0x58** (`HC16`, 128-bit), **BLINCS-144-0x59** (`HC16`, 144-bit), **SLH-DSA-SHA2-128s** (FIPS 205), **ML-DSA-44** (`mldsa-native` and `pyca/verified-garbage`, FIPS 204), and **FAEST-EM-128s** (v3.0.0), giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **BLINCS-128-0x58** | `BLINCS-BLAKE3-q40-128-hc16-7-7-7-7-14` (`PID = 0x58`, 128-bit HC16) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/05933b60d3bb2a51e3bc5757239d26e6d02600cc) (`blincs-pid58` @ `05933b60` + `blake3-servil-core =0.15.0`) | 6,720 B | **32 B** | 6,752 B | **32 B** | Hash-only (BLAKE3, $N = 16$ B, 128-bit, HC16, $q \le 2^{40}$) |
| **BLINCS-144-0x59** | `BLINCS-BLAKE3-q40-160-hc16-7-7-7-7-14` (`PID = 0x59`, 144-bit HC16) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/fff5f24d5fe39d6e7979180bcf91dac4e86f17ce) (`blincs144-pid59` @ `fff5f24d` + `blake3-servil-core =0.15.0`) | 9,712 B | 40 B | 9,752 B | **32 B** | Hash-only (BLAKE3, $N = 20$ B, 144-bit, HC16, $q \le 2^{40}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1) | `sphincs/sphincsplus` `sha2-avx2` / `ref` (`7ec789a`, 8-way AVX2 SHA-256 on x86-64 / ref on ARM64) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512/NEON C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (Cat. 2) | `pyca/verified-garbage` (`4d377d81`, Lean-verified Rust + AVX2/NEON/SHA3 asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES/ARMv8-crypto + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Results (2026-12-04, Single Core — `BLINCS-128-0x58` & `BLINCS-144-0x59` on `blake3-servil-core =0.15.0`)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, multi-key pools, self-verified before timing).

Cell order: `BLINCS-128-0x58` / `BLINCS-144-0x59` / `SLH-DSA-128s` / `ML-DSA-44` / `ML-DSA-44 (VG)` / `FAEST-EM-128s`.

| Machine | `0x58` / `0x59` KeyGen | Verify 64 B | Sign 64 B | Verify 1 MiB | Sign 16 MiB |
|---|---:|---|---|---|---|
| **Apple M6** *(bare metal, ARM64 SME2+NEON+SHA3)* | **67.65** / 87.59 ms | 19.8 / 23.4 / 246.8 / 12.7 / **9.2 µs** / 1.49 ms | 3.47 / 4.94 / 246.35 ms / 38.2 / **29.3 µs** / 1.82 ms | **156.5** / 159.9 µs / 1.81 / 1.26 ms / 846.5 µs / 2.21 ms | **10.18** / 11.65 / 296.86 / 20.14 / 13.43 / 13.96 ms |
| **Apple M4** *(bare metal, ARM64 SME+NEON+SHA3)* | **76.21** / 99.75 ms | 22.3 / 26.4 / 280.9 / 13.9 / **10.5 µs** / 1.81 ms | 4.00 / 5.66 / 282.50 ms / 42.4 / **32.9 µs** / 2.20 ms | **177.3** / 180.4 µs / 1.97 / 1.34 ms / 965.2 µs / 2.63 ms | **12.07** / 13.74 / 338.69 / 21.28 / 15.32 / 15.63 ms |
| **Ryzen 7 9700X** *(bare metal, Zen 5 AVX-512+VAES)* | **27.26** / 34.44 ms | 13.8 / 15.7 / 118.5 / 11.4 / **11.1 µs** / 1.12 ms | 1.34 / 1.73 / 77.13 ms / **37.0** / 38.7 µs / 1.34 ms | **74.0** / 76.5 µs / 1.72 / 1.48 / 1.36 / 2.56 ms | **4.27** / 4.66 / 128.23 / 23.50 / 21.64 / 24.42 ms |
| **EPYC 9255** *(bare metal, Zen 5 AVX-512+VAES)* | **34.05** / 43.04 ms | 17.5 / 19.9 / 150.5 / 14.4 / **13.9 µs** / 1.41 ms | 1.68 / 2.16 / 97.55 ms / **46.7** / 48.9 µs / 1.68 ms | **92.5** / 94.7 µs / 2.18 / 1.86 / 1.71 / 3.23 ms | **5.31** / 5.81 / 161.90 / 29.67 / 27.26 / 30.76 ms |
| **Xeon Gold 6330** *(bare metal, Ice Lake AVX-512+VAES)* | **119.39** / 153.05 ms | 38.6 / 46.7 / 372.8 / **33.0** / 34.8 µs / 3.72 ms | 5.83 / 7.50 / 219.05 ms / **115.8** / 128.7 µs / 4.50 ms | **297.2** / 305.2 µs / 6.32 / 3.75 / 4.36 / 7.30 ms | **18.55** / 20.25 / 409.61 / 59.63 / 68.89 / 61.53 ms |
| **2× EPYC 7443** *(bare metal, Zen 3 AVX2+AES-NI)* | **121.13** / 150.03 ms | 26.3 / 33.3 / 207.7 / **19.1** / **19.1 µs** / 2.44 ms | 5.85 / 7.18 / 136.69 ms / **64.2** / 65.3 µs / 3.04 ms | **236.5** / 242.8 µs / 2.82 / 1.98 / 2.09 / 4.41 ms | **16.13** / 17.41 / 220.37 / 31.45 / 33.11 / 34.14 ms |
| **AmpereOne (VM)** *(Linux ARM64 VM, NEON+Crypto)* | **322.78** / 403.71 ms | 59.3 / 71.2 / 586.0 / 41.9 / **28.4 µs** / 5.60 ms | 15.77 / 19.39 / 590.09 ms / 126.4 / **93.1 µs** / 7.24 ms | **735.2** / 742.9 µs / 3.86 / 3.25 / 2.06 / 9.13 ms | 53.10 / 57.07 / 698.14 / 52.77 / **32.90 ms** / 64.90 ms |

### Hypercube `HC16` Speedup: `BLINCS-128-0x56` → `BLINCS-128-0x58` and `BLINCS-144-0x57` → `BLINCS-144-0x59` (both on `blake3-servil-core =0.15.0`)

| Machine | `0x56` → `0x58` KeyGen | `0x56` → `0x58` Sign 64 B | `0x56` → `0x58` Verify 64 B | `0x57` → `0x59` KeyGen / Sign / Verify |
|---|---:|---:|---:|---:|
| **Apple M6** | `161.34 → 67.65 ms` (**`-58.1%` faster**) | `6.66 → 3.47 ms` (**`-47.9%` faster**) | `48.09 → 19.82 µs` (**`-58.8%` faster**) | `-28.6%` / `-18.2%` / `-41.8%` |
| **Apple M4** | `180.30 → 76.21 ms` (**`-57.7%` faster**) | `7.57 → 4.00 ms` (**`-47.2%` faster**) | `53.31 → 22.33 µs` (**`-58.1%` faster**) | `-28.0%` / `-17.3%` / `-41.0%` |
| **Ryzen 7 9700X** | `68.48 → 27.26 ms` (**`-60.2%` faster**) | `2.77 → 1.34 ms` (**`-51.5%` faster**) | `27.83 → 13.81 µs` (**`-50.4%` faster**) | `-32.2%` / `-26.4%` / `-27.6%` |
| **EPYC 9255** | `85.90 → 34.05 ms` (**`-60.4%` faster**) | `3.47 → 1.68 ms` (**`-51.5%` faster**) | `35.30 → 17.48 µs` (**`-50.5%` faster**) | `-31.9%` / `-26.2%` / `-27.6%` |
| **Xeon Gold 6330** | `297.60 → 119.39 ms` (**`-59.9%` faster**) | `11.98 → 5.83 ms` (**`-51.3%` faster**) | `79.25 → 38.55 µs` (**`-51.4%` faster**) | `-30.6%` / `-26.1%` / `-21.7%` |
| **2× EPYC 7443** | `311.61 → 121.13 ms` (**`-61.1%` faster**) | `12.10 → 5.85 ms` (**`-51.6%` faster**) | `57.46 → 26.34 µs` (**`-54.2%` faster**) | `-33.7%` / `-28.5%` / `-31.6%` |
| **AmpereOne (VM)** | `826.20 → 322.78 ms` (**`-60.9%` faster**) | `31.91 → 15.77 ms` (**`-50.6%` faster**) | `146.48 → 59.27 µs` (**`-59.5%` faster**) | `-33.5%` / `-25.6%` / `-41.2%` |

Key observations across all 7 machines:
- **`BLINCS-128-0x58` vs `BLINCS-128-0x56`:** Replacing base-64 Winternitz (`len = 24`, `max 63` steps) with constant-sum Hypercube `HC16` (`w = 16`, `len = 36`, `max 15` steps, exact sum `Sigma = 169`, zero checksum chains, zero variance) cuts compressions by **`-61.6%`** KeyGen (`25.36M → 9.73M`), **`-51.8%`** Sign (`951k → 459k`), and **`-69.2%`** Verify (`4,147 → 1,276` exact), delivering **`-57.7%` to `-61.1%` faster KeyGen**, **`-47.2%` to `-51.6%` faster Sign 64 B** (matching `FAEST-EM-128s` at **`1.34 ms`** on Ryzen 7 9700X and **`1.68 ms`** on EPYC 9255, and reaching **`3.47 ms`** on Apple M6), and **`-50.4%` to `-59.5%` faster Verify 64 B** (**`13.8 µs`** on 9700X — `1.21×` of `mldsa-native`, **`19.8 µs`** on Apple M6) at `+960 B` wire size (`6,752 B` vs `5,792 B`).
- **Hash-only vs hash-only (`BLINCS-128-0x58` vs `SLH-DSA-128s`):** `BLINCS-128-0x58` is **14.5% smaller** (`6,720 B` vs `7,856 B`), verifies **7.9×–12.6× faster** at 64 B (`13.8–38.6 µs` vs `118.5–372.8 µs` on bare metal), signs **23.4×–71.0× faster** at 64 B (`1.34–5.85 ms` vs `77.13–282.50 ms`), and verifies **11.1×–23.3× faster** at 1 MiB.
- **Large-message throughput:** `BLINCS-128-0x58` is **#1 fastest to sign at 16 MiB on all 6 bare-metal machines** (Apple M6 **`10.18 ms`** vs `13.43 ms` ML-DSA-44 VG, Apple M4 **`12.07 ms`** vs `15.32 ms`, Ryzen 7 9700X **`4.27 ms`** vs `21.64 ms`) and **#1 fastest to verify at 1 MiB on all 7 machines** (**`74.0 µs`** on Ryzen 7 9700X, **18.4× faster than ML-DSA-44 VG** and **20.0× faster than `mldsa-native`**), with `BLINCS-144-0x59` right behind at #2 across every bare-metal host.

Raw TSV samples and dual checksums (`SHA256SUMS` + `BLAKE3SUMS`) live in [`results/2026-12-04-blincs-pid58-pid59/`](results/2026-12-04-blincs-pid58-pid59/) (with historical datasets preserved intact in [`results/2026-12-04-blincs144-pid59/`](results/2026-12-04-blincs144-pid59/), [`results/2026-12-04-blincs144/`](results/2026-12-04-blincs144/), [`results/2026-12-03-opt/`](results/2026-12-03-opt/), [`results/2026-12-03/`](results/2026-12-03/), and [`results/2026-11-29/`](results/2026-11-29/)); the standalone interactive map lives in [`docs/index.html`](docs/index.html).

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
  apple-m6:results/2026-12-04-blincs-pid58-pid59/raw/apple-m6.tsv \
  apple-m4:results/2026-12-04-blincs-pid58-pid59/raw/apple-m4.tsv \
  x86-9700x:results/2026-12-04-blincs-pid58-pid59/raw/x86-9700x.tsv \
  x86-epyc-9255:results/2026-12-04-blincs-pid58-pid59/raw/x86-epyc-9255.tsv \
  x86-icelake:results/2026-12-04-blincs-pid58-pid59/raw/x86-icelake.tsv \
  x86-avx2:results/2026-12-04-blincs-pid58-pid59/raw/x86-avx2.tsv \
  arm-vm:results/2026-12-04-blincs-pid58-pid59/raw/arm-vm.tsv
```

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
