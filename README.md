# bench-sigs

Single-core, bare-metal benchmark suite and interactive trade-off map comparing **Signet (`BLINCS-48-X`)** against the newest 128-bit parameterizations and fastest native implementations of **ML-DSA** and **FAEST**, giving **signature and public-key wire size** equal first-class weight alongside speed.

Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | PK | **PK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **Signet** | `BLINCS-48-X` Draft `0.6.0` | `servil-software-factory/signet` (`blake3-servil-core 0.12.0`) | **3,990 B** | **32 B** | **4,022 B** | 32 B | Hash-only (BLAKE3, $q \le 2^{48}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512 C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | 32 B | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Bare-Metal Results (2026-11-29, Single Core)

Measured across 4 quiet bare-metal Linux hosts (`performance` governor, 4 alternating fresh-process layouts per host, 16-key pools, self-verified before timing):

| Machine | Verify 64 B (`Signet` / `ML-DSA` / `FAEST`) | Sign 64 B (`Signet` / `ML-DSA` / `FAEST`) | Keygen / Load (`Signet` / `ML-DSA` / `FAEST`) | Verify 1 MiB (`Signet` / `ML-DSA` / `FAEST`) | Sign 16 MiB (`Signet` / `ML-DSA` / `FAEST`) |
|---|---|---|---|---|---|
| **Ryzen 7 9700X** (Zen 5, AVX-512+VAES) | **50.5 µs** / **11.4 µs** / 1.12 ms | 5.40 ms / **37.1 µs** / 1.34 ms | 54.49 ms / 9.9 µs / **16 ns** | **110.2 µs** / 1.48 ms / 2.56 ms | **6.42 ms** / 23.52 ms / 24.43 ms |
| **EPYC 9255** (Zen 5, AVX-512+VAES) | **63.2 µs** / **14.4 µs** / 1.42 ms | 6.76 ms / **46.5 µs** / 1.69 ms | 68.25 ms / 12.5 µs / **20 ns** | **135.6 µs** / 1.87 ms / 3.24 ms | **8.04 ms** / 29.67 ms / 30.89 ms |
| **Xeon Gold 6330** (Ice Lake, AVX-512+VAES) | **131.2 µs** / **33.0 µs** / 3.71 ms | 18.52 ms / **115.8 µs** / 4.50 ms | 199.69 ms / 29.6 µs / **51 ns** | **387.5 µs** / 3.75 ms / 7.29 ms | **22.67 ms** / 59.65 ms / 61.53 ms |
| **2× EPYC 7443** (Zen 3, AVX2+AES-NI) | **67.5 µs** / **19.2 µs** / 2.45 ms | 15.73 ms / **64.0 µs** / 3.04 ms | 160.03 ms / 18.5 µs / **25 ns** | **277.9 µs** / 1.98 ms / 4.41 ms | **19.18 ms** / 31.44 ms / 34.09 ms |

Raw TSV samples and dual checksums (`SHA256SUMS` + `BLAKE3SUMS`) live in [`results/2026-11-29/`](results/2026-11-29/); the standalone interactive map lives in [`docs/index.html`](docs/index.html).

## Reproducing

```sh
sh tools/fetch_deps.sh
BENCH_SIGS_DEPS="$PWD/deps" cargo build --release
./target/release/bench-sigs --self-test
./target/release/bench-sigs --contender signet --when-quiet
./target/release/bench-sigs --contender mldsa44 --when-quiet
./target/release/bench-sigs --contender faest_em_128s --when-quiet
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
