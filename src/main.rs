//! Head-to-head single-core benchmark: BLINCS-128 (0x60) vs Bonsai (Regular & Custody) vs leanSPHINCS vs pre-quantum Ed25519, ECDSA and RSA-2048 vs SLH-DSA-SHA2-128s/128f vs ML-DSA-44 vs FN-DSA-512 vs FAEST-EM-128s.
//! Uses bench-hashes' `clocks` crate (wall time + core cycles + instructions + cache misses + load/power).

mod bt_overnight;
mod opt0x63;

use blincs::{IMPRINT_LEN, Imprint, Randomness, SEED_LEN, SIGNET_ID_LEN, Signet};
use blincs_verify::SignetId as VerifySignetId;
use leansphincs_layered::{PUB_KEY_SIZE as LEAN_PK_BYTES, SIG_SIZE as LEAN_SIG_BYTES, Signer as LeanSigner, verify as lean_verify};
use ring::signature::KeyPair as _;
use std::env;
use std::fs;
use std::hint::black_box;
use std::process;
use verified_garbage::mldsa44::{SigningKey44 as VgSk44, VerifyingKey44 as VgVk44};
use zpq_blake2_160::{KeyMode as BonsaiMode, PUBLIC_KEY_BYTES as BONSAI_PK_BYTES, SIGNATURE_BYTES as BONSAI_SIG_BYTES, SigningKey as BonsaiSk, verify as bonsai_verify};

const BENCH_CTX_BYTES: &[u8] = b"sig-bench v1";
const POOL_SIZE: usize = 16;

unsafe extern "C" {
    fn bench_mldsa44_pk_bytes() -> usize;
    fn bench_mldsa44_sk_bytes() -> usize;
    fn bench_mldsa44_sig_bytes() -> usize;
    fn bench_mldsa44_keygen(pk: *mut u8, sk: *mut u8, seed32: *const u8) -> i32;
    fn bench_mldsa44_sign(
        sig: *mut u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        rnd32: *const u8,
        sk: *const u8,
    ) -> i32;
    fn bench_mldsa44_verify(
        sig: *const u8,
        msg: *const u8,
        msg_len: usize,
        ctx: *const u8,
        ctx_len: usize,
        pk: *const u8,
    ) -> i32;

    fn bench_faest_pk_bytes() -> usize;
    fn bench_faest_sk_bytes() -> usize;
    fn bench_faest_sig_bytes() -> usize;
    fn bench_faest_keygen(pk: *mut u8, sk: *mut u8, seed32: *const u8) -> i32;
    fn bench_faest_sign(
        sig: *mut u8,
        msg: *const u8,
        msg_len: usize,
        sk: *const u8,
        rho: *const u8,
        rho_len: usize,
    ) -> i32;
    fn bench_faest_verify(sig: *const u8, msg: *const u8, msg_len: usize, pk: *const u8) -> i32;

    fn bench_slhdsa_pk_bytes() -> usize;
    fn bench_slhdsa_sk_bytes() -> usize;
    fn bench_slhdsa_sig_bytes() -> usize;
    fn bench_slhdsa_seed_bytes() -> usize;
    fn bench_slhdsa_keygen(pk: *mut u8, sk: *mut u8, seed48: *const u8) -> i32;
    fn bench_slhdsa_sign(sig: *mut u8, msg: *const u8, msg_len: usize, sk: *const u8) -> i32;
    fn bench_slhdsa_verify(sig: *const u8, msg: *const u8, msg_len: usize, pk: *const u8) -> i32;

    fn bench_slhdsa128f_pk_bytes() -> usize;
    fn bench_slhdsa128f_sk_bytes() -> usize;
    fn bench_slhdsa128f_sig_bytes() -> usize;
    fn bench_slhdsa128f_seed_bytes() -> usize;
    fn bench_slhdsa128f_keygen(pk: *mut u8, sk: *mut u8, seed48: *const u8) -> i32;
    fn bench_slhdsa128f_sign(sig: *mut u8, msg: *const u8, msg_len: usize, sk: *const u8) -> i32;
    fn bench_slhdsa128f_verify(sig: *const u8, msg: *const u8, msg_len: usize, pk: *const u8) -> i32;

    fn bench_fndsa512_seed(seed: u64);
    fn bench_fndsa512_pk_bytes() -> usize;
    fn bench_fndsa512_sk_bytes() -> usize;
    fn bench_fndsa512_sig_bytes() -> usize;
    fn bench_fndsa512_keygen(pk: *mut u8, sk: *mut u8) -> i32;
    fn bench_fndsa512_sign(sig: *mut u8, msg: *const u8, msg_len: usize, sk: *const u8) -> i32;
    fn bench_fndsa512_verify(sig: *const u8, msg: *const u8, msg_len: usize, pk: *const u8) -> i32;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Contender {
    Blincs0x60,
    Blincs0x62,
    Blincs0x63,
    V63Order,
    V63Pp19,
    V63PpFf,
    V63ChFf,
    O63T16F512,
    O63T32F1k,
    O63T64F2k,
    O63T128F16k,
    O63T256F16k,
    Bt0x60Batch32,
    BtFors4xKg,
    BtPors8xKg,
    BtPors4xKgEq,
    BtPors2xSign,
    BtD4_4x2x,
    BtPors16xKg,
    BtD4_32xKg,
    BtForsD4_33xKg,
    BtForsD4_2xSign,
    BtForsD4_8xKg,
    BtF2,
    BtF2Prf32,
    BtF2T4Oc,
    BtF2T16Oc,
    BtF2T16Bulk,
    BonsaiRegular,
    BonsaiCustody,
    LeanSphincs,
    Ed25519,
    EcdsaP256,
    EcdsaSecp256k1,
    Rsa2048,
    Ed25519Vg,
    EcdsaP256Vg,
    EcdsaSecp256k1Vg,
    Rsa2048Vg,
    Mldsa44,
    Mldsa44Vg,
    FnDsa512,
    FaestEm128s,
    SlhDsaSha2_128s,
    SlhDsaSha2_128f,
}

impl Contender {
    fn from_str(s: &str) -> Self {
        match s {
            "blincs_0x60" => Self::Blincs0x60,
            "blincs_0x62" => Self::Blincs0x62,
            "blincs_0x63" => Self::Blincs0x63,
            "v63_order" => Self::V63Order,
            "v63_pp19" => Self::V63Pp19,
            "v63_pp_ff" => Self::V63PpFf,
            "v63_ch_ff" => Self::V63ChFf,
            "o63_t16_f512" => Self::O63T16F512,
            "o63_t32_f1k" => Self::O63T32F1k,
            "o63_t64_f2k" => Self::O63T64F2k,
            "o63_t128_f16k" => Self::O63T128F16k,
            "o63_t256_f16k" => Self::O63T256F16k,
            "bt_0x60_batch32" => Self::Bt0x60Batch32,
            "bt_fors_4xkg" => Self::BtFors4xKg,
            "bt_pors_8xkg" => Self::BtPors8xKg,
            "bt_pors_4xkg_eq" => Self::BtPors4xKgEq,
            "bt_pors_2xsign" => Self::BtPors2xSign,
            "bt_d4_4xkg_2xsign" => Self::BtD4_4x2x,
            "bt_pors_16xkg" => Self::BtPors16xKg,
            "bt_d4_32xkg" => Self::BtD4_32xKg,
            "bt_fors_d4_33xkg" => Self::BtForsD4_33xKg,
            "bt_fors_d4_2xsign" => Self::BtForsD4_2xSign,
            "bt_fors_d4_8xkg" => Self::BtForsD4_8xKg,
            "bt_f2" => Self::BtF2,
            "bt_f2_prf32" => Self::BtF2Prf32,
            "bt_f2_t4oc" => Self::BtF2T4Oc,
            "bt_f2_t16oc" => Self::BtF2T16Oc,
            "bt_f2_t16b" => Self::BtF2T16Bulk,
            "bonsai_regular" => Self::BonsaiRegular,
            "bonsai_custody" => Self::BonsaiCustody,
            "leansphincs" => Self::LeanSphincs,
            "ed25519" => Self::Ed25519,
            "ecdsa_p256" => Self::EcdsaP256,
            "ecdsa_secp256k1" => Self::EcdsaSecp256k1,
            "rsa2048" => Self::Rsa2048,
            "ed25519_vg" => Self::Ed25519Vg,
            "ecdsa_p256_vg" => Self::EcdsaP256Vg,
            "ecdsa_secp256k1_vg" => Self::EcdsaSecp256k1Vg,
            "rsa2048_vg" => Self::Rsa2048Vg,
            "mldsa44" => Self::Mldsa44,
            "mldsa44_vg" => Self::Mldsa44Vg,
            "fndsa512" => Self::FnDsa512,
            "faest_em_128s" => Self::FaestEm128s,
            "slh_dsa_sha2_128s" => Self::SlhDsaSha2_128s,
            "slh_dsa_sha2_128f" => Self::SlhDsaSha2_128f,
            other => panic!("unknown contender: {other}"),
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Blincs0x60 => "blincs_0x60",
            Self::Blincs0x62 => "blincs_0x62",
            Self::Blincs0x63 => "blincs_0x63",
            Self::V63Order => "v63_order",
            Self::V63Pp19 => "v63_pp19",
            Self::V63PpFf => "v63_pp_ff",
            Self::V63ChFf => "v63_ch_ff",
            Self::O63T16F512 => "o63_t16_f512",
            Self::O63T32F1k => "o63_t32_f1k",
            Self::O63T64F2k => "o63_t64_f2k",
            Self::O63T128F16k => "o63_t128_f16k",
            Self::O63T256F16k => "o63_t256_f16k",
            Self::Bt0x60Batch32 => "bt_0x60_batch32",
            Self::BtFors4xKg => "bt_fors_4xkg",
            Self::BtPors8xKg => "bt_pors_8xkg",
            Self::BtPors4xKgEq => "bt_pors_4xkg_eq",
            Self::BtPors2xSign => "bt_pors_2xsign",
            Self::BtD4_4x2x => "bt_d4_4xkg_2xsign",
            Self::BtPors16xKg => "bt_pors_16xkg",
            Self::BtD4_32xKg => "bt_d4_32xkg",
            Self::BtForsD4_33xKg => "bt_fors_d4_33xkg",
            Self::BtForsD4_2xSign => "bt_fors_d4_2xsign",
            Self::BtForsD4_8xKg => "bt_fors_d4_8xkg",
            Self::BtF2 => "bt_f2",
            Self::BtF2Prf32 => "bt_f2_prf32",
            Self::BtF2T4Oc => "bt_f2_t4oc",
            Self::BtF2T16Oc => "bt_f2_t16oc",
            Self::BtF2T16Bulk => "bt_f2_t16b",
            Self::BonsaiRegular => "bonsai_regular",
            Self::BonsaiCustody => "bonsai_custody",
            Self::LeanSphincs => "leansphincs",
            Self::Ed25519 => "ed25519",
            Self::EcdsaP256 => "ecdsa_p256",
            Self::EcdsaSecp256k1 => "ecdsa_secp256k1",
            Self::Rsa2048 => "rsa2048",
            Self::Ed25519Vg => "ed25519_vg",
            Self::EcdsaP256Vg => "ecdsa_p256_vg",
            Self::EcdsaSecp256k1Vg => "ecdsa_secp256k1_vg",
            Self::Rsa2048Vg => "rsa2048_vg",
            Self::Mldsa44 => "mldsa44",
            Self::Mldsa44Vg => "mldsa44_vg",
            Self::FnDsa512 => "fndsa512",
            Self::FaestEm128s => "faest_em_128s",
            Self::SlhDsaSha2_128s => "slh_dsa_sha2_128s",
            Self::SlhDsaSha2_128f => "slh_dsa_sha2_128f",
        }
    }

    /// (repo_url, version_or_branch, commit_40hex, b3_git_archive_tar)
    fn provenance(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Self::Blincs0x60 | Self::Blincs0x62 | Self::Blincs0x63 | Self::V63Order | Self::V63Pp19 | Self::V63PpFf | Self::V63ChFf | Self::O63T16F512 | Self::O63T32F1k | Self::O63T64F2k | Self::O63T128F16k | Self::O63T256F16k | Self::Bt0x60Batch32 | Self::BtFors4xKg | Self::BtPors8xKg | Self::BtPors4xKgEq | Self::BtPors2xSign | Self::BtD4_4x2x | Self::BtPors16xKg | Self::BtD4_32xKg | Self::BtForsD4_33xKg | Self::BtForsD4_2xSign | Self::BtForsD4_8xKg | Self::BtF2 | Self::BtF2Prf32 | Self::BtF2T4Oc | Self::BtF2T16Oc | Self::BtF2T16Bulk => (
                "https://github.com/servil-software-factory/blincs",
                "0.1.0 (BLINCS-128 0x60 / overnight breakthrough prototypes)",
                "bfad6aa336f9af320afc4be61db58f49643cc000",
                "edb92df07c6318079575f49e6a22515bf4a677049a312f62cf3117147a5c16fa",
            ),
            Self::BonsaiRegular | Self::BonsaiCustody => (
                "https://github.com/valargroup/bonsai",
                "zpq-blake2-160 0.4.0 (unreleased main, BLAKE2s/2b + WOTS+C, PR #40)",
                "55798ebb147b4293c4d7708e15b458645a407941",
                "bcd833a420127b3be6b21a0c178b431898b4bef707934918aea84c5960a333ea",
            ),
            Self::LeanSphincs => (
                "https://github.com/partylikeits1983/leanSPHINCS",
                "leansphincs-layered 0.1.0 (EthLib PR #152 parameters, default-features=false)",
                "8c06e0dd19b6025b3a98ad159099a4dd7d089905",
                "4c65a79ae9126046e2475fa6e60090420293e392783207684f39b5576311df0b",
            ),
            Self::Rsa2048 => (
                "https://github.com/openssl/openssl",
                OPENSSL_PROVENANCE.0,
                OPENSSL_PROVENANCE.1,
                OPENSSL_PROVENANCE.2,
            ),
            Self::Ed25519 | Self::EcdsaP256 => (
                "https://github.com/briansmith/ring",
                "ring 0.17.14 from crates.io (.crate SHA-256 a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7)",
                "2723abbca9e83347d82b056d5b239c6604f786df",
                "32243fdb313430f742b18c45e0c69ff0601865bc6389d5d2340fb132599f4d5f",
            ),
            Self::EcdsaSecp256k1 => (
                "https://github.com/rust-bitcoin/rust-secp256k1",
                "secp256k1 0.33.1 from crates.io (.crate SHA-256 d7f404a8dab7a7a5a631e741d8699aa9c8e1d689fc26ccf897c7187565490b69; libsecp256k1 6e2c8bc4ecdc via secp256k1-sys 0.14.1)",
                "8820a6e310be639d27ded9e3cc9bf3895fde545a",
                "f41c99abc14a746965d8909596ec7152fb53439819a5f656d913d441e6ab4f59",
            ),
            Self::Mldsa44 => (
                "https://github.com/pq-code-package/mldsa-native",
                "v2.1.0",
                "c9999d77599a9f0f0281ad745ad59a83f177b22c",
                "1ecc48438eab906b00f808196fb90400ff9a4435d251b5a417f14f9f4bd09985",
            ),
            Self::Mldsa44Vg | Self::Ed25519Vg | Self::EcdsaP256Vg | Self::EcdsaSecp256k1Vg | Self::Rsa2048Vg => (
                "https://github.com/pyca/verified-garbage",
                "verified-garbage 0.1.0 (main)",
                "ca960e35dc7d360654daab8d593d1396a9f6dfcb",
                "cd52d03c1224202715f474134a83d8654595293bca78dbaf3f2356bee06b9412",
            ),
            Self::FnDsa512 => (
                "https://github.com/PQClean/PQClean",
                "master (0586a82)",
                "0586a824fc0d49df0b6b6e9179d8d15d06d0974f",
                "963e93b5b270a26d310a51315b9004498a1c820ed756b00392672f437a6d45ba",
            ),
            Self::FaestEm128s => (
                "https://github.com/faest-sign/faest-arch-opt",
                "v3.0.0 (1d83309)",
                "1d8330979cb467c54edac43ffe695da249fa3417",
                "ef2e8417736ffa62c2d6652e82a495d8ffe69c46a206572c59169939e53311e5",
            ),
            Self::SlhDsaSha2_128s | Self::SlhDsaSha2_128f => (
                "https://github.com/sphincs/sphincsplus",
                "master (7ec789a)",
                "7ec789ace6874d875f4bb84cb61b81155398167e",
                "752d4a6809ac304e53a3a34dc8629c1fe08d178e453c445487d23aafa77c03ec",
            ),
        }
    }

    fn sizes(self) -> (usize, usize, usize) {
        match self {
            Self::Blincs0x60 | Self::Bt0x60Batch32 => (SIGNET_ID_LEN, SEED_LEN, IMPRINT_LEN),
            Self::Blincs0x62 => (blincs_0x62::SIGNET_ID_LEN, blincs_0x62::SEED_LEN, blincs_0x62::IMPRINT_LEN),
            Self::Blincs0x63 | Self::V63Order | Self::V63Pp19 | Self::V63PpFf | Self::V63ChFf | Self::O63T16F512 | Self::O63T32F1k | Self::O63T64F2k | Self::O63T128F16k | Self::O63T256F16k => (blincs_0x63::SIGNET_ID_LEN, blincs_0x63::SEED_LEN, blincs_0x63::IMPRINT_LEN),
            Self::BtFors4xKg => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::fors4x::SIG_LEN),
            Self::BtPors8xKg => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::pors::PORS_8XKG.sig_len()),
            Self::BtPors4xKgEq => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::pors::PORS_4XKG_EQ.sig_len()),
            Self::BtPors2xSign => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::pors::PORS_2XSIGN.sig_len()),
            Self::BtD4_4x2x => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::pors::PORS_D4_4X2X.sig_len()),
            Self::BtPors16xKg => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::pors::PORS_16XKG.sig_len()),
            Self::BtD4_32xKg => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::pors::PORS_D4_32XKG.sig_len()),
            Self::BtForsD4_33xKg | Self::BtForsD4_2xSign | Self::BtForsD4_8xKg => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::fors_d4::SIG_LEN),
            Self::BtF2 | Self::BtF2Prf32 | Self::BtF2T4Oc | Self::BtF2T16Oc | Self::BtF2T16Bulk => (SIGNET_ID_LEN, SEED_LEN, bt_overnight::f2::SIG_LEN),
            Self::BonsaiRegular | Self::BonsaiCustody => (BONSAI_PK_BYTES, 60, BONSAI_SIG_BYTES),
            Self::LeanSphincs => (LEAN_PK_BYTES, leansphincs_layered::SEED_LEN, LEAN_SIG_BYTES),
            Self::Ed25519 | Self::Ed25519Vg => (32, 32, 64),
            // P-256: uncompressed point, as ring and TLS carry it; fixed-width r ‖ s.
            Self::EcdsaP256 | Self::EcdsaP256Vg => (65, 32, 64),
            // secp256k1: compressed point and compact r ‖ s, as Bitcoin carries them.
            Self::EcdsaSecp256k1 | Self::EcdsaSecp256k1Vg => (33, 32, 64),
            // RSA-2048: the DER RSAPublicKey (modulus and exponent); the PKCS#8 private key is
            // about this long (its length moves a few bytes from key to key).
            Self::Rsa2048 | Self::Rsa2048Vg => (270, 1218, 256),
            Self::Mldsa44 | Self::Mldsa44Vg => unsafe {
                (
                    bench_mldsa44_pk_bytes(),
                    bench_mldsa44_sk_bytes(),
                    bench_mldsa44_sig_bytes(),
                )
            },
            Self::FnDsa512 => unsafe {
                (
                    bench_fndsa512_pk_bytes(),
                    bench_fndsa512_sk_bytes(),
                    bench_fndsa512_sig_bytes(),
                )
            },
            Self::FaestEm128s => unsafe {
                (
                    bench_faest_pk_bytes(),
                    bench_faest_sk_bytes(),
                    bench_faest_sig_bytes(),
                )
            },
            Self::SlhDsaSha2_128s => unsafe {
                (
                    bench_slhdsa_pk_bytes(),
                    bench_slhdsa_sk_bytes(),
                    bench_slhdsa_sig_bytes(),
                )
            },
            Self::SlhDsaSha2_128f => unsafe {
                (
                    bench_slhdsa128f_pk_bytes(),
                    bench_slhdsa128f_sk_bytes(),
                    bench_slhdsa128f_sig_bytes(),
                )
            },
        }
    }
}

fn make_bonsai_seeds(i: usize) -> ([u8; 20], [u8; 20], [u8; 20]) {
    let s0 = make_seed(i);
    let s1 = make_seed(i + 200);
    let s2 = make_seed(i + 400);
    let mut a = [0u8; 20];
    let mut b = [0u8; 20];
    let mut c = [0u8; 20];
    a.copy_from_slice(&s0[..20]);
    b.copy_from_slice(&s1[..20]);
    c.copy_from_slice(&s2[..20]);
    (a, b, c)
}

fn make_seed(i: usize) -> [u8; 32] {
    let mut s = [0u8; 32];
    for (k, b) in s.iter_mut().enumerate() {
        *b = ((i as u32).wrapping_mul(37).wrapping_add((k as u32).wrapping_mul(17)).wrapping_add(11)) as u8;
    }
    s
}

/// leanSPHINCS signs a 32-byte message. A caller with a longer one signs its Keccak-256 hash, as an
/// Ethereum account signs a transaction hash; the hash is part of every timed sign and verify.
fn lean_message(msg: &[u8]) -> [u8; 32] {
    use tiny_keccak::Hasher;
    let mut h = tiny_keccak::Keccak::v256();
    h.update(msg);
    let mut out = [0u8; 32];
    h.finalize(&mut out);
    out
}

/// A fresh RSA-2048 key with e = 65537 from OpenSSL.
fn rsa_keygen() -> openssl::pkey::PKey<openssl::pkey::Private> {
    openssl::pkey::PKey::from_rsa(openssl::rsa::Rsa::generate(2048).unwrap()).unwrap()
}

/// libsecp256k1 signs a 32-byte digest; the harness takes SHA-256 of the message (ring's, with the
/// CPU's SHA instructions where it has them) inside every timed sign and verify.
fn sha256(msg: &[u8]) -> [u8; 32] {
    ring::digest::digest(&ring::digest::SHA256, msg).as_ref().try_into().unwrap()
}

/// One pre-quantum scheme behind three closures over a pool of keys.
struct Pooled<'a> {
    kpool: usize,
    keygen: Option<&'a dyn Fn(usize)>,
    sign: &'a dyn Fn(usize, &[u8]) -> Vec<u8>,
    verify: &'a dyn Fn(usize, &[u8], &[u8]) -> bool,
}

fn run_pooled(key: &str, s: &Pooled, batches: usize, batch_ns: u64, idle_batches: usize, sizes: &[(&str, usize)], sk_bytes: usize) {
    {
        let sig = (s.sign)(0, b"warmup");
        assert!((s.verify)(0, b"warmup", &sig));
    }
    if let Some(keygen) = s.keygen {
        let mut ki = 0usize;
        let b = clocks::measure(batches, batch_ns, || {
            keygen(ki % POOL_SIZE);
            ki += 1;
        });
        emit_batches(key, "keygen", "seed", sk_bytes, &b);
    }
    for &(label, len) in sizes {
        let msg = make_msg(len);
        let sigs: Vec<Vec<u8>> = (0..s.kpool).map(|i| (s.sign)(i, &msg)).collect();
        for (i, sig) in sigs.iter().enumerate() {
            assert!((s.verify)(i, &msg, sig));
        }
        let mut si = 0usize;
        let sb = clocks::measure(batches, batch_ns, || {
            black_box((s.sign)(si % s.kpool, black_box(&msg)));
            si += 1;
        });
        emit_batches(key, "sign", label, len, &sb);

        let mut vi = 0usize;
        let vb = clocks::measure(batches, batch_ns, || {
            let idx = vi % s.kpool;
            vi += 1;
            assert!(black_box((s.verify)(idx, black_box(&msg), black_box(&sigs[idx]))));
        });
        emit_batches(key, "verify", label, len, &vb);

        if len == 64 && idle_batches > 0 {
            let mut isi = 0usize;
            let mut idx_slot = 0usize;
            let isb: Vec<clocks::PreparedBatch> = (0..idle_batches.min(4))
                .map(|_| {
                    clocks::measure_after_gaps_prepared(
                        1,
                        clocks::Gap::Idle,
                        5_000_000,
                        &mut idx_slot,
                        |slot| {
                            *slot = isi % s.kpool;
                            isi += 1;
                        },
                        |idx| {
                            black_box((s.sign)(*idx, black_box(&msg)));
                        },
                    )
                })
                .collect();
            emit_prepared(key, "sign_idle", label, len, &isb);

            let mut ivi = 0usize;
            let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                .map(|_| {
                    clocks::measure_after_gaps_prepared(
                        1,
                        clocks::Gap::Idle,
                        5_000_000,
                        &mut idx_slot,
                        |slot| {
                            *slot = ivi % s.kpool;
                            ivi += 1;
                        },
                        |idx| {
                            assert!(black_box((s.verify)(*idx, black_box(&msg), black_box(&sigs[*idx]))));
                        },
                    )
                })
                .collect();
            emit_prepared(key, "verify_idle", label, len, &ivb);
        }
    }
}

/// Builds the pool for one pre-quantum contender and hands its three closures to `f`.
fn with_pooled(c: Contender, f: &mut dyn FnMut(&Pooled)) {
    use ring::signature as rs;
    let seeds: Vec<[u8; 32]> = (0..POOL_SIZE).map(make_seed).collect();
    let rng = ring::rand::SystemRandom::new();
    let kpool = 4usize;
    match c {
        Contender::Ed25519 => {
            let kps: Vec<rs::Ed25519KeyPair> = seeds[..kpool].iter().map(|s| rs::Ed25519KeyPair::from_seed_unchecked(s).unwrap()).collect();
            let pks: Vec<Vec<u8>> = kps.iter().map(|k| k.public_key().as_ref().to_vec()).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|i| {
                    black_box(rs::Ed25519KeyPair::from_seed_unchecked(black_box(&seeds[i])).unwrap());
                }),
                sign: &|i, m| kps[i].sign(m).as_ref().to_vec(),
                verify: &|i, m, sig| rs::UnparsedPublicKey::new(&rs::ED25519, &pks[i]).verify(m, sig).is_ok(),
            });
        }
        Contender::EcdsaP256 => {
            let alg = &rs::ECDSA_P256_SHA256_FIXED_SIGNING;
            let kps: Vec<rs::EcdsaKeyPair> = (0..kpool)
                .map(|_| rs::EcdsaKeyPair::from_pkcs8(alg, rs::EcdsaKeyPair::generate_pkcs8(alg, &rng).unwrap().as_ref(), &rng).unwrap())
                .collect();
            let pks: Vec<Vec<u8>> = kps.iter().map(|k| k.public_key().as_ref().to_vec()).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|_| {
                    black_box(rs::EcdsaKeyPair::generate_pkcs8(alg, &rng).unwrap());
                }),
                sign: &|i, m| kps[i].sign(&rng, m).unwrap().as_ref().to_vec(),
                verify: &|i, m, sig| rs::UnparsedPublicKey::new(&rs::ECDSA_P256_SHA256_FIXED, &pks[i]).verify(m, sig).is_ok(),
            });
        }
        Contender::EcdsaSecp256k1 => {
            let sks: Vec<secp256k1::SecretKey> = seeds[..kpool].iter().map(|s| secp256k1::SecretKey::from_secret_bytes(*s).unwrap()).collect();
            let pks: Vec<[u8; 33]> = sks.iter().map(|sk| secp256k1::PublicKey::from_secret_key(sk).serialize()).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|i| {
                    let sk = secp256k1::SecretKey::from_secret_bytes(black_box(seeds[i])).unwrap();
                    black_box(secp256k1::PublicKey::from_secret_key(&sk).serialize());
                }),
                sign: &|i, m| secp256k1::ecdsa::sign(secp256k1::Message::from_digest(sha256(m)), &sks[i]).serialize_compact().to_vec(),
                verify: &|i, m, sig| {
                    let pk = secp256k1::PublicKey::from_byte_array_compressed(pks[i]).unwrap();
                    let sig = secp256k1::ecdsa::Signature::from_compact(sig).unwrap();
                    secp256k1::ecdsa::verify(&sig, secp256k1::Message::from_digest(sha256(m)), &pk).is_ok()
                },
            });
        }
        Contender::Rsa2048 => {
            use openssl::{hash::MessageDigest, pkey::PKey, rsa::Rsa, sign::{Signer, Verifier}};
            let kpool = 2usize;
            let keys: Vec<PKey<openssl::pkey::Private>> = (0..kpool).map(|_| rsa_keygen()).collect();
            let pks: Vec<Vec<u8>> = keys.iter().map(|k| k.rsa().unwrap().public_key_to_der_pkcs1().unwrap()).collect();
            assert!(pks.iter().all(|pk| pk.len() == 270));
            // The verifier starts from the public key's bytes, as the other schemes' verifiers do.
            f(&Pooled {
                kpool,
                keygen: Some(&|_| {
                    black_box(rsa_keygen());
                }),
                sign: &|i, m| {
                    let mut signer = Signer::new(MessageDigest::sha256(), &keys[i]).unwrap();
                    signer.sign_oneshot_to_vec(m).unwrap()
                },
                verify: &|i, m, sig| {
                    let pk = PKey::from_rsa(Rsa::public_key_from_der_pkcs1(&pks[i]).unwrap()).unwrap();
                    let mut v = Verifier::new(MessageDigest::sha256(), &pk).unwrap();
                    v.verify_oneshot(sig, m).unwrap_or(false)
                },
            });
        }
        Contender::Ed25519Vg => {
            use verified_garbage::ed25519::{SigningKey, VerifyingKey};
            let sks: Vec<SigningKey> = seeds[..kpool].iter().map(SigningKey::from_seed).collect();
            let pks: Vec<[u8; 32]> = sks.iter().map(|k| *k.verifying_key().as_bytes()).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|i| {
                    black_box(SigningKey::from_seed(black_box(&seeds[i])));
                }),
                sign: &|i, m| sks[i].sign(m).to_vec(),
                verify: &|i, m, sig| VerifyingKey::from_bytes(&pks[i]).verify(m, sig).is_ok(),
            });
        }
        Contender::EcdsaP256Vg => {
            use verified_garbage::ec::{P256, PrivateKey, PublicKey};
            use verified_garbage::hashes::sha256::Sha256;
            let sks: Vec<PrivateKey<P256>> = seeds[..kpool].iter().map(PrivateKey::<P256>::from_bytes).collect();
            let pks: Vec<[u8; 65]> = sks.iter().map(|k| *k.public_key().unwrap().as_bytes()).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|i| {
                    black_box(PrivateKey::<P256>::from_bytes(black_box(&seeds[i])).public_key().unwrap());
                }),
                sign: &|i, m| sks[i].sign::<Sha256>(m).unwrap().to_vec(),
                verify: &|i, m, sig| match <&[u8; 64]>::try_from(sig) {
                    Ok(sig) => PublicKey::<P256>::from_bytes(&pks[i]).verify::<Sha256>(m, sig).is_ok(),
                    Err(_) => false,
                },
            });
        }
        Contender::EcdsaSecp256k1Vg => {
            use verified_garbage::ec::{PrivateKey, PublicKey, Secp256k1};
            use verified_garbage::hashes::sha256::Sha256;
            let sks: Vec<PrivateKey<Secp256k1>> = seeds[..kpool].iter().map(PrivateKey::<Secp256k1>::from_bytes).collect();
            // The compressed point, 33 bytes, as the libsecp256k1 contender carries it.
            let pks: Vec<[u8; 33]> = sks.iter().map(|k| Secp256k1::compress_public_key(k.public_key().unwrap().as_bytes()).unwrap()).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|i| {
                    let pk = PrivateKey::<Secp256k1>::from_bytes(black_box(&seeds[i])).public_key().unwrap();
                    black_box(Secp256k1::compress_public_key(pk.as_bytes()).unwrap());
                }),
                sign: &|i, m| sks[i].sign::<Sha256>(m).unwrap().to_vec(),
                verify: &|i, m, sig| match (<&[u8; 64]>::try_from(sig), Secp256k1::decompress_public_key(&pks[i])) {
                    (Ok(sig), Some(q)) => PublicKey::<Secp256k1>::from_bytes(&q).verify::<Sha256>(m, sig).is_ok(),
                    _ => false,
                },
            });
        }
        Contender::Rsa2048Vg => {
            use verified_garbage::hashes::sha256::Sha256;
            use verified_garbage::rsa::{BigUint, PrivateKey, PublicKey, keygen, pkcs1_sig::Hash};
            let e = [1u8, 0, 1];
            let kpool = 2usize;
            let keys: Vec<PrivateKey> = (0..kpool).map(|_| keygen::generate(2048, BigUint::from_be_bytes(&e)).unwrap()).collect();
            // The verifier starts from the modulus and exponent bytes, as the OpenSSL contender starts from DER.
            let pks: Vec<(Vec<u8>, Vec<u8>)> = keys.iter().map(|k| { let c = k.components(); (c[0].as_be_bytes().to_vec(), c[1].as_be_bytes().to_vec()) }).collect();
            f(&Pooled {
                kpool,
                keygen: Some(&|_| {
                    black_box(keygen::generate(2048, BigUint::from_be_bytes(&e)).unwrap());
                }),
                sign: &|i, m| keys[i].sign_pkcs1v15(&Sha256::digest(m), Hash::Sha256).unwrap(),
                verify: &|i, m, sig| match PublicKey::new(BigUint::from_be_bytes(&pks[i].0), BigUint::from_be_bytes(&pks[i].1)) {
                    Ok(pk) => pk.verify_pkcs1v15(sig, &Sha256::digest(m), Hash::Sha256).is_ok(),
                    Err(_) => false,
                },
            });
        }
        _ => unreachable!("with_pooled is for the pre-quantum contenders"),
    }
}

/// (version, source commit, BLAKE3 of `git archive` at that commit) of the OpenSSL this binary builds.
const OPENSSL_PROVENANCE: (&str, &str, &str) = ("OpenSSL 3.6.3, built from openssl-src 300.6.1+3.6.3 (crates.io .crate SHA-256 46eb8fb9fb3b61ce1c0f8a026c4c1a0714d3a9e138e7fbde78753ce2babc3846) through openssl 0.10.82", "aae016bfd52fcad2bc9657c2c782cfdf73b1ed5f", "747634333050a661f01efeb4b4bad4758e75886aeb6357cd7fe74f230fdb253a");

fn make_msg(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i.wrapping_mul(31).wrapping_add(7) & 0xff) as u8).collect()
}

fn emit_batches(contender: &str, workload: &str, point: &str, bytes: usize, batches: &[clocks::Batch]) {
    for b in batches {
        let (cyc, ins, cm, mhz, e_pct) = if let Some(c) = b.counts {
            let total_time = c.p.time_ns + c.e.time_ns;
            (
                c.p.cycles + c.e.cycles,
                c.p.instructions + c.e.instructions,
                c.p.cache_misses + c.e.cache_misses,
                if total_time > 0 { c.mhz() } else { 0 },
                if total_time > 0 { c.e_percent() } else { 0 },
            )
        } else {
            (0, 0, 0, 0, 0)
        };
        println!(
            "{contender}\t{workload}\t{point}\t{bytes}\t{}\t{}\t{cyc}\t{ins}\t{cm}\t{mhz}\t{e_pct}",
            b.calls, b.wall_ns
        );
    }
}

fn emit_batches_scaled(contender: &str, workload: &str, point: &str, bytes: usize, scale: u64, batches: &[clocks::Batch]) {
    for b in batches {
        let (cyc, ins, cm, mhz, e_pct) = if let Some(c) = b.counts {
            let total_time = c.p.time_ns + c.e.time_ns;
            (
                c.p.cycles + c.e.cycles,
                c.p.instructions + c.e.instructions,
                c.p.cache_misses + c.e.cache_misses,
                if total_time > 0 { c.mhz() } else { 0 },
                if total_time > 0 { c.e_percent() } else { 0 },
            )
        } else {
            (0, 0, 0, 0, 0)
        };
        println!(
            "{contender}\t{workload}\t{point}\t{bytes}\t{}\t{}\t{cyc}\t{ins}\t{cm}\t{mhz}\t{e_pct}",
            b.calls * scale,
            b.wall_ns
        );
    }
}

fn emit_prepared(contender: &str, workload: &str, point: &str, bytes: usize, batches: &[clocks::PreparedBatch]) {
    let calls: Vec<clocks::Batch> = batches.iter().map(|b| b.calls).collect();
    emit_batches(contender, workload, point, bytes, &calls);
}

fn read_cpu_model() -> String {
    if let Ok(txt) = fs::read_to_string("/proc/cpuinfo") {
        for line in txt.lines() {
            if let Some(rest) = line.strip_prefix("model name") {
                if let Some((_, val)) = rest.split_once(':') {
                    return val.trim().to_owned();
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    if let Ok(out) = process::Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            if !s.is_empty() {
                return s;
            }
        }
    }
    "unknown".to_owned()
}

fn read_governor() -> String {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .map(|s| s.trim().to_owned())
        .unwrap_or_else(|_| "unknown".to_owned())
}

fn self_test_all() {
    let dir = env::temp_dir().join(format!("bench-sigs-selftest-{}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let state = dir.join("blincs.salt");
    Randomness::create(&state).unwrap();
    let rng = Randomness::initialize(&state).unwrap();

    let msg = make_msg(128);
    let mut bad_msg = msg.clone();
    bad_msg[0] ^= 1;
    let seed = make_seed(0);
    let rnd = make_seed(99);

    // 1. BLINCS-128 (0x60) & byte-exact 0x63 opt A/B self-test
    {
        let sk63 = blincs_0x63::Signet::from_seed(&seed);
        let mut ref_sig = [0u8; opt0x63::IMPRINT_LEN];
        let mut opt_sig = [0u8; opt0x63::IMPRINT_LEN];
        for (name, cfg) in [
            ("o63_t16_f512", opt0x63::OptConfig { kg_tile: 16, fors_tile_leaves: 512, wots_grind_batch: 64, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::BranchlessChainsFoldFors }),
            ("o63_t32_f1k", opt0x63::OptConfig { kg_tile: 32, fors_tile_leaves: 1024, wots_grind_batch: 64, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::BranchlessPingPongFoldFors }),
            ("o63_t64_f2k", opt0x63::OptConfig { kg_tile: 64, fors_tile_leaves: 2048, wots_grind_batch: 128, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::BranchlessPingPongP19 }),
            ("o63_t128_f16k", opt0x63::OptConfig { kg_tile: 128, fors_tile_leaves: 16384, wots_grind_batch: 128, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::BranchlessChainsFoldFors }),
        ] {
            let osk = opt0x63::OptSignet::from_seed(&seed, cfg);
            assert_eq!(osk.vk(), sk63.id().as_bytes(), "{name} vk mismatch vs blincs_0x63");
            osk.sign_deterministic(&rnd, &msg, &mut opt_sig);
            blincs_verify_0x63::SignetId::from_bytes(sk63.id().as_bytes()).verify(&msg, &opt_sig).expect("blincs_verify_0x63 must accept opt_sig");
            if ref_sig[0] == 0 && ref_sig[1] == 0 {
                ref_sig = opt_sig;
            } else {
                assert_eq!(opt_sig, ref_sig, "{name} sig diverged across configs");
            }
            for vm in [opt0x63::VerifyMode::OrderOnlyPingPongP19, opt0x63::VerifyMode::BranchlessPingPongP19, opt0x63::VerifyMode::BranchlessPingPongFoldFors, opt0x63::VerifyMode::BranchlessChainsFoldFors] {
                assert!(opt0x63::verify_opt(osk.vk(), &msg, &opt_sig, vm));
                assert!(!opt0x63::verify_opt(osk.vk(), &bad_msg, &opt_sig, vm));
                let mut bad = opt_sig;
                bad[5976] ^= 1;
                assert!(!opt0x63::verify_opt(osk.vk(), &msg, &bad, vm));
            }
        }
        eprintln!("SELF-TEST PASS: all opt0x63 variants byte-exact with blincs_0x63 + blincs_verify_0x63!");
    }
    {
        let (pk_b, sk_b, sig_b) = Contender::Blincs0x60.sizes();
        let sk = Signet::from_seed(&seed);
        let vk = VerifySignetId::from_bytes(sk.id().as_bytes());
        let sig = sk.imprint(&rng, &msg);
        vk.verify(&msg, sig.as_bytes()).expect("blincs_0x60 verify ok");
        assert!(vk.verify(&bad_msg, sig.as_bytes()).is_err(), "blincs_0x60 bad msg rejected");
        let mut bad_bytes = *sig.as_bytes();
        bad_bytes[0] ^= 1;
        assert!(vk.verify(&msg, &bad_bytes).is_err(), "blincs_0x60 bad sig rejected");
        eprintln!("SELF-TEST PASS: blincs_0x60 (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)", pk_b + sig_b);

        // 1b. bt_0x60_batch32 (ZERO-SPEC-CHANGE 0x60 single-core batch verify!)
        {
            let mut batch_msgs: Vec<Vec<u8>> = (0..32).map(|i| { let mut m = msg.clone(); m[0] ^= i as u8; m }).collect();
            let batch_sigs: Vec<Imprint> = batch_msgs.iter().map(|m| sk.imprint(&rng, m)).collect();
            let msg_refs: Vec<&[u8]> = batch_msgs.iter().map(|m| m.as_slice()).collect();
            let sig_refs: Vec<&[u8; IMPRINT_LEN]> = batch_sigs.iter().map(|s| s.as_bytes()).collect();
            let mut scratch = bt_overnight::batch0x60::BatchScratch::new();
            let mut res = [false; 32];
            bt_overnight::batch0x60::verify_batch_same_key(sk.id().as_bytes(), &msg_refs, &sig_refs, &mut scratch, &mut res);
            assert!(res.iter().all(|&x| x), "bt_0x60_batch32 all 32 valid must pass");
            // Tamper slot 17 message AND slot 5 signature byte -> ONLY slots 5 and 17 fail!
            batch_msgs[17][3] ^= 1;
            let mut bad5 = *batch_sigs[5].as_bytes();
            bad5[400] ^= 1;
            let msg_refs2: Vec<&[u8]> = batch_msgs.iter().map(|m| m.as_slice()).collect();
            let mut sig_refs2: Vec<&[u8; IMPRINT_LEN]> = batch_sigs.iter().map(|s| s.as_bytes()).collect();
            sig_refs2[5] = &bad5;
            bt_overnight::batch0x60::verify_batch_same_key(sk.id().as_bytes(), &msg_refs2, &sig_refs2, &mut scratch, &mut res);
            for (i, &ok) in res.iter().enumerate() {
                assert_eq!(ok, i != 5 && i != 17, "bt_0x60_batch32 tamper isolation failed at slot {i}");
            }
            eprintln!("SELF-TEST PASS: bt_0x60_batch32 (32x real 0x60 sigs + tamper isolation at slots 5 & 17)");
        }

        // 1c. bt_f2 (Zooko's selected F2: HT(7,7,14), FORS 16x2^11, gf=8, sigma=72, 32 B vk=K_V, 6,728 B)
        bt_overnight::f2::self_test();
        eprintln!("SELF-TEST PASS: bt_f2 & bt_f2_prf32 (pk=32 B vk=K_V, sig={} B, all section tampers rejected)", bt_overnight::f2::SIG_LEN);

        // 1c. bt_fors_4xkg (Pure FORS HT(7,8,14), 6,464 B)
        {
            let s = bt_overnight::fors4x::Signer::from_seed(&seed);
            let vk = s.vk_bytes();
            let sig = s.sign(&rnd, &msg);
            assert!(bt_overnight::fors4x::verify_from_bytes(&vk, &msg, &sig), "bt_fors_4xkg valid");
            assert!(!bt_overnight::fors4x::verify_from_bytes(&vk, &bad_msg, &sig), "bt_fors_4xkg bad msg");
            let mut bad_s = sig;
            bad_s[100] ^= 1;
            assert!(!bt_overnight::fors4x::verify_from_bytes(&vk, &msg, &bad_s), "bt_fors_4xkg bad sig");
            eprintln!("SELF-TEST PASS: bt_fors_4xkg (pk=32 B, sig={} B, 4x KG + 256 KiB cache)", sig.len());
        }

        // 1d. PORS+FP breakthroughs: 8xKG, 4xKG-eq, 2xSign, D4 4xKG+1.7xSign
        macro_rules! test_pors {
            ($label:expr, $params:expr) => {{
                let s = bt_overnight::pors::PorsSigner::from_seed($params, &seed);
                let vk = s.vk_bytes();
                let sig = s.sign(&rnd, &msg);
                assert!(bt_overnight::pors::verify_from_bytes(&$params, &vk, &msg, &sig), "{} valid", $label);
                assert!(!bt_overnight::pors::verify_from_bytes(&$params, &vk, &bad_msg, &sig), "{} bad msg", $label);
                let mut bad_s = sig.clone();
                bad_s[50] ^= 1;
                assert!(!bt_overnight::pors::verify_from_bytes(&$params, &vk, &msg, &bad_s), "{} bad sig", $label);
                // Also verify non-zero unused sibling tail rejection if any unused sibling slot exists
                let mut bad_wots = sig.clone();
                bad_wots[600] ^= 1;
                assert!(!bt_overnight::pors::verify_from_bytes(&$params, &vk, &msg, &bad_wots), "{} bad wots", $label);
                eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", $label, sig.len());
            }};
        }
        test_pors!("bt_pors_8xkg", bt_overnight::pors::PORS_8XKG);
        test_pors!("bt_pors_4xkg_eq", bt_overnight::pors::PORS_4XKG_EQ);
        test_pors!("bt_pors_2xsign", bt_overnight::pors::PORS_2XSIGN);
        test_pors!("bt_d4_4xkg_2xsign", bt_overnight::pors::PORS_D4_4X2X);
        test_pors!("bt_pors_16xkg", bt_overnight::pors::PORS_16XKG);
        test_pors!("bt_d4_32xkg", bt_overnight::pors::PORS_D4_32XKG);

        // 1e. Pure-FORS d=4 breakthroughs (ZERO Octopus, 100% identical H=31 FORS 16x2^9 gf=14 security to 0x60!)
        for &(label, params) in &[
            ("bt_fors_d4_33xkg", bt_overnight::fors_d4::FORS_D4_33XKG),
            ("bt_fors_d4_2xsign", bt_overnight::fors_d4::FORS_D4_2XSIGN),
            ("bt_fors_d4_8xkg", bt_overnight::fors_d4::FORS_D4_8XKG),
        ] {
            let s = bt_overnight::fors_d4::ForsD4Signer::from_seed(params, &seed);
            let vk = s.vk_bytes();
            let sig = s.sign(&rnd, &msg);
            assert!(bt_overnight::fors_d4::verify_from_bytes(&params, &vk, &msg, &sig), "{label} valid");
            assert!(!bt_overnight::fors_d4::verify_from_bytes(&params, &vk, &bad_msg, &sig), "{label} bad msg");
            let mut bad_s = sig;
            bad_s[200] ^= 1;
            assert!(!bt_overnight::fors_d4::verify_from_bytes(&params, &vk, &msg, &bad_s), "{label} bad sig");
            eprintln!("SELF-TEST PASS: {label} (pk=32 B, sig={} B)", sig.len());
        }
    }

    // 2. ML-DSA-44
    {
        let (pk_b, sk_b, sig_b) = Contender::Mldsa44.sizes();
        let mut pk = vec![0u8; pk_b];
        let mut sk = vec![0u8; sk_b];
        let mut sig = vec![0u8; sig_b];
        unsafe {
            assert_eq!(bench_mldsa44_keygen(pk.as_mut_ptr(), sk.as_mut_ptr(), seed.as_ptr()), 0);
            assert_eq!(
                bench_mldsa44_sign(
                    sig.as_mut_ptr(),
                    msg.as_ptr(),
                    msg.len(),
                    BENCH_CTX_BYTES.as_ptr(),
                    BENCH_CTX_BYTES.len(),
                    rnd.as_ptr(),
                    sk.as_ptr(),
                ),
                0
            );
            assert_eq!(
                bench_mldsa44_verify(
                    sig.as_ptr(),
                    msg.as_ptr(),
                    msg.len(),
                    BENCH_CTX_BYTES.as_ptr(),
                    BENCH_CTX_BYTES.len(),
                    pk.as_ptr(),
                ),
                0
            );
            assert_ne!(
                bench_mldsa44_verify(
                    sig.as_ptr(),
                    bad_msg.as_ptr(),
                    bad_msg.len(),
                    BENCH_CTX_BYTES.as_ptr(),
                    BENCH_CTX_BYTES.len(),
                    pk.as_ptr(),
                ),
                0
            );
            sig[0] ^= 1;
            assert_ne!(
                bench_mldsa44_verify(
                    sig.as_ptr(),
                    msg.as_ptr(),
                    msg.len(),
                    BENCH_CTX_BYTES.as_ptr(),
                    BENCH_CTX_BYTES.len(),
                    pk.as_ptr(),
                ),
                0
            );
        }
        eprintln!("SELF-TEST PASS: mldsa44 (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)", pk_b + sig_b);
    }

    // 3. FAEST-EM-128s
    {
        let (pk_b, sk_b, sig_b) = Contender::FaestEm128s.sizes();
        let mut pk = vec![0u8; pk_b];
        let mut sk = vec![0u8; sk_b];
        let mut sig = vec![0u8; sig_b];
        unsafe {
            assert_eq!(bench_faest_keygen(pk.as_mut_ptr(), sk.as_mut_ptr(), seed.as_ptr()), 0);
            assert_eq!(
                bench_faest_sign(sig.as_mut_ptr(), msg.as_ptr(), msg.len(), sk.as_ptr(), rnd.as_ptr(), 16),
                0
            );
            assert_eq!(bench_faest_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
            assert_ne!(bench_faest_verify(sig.as_ptr(), bad_msg.as_ptr(), bad_msg.len(), pk.as_ptr()), 0);
            sig[0] ^= 1;
            assert_ne!(bench_faest_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
        }
        eprintln!(
            "SELF-TEST PASS: faest_em_128s (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)",
            pk_b + sig_b
        );
    }

    // 4. SLH-DSA-SHA2-128s
    {
        let (pk_b, sk_b, sig_b) = Contender::SlhDsaSha2_128s.sizes();
        let seed_b = unsafe { bench_slhdsa_seed_bytes() };
        let mut seed48 = vec![0u8; seed_b];
        seed48[..32].copy_from_slice(&seed);
        let mut pk = vec![0u8; pk_b];
        let mut sk = vec![0u8; sk_b];
        let mut sig = vec![0u8; sig_b];
        unsafe {
            assert_eq!(bench_slhdsa_keygen(pk.as_mut_ptr(), sk.as_mut_ptr(), seed48.as_ptr()), 0);
            assert_eq!(bench_slhdsa_sign(sig.as_mut_ptr(), msg.as_ptr(), msg.len(), sk.as_ptr()), 0);
            assert_eq!(bench_slhdsa_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
            assert_ne!(bench_slhdsa_verify(sig.as_ptr(), bad_msg.as_ptr(), bad_msg.len(), pk.as_ptr()), 0);
            sig[0] ^= 1;
            assert_ne!(bench_slhdsa_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
        }
        eprintln!(
            "SELF-TEST PASS: slh_dsa_sha2_128s (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)",
            pk_b + sig_b
        );
    }

    // 5. ML-DSA-44 (verified-garbage) + cross-verify against mldsa-native!
    {
        let (pk_b, sk_b, sig_b) = Contender::Mldsa44Vg.sizes();
        let sk = VgSk44::from_seed(&seed).expect("vg keygen");
        let vk = VgVk44::from_bytes(sk.verifying_key().as_bytes());
        let mut sig = sk.sign_deterministic(&msg, BENCH_CTX_BYTES).expect("vg sign");
        vk.verify(&msg, BENCH_CTX_BYTES, &sig).expect("vg verify ok");
        assert!(vk.verify(&bad_msg, BENCH_CTX_BYTES, &sig).is_err(), "vg bad msg rejected");
        // Cross-verify VG signature with mldsa-native!
        unsafe {
            assert_eq!(
                bench_mldsa44_verify(
                    sig.as_ptr(),
                    msg.as_ptr(),
                    msg.len(),
                    BENCH_CTX_BYTES.as_ptr(),
                    BENCH_CTX_BYTES.len(),
                    vk.as_bytes().as_ptr(),
                ),
                0,
                "mldsa-native must verify verified-garbage ML-DSA-44 signature"
            );
        }
        sig[0] ^= 1;
        assert!(vk.verify(&msg, BENCH_CTX_BYTES, &sig).is_err(), "vg bad sig rejected");
        eprintln!(
            "SELF-TEST PASS: mldsa44_vg (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B; cross-verified with mldsa-native)",
            pk_b + sig_b
        );
    }

    // 6. Bonsai (ZPQ-SHA2-160 Regular)
    {
        let (pk_b, sk_b, sig_b) = Contender::BonsaiRegular.sizes();
        let (a, b, c) = make_bonsai_seeds(0);
        let sk = BonsaiSk::from_seeds(BonsaiMode::Regular, a, b, c);
        let pk = sk.public_key();
        let mut sig = sk.sign(&msg);
        assert!(bonsai_verify(&pk, &msg, &sig), "bonsai_regular verify ok");
        assert!(!bonsai_verify(&pk, &bad_msg, &sig), "bonsai_regular bad msg rejected");
        sig[0] ^= 1;
        assert!(!bonsai_verify(&pk, &msg, &sig), "bonsai_regular bad sig rejected");
        eprintln!(
            "SELF-TEST PASS: bonsai_regular (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)",
            pk_b + sig_b
        );
    }

    // leanSPHINCS (EthLib layered 10+8+8, Keccak-256)
    {
        let (pk_b, sk_b, sig_b) = Contender::LeanSphincs.sizes();
        let sk = LeanSigner::from_seed(&seed).unwrap();
        let pk = sk.public_key();
        let mut sig = sk.sign(&lean_message(&msg)).unwrap();
        assert_eq!(sig.len(), sig_b);
        assert_eq!(lean_verify(&pk, &lean_message(&msg), &sig), Ok(true), "leansphincs verify ok");
        assert_eq!(lean_verify(&pk, &lean_message(&bad_msg), &sig), Ok(false), "leansphincs bad msg rejected");
        sig[0] ^= 1;
        assert_eq!(lean_verify(&pk, &lean_message(&msg), &sig), Ok(false), "leansphincs bad sig rejected");
        eprintln!(
            "SELF-TEST PASS: leansphincs (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)",
            pk_b + sig_b
        );
    }

    // Pre-quantum baselines
    for c in [
        Contender::Ed25519,
        Contender::EcdsaP256,
        Contender::EcdsaSecp256k1,
        Contender::Rsa2048,
        Contender::Ed25519Vg,
        Contender::EcdsaP256Vg,
        Contender::EcdsaSecp256k1Vg,
        Contender::Rsa2048Vg,
    ] {
        let (pk_b, sk_b, sig_b) = c.sizes();
        with_pooled(c, &mut |s| {
            let mut sig = (s.sign)(0, &msg);
            assert_eq!(sig.len(), sig_b, "{} signature size", c.key());
            assert!((s.verify)(0, &msg, &sig), "{} verify ok", c.key());
            assert!(!(s.verify)(0, &bad_msg, &sig), "{} bad msg rejected", c.key());
            sig[5] ^= 1;
            assert!(!(s.verify)(0, &msg, &sig), "{} bad sig rejected", c.key());
        });
        eprintln!("SELF-TEST PASS: {} (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)", c.key(), pk_b + sig_b);
    }

    // Verified Garbage's pre-quantum signatures are accepted by the other library for the same scheme.
    {
        use ring::signature as rs;
        use verified_garbage::hashes::sha256::Sha256;
        let ed = verified_garbage::ed25519::SigningKey::from_seed(&seed);
        assert_eq!(ed.verifying_key().as_bytes(), rs::Ed25519KeyPair::from_seed_unchecked(&seed).unwrap().public_key().as_ref());
        assert!(rs::UnparsedPublicKey::new(&rs::ED25519, ed.verifying_key().as_bytes()).verify(&msg, &ed.sign(&msg)).is_ok());

        let p = verified_garbage::ec::PrivateKey::<verified_garbage::ec::P256>::from_bytes(&seed);
        let sig = p.sign::<Sha256>(&msg).unwrap();
        assert!(rs::UnparsedPublicKey::new(&rs::ECDSA_P256_SHA256_FIXED, p.public_key().unwrap().as_bytes()).verify(&msg, &sig).is_ok());

        let k = verified_garbage::ec::PrivateKey::<verified_garbage::ec::Secp256k1>::from_bytes(&seed);
        let q = verified_garbage::ec::Secp256k1::compress_public_key(k.public_key().unwrap().as_bytes()).unwrap();
        assert_eq!(q, secp256k1::PublicKey::from_secret_key(&secp256k1::SecretKey::from_secret_bytes(seed).unwrap()).serialize());
        let mut sig = secp256k1::ecdsa::Signature::from_compact(&k.sign::<Sha256>(&msg).unwrap()).unwrap();
        sig.normalize_s();
        let pk = secp256k1::PublicKey::from_byte_array_compressed(q).unwrap();
        assert!(secp256k1::ecdsa::verify(&sig, secp256k1::Message::from_digest(sha256(&msg)), &pk).is_ok());

        use verified_garbage::rsa::{BigUint, keygen, pkcs1_sig::Hash};
        let r = keygen::generate(2048, BigUint::from_be_bytes(&[1, 0, 1])).unwrap();
        let sig = r.sign_pkcs1v15(&Sha256::digest(&msg), Hash::Sha256).unwrap();
        let c = r.components();
        let n = openssl::bn::BigNum::from_slice(c[0].as_be_bytes()).unwrap();
        let e = openssl::bn::BigNum::from_slice(c[1].as_be_bytes()).unwrap();
        let pk = openssl::pkey::PKey::from_rsa(openssl::rsa::Rsa::from_public_components(n, e).unwrap()).unwrap();
        let mut v = openssl::sign::Verifier::new(openssl::hash::MessageDigest::sha256(), &pk).unwrap();
        assert!(v.verify_oneshot(&sig, &msg).unwrap());
        eprintln!("SELF-TEST PASS: Verified Garbage Ed25519, ECDSA P-256, ECDSA secp256k1 and RSA-2048 signatures verify under ring, libsecp256k1 and OpenSSL");
    }

    // 7. SLH-DSA-SHA2-128f
    {
        let (pk_b, sk_b, sig_b) = Contender::SlhDsaSha2_128f.sizes();
        let seed_b = unsafe { bench_slhdsa128f_seed_bytes() };
        let mut seed48 = vec![0u8; seed_b];
        seed48[..32].copy_from_slice(&seed);
        let mut pk = vec![0u8; pk_b];
        let mut sk = vec![0u8; sk_b];
        let mut sig = vec![0u8; sig_b];
        unsafe {
            assert_eq!(bench_slhdsa128f_keygen(pk.as_mut_ptr(), sk.as_mut_ptr(), seed48.as_ptr()), 0);
            assert_eq!(bench_slhdsa128f_sign(sig.as_mut_ptr(), msg.as_ptr(), msg.len(), sk.as_ptr()), 0);
            assert_eq!(bench_slhdsa128f_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
            assert_ne!(bench_slhdsa128f_verify(sig.as_ptr(), bad_msg.as_ptr(), bad_msg.len(), pk.as_ptr()), 0);
            sig[0] ^= 1;
            assert_ne!(bench_slhdsa128f_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
        }
        eprintln!(
            "SELF-TEST PASS: slh_dsa_sha2_128f (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)",
            pk_b + sig_b
        );
    }

    // 8. FN-DSA-512 (Falcon-512 padded)
    {
        let (pk_b, sk_b, sig_b) = Contender::FnDsa512.sizes();
        let mut pk = vec![0u8; pk_b];
        let mut sk = vec![0u8; sk_b];
        let mut sig = vec![0u8; sig_b];
        unsafe {
            bench_fndsa512_seed(0x4245_4e43_485f_3531);
            assert_eq!(bench_fndsa512_keygen(pk.as_mut_ptr(), sk.as_mut_ptr()), 0);
            assert_eq!(bench_fndsa512_sign(sig.as_mut_ptr(), msg.as_ptr(), msg.len(), sk.as_ptr()), 0);
            assert_eq!(bench_fndsa512_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
            assert_ne!(bench_fndsa512_verify(sig.as_ptr(), bad_msg.as_ptr(), bad_msg.len(), pk.as_ptr()), 0);
            sig[0] ^= 1;
            assert_ne!(bench_fndsa512_verify(sig.as_ptr(), msg.as_ptr(), msg.len(), pk.as_ptr()), 0);
        }
        eprintln!(
            "SELF-TEST PASS: fndsa512 (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)",
            pk_b + sig_b
        );
    }

    let _ = fs::remove_dir_all(&dir);
}

#[inline(never)]
fn run_contender(c: Contender, batches: usize, batch_ms: u64, idle_batches: usize, layout_pad: usize, sign_p99_n: usize, fast_sizes: bool) {
    // Shift stack frame slightly across layout runs to reduce alignment bias.
    let mut stack_pad = [0u8; 4096];
    let pad_idx = layout_pad % stack_pad.len();
    black_box(&mut stack_pad[pad_idx]);

    let (pk_b, sk_b, sig_b) = c.sizes();
    let (src_url, src_ver, src_commit, src_b3_tar) = c.provenance();
    println!("#meta\tcontender\t{}", c.key());
    println!("#meta\tsource_url\t{src_url}");
    println!("#meta\tsource_version\t{src_ver}");
    println!("#meta\tsource_commit\t{src_commit}");
    println!("#meta\tsource_b3_tar\t{src_b3_tar}");
    println!("#meta\tpk_bytes\t{pk_b}");
    println!("#meta\tsk_bytes\t{sk_b}");
    println!("#meta\tsig_bytes\t{sig_b}");
    println!("#meta\twire_total_bytes\t{}", pk_b + sig_b);
    println!("#meta\tcpu\t{}", read_cpu_model());
    println!("#meta\tgovernor\t{}", read_governor());
    println!("#meta\twall_clock\t{}", clocks::WALL_CLOCK);
    println!("#meta\tcounter_overhead\t{}", clocks::read_overhead());
    println!("contender\tworkload\tpoint\tbytes\tcalls\twall_ns\tcycles\tinsns\tcache_misses\tmhz\te_pct");

    let batch_ns = batch_ms * 1_000_000;
    let seeds: Vec<[u8; 32]> = (0..POOL_SIZE).map(make_seed).collect();
    let rnds: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(1000 + i)).collect();
    let sizes_all: &[(&str, usize)] = &[
        ("64 B", 64),
        ("1 KiB", 1024),
        ("64 KiB", 65_536),
        ("1 MiB", 1_048_576),
        ("16 MiB", 16 * 1_048_576),
    ];
    let sizes_fast: &[(&str, usize)] = &[("64 B", 64), ("1 MiB", 1_048_576)];
    let sizes = if fast_sizes { sizes_fast } else { sizes_all };

    match c {
        Contender::Blincs0x60 => {
            let dir = env::temp_dir().join(format!("bench-sigs-blincs0x60-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("blincs.salt");
            Randomness::create(&state).unwrap();
            let rng = Randomness::initialize(&state).unwrap();

            let sks: Vec<Signet> = seeds.iter().map(Signet::from_seed).collect();
            // Every timed verify starts from the verifying key's bytes, as every contender's does.
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.id().as_bytes()).collect();

            // Warmup
            for i in 0..4 {
                let s = sks[i].imprint(&rng, b"warmup");
                VerifySignetId::from_bytes(&vks[i]).verify(b"warmup", s.as_bytes()).unwrap();
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Signet::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Imprint> = sks.iter().map(|sk| sk.imprint(&rng, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    VerifySignetId::from_bytes(vk).verify(&msg, sig.as_bytes()).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % POOL_SIZE];
                    si += 1;
                    black_box(sk.imprint(&rng, black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(VerifySignetId::from_bytes(black_box(&vks[idx])).verify(black_box(&msg), black_box(sigs[idx].as_bytes()))).is_ok());
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && sign_p99_n > 0 {
                    // Single-call independent sign timings for exact empirical p50/mean/p95/p99!
                    for sample_i in 0..sign_p99_n {
                        let sk = &sks[sample_i % POOL_SIZE];
                        let mut m = msg.clone();
                        m[0] ^= (sample_i & 0xFF) as u8;
                        m[1] ^= ((sample_i >> 8) & 0xFF) as u8;
                        let sb1 = clocks::measure(1, 1, || {
                            black_box(sk.imprint(&rng, black_box(&m)));
                        });
                        emit_batches(c.key(), "sign_single", label, len, &sb1);
                    }
                }

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].imprint(&rng, black_box(&msg)));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(VerifySignetId::from_bytes(black_box(&vks[*idx])).verify(black_box(&msg), black_box(sigs[*idx].as_bytes()))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::Blincs0x62 => {
            let dir = env::temp_dir().join(format!("bench-sigs-blincs0x62-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("blincs.salt");
            blincs_0x62::Randomness::create(&state).unwrap();
            let rng = blincs_0x62::Randomness::initialize(&state).unwrap();

            let sks: Vec<blincs_0x62::Signet> = seeds.iter().map(blincs_0x62::Signet::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.id().as_bytes()).collect();

            for i in 0..4 {
                let s = sks[i].imprint(&rng, b"warmup");
                blincs_verify_0x62::SignetId::from_bytes(&vks[i]).verify(b"warmup", s.as_bytes()).unwrap();
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(blincs_0x62::Signet::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<blincs_0x62::Imprint> = sks.iter().map(|sk| sk.imprint(&rng, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    blincs_verify_0x62::SignetId::from_bytes(vk).verify(&msg, sig.as_bytes()).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % POOL_SIZE];
                    si += 1;
                    black_box(sk.imprint(&rng, black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(blincs_verify_0x62::SignetId::from_bytes(black_box(&vks[idx])).verify(black_box(&msg), black_box(sigs[idx].as_bytes()))).is_ok());
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && sign_p99_n > 0 {
                    for sample_i in 0..sign_p99_n {
                        let sk = &sks[sample_i % POOL_SIZE];
                        let mut m = msg.clone();
                        m[0] ^= (sample_i & 0xFF) as u8;
                        m[1] ^= ((sample_i >> 8) & 0xFF) as u8;
                        let sb1 = clocks::measure(1, 1, || {
                            black_box(sk.imprint(&rng, black_box(&m)));
                        });
                        emit_batches(c.key(), "sign_single", label, len, &sb1);
                    }
                }

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].imprint(&rng, black_box(&msg)));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(blincs_verify_0x62::SignetId::from_bytes(black_box(&vks[*idx])).verify(black_box(&msg), black_box(sigs[*idx].as_bytes()))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::Blincs0x63 => {
            let dir = env::temp_dir().join(format!("bench-sigs-blincs0x63-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("blincs.salt");
            blincs_0x63::Randomness::create(&state).unwrap();
            let rng = blincs_0x63::Randomness::initialize(&state).unwrap();

            let sks: Vec<blincs_0x63::Signet> = seeds.iter().map(blincs_0x63::Signet::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.id().as_bytes()).collect();

            for i in 0..4 {
                let s = sks[i].imprint(&rng, b"warmup");
                blincs_verify_0x63::SignetId::from_bytes(&vks[i]).verify(b"warmup", s.as_bytes()).unwrap();
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(blincs_0x63::Signet::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<blincs_0x63::Imprint> = sks.iter().map(|sk| sk.imprint(&rng, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    blincs_verify_0x63::SignetId::from_bytes(vk).verify(&msg, sig.as_bytes()).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % POOL_SIZE];
                    si += 1;
                    black_box(sk.imprint(&rng, black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(blincs_verify_0x63::SignetId::from_bytes(black_box(&vks[idx])).verify(black_box(&msg), black_box(sigs[idx].as_bytes()))).is_ok());
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && sign_p99_n > 0 {
                    for sample_i in 0..sign_p99_n {
                        let sk = &sks[sample_i % POOL_SIZE];
                        let mut m = msg.clone();
                        m[0] ^= (sample_i & 0xFF) as u8;
                        m[1] ^= ((sample_i >> 8) & 0xFF) as u8;
                        let sb1 = clocks::measure(1, 1, || {
                            black_box(sk.imprint(&rng, black_box(&m)));
                        });
                        emit_batches(c.key(), "sign_single", label, len, &sb1);
                    }
                }

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].imprint(&rng, black_box(&msg)));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(blincs_verify_0x63::SignetId::from_bytes(black_box(&vks[*idx])).verify(black_box(&msg), black_box(sigs[*idx].as_bytes()))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::V63Order | Contender::V63Pp19 | Contender::V63PpFf | Contender::V63ChFf => {
            let vmode = match c {
                Contender::V63Order => opt0x63::VerifyMode::OrderOnlyPingPongP19,
                Contender::V63Pp19 => opt0x63::VerifyMode::BranchlessPingPongP19,
                Contender::V63PpFf => opt0x63::VerifyMode::BranchlessPingPongFoldFors,
                Contender::V63ChFf => opt0x63::VerifyMode::BranchlessChainsFoldFors,
                _ => unreachable!(),
            };
            let dir = env::temp_dir().join(format!("bench-sigs-v63-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("blincs.salt");
            blincs_0x63::Randomness::create(&state).unwrap();
            let rng = blincs_0x63::Randomness::initialize(&state).unwrap();
            let sks: Vec<blincs_0x63::Signet> = seeds.iter().map(blincs_0x63::Signet::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.id().as_bytes()).collect();
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<blincs_0x63::Imprint> = sks.iter().map(|sk| sk.imprint(&rng, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(opt0x63::verify_opt(vk, &msg, sig.as_bytes(), vmode));
                }
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(opt0x63::verify_opt(black_box(&vks[idx]), black_box(&msg), black_box(sigs[idx].as_bytes()), vmode)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut ivi = 0usize;
                    let mut idx_slot = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                                |idx| { assert!(black_box(opt0x63::verify_opt(black_box(&vks[*idx]), black_box(&msg), black_box(sigs[*idx].as_bytes()), vmode))); },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::O63T16F512 | Contender::O63T32F1k | Contender::O63T64F2k | Contender::O63T128F16k | Contender::O63T256F16k => {
            let cfg = match c {
                Contender::O63T16F512 => opt0x63::OptConfig { kg_tile: 16, fors_tile_leaves: 512, wots_grind_batch: 64, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::OrderOnlyPingPongP19 },
                Contender::O63T32F1k => opt0x63::OptConfig { kg_tile: 32, fors_tile_leaves: 1024, wots_grind_batch: 64, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::OrderOnlyPingPongP19 },
                Contender::O63T64F2k => opt0x63::OptConfig { kg_tile: 64, fors_tile_leaves: 2048, wots_grind_batch: 128, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::OrderOnlyPingPongP19 },
                Contender::O63T128F16k => opt0x63::OptConfig { kg_tile: 128, fors_tile_leaves: 16384, wots_grind_batch: 128, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::OrderOnlyPingPongP19 },
                Contender::O63T256F16k => opt0x63::OptConfig { kg_tile: 256, fors_tile_leaves: 16384, wots_grind_batch: 128, l2_sib_bulk: true, verify_mode: opt0x63::VerifyMode::OrderOnlyPingPongP19 },
                _ => unreachable!(),
            };
            let sks: Vec<opt0x63::OptSignet> = seeds.iter().map(|s| opt0x63::OptSignet::from_seed(s, cfg)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.vk()).collect();
            let mut tmp_sig = [0u8; opt0x63::IMPRINT_LEN];
            let opt_r = make_seed(77);
            for i in 0..4 {
                sks[i].sign_deterministic(&opt_r, b"warmup", &mut tmp_sig);
                blincs_verify_0x63::SignetId::from_bytes(&vks[i]).verify(b"warmup", &tmp_sig).unwrap();
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(opt0x63::OptSignet::from_seed(black_box(s), cfg));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let mut sigs = vec![[0u8; opt0x63::IMPRINT_LEN]; POOL_SIZE];
                for i in 0..POOL_SIZE {
                    let r = make_seed(100 + i);
                    sks[i].sign_deterministic(&r, &msg, &mut sigs[i]);
                    blincs_verify_0x63::SignetId::from_bytes(&vks[i]).verify(&msg, &sigs[i]).unwrap();
                }
                let mut si = 0usize;
                let mut out_buf = [0u8; opt0x63::IMPRINT_LEN];
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    let mut r = opt_r;
                    r[0] ^= (si & 0xFF) as u8;
                    r[1] ^= ((si >> 8) & 0xFF) as u8;
                    si += 1;
                    sks[idx].sign_deterministic(black_box(&r), black_box(&msg), &mut out_buf);
                    black_box(out_buf[0]);
                });
                emit_batches(c.key(), "sign", label, len, &sb);
            }
        }
        Contender::Bt0x60Batch32 => {
            let dir = env::temp_dir().join(format!("bench-sigs-bt0x60b32-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("blincs.salt");
            Randomness::create(&state).unwrap();
            let rng = Randomness::initialize(&state).unwrap();

            let sk = Signet::from_seed(&seeds[0]);
            let vk = *sk.id().as_bytes();
            let mut scratch = bt_overnight::batch0x60::BatchScratch::new();

            for &(label, len) in sizes {
                // Generate 64 distinct valid 0x60 signatures over messages of size `len` (32 for large msgs to keep setup quick)
                let count = if len <= 1024 { 64 } else { 32 };
                let msgs: Vec<Vec<u8>> = (0..count)
                    .map(|i| {
                        let mut m = make_msg(len);
                        m[0] ^= i as u8;
                        m
                    })
                    .collect();
                let sigs: Vec<Imprint> = msgs.iter().map(|m| sk.imprint(&rng, m)).collect();
                let msg_refs: Vec<&[u8]> = msgs.iter().map(|m| m.as_slice()).collect();
                let sig_refs: Vec<&[u8; IMPRINT_LEN]> = sigs.iter().map(|s| s.as_bytes()).collect();
                let mut res32 = [false; 32];
                bt_overnight::batch0x60::verify_batch_same_key(&vk, &msg_refs[..32], &sig_refs[..32], &mut scratch, &mut res32);
                assert!(res32.iter().all(|&x| x));

                // Measure B=32 (emitted as `verify`, scaled by 32 -> per-signature cost!)
                let vb32 = clocks::measure(batches, batch_ns, || {
                    bt_overnight::batch0x60::verify_batch_same_key(black_box(&vk), black_box(&msg_refs[..32]), black_box(&sig_refs[..32]), &mut scratch, &mut res32);
                    assert!(black_box(res32[0] & res32[31]));
                });
                emit_batches_scaled(c.key(), "verify", label, len, 32, &vb32);

                if len == 64 {
                    let mut res16 = [false; 16];
                    let vb16 = clocks::measure(batches, batch_ns, || {
                        bt_overnight::batch0x60::verify_batch_same_key(
                            black_box(&vk),
                            black_box(&msg_refs[..16]),
                            black_box(&sig_refs[..16]),
                            &mut scratch,
                            &mut res16,
                        );
                        assert!(black_box(res16[0] & res16[15]));
                    });
                    emit_batches_scaled(c.key(), "verify_b16", label, len, 16, &vb16);

                    let mut res64 = [false; 64];
                    let vb64 = clocks::measure(batches, batch_ns, || {
                        bt_overnight::batch0x60::verify_batch_same_key(
                            black_box(&vk),
                            black_box(&msg_refs[..64]),
                            black_box(&sig_refs[..64]),
                            &mut scratch,
                            &mut res64,
                        );
                        assert!(black_box(res64[0] & res64[63]));
                    });
                    emit_batches_scaled(c.key(), "verify_b64", label, len, 64, &vb64);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::BtFors4xKg => {
            let sks: Vec<bt_overnight::fors4x::Signer> = seeds.iter().map(bt_overnight::fors4x::Signer::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.vk_bytes()).collect();
            for i in 0..4 {
                let s = sks[i].sign(&rnds[i], b"warmup");
                assert!(bt_overnight::fors4x::verify_from_bytes(&vks[i], b"warmup", &s));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(bt_overnight::fors4x::Signer::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; bt_overnight::fors4x::SIG_LEN]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&rnds[i], &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(bt_overnight::fors4x::verify_from_bytes(vk, &msg, sig));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&rnds[idx]), black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(bt_overnight::fors4x::verify_from_bytes(black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]))));
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].sign(black_box(&rnds[*idx]), black_box(&msg)));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(bt_overnight::fors4x::verify_from_bytes(black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]))));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BtPors8xKg | Contender::BtPors4xKgEq | Contender::BtPors2xSign | Contender::BtD4_4x2x | Contender::BtPors16xKg | Contender::BtD4_32xKg => {
            macro_rules! run_pors_bench {
                ($params:expr) => {{
                    let p = $params;
                    let sks: Vec<_> = seeds.iter().map(|s| bt_overnight::pors::PorsSigner::from_seed(p, s)).collect();
                    let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.vk_bytes()).collect();
                    for i in 0..4 {
                        let s = sks[i].sign(&rnds[i], b"warmup");
                        assert!(bt_overnight::pors::verify_from_bytes(&p, &vks[i], b"warmup", &s));
                    }
                    let mut ki = 0usize;
                    let b = clocks::measure(batches, batch_ns, || {
                        let s = &seeds[ki % POOL_SIZE];
                        ki += 1;
                        black_box(bt_overnight::pors::PorsSigner::from_seed(p, black_box(s)));
                    });
                    emit_batches(c.key(), "keygen", "seed", 32, &b);

                    for &(label, len) in sizes {
                        let msg = make_msg(len);
                        let sigs: Vec<Vec<u8>> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&rnds[i], &msg)).collect();
                        for (vk, sig) in vks.iter().zip(sigs.iter()) {
                            assert!(bt_overnight::pors::verify_from_bytes(&p, vk, &msg, sig));
                        }
                        let mut si = 0usize;
                        let sb = clocks::measure(batches, batch_ns, || {
                            let idx = si % POOL_SIZE;
                            si += 1;
                            black_box(sks[idx].sign(black_box(&rnds[idx]), black_box(&msg)));
                        });
                        emit_batches(c.key(), "sign", label, len, &sb);

                        let mut vi = 0usize;
                        let vb = clocks::measure(batches, batch_ns, || {
                            let idx = vi % POOL_SIZE;
                            vi += 1;
                            assert!(black_box(bt_overnight::pors::verify_from_bytes(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]))));
                        });
                        emit_batches(c.key(), "verify", label, len, &vb);

                        if len == 64 && idle_batches > 0 {
                            let mut isi = 0usize;
                            let mut idx_slot = 0usize;
                            let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                                .map(|_| {
                                    clocks::measure_after_gaps_prepared(
                                        1,
                                        clocks::Gap::Idle,
                                        5_000_000,
                                        &mut idx_slot,
                                        |slot| {
                                            *slot = isi % POOL_SIZE;
                                            isi += 1;
                                        },
                                        |idx| {
                                            black_box(sks[*idx].sign(black_box(&rnds[*idx]), black_box(&msg)));
                                        },
                                    )
                                })
                                .collect();
                            emit_prepared(c.key(), "sign_idle", label, len, &isb);

                            let mut ivi = 0usize;
                            let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                                .map(|_| {
                                    clocks::measure_after_gaps_prepared(
                                        1,
                                        clocks::Gap::Idle,
                                        5_000_000,
                                        &mut idx_slot,
                                        |slot| {
                                            *slot = ivi % POOL_SIZE;
                                            ivi += 1;
                                        },
                                        |idx| {
                                            assert!(black_box(bt_overnight::pors::verify_from_bytes(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]))));
                                        },
                                    )
                                })
                                .collect();
                            emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                        }
                    }
                }};
            }
            match c {
                Contender::BtPors8xKg => run_pors_bench!(bt_overnight::pors::PORS_8XKG),
                Contender::BtPors4xKgEq => run_pors_bench!(bt_overnight::pors::PORS_4XKG_EQ),
                Contender::BtPors2xSign => run_pors_bench!(bt_overnight::pors::PORS_2XSIGN),
                Contender::BtD4_4x2x => run_pors_bench!(bt_overnight::pors::PORS_D4_4X2X),
                Contender::BtPors16xKg => run_pors_bench!(bt_overnight::pors::PORS_16XKG),
                Contender::BtD4_32xKg => run_pors_bench!(bt_overnight::pors::PORS_D4_32XKG),
                _ => unreachable!(),
            }
        }
        Contender::BtForsD4_33xKg | Contender::BtForsD4_2xSign | Contender::BtForsD4_8xKg => {
            let p = match c {
                Contender::BtForsD4_33xKg => bt_overnight::fors_d4::FORS_D4_33XKG,
                Contender::BtForsD4_2xSign => bt_overnight::fors_d4::FORS_D4_2XSIGN,
                Contender::BtForsD4_8xKg => bt_overnight::fors_d4::FORS_D4_8XKG,
                _ => unreachable!(),
            };
            let sks: Vec<_> = seeds.iter().map(|s| bt_overnight::fors_d4::ForsD4Signer::from_seed(p, s)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.vk_bytes()).collect();
            for i in 0..4 {
                let s = sks[i].sign(&rnds[i], b"warmup");
                assert!(bt_overnight::fors_d4::verify_from_bytes(&p, &vks[i], b"warmup", &s));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(bt_overnight::fors_d4::ForsD4Signer::from_seed(p, black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; bt_overnight::fors_d4::SIG_LEN]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&rnds[i], &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(bt_overnight::fors_d4::verify_from_bytes(&p, vk, &msg, sig));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&rnds[idx]), black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(bt_overnight::fors_d4::verify_from_bytes(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]))));
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].sign(black_box(&rnds[*idx]), black_box(&msg)));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(bt_overnight::fors_d4::verify_from_bytes(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]))));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BtF2 | Contender::BtF2Prf32 | Contender::BtF2T4Oc | Contender::BtF2T16Oc | Contender::BtF2T16Bulk => {
            macro_rules! run_f2 {
                ($ty:ty) => {{
                    let sks: Vec<_> = seeds.iter().map(<$ty>::from_seed).collect();
                    let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.vk_bytes()).collect();
                    for i in 0..4 {
                        let s = sks[i].sign(&rnds[i], b"warmup");
                        assert!(bt_overnight::f2::verify_from_bytes(&vks[i], b"warmup", &s));
                    }
                    let mut ki = 0usize;
                    let b = clocks::measure(batches, batch_ns, || {
                        let s = &seeds[ki % POOL_SIZE];
                        ki += 1;
                        black_box(<$ty>::from_seed(black_box(s)));
                    });
                    emit_batches(c.key(), "keygen", "seed", 32, &b);

                    for &(label, len) in sizes {
                        let msg = make_msg(len);
                        let sigs: Vec<[u8; bt_overnight::f2::SIG_LEN]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&rnds[i], &msg)).collect();
                        for (vk, sig) in vks.iter().zip(sigs.iter()) {
                            assert!(bt_overnight::f2::verify_from_bytes(vk, &msg, sig));
                        }
                        let mut si = 0usize;
                        let sb = clocks::measure(batches, batch_ns, || {
                            let idx = si % POOL_SIZE;
                            si += 1;
                            black_box(sks[idx].sign(black_box(&rnds[idx]), black_box(&msg)));
                        });
                        emit_batches(c.key(), "sign", label, len, &sb);

                        let mut vi = 0usize;
                        let vb = clocks::measure(batches, batch_ns, || {
                            let idx = vi % POOL_SIZE;
                            vi += 1;
                            assert!(black_box(bt_overnight::f2::verify_from_bytes(black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]))));
                        });
                        emit_batches(c.key(), "verify", label, len, &vb);

                        if len == 64 && sign_p99_n > 0 {
                            for sample_i in 0..sign_p99_n {
                                let sk = &sks[sample_i % POOL_SIZE];
                                let r_i = make_seed(50_000 + sample_i);
                                let mut m = msg.clone();
                                m[0] ^= (sample_i & 0xFF) as u8;
                                m[1] ^= ((sample_i >> 8) & 0xFF) as u8;
                                let sb1 = clocks::measure(1, 1, || {
                                    black_box(sk.sign(black_box(&r_i), black_box(&m)));
                                });
                                emit_batches(c.key(), "sign_single", label, len, &sb1);
                            }
                        }

                        if len == 64 && idle_batches > 0 {
                            let mut isi = 0usize;
                            let mut idx_slot = 0usize;
                            let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                                .map(|_| {
                                    clocks::measure_after_gaps_prepared(
                                        1,
                                        clocks::Gap::Idle,
                                        5_000_000,
                                        &mut idx_slot,
                                        |slot| {
                                            *slot = isi % POOL_SIZE;
                                            isi += 1;
                                        },
                                        |idx| {
                                            black_box(sks[*idx].sign(black_box(&rnds[*idx]), black_box(&msg)));
                                        },
                                    )
                                })
                                .collect();
                            emit_prepared(c.key(), "sign_idle", label, len, &isb);

                            let mut ivi = 0usize;
                            let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                                .map(|_| {
                                    clocks::measure_after_gaps_prepared(
                                        1,
                                        clocks::Gap::Idle,
                                        5_000_000,
                                        &mut idx_slot,
                                        |slot| {
                                            *slot = ivi % POOL_SIZE;
                                            ivi += 1;
                                        },
                                        |idx| {
                                            assert!(black_box(bt_overnight::f2::verify_from_bytes(black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]))));
                                        },
                                    )
                                })
                                .collect();
                            emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                        }
                    }
                }};
            }
            match c {
                Contender::BtF2 => run_f2!(bt_overnight::f2::F2Signer<true>),
                Contender::BtF2Prf32 => run_f2!(bt_overnight::f2::F2Signer<false>),
                Contender::BtF2T4Oc => run_f2!(bt_overnight::f2::F2T4OnCoreSigner),
                Contender::BtF2T16Oc => run_f2!(bt_overnight::f2::F2T16OnCoreSigner),
                Contender::BtF2T16Bulk => run_f2!(bt_overnight::f2::F2T16BulkSigner),
                _ => unreachable!(),
            }
        }
        Contender::Mldsa44 => {
            let mut pks = vec![vec![0u8; pk_b]; POOL_SIZE];
            let mut sks = vec![vec![0u8; sk_b]; POOL_SIZE];
            for i in 0..POOL_SIZE {
                unsafe {
                    assert_eq!(bench_mldsa44_keygen(pks[i].as_mut_ptr(), sks[i].as_mut_ptr(), seeds[i].as_ptr()), 0);
                }
            }
            let mut sig_buf = vec![0u8; sig_b];
            let mut pk_buf = vec![0u8; pk_b];
            let mut sk_buf = vec![0u8; sk_b];

            // Warmup
            for i in 0..8 {
                unsafe {
                    assert_eq!(
                        bench_mldsa44_sign(
                            sig_buf.as_mut_ptr(),
                            b"warmup".as_ptr(),
                            6,
                            BENCH_CTX_BYTES.as_ptr(),
                            BENCH_CTX_BYTES.len(),
                            rnds[i % POOL_SIZE].as_ptr(),
                            sks[i % POOL_SIZE].as_ptr(),
                        ),
                        0
                    );
                    assert_eq!(
                        bench_mldsa44_verify(
                            sig_buf.as_ptr(),
                            b"warmup".as_ptr(),
                            6,
                            BENCH_CTX_BYTES.as_ptr(),
                            BENCH_CTX_BYTES.len(),
                            pks[i % POOL_SIZE].as_ptr(),
                        ),
                        0
                    );
                }
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                unsafe {
                    assert_eq!(
                        bench_mldsa44_keygen(
                            black_box(pk_buf.as_mut_ptr()),
                            black_box(sk_buf.as_mut_ptr()),
                            black_box(s.as_ptr()),
                        ),
                        0
                    );
                }
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let mut sigs = vec![vec![0u8; sig_b]; POOL_SIZE];
                for i in 0..POOL_SIZE {
                    unsafe {
                        assert_eq!(
                            bench_mldsa44_sign(
                                sigs[i].as_mut_ptr(),
                                msg.as_ptr(),
                                msg.len(),
                                BENCH_CTX_BYTES.as_ptr(),
                                BENCH_CTX_BYTES.len(),
                                rnds[i].as_ptr(),
                                sks[i].as_ptr(),
                            ),
                            0
                        );
                        assert_eq!(
                            bench_mldsa44_verify(
                                sigs[i].as_ptr(),
                                msg.as_ptr(),
                                msg.len(),
                                BENCH_CTX_BYTES.as_ptr(),
                                BENCH_CTX_BYTES.len(),
                                pks[i].as_ptr(),
                            ),
                            0
                        );
                    }
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    unsafe {
                        assert_eq!(
                            bench_mldsa44_sign(
                                black_box(sig_buf.as_mut_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                BENCH_CTX_BYTES.as_ptr(),
                                BENCH_CTX_BYTES.len(),
                                rnds[idx].as_ptr(),
                                sks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    unsafe {
                        assert_eq!(
                            bench_mldsa44_verify(
                                black_box(sigs[idx].as_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                BENCH_CTX_BYTES.as_ptr(),
                                BENCH_CTX_BYTES.len(),
                                pks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_mldsa44_sign(
                                            black_box(sig_buf.as_mut_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            BENCH_CTX_BYTES.as_ptr(),
                                            BENCH_CTX_BYTES.len(),
                                            rnds[*idx].as_ptr(),
                                            sks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_mldsa44_verify(
                                            black_box(sigs[*idx].as_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            BENCH_CTX_BYTES.as_ptr(),
                                            BENCH_CTX_BYTES.len(),
                                            pks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::Mldsa44Vg => {
            let sks: Vec<VgSk44> = seeds.iter().map(|s| VgSk44::from_seed(s).unwrap()).collect();
            // Every timed verify starts from the verifying key's bytes, as every contender's does.
            let vks: Vec<[u8; 1312]> = sks.iter().map(|s| *s.verifying_key().as_bytes()).collect();

            // Warmup
            for i in 0..8 {
                let s = sks[i].sign_deterministic(b"warmup", BENCH_CTX_BYTES).unwrap();
                VgVk44::from_bytes(&vks[i]).verify(b"warmup", BENCH_CTX_BYTES, &s).unwrap();
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(VgSk44::from_seed(black_box(s)).unwrap());
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; 2420]> = sks
                    .iter()
                    .map(|sk| sk.sign_deterministic(&msg, BENCH_CTX_BYTES).unwrap())
                    .collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    VgVk44::from_bytes(vk).verify(&msg, BENCH_CTX_BYTES, sig).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign_deterministic(black_box(&msg), BENCH_CTX_BYTES).unwrap());
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(VgVk44::from_bytes(&vks[idx]).verify(black_box(&msg), BENCH_CTX_BYTES, black_box(&sigs[idx]))).is_ok());
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].sign_deterministic(black_box(&msg), BENCH_CTX_BYTES).unwrap());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(VgVk44::from_bytes(&vks[*idx]).verify(black_box(&msg), BENCH_CTX_BYTES, black_box(&sigs[*idx]))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::FaestEm128s => {
            let mut pks = vec![vec![0u8; pk_b]; POOL_SIZE];
            let mut sks = vec![vec![0u8; sk_b]; POOL_SIZE];
            for i in 0..POOL_SIZE {
                unsafe {
                    assert_eq!(bench_faest_keygen(pks[i].as_mut_ptr(), sks[i].as_mut_ptr(), seeds[i].as_ptr()), 0);
                }
            }
            let mut sig_buf = vec![0u8; sig_b];
            let mut pk_buf = vec![0u8; pk_b];
            let mut sk_buf = vec![0u8; sk_b];

            // Warmup
            for i in 0..4 {
                unsafe {
                    assert_eq!(
                        bench_faest_sign(sig_buf.as_mut_ptr(), b"warmup".as_ptr(), 6, sks[i].as_ptr(), rnds[i].as_ptr(), 16),
                        0
                    );
                    assert_eq!(bench_faest_verify(sig_buf.as_ptr(), b"warmup".as_ptr(), 6, pks[i].as_ptr()), 0);
                }
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                unsafe {
                    assert_eq!(
                        bench_faest_keygen(
                            black_box(pk_buf.as_mut_ptr()),
                            black_box(sk_buf.as_mut_ptr()),
                            black_box(s.as_ptr()),
                        ),
                        0
                    );
                }
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let mut sigs = vec![vec![0u8; sig_b]; POOL_SIZE];
                for i in 0..POOL_SIZE {
                    unsafe {
                        assert_eq!(
                            bench_faest_sign(sigs[i].as_mut_ptr(), msg.as_ptr(), msg.len(), sks[i].as_ptr(), rnds[i].as_ptr(), 16),
                            0
                        );
                        assert_eq!(bench_faest_verify(sigs[i].as_ptr(), msg.as_ptr(), msg.len(), pks[i].as_ptr()), 0);
                    }
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    unsafe {
                        assert_eq!(
                            bench_faest_sign(
                                black_box(sig_buf.as_mut_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                sks[idx].as_ptr(),
                                rnds[idx].as_ptr(),
                                16,
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    unsafe {
                        assert_eq!(
                            bench_faest_verify(black_box(sigs[idx].as_ptr()), black_box(msg.as_ptr()), msg.len(), pks[idx].as_ptr()),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_faest_sign(
                                            black_box(sig_buf.as_mut_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            sks[*idx].as_ptr(),
                                            rnds[*idx].as_ptr(),
                                            16,
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_faest_verify(
                                            black_box(sigs[*idx].as_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            pks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::SlhDsaSha2_128s => {
            let seed_b = unsafe { bench_slhdsa_seed_bytes() };
            let seeds48: Vec<Vec<u8>> = (0..POOL_SIZE)
                .map(|i| {
                    let s32 = make_seed(i);
                    let mut v = vec![0u8; seed_b];
                    v[..32].copy_from_slice(&s32);
                    v[32..].copy_from_slice(&s32[..seed_b - 32]);
                    v
                })
                .collect();
            let mut pks = vec![vec![0u8; pk_b]; POOL_SIZE];
            let mut sks = vec![vec![0u8; sk_b]; POOL_SIZE];
            for i in 0..POOL_SIZE {
                unsafe {
                    assert_eq!(bench_slhdsa_keygen(pks[i].as_mut_ptr(), sks[i].as_mut_ptr(), seeds48[i].as_ptr()), 0);
                }
            }
            let mut sig_buf = vec![0u8; sig_b];
            let mut pk_buf = vec![0u8; pk_b];
            let mut sk_buf = vec![0u8; sk_b];

            // Warmup (2 calls since SLH-DSA-128s sign is ~50-100ms)
            for i in 0..2 {
                unsafe {
                    assert_eq!(bench_slhdsa_sign(sig_buf.as_mut_ptr(), b"warmup".as_ptr(), 6, sks[i].as_ptr()), 0);
                    assert_eq!(bench_slhdsa_verify(sig_buf.as_ptr(), b"warmup".as_ptr(), 6, pks[i].as_ptr()), 0);
                }
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds48[ki % POOL_SIZE];
                ki += 1;
                unsafe {
                    assert_eq!(
                        bench_slhdsa_keygen(
                            black_box(pk_buf.as_mut_ptr()),
                            black_box(sk_buf.as_mut_ptr()),
                            black_box(s.as_ptr()),
                        ),
                        0
                    );
                }
            });
            emit_batches(c.key(), "keygen", "seed", seed_b, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                // Generate 4 distinct valid sigs for verify pool (fast, ~0.2s)
                let vpool = 4usize;
                let mut sigs = vec![vec![0u8; sig_b]; vpool];
                for i in 0..vpool {
                    unsafe {
                        assert_eq!(bench_slhdsa_sign(sigs[i].as_mut_ptr(), msg.as_ptr(), msg.len(), sks[i].as_ptr()), 0);
                        assert_eq!(bench_slhdsa_verify(sigs[i].as_ptr(), msg.as_ptr(), msg.len(), pks[i].as_ptr()), 0);
                    }
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    unsafe {
                        assert_eq!(
                            bench_slhdsa_sign(
                                black_box(sig_buf.as_mut_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                sks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % vpool;
                    vi += 1;
                    unsafe {
                        assert_eq!(
                            bench_slhdsa_verify(
                                black_box(sigs[idx].as_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                pks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    // Cap sign_idle to 4 batches for SLH-DSA (~400ms total) so round stays fast
                    let s_idle_n = idle_batches.min(4);
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..s_idle_n)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_slhdsa_sign(
                                            black_box(sig_buf.as_mut_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            sks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % vpool;
                                    ivi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_slhdsa_verify(
                                            black_box(sigs[*idx].as_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            pks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BonsaiRegular | Contender::BonsaiCustody => {
            let mode = if c == Contender::BonsaiCustody {
                BonsaiMode::Custody
            } else {
                BonsaiMode::Regular
            };
            let kpool = if mode == BonsaiMode::Custody { 2usize } else { 4usize };
            let bseeds: Vec<([u8; 20], [u8; 20], [u8; 20])> = (0..POOL_SIZE).map(make_bonsai_seeds).collect();
            let sks: Vec<BonsaiSk> = bseeds[..kpool]
                .iter()
                .map(|&(a, b, d)| BonsaiSk::from_seeds(mode, a, b, d))
                .collect();
            let pks: Vec<[u8; BONSAI_PK_BYTES]> = sks.iter().map(BonsaiSk::public_key).collect();

            // Warmup
            {
                let s = sks[0].sign(b"warmup");
                assert!(bonsai_verify(&pks[0], b"warmup", &s));
            }

            let kg_batches = if mode == BonsaiMode::Custody { batches.min(3) } else { batches };
            let mut ki = 0usize;
            let b = clocks::measure(kg_batches, batch_ns, || {
                let (a, b_s, d) = bseeds[ki % POOL_SIZE];
                ki += 1;
                black_box(BonsaiSk::from_seeds(mode, black_box(a), black_box(b_s), black_box(d)));
            });
            emit_batches(c.key(), "keygen", "seed", 60, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let vpool = if mode == BonsaiMode::Regular && len >= 16 * 1_048_576 {
                    1usize
                } else if mode == BonsaiMode::Regular && len >= 1_048_576 {
                    2usize
                } else {
                    kpool
                };
                let sigs: Vec<[u8; BONSAI_SIG_BYTES]> = sks[..vpool].iter().map(|sk| sk.sign(&msg)).collect();
                for (pk, sig) in pks[..vpool].iter().zip(sigs.iter()) {
                    assert!(bonsai_verify(pk, &msg, sig));
                }

                let sign_batches = if mode == BonsaiMode::Regular && len >= 16 * 1_048_576 {
                    batches.min(2)
                } else if mode == BonsaiMode::Custody || (mode == BonsaiMode::Regular && len >= 1_048_576) {
                    batches.min(4)
                } else {
                    batches
                };
                let mut si = 0usize;
                let sb = clocks::measure(sign_batches, batch_ns, || {
                    let sk = &sks[si % kpool];
                    si += 1;
                    black_box(sk.sign(black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % vpool;
                    vi += 1;
                    assert!(black_box(bonsai_verify(black_box(&pks[idx]), black_box(&msg), black_box(&sigs[idx]))));
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let s_idle_n = idle_batches.min(4);
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..s_idle_n)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % kpool;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].sign(black_box(&msg)));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % vpool;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert!(black_box(bonsai_verify(
                                        black_box(&pks[*idx]),
                                        black_box(&msg),
                                        black_box(&sigs[*idx]),
                                    )));
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::Ed25519
        | Contender::EcdsaP256
        | Contender::EcdsaSecp256k1
        | Contender::Rsa2048
        | Contender::Ed25519Vg
        | Contender::EcdsaP256Vg
        | Contender::EcdsaSecp256k1Vg
        | Contender::Rsa2048Vg => {
            with_pooled(c, &mut |s| run_pooled(c.key(), s, batches, batch_ns, idle_batches, sizes, sk_b));
        }
        Contender::LeanSphincs => {
            let kpool = 4usize;
            let sks: Vec<LeanSigner> = seeds[..kpool].iter().map(|s| LeanSigner::from_seed(s).unwrap()).collect();
            let pks: Vec<[u8; LEAN_PK_BYTES]> = sks.iter().map(LeanSigner::public_key).collect();

            // Warmup
            {
                let m = lean_message(b"warmup");
                let s = sks[0].sign(&m).unwrap();
                assert_eq!(lean_verify(&pks[0], &m, &s), Ok(true));
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(LeanSigner::from_seed(black_box(s)).unwrap());
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Vec<u8>> = sks.iter().map(|sk| sk.sign(&lean_message(&msg)).unwrap()).collect();
                for (pk, sig) in pks.iter().zip(sigs.iter()) {
                    assert_eq!(lean_verify(pk, &lean_message(&msg), sig), Ok(true));
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % kpool];
                    si += 1;
                    black_box(sk.sign(&lean_message(black_box(&msg))).unwrap());
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % kpool;
                    vi += 1;
                    assert_eq!(
                        black_box(lean_verify(black_box(&pks[idx]), &lean_message(black_box(&msg)), black_box(&sigs[idx]))),
                        Ok(true)
                    );
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let s_idle_n = idle_batches.min(4);
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..s_idle_n)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % kpool;
                                    isi += 1;
                                },
                                |idx| {
                                    black_box(sks[*idx].sign(&lean_message(black_box(&msg))).unwrap());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % kpool;
                                    ivi += 1;
                                },
                                |idx| {
                                    assert_eq!(
                                        black_box(lean_verify(
                                            black_box(&pks[*idx]),
                                            &lean_message(black_box(&msg)),
                                            black_box(&sigs[*idx]),
                                        )),
                                        Ok(true)
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::SlhDsaSha2_128f => {
            let seed_b = unsafe { bench_slhdsa128f_seed_bytes() };
            let seeds48: Vec<Vec<u8>> = (0..POOL_SIZE)
                .map(|i| {
                    let s32 = make_seed(i);
                    let mut v = vec![0u8; seed_b];
                    v[..32].copy_from_slice(&s32);
                    v[32..].copy_from_slice(&s32[..seed_b - 32]);
                    v
                })
                .collect();
            let mut pks = vec![vec![0u8; pk_b]; POOL_SIZE];
            let mut sks = vec![vec![0u8; sk_b]; POOL_SIZE];
            for i in 0..POOL_SIZE {
                unsafe {
                    assert_eq!(bench_slhdsa128f_keygen(pks[i].as_mut_ptr(), sks[i].as_mut_ptr(), seeds48[i].as_ptr()), 0);
                }
            }
            let mut sig_buf = vec![0u8; sig_b];
            let mut pk_buf = vec![0u8; pk_b];
            let mut sk_buf = vec![0u8; sk_b];

            for i in 0..4 {
                unsafe {
                    assert_eq!(bench_slhdsa128f_sign(sig_buf.as_mut_ptr(), b"warmup".as_ptr(), 6, sks[i].as_ptr()), 0);
                    assert_eq!(bench_slhdsa128f_verify(sig_buf.as_ptr(), b"warmup".as_ptr(), 6, pks[i].as_ptr()), 0);
                }
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds48[ki % POOL_SIZE];
                ki += 1;
                unsafe {
                    assert_eq!(
                        bench_slhdsa128f_keygen(
                            black_box(pk_buf.as_mut_ptr()),
                            black_box(sk_buf.as_mut_ptr()),
                            black_box(s.as_ptr()),
                        ),
                        0
                    );
                }
            });
            emit_batches(c.key(), "keygen", "seed", seed_b, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let vpool = 8usize;
                let mut sigs = vec![vec![0u8; sig_b]; vpool];
                for i in 0..vpool {
                    unsafe {
                        assert_eq!(bench_slhdsa128f_sign(sigs[i].as_mut_ptr(), msg.as_ptr(), msg.len(), sks[i].as_ptr()), 0);
                        assert_eq!(bench_slhdsa128f_verify(sigs[i].as_ptr(), msg.as_ptr(), msg.len(), pks[i].as_ptr()), 0);
                    }
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    unsafe {
                        assert_eq!(
                            bench_slhdsa128f_sign(
                                black_box(sig_buf.as_mut_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                sks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % vpool;
                    vi += 1;
                    unsafe {
                        assert_eq!(
                            bench_slhdsa128f_verify(
                                black_box(sigs[idx].as_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                pks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_slhdsa128f_sign(
                                            black_box(sig_buf.as_mut_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            sks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % vpool;
                                    ivi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_slhdsa128f_verify(
                                            black_box(sigs[*idx].as_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            pks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::FnDsa512 => {
            let mut pks = vec![vec![0u8; pk_b]; POOL_SIZE];
            let mut sks = vec![vec![0u8; sk_b]; POOL_SIZE];
            unsafe {
                bench_fndsa512_seed(0x464e_4453_4135_3132);
            }
            for i in 0..POOL_SIZE {
                unsafe {
                    assert_eq!(bench_fndsa512_keygen(pks[i].as_mut_ptr(), sks[i].as_mut_ptr()), 0);
                }
            }
            let mut sig_buf = vec![0u8; sig_b];
            let mut pk_buf = vec![0u8; pk_b];
            let mut sk_buf = vec![0u8; sk_b];

            for i in 0..8 {
                unsafe {
                    assert_eq!(bench_fndsa512_sign(sig_buf.as_mut_ptr(), b"warmup".as_ptr(), 6, sks[i].as_ptr()), 0);
                    assert_eq!(bench_fndsa512_verify(sig_buf.as_ptr(), b"warmup".as_ptr(), 6, pks[i].as_ptr()), 0);
                }
            }

            let b = clocks::measure(batches, batch_ns, || unsafe {
                assert_eq!(
                    bench_fndsa512_keygen(black_box(pk_buf.as_mut_ptr()), black_box(sk_buf.as_mut_ptr())),
                    0
                );
            });
            emit_batches(c.key(), "keygen", "seed", 48, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let mut sigs = vec![vec![0u8; sig_b]; POOL_SIZE];
                for i in 0..POOL_SIZE {
                    unsafe {
                        assert_eq!(bench_fndsa512_sign(sigs[i].as_mut_ptr(), msg.as_ptr(), msg.len(), sks[i].as_ptr()), 0);
                        assert_eq!(bench_fndsa512_verify(sigs[i].as_ptr(), msg.as_ptr(), msg.len(), pks[i].as_ptr()), 0);
                    }
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    unsafe {
                        assert_eq!(
                            bench_fndsa512_sign(
                                black_box(sig_buf.as_mut_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                sks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    unsafe {
                        assert_eq!(
                            bench_fndsa512_verify(
                                black_box(sigs[idx].as_ptr()),
                                black_box(msg.as_ptr()),
                                msg.len(),
                                pks[idx].as_ptr(),
                            ),
                            0
                        );
                    }
                });
                emit_batches(c.key(), "verify", label, len, &vb);

                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = isi % POOL_SIZE;
                                    isi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_fndsa512_sign(
                                            black_box(sig_buf.as_mut_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            sks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);

                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches)
                        .map(|_| {
                            clocks::measure_after_gaps_prepared(
                                1,
                                clocks::Gap::Idle,
                                5_000_000,
                                &mut idx_slot,
                                |slot| {
                                    *slot = ivi % POOL_SIZE;
                                    ivi += 1;
                                },
                                |idx| unsafe {
                                    assert_eq!(
                                        bench_fndsa512_verify(
                                            black_box(sigs[*idx].as_ptr()),
                                            black_box(msg.as_ptr()),
                                            msg.len(),
                                            pks[*idx].as_ptr(),
                                        ),
                                        0
                                    );
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut contender: Option<Contender> = None;
    let mut self_test = false;
    let mut when_quiet = false;
    let mut batches = 8usize;
    let mut batch_ms = 120u64;
    let mut idle_batches = 12usize;
    let mut layout_pad = 0usize;
    let mut sign_p99_n = 250usize;
    let mut fast_sizes = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--self-test" => self_test = true,
            "--profile-0x63" => {
                opt0x63::profile_0x63();
                return;
            }
            "--when-quiet" => when_quiet = true,
            "--sizes-fast" => fast_sizes = true,
            "--contender" => {
                i += 1;
                contender = Some(Contender::from_str(&args[i]));
            }
            "--batches" => {
                i += 1;
                batches = args[i].parse().unwrap();
            }
            "--batch-ms" => {
                i += 1;
                batch_ms = args[i].parse().unwrap();
            }
            "--idle-batches" => {
                i += 1;
                idle_batches = args[i].parse().unwrap();
            }
            "--layout-pad" => {
                i += 1;
                layout_pad = args[i].parse().unwrap();
            }
            "--sign-p99" => {
                i += 1;
                sign_p99_n = args[i].parse().unwrap();
            }
            other => panic!("unknown arg: {other}"),
        }
        i += 1;
    }

    if self_test {
        self_test_all();
        return;
    }

    let c = contender.expect(
        "pass --contender blincs_0x60|bonsai_regular|bonsai_custody|leansphincs|ed25519|ecdsa_p256|ecdsa_secp256k1|rsa2048|ed25519_vg|ecdsa_p256_vg|ecdsa_secp256k1_vg|rsa2048_vg|mldsa44|mldsa44_vg|fndsa512|faest_em_128s|slh_dsa_sha2_128s|slh_dsa_sha2_128f or --self-test",
    );
    if when_quiet {
        clocks::load::wait_until_quiet().expect("machine did not become quiet");
    }
    run_contender(c, batches, batch_ms, idle_batches, layout_pad, sign_p99_n, fast_sizes);
}
