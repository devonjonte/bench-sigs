# bench-sigs

Single-core benchmark suite and interactive trade-off map comparing **BLINCS-128 (`PID = 0x56`)**, **BLINCS-144 v2.0 Hypercube (`PID = 0x59`, `HC16`, 144-bit)**, **SLH-DSA-SHA2-128s** (FIPS 205), **ML-DSA-44** (`mldsa-native` and `pyca/verified-garbage`, FIPS 204), and **FAEST-EM-128s** (v3.0.0), giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **BLINCS-128** | `BLINCS-BLAKE3-q40-7-7-7-7-14` (`PID = 0x56`, Cat. 1) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/b3ccf55526c0657269e4e829a9a90a63d5619ac0) (`f49f09c`, pure safe Rust + `blake3-servil-core =0.15.0`) | 5,760 B | **32 B** | 5,792 B | **32 B** | Hash-only (BLAKE3, $N = 16$ B, $q \le 2^{40}$) |
| **BLINCS-144** | `BLINCS-BLAKE3-q40-160-hc16-7-7-7-7-14` (`PID = 0x59`, 144-bit HC16) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/26514a9fcd0d878b9277cb4d377e31018e5278e9) (`blincs144-pid59` @ `26514a9f` + `blake3-servil-core =0.15.0`) | 9,712 B | 40 B | 9,752 B | **32 B** | Hash-only (BLAKE3, $N = 20$ B, 144-bit, HC16, $q \le 2^{40}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1) | `sphincs/sphincsplus` `sha2-avx2` / `ref` (`7ec789a`, 8-way AVX2 SHA-256 on x86-64 / ref on ARM64) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512/NEON C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (Cat. 2) | `pyca/verified-garbage` (`4d377d81`, Lean-verified Rust + AVX2/NEON/SHA3 asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES/ARMv8-crypto + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Results (2026-12-04, Single Core — BLINCS-144 v2.0 Hypercube `PID = 0x59` on `blake3-servil-core =0.15.0`)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, multi-key pools, self-verified before timing).

Cell order: `BLINCS-128` / `BLINCS-144 (0x59)` / `SLH-DSA-128s` / `ML-DSA-44` / `ML-DSA-44 (VG)` / `FAEST-EM-128s`.

| Machine | BLINCS-128 / 144 KeyGen | Verify 64 B | Sign 64 B | Verify 1 MiB | Sign 16 MiB |
|---|---:|---|---|---|---|
| **Apple M6** *(bare metal, ARM64 SME2+NEON+SHA3)* | 161.34 / **87.59 ms** | 48.1 / 23.4 / 246.8 / 12.7 / **9.2 µs** / 1.49 ms | 6.66 / 4.94 / 246.35 ms / 38.2 / **29.3 µs** / 1.82 ms | 183.5 / **159.9 µs** / 1.81 / 1.26 ms / 846.5 µs / 2.21 ms | 13.36 / **11.65 ms** / 296.86 / 20.14 / 13.43 / 13.96 ms |
| **Apple M4** *(bare metal, ARM64 SME+NEON+SHA3)* | 180.30 / **99.75 ms** | 53.3 / 26.4 / 280.9 / 13.9 / **10.5 µs** / 1.81 ms | 7.57 / 5.66 / 282.50 ms / 42.4 / **32.9 µs** / 2.20 ms | 206.1 / **180.4 µs** / 1.97 / 1.34 ms / 965.2 µs / 2.63 ms | 15.66 / **13.74 ms** / 338.69 / 21.28 / 15.32 / 15.63 ms |
| **Ryzen 7 9700X** *(bare metal, Zen 5 AVX-512+VAES)* | 68.48 / **34.44 ms** | 27.8 / 15.7 / 118.5 / 11.4 / **11.1 µs** / 1.12 ms | 2.77 / 1.73 / 77.13 ms / **37.0** / 38.7 µs / 1.34 ms | 88.3 / **76.5 µs** / 1.72 / 1.48 / 1.36 / 2.56 ms | 5.70 / **4.66 ms** / 128.23 / 23.50 / 21.64 / 24.42 ms |
| **EPYC 9255** *(bare metal, Zen 5 AVX-512+VAES)* | 85.90 / **43.04 ms** | 35.3 / 19.9 / 150.5 / 14.4 / **13.9 µs** / 1.41 ms | 3.47 / 2.16 / 97.55 ms / **46.7** / 48.9 µs / 1.68 ms | 109.4 / **94.7 µs** / 2.18 / 1.86 / 1.71 / 3.23 ms | 7.12 / **5.81 ms** / 161.90 / 29.67 / 27.26 / 30.76 ms |
| **Xeon Gold 6330** *(bare metal, Ice Lake AVX-512+VAES)* | 297.60 / **153.05 ms** | 79.3 / 46.7 / 372.8 / **33.0** / 34.8 µs / 3.72 ms | 11.98 / 7.50 / 219.05 ms / **115.8** / 128.7 µs / 4.50 ms | 337.6 / **305.2 µs** / 6.32 / 3.75 / 4.36 / 7.30 ms | 24.66 / **20.25 ms** / 409.61 / 59.63 / 68.89 / 61.53 ms |
| **2× EPYC 7443** *(bare metal, Zen 3 AVX2+AES-NI)* | 311.61 / **150.03 ms** | 57.5 / 33.3 / 207.7 / **19.1** / **19.1 µs** / 2.44 ms | 12.10 / 7.18 / 136.69 ms / **64.2** / 65.3 µs / 3.04 ms | 267.5 / **242.8 µs** / 2.82 / 1.98 / 2.09 / 4.41 ms | 22.33 / **17.41 ms** / 220.37 / 31.45 / 33.11 / 34.14 ms |
| **AmpereOne (VM)** *(Linux ARM64 VM, NEON+Crypto)* | 826.20 / **403.71 ms** | 146.5 / 71.2 / 586.0 / 41.9 / **28.4 µs** / 5.60 ms | 31.91 / 19.39 / 590.09 ms / 126.4 / **93.1 µs** / 7.24 ms | 820.7 / **742.9 µs** / 3.86 / 3.25 / 2.06 / 9.13 ms | 69.40 / 57.07 / 698.14 / 52.77 / **32.90 ms** / 64.90 ms |

### BLINCS-144 Progression: `0.14.0` (`0x57` w32) → `0.15.0` (`0x57` w32) → `0.15.0` (`0x59` Hypercube HC16)

| Machine | KeyGen (`0x57` → `0x59`) | Sign 64 B (`0x57` → `0x59`) | Verify 64 B (`0x57` → `0x59`) | Total vs `0.14.0` (`KeyGen / Sign / Verify`) |
|---|---:|---:|---:|---:|
| **Apple M6** | `122.62 → 87.59 ms` (**`-28.6%` faster**) | `6.04 → 4.94 ms` (**`-18.2%` faster**) | `40.20 → 23.39 µs` (**`-41.8%` faster**) | *(first measured on `0.15.0`)* |
| **Apple M4** | `138.52 → 99.75 ms` (**`-28.0%` faster**) | `6.84 → 5.66 ms` (**`-17.3%` faster**) | `44.80 → 26.44 µs` (**`-41.0%` faster**) | *(first measured on `0.15.0`)* |
| **Ryzen 7 9700X** | `50.78 → 34.44 ms` (**`-32.2%` faster**) | `2.35 → 1.73 ms` (**`-26.4%` faster**) | `21.69 → 15.71 µs` (**`-27.6%` faster**) | **`-76.3%` / `-80.9%` / `-61.6%`** (`4.2×` / `5.2×` / `2.6×`) |
| **EPYC 9255** | `63.23 → 43.04 ms` (**`-31.9%` faster**) | `2.93 → 2.16 ms` (**`-26.2%` faster**) | `27.42 → 19.85 µs` (**`-27.6%` faster**) | **`-76.3%` / `-80.9%` / `-58.5%`** (`4.2×` / `5.2×` / `2.4×`) |
| **Xeon Gold 6330** | `220.49 → 153.05 ms` (**`-30.6%` faster**) | `10.14 → 7.50 ms` (**`-26.1%` faster**) | `59.64 → 46.71 µs` (**`-21.7%` faster**) | **`-71.0%` / `-73.2%` / `-62.1%`** (`3.5×` / `3.7×` / `2.6×`) |
| **2× EPYC 7443** | `226.26 → 150.03 ms` (**`-33.7%` faster**) | `10.05 → 7.18 ms` (**`-28.5%` faster**) | `48.68 → 33.31 µs` (**`-31.6%` faster**) | **`-60.4%` / `-62.3%` / `-57.1%`** (`2.5×` / `2.7×` / `2.3×`) |
| **AmpereOne (VM)** | `606.99 → 403.71 ms` (**`-33.5%` faster**) | `26.08 → 19.39 ms` (**`-25.6%` faster**) | `120.97 → 71.19 µs` (**`-41.2%` faster**) | **`-58.1%` / `-59.1%` / `-59.7%`** (`2.4×` / `2.4×` / `2.5×`) |

Key observations across all 7 machines:
- **Hypercube `HC16` (`PID = 0x59`) vs `w = 32` (`PID = 0x57`):** Replacing base-32 Winternitz (`len = 34`, `max 31` steps) with constant-sum Hypercube `HC16` (`w = 16`, `len = 44`, `max 15` steps, exact sum `Sigma = 219`, zero checksum chains, zero variance) cuts compressions by **`-34.3%`** KeyGen (`18.10M → 11.89M`), **`-26.5%`** Sign (`745k → 547k`), and **`-48.3%`** Verify (`3,083 → 1,595` exact), delivering **`-28.0%` to `-33.7%` faster KeyGen**, **`-17.3%` to `-28.5%` faster Sign 64 B** (breaking 5 ms on Apple M6 at **`4.94 ms`** and reaching **`1.73 ms`** on Ryzen 7 9700X), and **`-21.7%` to `-41.8%` faster Verify 64 B** (**`15.7 µs`** on 9700X, **`19.9 µs`** on EPYC 9255, **`23.4 µs`** on Apple M6) at `+1,000 B` wire size (`9,752 B` vs `8,752 B`).
- **Hash-only vs hash-only (BLINCS-144 `0x59` vs SLH-DSA-128s):** BLINCS-144 verifies **6.2×–10.6× faster** at 64 B (`15.7–46.7 µs` vs `118.5–372.8 µs` on bare metal), signs **19.0×–50.0× faster** at 64 B (`1.73–7.50 ms` vs `77.13–282.50 ms`), and verifies **11.0×–22.9× faster** at 1 MiB.
- **Large-message throughput:** BLINCS-144 is **#1 fastest to sign at 16 MiB on all 6 bare-metal machines** (Apple M6 **`11.65 ms`** vs `13.43 ms` ML-DSA-44 VG, Apple M4 **`13.74 ms`** vs `15.32 ms`, Ryzen 7 9700X **`4.66 ms`** vs `21.64 ms`) and **#1 fastest to verify at 1 MiB on all 7 machines** (**`76.5 µs`** on Ryzen 7 9700X, **17.8× faster than ML-DSA-44 VG** and **19.3× faster than `mldsa-native`**).

Raw TSV samples and dual checksums (`SHA256SUMS` + `BLAKE3SUMS`) live in [`results/2026-12-04-blincs144-pid59/`](results/2026-12-04-blincs144-pid59/) (with historical datasets preserved intact in [`results/2026-12-04-blincs144/`](results/2026-12-04-blincs144/), [`results/2026-12-03-opt/`](results/2026-12-03-opt/), [`results/2026-12-03/`](results/2026-12-03/), and [`results/2026-11-29/`](results/2026-11-29/)); the standalone interactive map lives in [`docs/index.html`](docs/index.html).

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
  apple-m6:results/2026-12-04-blincs144-pid59/raw/apple-m6.tsv \
  apple-m4:results/2026-12-04-blincs144-pid59/raw/apple-m4.tsv \
  x86-9700x:results/2026-12-04-blincs144-pid59/raw/x86-9700x.tsv \
  x86-epyc-9255:results/2026-12-04-blincs144-pid59/raw/x86-epyc-9255.tsv \
  x86-icelake:results/2026-12-04-blincs144-pid59/raw/x86-icelake.tsv \
  x86-avx2:results/2026-12-04-blincs144-pid59/raw/x86-avx2.tsv \
  arm-vm:results/2026-12-04-blincs144-pid59/raw/arm-vm.tsv
```

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
