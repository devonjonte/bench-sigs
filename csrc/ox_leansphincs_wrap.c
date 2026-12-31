#include <stddef.h>
#include <stdint.h>
#include <string.h>

#define OX_RT_HOST 1
#define export_name(name)
#define LS(name) ox_leansphincs_##name
#ifndef LANES
#if defined(__AVX512F__)
#define LANES 8
#elif defined(__AVX2__)
#define LANES 4
#else
#define LANES 2
#endif
#endif

#include "leansphincs.c"

size_t bench_ox_leansphincs_lanes(void) { return (size_t)LANES; }
size_t bench_ox_leansphincs_pk_bytes(void) { return (size_t)(2 * N); }
size_t bench_ox_leansphincs_sk_bytes(void) { return (size_t)ox_leansphincs_signing_key_size(10); }
size_t bench_ox_leansphincs_sig_bytes(void) { return (size_t)SIG_SIZE; }

int bench_ox_leansphincs_keygen(uint8_t *pk, uint8_t *sk, const uint8_t *seed32) {
    if (ox_leansphincs_keygen(seed32, 10, sk) != 1) return -1;
    memcpy(pk, sk + SK_P, N);
    memcpy(pk + N, sk + SK_ROOT, N);
    return 0;
}

int bench_ox_leansphincs_sign(uint8_t *sig, const uint8_t *msg40, const uint8_t *sk, size_t sk_len) {
    return ox_leansphincs_sign(sk, (uint32_t)sk_len, msg40, sig) == 1 ? 0 : -1;
}

int bench_ox_leansphincs_verify(const uint8_t *sig, const uint8_t *msg40, const uint8_t *pk) {
    return ox_leansphincs_verify(pk, msg40, sig) == 1 ? 0 : -1;
}
