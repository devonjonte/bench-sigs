# bench-sigs

Single-core, bare-metal benchmark suite and interactive trade-off map comparing **Signet (`BLINCS-48-X`)** against **SLH-DSA-SHA2-128s** (FIPS 205), **ML-DSA-44** (FIPS 204), and **FAEST-EM-128s** (v3.0.0), giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **Signet** | `BLINCS-48-X` Draft `0.6.0` | `servil-software-factory/signet` (`blake3-servil-core 0.12.0`) | **3,990 B** | **32 B** | **4,022 B** | 32 B | Hash-only (BLAKE3, $q \le 2^{48}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1) | `sphincs/sphincsplus` `sha2-avx2` (`7ec789a`, 8-way AVX2 SHA-256) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512 C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | 32 B | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Bare-Metal Results (2026-11-29, Single Core)

Measured across 4 quiet bare-metal Linux hosts (`performance` governor, 4 alternating fresh-process layouts per host, multi-key pools, self-verified before timing):

| Machine | Verify 64 B (`Signet` / `SLH-DSA` / `ML-DSA` / `FAEST`) | Sign 64 B (`Signet` / `SLH-DSA` / `ML-DSA` / `FAEST`) | Keygen / Load (`Signet` / `SLH-DSA` / `ML-DSA` / `FAEST`) | Verify 1 MiB (`Signet` / `SLH-DSA` / `ML-DSA` / `FAEST`) | Sign 16 MiB (`Signet` / `SLH-DSA` / `ML-DSA` / `FAEST`) |
|---|---|---|---|---|---|
| **Ryzen 7 9700X** (Zen 5, AVX-512+VAES) | **50.1 µs** / 119.0 µs / **11.4 µs** / 1.12 ms | 5.38 ms / 77.22 ms / **36.9 µs** / 1.33 ms | 55.07 ms / 10.16 ms / 9.9 µs / **16 ns** | **110.5 µs** / 1.72 ms / 1.48 ms / 2.56 ms | **6.39 ms** / 129.04 ms / 23.51 ms / 24.36 ms |
| **EPYC 9255** (Zen 5, AVX-512+VAES) | **63.3 µs** / 281.4 µs / **14.4 µs** / 1.42 ms | 6.81 ms / 97.33 ms / **46.4 µs** / 1.69 ms | 68.83 ms / 12.92 ms / 12.4 µs / **20 ns** | **135.5 µs** / 7.64 ms / 1.86 ms / 3.23 ms | **8.12 ms** / 331.87 ms / 29.67 ms / 30.79 ms |
| **Xeon Gold 6330** (Ice Lake, AVX-512+VAES) | **131.3 µs** / 371.6 µs / **32.9 µs** / 3.73 ms | 18.41 ms / 219.74 ms / **115.8 µs** / 4.51 ms | 199.99 ms / 28.96 ms / 29.7 µs / **50 ns** | **387.6 µs** / 6.31 ms / 3.75 ms / 7.30 ms | **22.74 ms** / 410.23 ms / 59.62 ms / 61.61 ms |
| **2× EPYC 7443** (Zen 3, AVX2+AES-NI) | **68.1 µs** / 208.5 µs / **19.2 µs** / 2.48 ms | 15.83 ms / 137.35 ms / **64.1 µs** / 3.04 ms | 161.43 ms / 18.07 ms / 18.4 µs / **26 ns** | **278.3 µs** / 2.83 ms / 1.99 ms / 4.44 ms | **19.18 ms** / 221.08 ms / 31.70 ms / 34.22 ms |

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
