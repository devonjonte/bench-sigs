#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include "api.h"
#include "randombytes.h"

#if defined(__x86_64__) || defined(_M_X64)
#define FNDSA_PK_BYTES PQCLEAN_FALCONPADDED512_AVX2_CRYPTO_PUBLICKEYBYTES
#define FNDSA_SK_BYTES PQCLEAN_FALCONPADDED512_AVX2_CRYPTO_SECRETKEYBYTES
#define FNDSA_SIG_BYTES PQCLEAN_FALCONPADDED512_AVX2_CRYPTO_BYTES
#define FNDSA_KEYPAIR PQCLEAN_FALCONPADDED512_AVX2_crypto_sign_keypair
#define FNDSA_SIGN PQCLEAN_FALCONPADDED512_AVX2_crypto_sign_signature
#define FNDSA_VERIFY PQCLEAN_FALCONPADDED512_AVX2_crypto_sign_verify
#elif defined(__aarch64__) || defined(_M_ARM64)
#define FNDSA_PK_BYTES PQCLEAN_FALCONPADDED512_AARCH64_CRYPTO_PUBLICKEYBYTES
#define FNDSA_SK_BYTES PQCLEAN_FALCONPADDED512_AARCH64_CRYPTO_SECRETKEYBYTES
#define FNDSA_SIG_BYTES PQCLEAN_FALCONPADDED512_AARCH64_CRYPTO_BYTES
#define FNDSA_KEYPAIR PQCLEAN_FALCONPADDED512_AARCH64_crypto_sign_keypair
#define FNDSA_SIGN PQCLEAN_FALCONPADDED512_AARCH64_crypto_sign_signature
#define FNDSA_VERIFY PQCLEAN_FALCONPADDED512_AARCH64_crypto_sign_verify
#else
#define FNDSA_PK_BYTES PQCLEAN_FALCONPADDED512_CLEAN_CRYPTO_PUBLICKEYBYTES
#define FNDSA_SK_BYTES PQCLEAN_FALCONPADDED512_CLEAN_CRYPTO_SECRETKEYBYTES
#define FNDSA_SIG_BYTES PQCLEAN_FALCONPADDED512_CLEAN_CRYPTO_BYTES
#define FNDSA_KEYPAIR PQCLEAN_FALCONPADDED512_CLEAN_crypto_sign_keypair
#define FNDSA_SIGN PQCLEAN_FALCONPADDED512_CLEAN_crypto_sign_signature
#define FNDSA_VERIFY PQCLEAN_FALCONPADDED512_CLEAN_crypto_sign_verify
#endif

static uint64_t fndsa_rng_state = 0x9e3779b97f4a7c15ULL;

void bench_fndsa512_seed(uint64_t seed) {
    fndsa_rng_state = seed ^ 0x9e3779b97f4a7c15ULL;
}

int PQCLEAN_randombytes(uint8_t *output, size_t n) {
    size_t i = 0;
    while (i < n) {
        uint64_t z = (fndsa_rng_state += 0x9e3779b97f4a7c15ULL);
        z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
        z = (z ^ (z >> 27)) * 0x94d049bb133111ebULL;
        z = z ^ (z >> 31);
        size_t chunk = (n - i < 8) ? (n - i) : 8;
        memcpy(output + i, &z, chunk);
        i += chunk;
    }
    return 0;
}

size_t bench_fndsa512_pk_bytes(void) { return FNDSA_PK_BYTES; }
size_t bench_fndsa512_sk_bytes(void) { return FNDSA_SK_BYTES; }
size_t bench_fndsa512_sig_bytes(void) { return FNDSA_SIG_BYTES; }

int bench_fndsa512_keygen(uint8_t *pk, uint8_t *sk) {
    return FNDSA_KEYPAIR(pk, sk);
}

int bench_fndsa512_sign(uint8_t *sig, const uint8_t *msg, size_t msg_len, const uint8_t *sk) {
    size_t siglen = 0;
    int rc = FNDSA_SIGN(sig, &siglen, msg, msg_len, sk);
    return (rc == 0 && siglen == FNDSA_SIG_BYTES) ? 0 : -1;
}

int bench_fndsa512_verify(const uint8_t *sig, const uint8_t *msg, size_t msg_len, const uint8_t *pk) {
    return FNDSA_VERIFY(sig, FNDSA_SIG_BYTES, msg, msg_len, pk);
}
