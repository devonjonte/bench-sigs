#!/bin/sh
set -eu
# Fetch pinned C/C++ competitor sources into ./deps (or $BENCH_SIGS_DEPS).
DEPS="${BENCH_SIGS_DEPS:-$(cd "$(dirname "$0")/.." && pwd)/deps}"
mkdir -p "$DEPS"

if [ ! -d "$DEPS/mldsa-native" ]; then
  git clone --depth 1 --branch v2.1.0 https://github.com/pq-code-package/mldsa-native.git "$DEPS/mldsa-native"
fi

if [ ! -d "$DEPS/faest-arch-opt" ]; then
  git clone https://github.com/faest-sign/faest-arch-opt.git "$DEPS/faest-arch-opt"
  git -C "$DEPS/faest-arch-opt" checkout 1d83309
fi

if [ ! -d "$DEPS/xkcp" ]; then
  git clone --depth 1 https://github.com/XKCP/XKCP.git "$DEPS/xkcp"
  git -C "$DEPS/xkcp" fetch --depth 1 origin eb5244d6b95fb1c434b211bac293093e18aa8fd1
  git -C "$DEPS/xkcp" checkout eb5244d6b95fb1c434b211bac293093e18aa8fd1
  git -C "$DEPS/xkcp" apply "$DEPS/faest-arch-opt/subprojects/packagefiles/0001-Fix-unaligned-load-in-KeccakP1600times4_AVX2_AddByte.patch"
  cp "$DEPS/faest-arch-opt/subprojects/packagefiles/xkcp/config.h" "$DEPS/xkcp/config.h"
fi

if [ ! -d "$DEPS/sphincsplus" ]; then
  git clone --depth 1 https://github.com/sphincs/sphincsplus.git "$DEPS/sphincsplus"
  git -C "$DEPS/sphincsplus" checkout 7ec789a 2>/dev/null || true
fi

if [ ! -d "$DEPS/pqclean-falcon512" ]; then
  git clone --depth 1 --filter=blob:none --sparse https://github.com/PQClean/PQClean.git "$DEPS/pqclean-falcon512"
  git -C "$DEPS/pqclean-falcon512" sparse-checkout set common crypto_sign/falcon-padded-512
  git -C "$DEPS/pqclean-falcon512" fetch --depth 1 origin 0586a824fc0d49df0b6b6e9179d8d15d06d0974f 2>/dev/null || true
  git -C "$DEPS/pqclean-falcon512" checkout 0586a824fc0d49df0b6b6e9179d8d15d06d0974f 2>/dev/null || true
fi

if [ ! -d "$DEPS/libfaest" ]; then
  git clone https://github.com/jedisct1/libfaest.git "$DEPS/libfaest"
  git -C "$DEPS/libfaest" checkout 15018b708fcc28f9698b6b8c86ed7306798b7d51
fi

echo "Dependencies ready in $DEPS"
