# bench-sigs

Single-core, bare-metal benchmark suite and interactive trade-off map comparing **SLH-DSA-SHA2-128s** (FIPS 205), **ML-DSA-44** (`mldsa-native` and `pyca/verified-garbage`, FIPS 204), and **FAEST-EM-128s** (v3.0.0), giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1) | `sphincs/sphincsplus` `sha2-avx2` (`7ec789a`, 8-way AVX2 SHA-256 / ARM64) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512/NEON C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (Cat. 2) | `pyca/verified-garbage` (`4d377d81`, Lean-verified Rust + AVX2/NEON/SHA3 asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES/ARMv8-crypto + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | 32 B | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Bare-Metal Results (2026-11-29, Single Core)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor; 4 alternating fresh-process layouts per host, multi-key pools, self-verified before timing):

| Machine | Verify 64 B (`SLH-DSA` / `ML-DSA` / `ML-DSA VG` / `FAEST`) | Sign 64 B (`SLH-DSA` / `ML-DSA` / `ML-DSA VG` / `FAEST`) | Verify 1 MiB (`SLH-DSA` / `ML-DSA` / `ML-DSA VG` / `FAEST`) |
|---|---|---|---|
| **Apple M6** (ARM64, SME2+NEON+SHA3) | 246.6 µs / 13.0 µs / **9.2 µs** / 1.51 ms | 246.79 ms / 39.0 µs / **30.0 µs** / 1.85 ms | 1.81 ms / 1.28 ms / **865.5 µs** / 2.31 ms |
| **Apple M4** (ARM64, SME+NEON+SHA3) | 292.2 µs / 14.3 µs / **10.9 µs** / 1.86 ms | 293.84 ms / 43.6 µs / **34.2 µs** / 2.26 ms | 2.04 ms / 1.39 ms / **1.00 ms** / 2.74 ms |
| **Ryzen 7 9700X** (Zen 5, AVX-512+VAES) | 119.0 µs / **11.4 µs** / 14.2 µs / 1.12 ms | 77.22 ms / **36.9 µs** / 45.2 µs / 1.33 ms | 1.72 ms / **1.48 ms** / 1.49 ms / 2.56 ms |
| **EPYC 9255** (Zen 5, AVX-512+VAES) | 281.4 µs / **14.4 µs** / 17.5 µs / 1.42 ms | 97.33 ms / **46.4 µs** / 56.1 µs / 1.69 ms | 7.64 ms / **1.86 ms** / 1.88 ms / 3.23 ms |
| **Xeon Gold 6330** (Ice Lake, AVX-512+VAES) | 371.6 µs / **32.9 µs** / 46.7 µs / 3.73 ms | 219.74 ms / **115.8 µs** / 171.6 µs / 4.51 ms | 6.31 ms / **3.75 ms** / 3.81 ms / 7.30 ms |
| **2× EPYC 7443** (Zen 3, AVX2+AES-NI) | 208.5 µs / **19.2 µs** / 23.0 µs / 2.48 ms | 137.35 ms / **64.1 µs** / 81.2 µs / 3.04 ms | 2.83 ms / **1.99 ms** / 2.00 ms / 4.44 ms |

Raw TSV samples and dual checksums (`SHA256SUMS` + `BLAKE3SUMS`) live in [`results/2026-11-29/`](results/2026-11-29/); the standalone interactive map lives in [`docs/index.html`](docs/index.html).

## Reproducing

```sh
sh tools/fetch_deps.sh
BENCH_SIGS_DEPS="$PWD/deps" cargo build --release
./target/release/bench-sigs --self-test
for c in signet slh_dsa_sha2_128s mldsa44 faest_em_128s; do
  ./target/release/bench-sigs --contender "$c" --when-quiet
done
```

Regenerate the interactive map from collected host TSVs:

```sh
python3 tools/build_map.py docs/index.html \
  x86-9700x:results/2026-11-29/raw/x86-9700x.tsv \
  x86-epyc-9255:results/2026-11-29/raw/x86-epyc-9255.tsv \
  x86-icelake:results/2026-11-29/raw/x86-icelake.tsv \
  x86-avx2:results/2026-11-29/raw/x86-avx2.tsv
```

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
