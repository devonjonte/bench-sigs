#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <mldsa_native.h>

/* Provide a deterministic fallback randombytes symbol in case monolithic_build_native
 * references it, though our benchmark calls mldsa_keypair_internal / mldsa_signature_internal
 * directly with pre-drawn 32-byte randomness. */
void randombytes(uint8_t *out, size_t outlen) {
    memset(out, 0x5A, outlen);
}

size_t bench_mldsa44_pk_bytes(void) { return MLDSA44_PUBLICKEYBYTES; }
size_t bench_mldsa44_sk_bytes(void) { return MLDSA44_SECRETKEYBYTES; }
size_t bench_mldsa44_sig_bytes(void) { return MLDSA44_BYTES; }

int bench_mldsa44_keygen(uint8_t *pk, uint8_t *sk, const uint8_t *seed32) {
    return mldsa_keypair_internal(pk, sk, seed32);
}

int bench_mldsa44_sign(uint8_t *sig, const uint8_t *msg, size_t msg_len,
                       const uint8_t *ctx, size_t ctx_len,
                       const uint8_t *rnd32, const uint8_t *sk) {
    uint8_t pre[MLD_DOMAIN_SEPARATION_MAX_BYTES];
    size_t pre_len = mldsa_prepare_domain_separation_prefix(
        pre, NULL, 0, ctx, ctx_len, MLD_PREHASH_NONE);
    if (pre_len == 0) {
        return -1;
    }
    return mldsa_signature_internal(sig, msg, msg_len, pre, pre_len, rnd32, sk, 0);
}

int bench_mldsa44_verify(const uint8_t *sig, const uint8_t *msg, size_t msg_len,
                         const uint8_t *ctx, size_t ctx_len, const uint8_t *pk) {
    return mldsa_verify(sig, msg, msg_len, ctx, ctx_len, pk);
}
