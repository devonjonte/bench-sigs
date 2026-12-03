# bench-sigs

Single-core benchmark suite and interactive trade-off map comparing **Signet (`BLINCS-BLAKE3-q40-7-7-7-7-14`, `PID = 0x56`)**, **SLH-DSA-SHA2-128s** (FIPS 205), **ML-DSA-44** (`mldsa-native` and `pyca/verified-garbage`, FIPS 204), and **FAEST-EM-128s** (v3.0.0), giving **signature and verifying-key wire size** equal first-class weight alongside speed.

- **Live interactive map:** **[https://devonjonte.github.io/bench-sigs/](https://devonjonte.github.io/bench-sigs/)**
- Built on [`bench-hashes`](https://github.com/servil-software-factory/bench-hashes)'s `clocks` crate (raw monotonic wall clock, core cycles, instructions, cache misses, clock speed, and quiet-host load gating) and styled in `bench-hashes`'s visual language.

## Contenders

| Scheme | Parameterization | Implementation | Sig | VK | **VK + Sig** | SK / Seed | Assumptions |
|---|---|---|---:|---:|---:|---:|---|
| **Signet (BLINCS-q40)** | `BLINCS-BLAKE3-q40-7-7-7-7-14` (`PID = 0x56`, Cat. 1) | [`servil-software-factory/signet`](https://github.com/devonjonte/signet/tree/blincs-q40-pid56) (`131f0cf`, pure safe Rust + `blake3-servil-core 0.13.0+dev` PR #612 `bef3b368`) | 5,760 B | **32 B** | 5,792 B | **32 B** | Hash-only (BLAKE3, $q \le 2^{40}$) |
| **SLH-DSA-128s** | FIPS 205 SHA2-128s (Cat. 1) | `sphincs/sphincsplus` `sha2-avx2` / `ref` (`7ec789a`, 8-way AVX2 SHA-256 on x86-64 / ref on ARM64) | 7,856 B | **32 B** | 7,888 B | 64 B | Hash-only (SHA-256, $q \le 2^{64}$) |
| **ML-DSA-44** | FIPS 204 ML-DSA-44 (Cat. 2) | `pq-code-package/mldsa-native` `v2.1.0` (`c9999d7`, native AVX2/AVX-512/NEON C90 + asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **ML-DSA-44 (VG)** | FIPS 204 ML-DSA-44 (Cat. 2) | `pyca/verified-garbage` (`4d377d81`, Lean-verified Rust + AVX2/NEON/SHA3 asm) | **2,420 B** | 1,312 B | **3,732 B** | 2,560 B (32 B seed) | Module-LWE / Module-SIS lattices |
| **FAEST-EM-128s** | FAEST v3.0.0 EM-128s (Cat. 1) | `faest-sign/faest-arch-opt` `v3.0.0` (`1d83309`, native AVX2/AES-NI/VAES/ARMv8-crypto + XKCP `eb5244d`) | **3,466 B** | **32 B** | **3,498 B** | **32 B** | AES-128 (Even–Mansour) + VOLE-in-the-head |

## Headline Results (2026-12-03, Single Core — Optimized Signet + BLAKE3 PR #612)

Measured across **6 quiet bare-metal hosts** (2 Apple Silicon Macs on AC power with `lowpowermode 0` + 4 Linux x86-64 hosts on `performance` governor) plus **1 Linux ARM64 cloud VM** (`AmpereOne (VM)`, shown separately for VM scope; 4 alternating fresh-process layouts per host, multi-key pools, self-verified before timing).

Cell order: `Signet (BLINCS-q40)` / `SLH-DSA-128s` / `ML-DSA-44` / `ML-DSA-44 (VG)` / `FAEST-EM-128s`.

| Machine | Signet KeyGen | Verify 64 B | Sign 64 B | Verify 1 MiB | Sign 16 MiB |
|---|---:|---|---|---|---|
| **Apple M6** *(bare metal, ARM64 SME2+NEON+SHA3)* | 161.17 ms (`-3.2%`) | 46.6 µs / 246.8 µs / 12.7 µs / **9.2 µs** / 1.49 ms | 6.65 ms / 246.35 ms / 38.2 µs / **29.3 µs** / 1.82 ms | **184.2 µs** / 1.81 ms / 1.26 ms / 846.5 µs / 2.21 ms | **13.36 ms** / 296.86 ms / 20.14 ms / 13.43 ms / 13.96 ms |
| **Apple M4** *(bare metal, ARM64 SME+NEON+SHA3)* | 180.37 ms (`-4.8%`) | 52.6 µs / 280.9 µs / 13.9 µs / **10.5 µs** / 1.81 ms | 7.57 ms / 282.50 ms / 42.4 µs / **32.9 µs** / 2.20 ms | **205.5 µs** / 1.97 ms / 1.34 ms / 965.2 µs / 2.63 ms | 15.64 ms / 338.69 ms / 21.28 ms / **15.32 ms** / 15.63 ms |
| **Ryzen 7 9700X** *(bare metal, Zen 5 AVX-512+VAES)* | **68.60 ms** (`-35.1%`) | 29.2 µs / 118.5 µs / 11.4 µs / **11.1 µs** / 1.12 ms | 2.77 ms / 77.13 ms / **37.0 µs** / 38.7 µs / 1.34 ms | **88.3 µs** / 1.72 ms / 1.48 ms / 1.36 ms / 2.56 ms | **5.71 ms** / 128.23 ms / 23.50 ms / 21.64 ms / 24.42 ms |
| **EPYC 9255** *(bare metal, Zen 5 AVX-512+VAES)* | **85.84 ms** (`-35.8%`) | 36.8 µs / 150.5 µs / 14.4 µs / **13.9 µs** / 1.41 ms | 3.46 ms / 97.55 ms / **46.7 µs** / 48.9 µs / 1.68 ms | **111.7 µs** / 2.18 ms / 1.86 ms / 1.71 ms / 3.23 ms | **7.10 ms** / 161.90 ms / 29.67 ms / 27.26 ms / 30.76 ms |
| **Xeon Gold 6330** *(bare metal, Ice Lake AVX-512+VAES)* | 297.63 ms (`-6.3%`) | 82.9 µs / 372.8 µs / **33.0 µs** / 34.8 µs / 3.72 ms | 11.99 ms / 219.05 ms / **115.8 µs** / 128.7 µs / 4.50 ms | **341.5 µs** / 6.32 ms / 3.75 ms / 4.36 ms / 7.30 ms | **24.71 ms** / 409.61 ms / 59.63 ms / 68.89 ms / 61.53 ms |
| **2× EPYC 7443** *(bare metal, Zen 3 AVX2+AES-NI)* | 311.03 ms (`+0.2%`) | 60.3 µs / 207.7 µs / **19.1 µs** / **19.1 µs** / 2.44 ms | 12.09 ms / 136.69 ms / **64.2 µs** / 65.3 µs / 3.04 ms | **268.8 µs** / 2.82 ms / 1.98 ms / 2.09 ms / 4.41 ms | **22.40 ms** / 220.37 ms / 31.45 ms / 33.11 ms / 34.14 ms |
| **AmpereOne (VM)** *(Linux ARM64 VM, NEON+Crypto)* | 825.53 ms (`+0.0%`) | 146.6 µs / 586.0 µs / 41.9 µs / **28.4 µs** / 5.60 ms | 31.78 ms / 590.09 ms / 126.4 µs / **93.1 µs** / 7.24 ms | **819.9 µs** / 3.86 ms / 3.25 ms / 2.06 ms / 9.13 ms | 69.11 ms / 698.14 ms / 52.77 ms / **32.90 ms** / 64.90 ms |

### Signet Optimization Speedup (`blake3-servil-core 0.13.0` → `Signet 131f0cf` + `BLAKE3 PR #612 bef3b368`)

| Machine | KeyGen | Sign 64 B | Verify 64 B | Sign 16 MiB |
|---|---:|---:|---:|---:|
| **Ryzen 7 9700X (Zen 5)** | `105.67 → 68.60 ms` (**`-35.1%` faster**) | `4.17 → 2.77 ms` (**`-33.5%` faster**) | `32.9 → 29.2 µs` (**`-11.3%` faster**) | `7.11 → 5.71 ms` (**`-19.6%` faster**) |
| **EPYC 9255 (Zen 5)** | `133.63 → 85.84 ms` (**`-35.8%` faster**) | `5.26 → 3.46 ms` (**`-34.2%` faster**) | `41.8 → 36.8 µs` (**`-12.1%` faster**) | `8.90 → 7.10 ms` (**`-20.2%` faster**) |
| **Xeon Gold 6330 (Ice Lake)** | `317.53 → 297.63 ms` (**`-6.3%` faster**) | `12.91 → 11.99 ms` (**`-7.1%` faster**) | `90.3 → 82.9 µs` (**`-8.2%` faster**) | `25.66 → 24.71 ms` (**`-3.7%` faster**) |
| **Apple M4 (SME+NEON)** | `189.55 → 180.37 ms` (**`-4.8%` faster**) | `7.88 → 7.57 ms` (**`-3.9%` faster**) | `53.9 → 52.6 µs` (**`-2.5%` faster**) | `15.98 → 15.64 ms` (**`-2.1%` faster**) |
| **Apple M6 (SME2+NEON)** | `166.42 → 161.17 ms` (**`-3.2%` faster**) | `6.83 → 6.65 ms` (**`-2.6%` faster**) | `48.3 → 46.6 µs` (**`-3.5%` faster**) | `13.53 → 13.36 ms` (**`-1.2%` faster**) |
| **2× EPYC 7443 (AVX2)** | `310.35 → 311.03 ms` (`+0.2%`) | `12.08 → 12.09 ms` (`+0.1%`) | `62.0 → 60.3 µs` (**`-2.7%` faster**) | `22.35 → 22.40 ms` (`+0.2%`) |
| **AmpereOne (VM)** | `825.40 → 825.53 ms` (`+0.0%`) | `32.03 → 31.78 ms` (`-0.8%` faster) | `146.2 → 146.6 µs` (`+0.3%`) | `69.33 → 69.11 ms` (`-0.3%` faster) |

Key observations across all 7 machines:
- **Hash-only vs hash-only (Signet BLINCS-q40 vs SLH-DSA-128s):** Signet signatures are **27% smaller** (`5,760 B` vs `7,856 B`), **3.4×–5.3× faster to verify** at 64 B (`29.2–82.9 µs` vs `118.5–372.8 µs` on bare metal), **11×–37× faster to sign** at 64 B (`2.77–12.09 ms` vs `77.13–282.50 ms`), and **4.7×–19.5× faster to verify** at 1 MiB.
- **Large-message throughput (Signet BLINCS-q40 vs ML-DSA-44 and FAEST):** At 1 MiB, Signet verifies **4.6×–15.4× faster than ML-DSA-44 (VG)** and **6.5×–16.8× faster than ML-DSA-44 (`mldsa-native`)** across all 6 bare-metal machines (`88.3 µs` vs `1.36–1.48 ms` on Ryzen 7 9700X; `184.2 µs` vs `846.5 µs–1.26 ms` on Apple M6). At 16 MiB, Signet is **#1 fastest to sign on Apple M6** (`13.36 ms` vs `13.43–296.86 ms`) and **1.4×–3.8× faster than both ML-DSA-44 implementations** on all 4 x86-64 hosts (`5.71 ms` vs `21.64–23.50 ms` on Ryzen 7 9700X).

Raw TSV samples and dual checksums (`SHA256SUMS` + `BLAKE3SUMS`) live in [`results/2026-12-03-opt/`](results/2026-12-03-opt/) (with the `blake3-servil-core 0.13.0` baseline preserved intact in [`results/2026-12-03/`](results/2026-12-03/) and `2026-11-29` in [`results/2026-11-29/`](results/2026-11-29/)); the standalone interactive map lives in [`docs/index.html`](docs/index.html).

## Reproducing

```sh
sh tools/fetch_deps.sh
BENCH_SIGS_DEPS="$PWD/deps" cargo build --release --locked
./target/release/bench-sigs --self-test
for c in signet slh_dsa_sha2_128s mldsa44 mldsa44_vg faest_em_128s; do
  ./target/release/bench-sigs --contender "$c" --when-quiet
done
```

Regenerate the interactive map from collected host TSVs:

```sh
python3 tools/build_map.py docs/index.html \
  apple-m6:results/2026-12-03/raw/apple-m6.tsv \
  apple-m4:results/2026-12-03/raw/apple-m4.tsv \
  x86-9700x:results/2026-12-03/raw/x86-9700x.tsv \
  x86-epyc-9255:results/2026-12-03/raw/x86-epyc-9255.tsv \
  x86-icelake:results/2026-12-03/raw/x86-icelake.tsv \
  x86-avx2:results/2026-12-03/raw/x86-avx2.tsv \
  arm-vm:results/2026-12-03/raw/arm-vm.tsv
```

## License

Dual-licensed at your option under **MIT**, **Apache-2.0**, or **TGPPL-1.0**, with **BOSL-1.0** for documentation.
