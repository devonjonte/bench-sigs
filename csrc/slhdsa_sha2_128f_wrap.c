#include <stddef.h>
#include <stdint.h>
#include "api.h"

size_t bench_slhdsa128f_pk_bytes(void) { return CRYPTO_PUBLICKEYBYTES; }
size_t bench_slhdsa128f_sk_bytes(void) { return CRYPTO_SECRETKEYBYTES; }
size_t bench_slhdsa128f_sig_bytes(void) { return CRYPTO_BYTES; }
size_t bench_slhdsa128f_seed_bytes(void) { return CRYPTO_SEEDBYTES; }

int bench_slhdsa128f_keygen(uint8_t *pk, uint8_t *sk, const uint8_t *seed48) {
    return crypto_sign_seed_keypair(pk, sk, seed48);
}

int bench_slhdsa128f_sign(uint8_t *sig, const uint8_t *msg, size_t msg_len, const uint8_t *sk) {
    size_t siglen = 0;
    int rc = crypto_sign_signature(sig, &siglen, msg, msg_len, sk);
    return (rc == 0 && siglen == CRYPTO_BYTES) ? 0 : -1;
}

int bench_slhdsa128f_verify(const uint8_t *sig, const uint8_t *msg, size_t msg_len, const uint8_t *pk) {
    return crypto_sign_verify(sig, CRYPTO_BYTES, msg, msg_len, pk);
}
