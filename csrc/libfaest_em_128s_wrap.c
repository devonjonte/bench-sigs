#include "faest.h"
#include <stddef.h>
#include <stdint.h>

const char *bench_libfaest_init_and_name(void) {
    (void) faest_init();
    return faest_implementation_name();
}

size_t bench_libfaest_pk_bytes(void) { return faestem128s_publickeybytes(); }
size_t bench_libfaest_sk_bytes(void) { return faestem128s_secretkeybytes(); }
size_t bench_libfaest_sig_bytes(void) { return faestem128s_sigbytes(); }

int bench_libfaest_keygen(uint8_t *pk, uint8_t *sk, const uint8_t *seed32) {
    return faestem128s_keypair(pk, sk, seed32);
}

int bench_libfaest_sign(uint8_t *sig, const uint8_t *msg, size_t msg_len,
                        const uint8_t *sk, const uint8_t *noise16) {
    return faestem128s_sign(sig, msg, msg_len, sk, noise16);
}

int bench_libfaest_verify(const uint8_t *sig, const uint8_t *msg, size_t msg_len,
                          const uint8_t *pk) {
    return faestem128s_verify(sig, msg, msg_len, pk);
}
