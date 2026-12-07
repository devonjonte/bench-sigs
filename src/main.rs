//! Head-to-head single-core benchmark: Signet BLINCS-128-0x5F vs Bonsai (Regular & Custody) vs leanSPHINCS vs pre-quantum Ed25519, ECDSA and RSA-2048 vs SLH-DSA-SHA2-128s/128f vs ML-DSA-44 vs FN-DSA-512 vs FAEST-EM-128s.
//! Uses bench-hashes' `clocks` crate (wall time + core cycles + instructions + cache misses + load/power).

#[allow(dead_code)]
mod blincs_bt;

use blincs_bt::scheme_0x5f::{Keypair0x5f, SIG_PAR_LEN, SignScratch0x5f, verify_par};
use blincs_bt::scheme_0x60_h15::{Keypair0x60H15, SIG_LEN_H15, Scratch0x60H15, verify_0x60_h15};
use blincs_bt::scheme_4ary::{
    P3_K12_OPT, P4_D4_F16, P4_D4_FAST, P4_F16, P4_F18, P4_K12, P4_Q30_F16, P4_Q30_K12, P4_Q30_K18,
    Turbo4Keypair, Turbo4Params, Turbo4Scratch, verify_turbo4,
};
use blincs_bt::scheme_opt2::{
    Opt2Keypair, Opt2Params, Opt2Scratch, P_OPT1_16, P_OPT2_15, P_OPT2_16, verify_opt2,
};
use blincs_bt::scheme_chunk::{
    Keypair5fChunk, SIG_5F_CHUNK_LEN, SignScratch5fChunk, TURBO_C_D4_FAST, TURBO_C_FORS16,
    TURBO_C_FORS18, TURBO_C_Q30, TURBO_C_Q30_FAST, TurboChunkKeypair, TurboChunkParams,
    TurboChunkScratch, verify_5f_chunk, verify_turbo_chunk,
};
use blincs_bt::scheme_split::{
    Keypair5fSplit, SIG_5F_SPLIT_LEN, SignScratch5fSplit, TURBO_S_D4_FAST, TURBO_S_FORS18,
    TURBO_S_FORS18_S64_W0, TURBO_S_Q30, TURBO_S_Q30_S64, TURBO_S_Q30_S64_W0, TurboSplitKeypair,
    TurboSplitParams, TurboSplitScratch, verify_5f_split, verify_turbo_split,
};
use blincs_bt::scheme_turbo::{
    TURBO_D3_FORS16_S66, TURBO_D3_FORS18_S66, TURBO_D3_Q30, TURBO_D3_Q30_FAST, TURBO_D4_FAST,
    TurboKeypair, TurboParams, TurboSignScratch, verify_turbo,
};
use signet::{Context, IMPRINT_LEN, Imprint, Randomness, SEED_LEN, SIGNET_ID_LEN, Signet, SignetId};
use leansphincs_layered::{PUB_KEY_SIZE as LEAN_PK_BYTES, SIG_SIZE as LEAN_SIG_BYTES, Signer as LeanSigner, verify as lean_verify};
use ring::signature::KeyPair as _;
use std::env;
use std::fs;
use std::hint::black_box;
use std::process;
use verified_garbage::mldsa44::{SigningKey44 as VgSk44, VerifyingKey44 as VgVk44};
use zpq_blake2_160::{KeyMode as BonsaiMode, PUBLIC_KEY_BYTES as BONSAI_PK_BYTES, SIGNATURE_BYTES as BONSAI_SIG_BYTES, SigningKey as BonsaiSk, verify as bonsai_verify};

const BENCH_CTX_BYTES: &[u8] = b"sig-bench v1";
const BENCH_CTX: Context<'static> = Context::new(BENCH_CTX_BYTES);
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
    Signet,
    Blincs0x5fPar,
    BlincsTurboFors,
    BlincsTurboForsBulk,
    BlincsTurboFors16,
    BlincsTurboQ30,
    BlincsTurboQ30Fast,
    BlincsTurboD4Fast,
    Blincs0x5fChunk,
    BlincsTcFors18,
    BlincsTcFors16,
    BlincsTcQ30,
    BlincsTcQ30Fast,
    BlincsTcD4Fast,
    Blincs0x5fSplit,
    BlincsTsFors18,
    BlincsTsQ30,
    BlincsTsQ30S64,
    BlincsTsQ30W0,
    BlincsTsF18W0,
    BlincsTsD4Fast,
    Blincs4aD4Fast,
    Blincs4aD4F16,
    Blincs4aF16,
    Blincs4aK12,
    Blincs4aF18,
    Blincs4aQ30F16,
    Blincs4aQ30K12,
    Blincs4aQ30K18,
    Blincs3aK12Opt,
    BlincsOpt2_16,
    BlincsOpt2_15,
    BlincsOpt1_16,
    Blincs0x60,
    Blincs0x60Stream,
    Blincs0x60H15,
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
            "signet" => Self::Signet,
            "blincs_0x5f_par" => Self::Blincs0x5fPar,
            "blincs_turbo_fors" => Self::BlincsTurboFors,
            "blincs_turbo_fors_bulk" => Self::BlincsTurboForsBulk,
            "blincs_turbo_fors16" => Self::BlincsTurboFors16,
            "blincs_turbo_q30" => Self::BlincsTurboQ30,
            "blincs_turbo_q30_fast" => Self::BlincsTurboQ30Fast,
            "blincs_turbo_d4_fast" => Self::BlincsTurboD4Fast,
            "blincs_0x5f_chunk" => Self::Blincs0x5fChunk,
            "blincs_tc_fors18" => Self::BlincsTcFors18,
            "blincs_tc_fors16" => Self::BlincsTcFors16,
            "blincs_tc_q30" => Self::BlincsTcQ30,
            "blincs_tc_q30_fast" => Self::BlincsTcQ30Fast,
            "blincs_tc_d4_fast" => Self::BlincsTcD4Fast,
            "blincs_0x5f_split" => Self::Blincs0x5fSplit,
            "blincs_ts_fors18" => Self::BlincsTsFors18,
            "blincs_ts_q30" => Self::BlincsTsQ30,
            "blincs_ts_q30_s64" => Self::BlincsTsQ30S64,
            "blincs_ts_q30_w0" => Self::BlincsTsQ30W0,
            "blincs_ts_f18_w0" => Self::BlincsTsF18W0,
            "blincs_ts_d4_fast" => Self::BlincsTsD4Fast,
            "blincs_4a_d4_fast" => Self::Blincs4aD4Fast,
            "blincs_4a_d4_f16" => Self::Blincs4aD4F16,
            "blincs_4a_f16" => Self::Blincs4aF16,
            "blincs_4a_k12" => Self::Blincs4aK12,
            "blincs_4a_f18" => Self::Blincs4aF18,
            "blincs_4a_q30_f16" => Self::Blincs4aQ30F16,
            "blincs_4a_q30_k12" => Self::Blincs4aQ30K12,
            "blincs_4a_q30_k18" => Self::Blincs4aQ30K18,
            "blincs_3a_k12_opt" => Self::Blincs3aK12Opt,
            "blincs_opt2_16" => Self::BlincsOpt2_16,
            "blincs_opt2_15" => Self::BlincsOpt2_15,
            "blincs_opt1_16" => Self::BlincsOpt1_16,
            "blincs_0x60" => Self::Blincs0x60,
            "blincs_0x60_stream" => Self::Blincs0x60Stream,
            "blincs_0x60_h15" => Self::Blincs0x60H15,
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
            Self::Signet => "signet",
            Self::Blincs0x5fPar => "blincs_0x5f_par",
            Self::BlincsTurboFors => "blincs_turbo_fors",
            Self::BlincsTurboForsBulk => "blincs_turbo_fors_bulk",
            Self::BlincsTurboFors16 => "blincs_turbo_fors16",
            Self::BlincsTurboQ30 => "blincs_turbo_q30",
            Self::BlincsTurboQ30Fast => "blincs_turbo_q30_fast",
            Self::BlincsTurboD4Fast => "blincs_turbo_d4_fast",
            Self::Blincs0x5fChunk => "blincs_0x5f_chunk",
            Self::BlincsTcFors18 => "blincs_tc_fors18",
            Self::BlincsTcFors16 => "blincs_tc_fors16",
            Self::BlincsTcQ30 => "blincs_tc_q30",
            Self::BlincsTcQ30Fast => "blincs_tc_q30_fast",
            Self::BlincsTcD4Fast => "blincs_tc_d4_fast",
            Self::Blincs0x5fSplit => "blincs_0x5f_split",
            Self::BlincsTsFors18 => "blincs_ts_fors18",
            Self::BlincsTsQ30 => "blincs_ts_q30",
            Self::BlincsTsQ30S64 => "blincs_ts_q30_s64",
            Self::BlincsTsQ30W0 => "blincs_ts_q30_w0",
            Self::BlincsTsF18W0 => "blincs_ts_f18_w0",
            Self::BlincsTsD4Fast => "blincs_ts_d4_fast",
            Self::Blincs4aD4Fast => "blincs_4a_d4_fast",
            Self::Blincs4aD4F16 => "blincs_4a_d4_f16",
            Self::Blincs4aF16 => "blincs_4a_f16",
            Self::Blincs4aK12 => "blincs_4a_k12",
            Self::Blincs4aF18 => "blincs_4a_f18",
            Self::Blincs4aQ30F16 => "blincs_4a_q30_f16",
            Self::Blincs4aQ30K12 => "blincs_4a_q30_k12",
            Self::Blincs4aQ30K18 => "blincs_4a_q30_k18",
            Self::Blincs3aK12Opt => "blincs_3a_k12_opt",
            Self::BlincsOpt2_16 => "blincs_opt2_16",
            Self::BlincsOpt2_15 => "blincs_opt2_15",
            Self::BlincsOpt1_16 => "blincs_opt1_16",
            Self::Blincs0x60 => "blincs_0x60",
            Self::Blincs0x60Stream => "blincs_0x60_stream",
            Self::Blincs0x60H15 => "blincs_0x60_h15",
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
            Self::Signet => (
                "https://github.com/devonjonte/signet",
                "0.1.0 (BLINCS-128-0x5F, exp/blincs-q10a)",
                "affcdefea3e8c983fa052c181da67c20663aecef",
                "ed0837a335f5471b00e66715199102ba497fd08af0e90a648491a0300b854d61",
            ),
            Self::Blincs0x5fPar
            | Self::BlincsTurboFors
            | Self::BlincsTurboForsBulk
            | Self::BlincsTurboFors16
            | Self::BlincsTurboQ30
            | Self::BlincsTurboQ30Fast
            | Self::BlincsTurboD4Fast
            | Self::Blincs0x5fChunk
            | Self::BlincsTcFors18
            | Self::BlincsTcFors16
            | Self::BlincsTcQ30
            | Self::BlincsTcQ30Fast
            | Self::BlincsTcD4Fast
            | Self::Blincs0x5fSplit
            | Self::BlincsTsFors18
            | Self::BlincsTsQ30
            | Self::BlincsTsQ30S64
            | Self::BlincsTsQ30W0
            | Self::BlincsTsF18W0
            | Self::BlincsTsD4Fast
            | Self::Blincs4aD4Fast
            | Self::Blincs4aD4F16
            | Self::Blincs4aF16
            | Self::Blincs4aK12
            | Self::Blincs4aF18
            | Self::Blincs4aQ30F16
            | Self::Blincs4aQ30K12
            | Self::Blincs4aQ30K18
            | Self::Blincs3aK12Opt
            | Self::BlincsOpt2_16
            | Self::BlincsOpt2_15
            | Self::BlincsOpt1_16
            | Self::Blincs0x60H15 => (
                "https://github.com/devonjonte/bench-sigs",
                "exp/blincs-breakthrough (Z3-proved counter-tweak BLAKE3 70aaee31)",
                "0000000000000000000000000000000000000000",
                "0000000000000000000000000000000000000000000000000000000000000000",
            ),
            Self::Blincs0x60 | Self::Blincs0x60Stream => (
                "https://github.com/devonjonte/signet",
                "0.1.0 (BLINCS-128-0x60, feat/blincs-128-0x60)",
                "15dff53f838c5ec61e90725989c02c3c48ff80fd",
                "0000000000000000000000000000000000000000000000000000000000000000",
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
            Self::Signet => (SIGNET_ID_LEN, SEED_LEN, IMPRINT_LEN),
            Self::Blincs0x5fPar => (32, 32, SIG_PAR_LEN),
            Self::BlincsTurboFors | Self::BlincsTurboForsBulk => (32, 32, TURBO_D3_FORS18_S66.sig_bytes()),
            Self::BlincsTurboFors16 => (32, 32, TURBO_D3_FORS16_S66.sig_bytes()),
            Self::BlincsTurboQ30 => (32, 32, TURBO_D3_Q30.sig_bytes()),
            Self::BlincsTurboQ30Fast => (32, 32, TURBO_D3_Q30_FAST.sig_bytes()),
            Self::BlincsTurboD4Fast => (32, 32, TURBO_D4_FAST.sig_bytes()),
            Self::Blincs0x5fChunk => (32, 32, SIG_5F_CHUNK_LEN),
            Self::BlincsTcFors18 => (32, 32, TURBO_C_FORS18.sig_bytes()),
            Self::BlincsTcFors16 => (32, 32, TURBO_C_FORS16.sig_bytes()),
            Self::BlincsTcQ30 => (32, 32, TURBO_C_Q30.sig_bytes()),
            Self::BlincsTcQ30Fast => (32, 32, TURBO_C_Q30_FAST.sig_bytes()),
            Self::BlincsTcD4Fast => (32, 32, TURBO_C_D4_FAST.sig_bytes()),
            Self::Blincs0x5fSplit => (32, 32, SIG_5F_SPLIT_LEN),
            Self::BlincsTsFors18 => (32, 32, TURBO_S_FORS18.sig_bytes()),
            Self::BlincsTsQ30 => (32, 32, TURBO_S_Q30.sig_bytes()),
            Self::BlincsTsQ30S64 => (32, 32, TURBO_S_Q30_S64.sig_bytes()),
            Self::BlincsTsQ30W0 => (32, 32, TURBO_S_Q30_S64_W0.sig_bytes()),
            Self::BlincsTsF18W0 => (32, 32, TURBO_S_FORS18_S64_W0.sig_bytes()),
            Self::BlincsTsD4Fast => (32, 32, TURBO_S_D4_FAST.sig_bytes()),
            Self::Blincs4aD4Fast => (32, 32, P4_D4_FAST.sig_bytes()),
            Self::Blincs4aD4F16 => (32, 32, P4_D4_F16.sig_bytes()),
            Self::Blincs4aF16 => (32, 32, P4_F16.sig_bytes()),
            Self::Blincs4aK12 => (32, 32, P4_K12.sig_bytes()),
            Self::Blincs4aF18 => (32, 32, P4_F18.sig_bytes()),
            Self::Blincs4aQ30F16 => (32, 32, P4_Q30_F16.sig_bytes()),
            Self::Blincs4aQ30K12 => (32, 32, P4_Q30_K12.sig_bytes()),
            Self::Blincs4aQ30K18 => (32, 32, P4_Q30_K18.sig_bytes()),
            Self::Blincs3aK12Opt => (32, 32, P3_K12_OPT.sig_bytes()),
            Self::BlincsOpt2_16 => (32, 32, P_OPT2_16.sig_bytes()),
            Self::BlincsOpt2_15 => (32, 32, P_OPT2_15.sig_bytes()),
            Self::BlincsOpt1_16 => (32, 32, P_OPT1_16.sig_bytes()),
            Self::Blincs0x60 | Self::Blincs0x60Stream => (blincs::SIGNET_ID_LEN, blincs::SEED_LEN, blincs::IMPRINT_LEN),
            Self::Blincs0x60H15 => (32, 32, SIG_LEN_H15),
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
    let state = dir.join("signet.salt");
    Randomness::create(&state).unwrap();
    let rng = Randomness::initialize(&state).unwrap();

    let msg = make_msg(128);
    let mut bad_msg = msg.clone();
    bad_msg[0] ^= 1;
    let seed = make_seed(0);
    let rnd = make_seed(99);

    // 1. Signet
    {
        let (pk_b, sk_b, sig_b) = Contender::Signet.sizes();
        let sk = Signet::from_seed(&seed);
        let vk = SignetId::from_bytes(sk.id().as_bytes());
        let sig = sk.imprint(&rng, BENCH_CTX, &msg);
        vk.verify(BENCH_CTX, &msg, &sig).expect("signet verify ok");
        assert!(vk.verify(BENCH_CTX, &bad_msg, &sig).is_err(), "signet bad msg rejected");
        let mut bad_bytes = *sig.as_bytes();
        bad_bytes[0] ^= 1;
        let bad_sig = Imprint::try_from(bad_bytes.as_slice()).unwrap();
        assert!(vk.verify(BENCH_CTX, &msg, &bad_sig).is_err(), "signet bad sig rejected");
        eprintln!("SELF-TEST PASS: signet (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)", pk_b + sig_b);
    }

    // 1b. BLINCS Breakthrough prototypes (0x5f_par + BLINCS-Turbo)
    {
        blake3_servil_core::initialize();
        blincs_bt::hc8::ensure_init();
        let pad = blincs_bt::has_avx512();
        let mut sc5 = SignScratch0x5f::new();
        let kp5 = Keypair0x5f::from_seed(&seed);
        let (_, sp) = kp5.sign(&msg, &rnd, &mut sc5);
        assert!(verify_par(&kp5.pk_bytes, &msg, &sp, false, pad), "0x5f_par verify ok");
        assert!(!verify_par(&kp5.pk_bytes, &bad_msg, &sp, false, pad), "0x5f_par bad msg");
        let mut bad_sp = sp; bad_sp[SIG_PAR_LEN - 1] ^= 1;
        assert!(!verify_par(&kp5.pk_bytes, &msg, &bad_sp, false, pad), "0x5f_par bad ckpt");
        eprintln!("SELF-TEST PASS: blincs_0x5f_par (pk=32 B, sig={SIG_PAR_LEN} B)");

        let mut sct = TurboSignScratch::new();
        for p in [TURBO_D3_FORS18_S66, TURBO_D3_FORS16_S66, TURBO_D3_Q30, TURBO_D3_Q30_FAST, TURBO_D4_FAST] {
            let kp = TurboKeypair::from_seed(p, &seed);
            let sig = kp.sign(&msg, &rnd, &mut sct);
            assert_eq!(sig.len(), p.sig_bytes());
            assert!(verify_turbo(&p, &kp.pk_bytes, &msg, &sig, false, pad), "{} verify ok", p.name);
            assert!(verify_turbo(&p, &kp.pk_bytes, &msg, &sig, true, pad), "{} bulk verify ok", p.name);
            assert!(!verify_turbo(&p, &kp.pk_bytes, &bad_msg, &sig, false, pad), "{} bad msg", p.name);
            let mut bad_sig = sig.clone(); bad_sig[sig.len() - 1] ^= 1;
            assert!(!verify_turbo(&p, &kp.pk_bytes, &msg, &bad_sig, false, pad), "{} bad ckpt", p.name);
            eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", p.name, p.sig_bytes());
        }

        let mut sc5c = SignScratch5fChunk::new();
        let kp5c = Keypair5fChunk::from_seed(&seed);
        let spc = kp5c.sign(&msg, &rnd, &mut sc5c);
        assert!(verify_5f_chunk(&kp5c.pk_bytes, &msg, &spc, pad), "0x5f_chunk verify ok");
        assert!(!verify_5f_chunk(&kp5c.pk_bytes, &bad_msg, &spc, pad), "0x5f_chunk bad msg");
        let mut bad_spc = spc; bad_spc[SIG_5F_CHUNK_LEN - 1] ^= 1;
        assert!(!verify_5f_chunk(&kp5c.pk_bytes, &msg, &bad_spc, pad), "0x5f_chunk bad ckpt");
        eprintln!("SELF-TEST PASS: blincs_0x5f_chunk (pk=32 B, sig={SIG_5F_CHUNK_LEN} B)");

        let mut sctc = TurboChunkScratch::new();
        for p in [TURBO_C_FORS18, TURBO_C_FORS16, TURBO_C_Q30, TURBO_C_Q30_FAST, TURBO_C_D4_FAST] {
            let kp = TurboChunkKeypair::from_seed(p, &seed);
            let sig = kp.sign(&msg, &rnd, &mut sctc);
            assert_eq!(sig.len(), p.sig_bytes());
            assert!(verify_turbo_chunk(&p, &kp.pk_bytes, &msg, &sig, pad), "{} verify ok", p.name);
            assert!(!verify_turbo_chunk(&p, &kp.pk_bytes, &bad_msg, &sig, pad), "{} bad msg", p.name);
            let mut bad_sig = sig.clone(); bad_sig[sig.len() - 1] ^= 1;
            assert!(!verify_turbo_chunk(&p, &kp.pk_bytes, &msg, &bad_sig, pad), "{} bad ckpt", p.name);
            eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", p.name, p.sig_bytes());
        }

        let mut sc5s = SignScratch5fSplit::new();
        let kp5s = Keypair5fSplit::from_seed(&seed);
        let sps = kp5s.sign(&msg, &rnd, &mut sc5s);
        assert!(verify_5f_split(&kp5s.pk_bytes, &msg, &sps, pad), "0x5f_split verify ok");
        assert!(!verify_5f_split(&kp5s.pk_bytes, &bad_msg, &sps, pad), "0x5f_split bad msg");
        let mut bad_sps = sps; bad_sps[SIG_5F_SPLIT_LEN - 1] ^= 1;
        assert!(!verify_5f_split(&kp5s.pk_bytes, &msg, &bad_sps, pad), "0x5f_split bad ckpt");
        eprintln!("SELF-TEST PASS: blincs_0x5f_split (pk=32 B, sig={SIG_5F_SPLIT_LEN} B)");

        let mut scts = TurboSplitScratch::new();
        for p in [TURBO_S_FORS18, TURBO_S_Q30, TURBO_S_Q30_S64, TURBO_S_Q30_S64_W0, TURBO_S_FORS18_S64_W0, TURBO_S_D4_FAST] {
            let kp = TurboSplitKeypair::from_seed(p, &seed);
            let sig = kp.sign(&msg, &rnd, &mut scts);
            assert_eq!(sig.len(), p.sig_bytes());
            assert!(verify_turbo_split(&p, &kp.pk_bytes, &msg, &sig, pad), "{} verify ok", p.name);
            assert!(!verify_turbo_split(&p, &kp.pk_bytes, &bad_msg, &sig, pad), "{} bad msg", p.name);
            let mut bad_sig = sig.clone(); bad_sig[sig.len() - 1] ^= 1;
            assert!(!verify_turbo_split(&p, &kp.pk_bytes, &msg, &bad_sig, pad), "{} bad ckpt", p.name);
            eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", p.name, p.sig_bytes());
        }

        let mut sc4 = Turbo4Scratch::new();
        for p in [P4_D4_FAST, P4_D4_F16, P4_F16, P4_K12, P4_F18, P4_Q30_F16, P4_Q30_K12, P4_Q30_K18, P3_K12_OPT] {
            let kp = Turbo4Keypair::from_seed(p, &seed);
            let sig = kp.sign(&msg, &rnd, &mut sc4);
            assert_eq!(sig.len(), p.sig_bytes());
            assert!(verify_turbo4(&p, &kp.pk_bytes, &msg, &sig, pad), "{} verify ok", p.name);
            assert!(!verify_turbo4(&p, &kp.pk_bytes, &bad_msg, &sig, pad), "{} bad msg", p.name);
            let mut bad_sig = sig.clone(); bad_sig[sig.len() - 1] ^= 1;
            assert!(!verify_turbo4(&p, &kp.pk_bytes, &msg, &bad_sig, pad), "{} bad wots", p.name);
            let mut bad_ckpt = sig.clone(); bad_ckpt[36 + 4 * p.d] ^= 1;
            assert!(!verify_turbo4(&p, &kp.pk_bytes, &msg, &bad_ckpt, pad), "{} bad ckpt", p.name);
            eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", p.name, p.sig_bytes());
        }

        let mut sco2 = Opt2Scratch::new();
        for p in [P_OPT2_16, P_OPT2_15, P_OPT1_16] {
            let kp = Opt2Keypair::from_seed(p, &seed);
            let sig = kp.sign(&msg, &rnd, &mut sco2);
            assert_eq!(sig.len(), p.sig_bytes());
            assert!(verify_opt2(&p, &kp.pk_bytes, &msg, &sig, pad), "{} verify ok", p.name);
            assert!(!verify_opt2(&p, &kp.pk_bytes, &bad_msg, &sig, pad), "{} bad msg", p.name);
            let mut bad_sig = sig.clone(); bad_sig[sig.len() - 1] ^= 1;
            assert!(!verify_opt2(&p, &kp.pk_bytes, &msg, &bad_sig, pad), "{} bad merkle", p.name);
            let mut bad_ctrw = sig.clone(); bad_ctrw[39] |= 0x80; // bit 31 set -> violates < 2^27 SUF-CMA!
            assert!(!verify_opt2(&p, &kp.pk_bytes, &msg, &bad_ctrw, pad), "{} bad ctr_w canonical", p.name);
            eprintln!("SELF-TEST PASS: {} (pk=32 B, sig={} B)", p.name, p.sig_bytes());
        }

        // 1c. Real production BLINCS-128 (0x60) crate ([7,8,16] + streaming verify) and real 0x60 [8,8,15]
        {
            let b_state = dir.join("blincs_0x60.salt");
            blincs::Randomness::create(&b_state).unwrap();
            let b_rng = blincs::Randomness::initialize(&b_state).unwrap();
            let b_sk = blincs::Signet::from_seed(&seed);
            let b_vk_bytes = *b_sk.id().as_bytes();
            let b_sig = b_sk.imprint(&b_rng, &msg);
            blincs::SignetId::from_bytes(&b_vk_bytes).verify(&msg, &b_sig).expect("blincs_0x60 verify ok");
            blincs_verify::SignetId::from_bytes(&b_vk_bytes).verify(&msg, b_sig.as_bytes()).expect("blincs_verify ok");
            assert!(blincs_verify::SignetId::from_bytes(&b_vk_bytes).verify(&bad_msg, b_sig.as_bytes()).is_err());
            let mut cur = 0usize;
            let sres: Result<(), blincs_verify::StreamVerifyError<()>> =
                blincs_verify::SignetId::from_bytes(&b_vk_bytes).verify_streaming(
                    |dst| { dst.copy_from_slice(&b_sig.as_bytes()[cur..cur + dst.len()]); cur += dst.len(); Ok(()) },
                    |k_1| Ok(*blake3_servil_core::convenience::hash_with(blake3_servil_core::Mode::Keyed(k_1), &msg).as_bytes()),
                );
            assert_eq!(sres, Ok(()));
            eprintln!("SELF-TEST PASS: blincs_0x60 + blincs_0x60_stream (pk=32 B, sig={} B)", blincs::IMPRINT_LEN);

            let mut sc15 = Scratch0x60H15::new();
            let kp15 = Keypair0x60H15::from_seed(&seed);
            let s15 = kp15.sign(&msg, &rnd, &mut sc15);
            assert!(verify_0x60_h15(&kp15.vk_bytes, &msg, &s15), "blincs_0x60_h15 verify ok");
            assert!(!verify_0x60_h15(&kp15.vk_bytes, &bad_msg, &s15), "blincs_0x60_h15 bad msg");
            let mut bad15 = s15; bad15[39] |= 0x20; // bit 21 set -> violates ctr_w < 2^21!
            assert!(!verify_0x60_h15(&kp15.vk_bytes, &msg, &bad15), "blincs_0x60_h15 bad ctr_w");
            eprintln!("SELF-TEST PASS: blincs_0x60_h15 (pk=32 B, sig={SIG_LEN_H15} B)");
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
fn run_contender(c: Contender, batches: usize, batch_ms: u64, idle_batches: usize, layout_pad: usize) {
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
    let sizes: &[(&str, usize)] = &[
        ("64 B", 64),
        ("1 KiB", 1024),
        ("64 KiB", 65_536),
        ("1 MiB", 1_048_576),
        ("16 MiB", 16 * 1_048_576),
    ];

    match c {
        Contender::Signet => {
            let dir = env::temp_dir().join(format!("bench-sigs-signet-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("signet.salt");
            Randomness::create(&state).unwrap();
            let rng = Randomness::initialize(&state).unwrap();

            let sks: Vec<Signet> = seeds.iter().map(Signet::from_seed).collect();
            // Every timed verify starts from the verifying key's bytes, as every contender's does.
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.id().as_bytes()).collect();

            // Warmup
            for i in 0..4 {
                let s = sks[i].imprint(&rng, BENCH_CTX, b"warmup");
                SignetId::from_bytes(&vks[i]).verify(BENCH_CTX, b"warmup", &s).unwrap();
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
                let sigs: Vec<Imprint> = sks.iter().map(|sk| sk.imprint(&rng, BENCH_CTX, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    SignetId::from_bytes(vk).verify(BENCH_CTX, &msg, sig).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % POOL_SIZE];
                    si += 1;
                    black_box(sk.imprint(&rng, BENCH_CTX, black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(SignetId::from_bytes(&vks[idx]).verify(BENCH_CTX, black_box(&msg), black_box(&sigs[idx]))).is_ok());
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
                                    black_box(sks[*idx].imprint(&rng, BENCH_CTX, black_box(&msg)));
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
                                    assert!(black_box(SignetId::from_bytes(&vks[*idx]).verify(BENCH_CTX, black_box(&msg), black_box(&sigs[*idx]))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::Blincs0x5fPar => {
            blake3_servil_core::initialize();
            blincs_bt::hc8::ensure_init();
            let pad = blincs_bt::has_avx512();
            let mut sc = SignScratch0x5f::new();
            let sks: Vec<Keypair0x5f> = seeds.iter().map(Keypair0x5f::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let (_, sp) = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_par(&vks[i], b"warmup", &sp, false, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Keypair0x5f::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; SIG_PAR_LEN]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc).1).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_par(vk, &msg, sig, false, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc).1);
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_par(black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), false, pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc).1); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_par(black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), false, pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BlincsTurboFors
        | Contender::BlincsTurboForsBulk
        | Contender::BlincsTurboFors16
        | Contender::BlincsTurboQ30
        | Contender::BlincsTurboQ30Fast
        | Contender::BlincsTurboD4Fast => {
            blake3_servil_core::initialize();
            let pad = blincs_bt::has_avx512();
            let (p, use_bulk): (TurboParams, bool) = match c {
                Contender::BlincsTurboFors => (TURBO_D3_FORS18_S66, false),
                Contender::BlincsTurboForsBulk => (TURBO_D3_FORS18_S66, true),
                Contender::BlincsTurboFors16 => (TURBO_D3_FORS16_S66, false),
                Contender::BlincsTurboQ30 => (TURBO_D3_Q30, false),
                Contender::BlincsTurboQ30Fast => (TURBO_D3_Q30_FAST, false),
                Contender::BlincsTurboD4Fast => (TURBO_D4_FAST, false),
                _ => unreachable!(),
            };
            let mut sc = TurboSignScratch::new();
            let sks: Vec<TurboKeypair> = seeds.iter().map(|s| TurboKeypair::from_seed(p, s)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_turbo(&p, &vks[i], b"warmup", &sp, use_bulk, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(TurboKeypair::from_seed(p, black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Vec<u8>> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_turbo(&p, vk, &msg, sig, use_bulk, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_turbo(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), use_bulk, pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_turbo(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), use_bulk, pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::Blincs0x5fChunk => {
            blake3_servil_core::initialize();
            blincs_bt::hc8::ensure_init();
            let pad = blincs_bt::has_avx512();
            let mut sc = SignScratch5fChunk::new();
            let sks: Vec<Keypair5fChunk> = seeds.iter().map(Keypair5fChunk::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_5f_chunk(&vks[i], b"warmup", &sp, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Keypair5fChunk::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; SIG_5F_CHUNK_LEN]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_5f_chunk(vk, &msg, sig, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_5f_chunk(black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_5f_chunk(black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BlincsTcFors18
        | Contender::BlincsTcFors16
        | Contender::BlincsTcQ30
        | Contender::BlincsTcQ30Fast
        | Contender::BlincsTcD4Fast => {
            blake3_servil_core::initialize();
            let pad = blincs_bt::has_avx512();
            let p: TurboChunkParams = match c {
                Contender::BlincsTcFors18 => TURBO_C_FORS18,
                Contender::BlincsTcFors16 => TURBO_C_FORS16,
                Contender::BlincsTcQ30 => TURBO_C_Q30,
                Contender::BlincsTcQ30Fast => TURBO_C_Q30_FAST,
                Contender::BlincsTcD4Fast => TURBO_C_D4_FAST,
                _ => unreachable!(),
            };
            let mut sc = TurboChunkScratch::new();
            let sks: Vec<TurboChunkKeypair> = seeds.iter().map(|s| TurboChunkKeypair::from_seed(p, s)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_turbo_chunk(&p, &vks[i], b"warmup", &sp, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(TurboChunkKeypair::from_seed(p, black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Vec<u8>> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_turbo_chunk(&p, vk, &msg, sig, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_turbo_chunk(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_turbo_chunk(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::Blincs0x5fSplit => {
            blake3_servil_core::initialize();
            blincs_bt::hc8::ensure_init();
            let pad = blincs_bt::has_avx512();
            let mut sc = SignScratch5fSplit::new();
            let sks: Vec<Keypair5fSplit> = seeds.iter().map(Keypair5fSplit::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_5f_split(&vks[i], b"warmup", &sp, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Keypair5fSplit::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; SIG_5F_SPLIT_LEN]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_5f_split(vk, &msg, sig, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_5f_split(black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_5f_split(black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BlincsTsFors18
        | Contender::BlincsTsQ30
        | Contender::BlincsTsQ30S64
        | Contender::BlincsTsQ30W0
        | Contender::BlincsTsF18W0
        | Contender::BlincsTsD4Fast => {
            blake3_servil_core::initialize();
            let pad = blincs_bt::has_avx512();
            let p: TurboSplitParams = match c {
                Contender::BlincsTsFors18 => TURBO_S_FORS18,
                Contender::BlincsTsQ30 => TURBO_S_Q30,
                Contender::BlincsTsQ30S64 => TURBO_S_Q30_S64,
                Contender::BlincsTsQ30W0 => TURBO_S_Q30_S64_W0,
                Contender::BlincsTsF18W0 => TURBO_S_FORS18_S64_W0,
                Contender::BlincsTsD4Fast => TURBO_S_D4_FAST,
                _ => unreachable!(),
            };
            let mut sc = TurboSplitScratch::new();
            let sks: Vec<TurboSplitKeypair> = seeds.iter().map(|s| TurboSplitKeypair::from_seed(p, s)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_turbo_split(&p, &vks[i], b"warmup", &sp, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(TurboSplitKeypair::from_seed(p, black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Vec<u8>> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_turbo_split(&p, vk, &msg, sig, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_turbo_split(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_turbo_split(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::Blincs4aD4Fast
        | Contender::Blincs4aD4F16
        | Contender::Blincs4aF16
        | Contender::Blincs4aK12
        | Contender::Blincs4aF18
        | Contender::Blincs4aQ30F16
        | Contender::Blincs4aQ30K12
        | Contender::Blincs4aQ30K18
        | Contender::Blincs3aK12Opt => {
            blake3_servil_core::initialize();
            let pad = blincs_bt::has_avx512();
            let p: Turbo4Params = match c {
                Contender::Blincs4aD4Fast => P4_D4_FAST,
                Contender::Blincs4aD4F16 => P4_D4_F16,
                Contender::Blincs4aF16 => P4_F16,
                Contender::Blincs4aK12 => P4_K12,
                Contender::Blincs4aF18 => P4_F18,
                Contender::Blincs4aQ30F16 => P4_Q30_F16,
                Contender::Blincs4aQ30K12 => P4_Q30_K12,
                Contender::Blincs4aQ30K18 => P4_Q30_K18,
                Contender::Blincs3aK12Opt => P3_K12_OPT,
                _ => unreachable!(),
            };
            let mut sc = Turbo4Scratch::new();
            let sks: Vec<Turbo4Keypair> = seeds.iter().map(|s| Turbo4Keypair::from_seed(p, s)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_turbo4(&p, &vks[i], b"warmup", &sp, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Turbo4Keypair::from_seed(p, black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Vec<u8>> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_turbo4(&p, vk, &msg, sig, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_turbo4(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_turbo4(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::BlincsOpt2_16 | Contender::BlincsOpt2_15 | Contender::BlincsOpt1_16 => {
            blake3_servil_core::initialize();
            let pad = blincs_bt::has_avx512();
            let p: Opt2Params = match c {
                Contender::BlincsOpt2_16 => P_OPT2_16,
                Contender::BlincsOpt2_15 => P_OPT2_15,
                Contender::BlincsOpt1_16 => P_OPT1_16,
                _ => unreachable!(),
            };
            let mut sc = Opt2Scratch::new();
            let sks: Vec<Opt2Keypair> = seeds.iter().map(|s| Opt2Keypair::from_seed(p, s)).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.pk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_opt2(&p, &vks[i], b"warmup", &sp, pad));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Opt2Keypair::from_seed(p, black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Vec<u8>> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_opt2(&p, vk, &msg, sig, pad));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_opt2(&p, black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]), pad)));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_opt2(&p, black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx]), pad))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
        }
        Contender::Blincs0x60 | Contender::Blincs0x60Stream => {
            let streaming = matches!(c, Contender::Blincs0x60Stream);
            let dir = env::temp_dir().join(format!("bench-sigs-blincs0x60-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("blincs.salt");
            blincs::Randomness::create(&state).unwrap();
            let rng = blincs::Randomness::initialize(&state).unwrap();

            let sks: Vec<blincs::Signet> = seeds.iter().map(blincs::Signet::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| *s.id().as_bytes()).collect();
            for i in 0..4 {
                let sig = sks[i].imprint(&rng, b"warmup");
                assert!(blincs_verify::SignetId::from_bytes(&vks[i]).verify(b"warmup", sig.as_bytes()).is_ok());
            }
            if !streaming {
                let mut ki = 0usize;
                let b = clocks::measure(batches, batch_ns, || {
                    let s = &seeds[ki % POOL_SIZE];
                    ki += 1;
                    black_box(blincs::Signet::from_seed(black_box(s)));
                });
                emit_batches(c.key(), "keygen", "seed", 32, &b);
            }
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<blincs::Imprint> = sks.iter().map(|sk| sk.imprint(&rng, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(blincs_verify::SignetId::from_bytes(vk).verify(&msg, sig.as_bytes()).is_ok());
                }
                if !streaming {
                    let mut si = 0usize;
                    let sb = clocks::measure(batches, batch_ns, || {
                        let idx = si % POOL_SIZE;
                        si += 1;
                        black_box(sks[idx].imprint(&rng, black_box(&msg)));
                    });
                    emit_batches(c.key(), "sign", label, len, &sb);
                }
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    if !streaming {
                        assert!(black_box(blincs_verify::SignetId::from_bytes(black_box(&vks[idx])).verify(black_box(&msg), black_box(sigs[idx].as_bytes()))).is_ok());
                    } else {
                        let sb_raw = black_box(sigs[idx].as_bytes());
                        let mut cur = 0usize;
                        let r: Result<(), blincs_verify::StreamVerifyError<()>> = blincs_verify::SignetId::from_bytes(black_box(&vks[idx])).verify_streaming(
                            |dst| { dst.copy_from_slice(&sb_raw[cur..cur + dst.len()]); cur += dst.len(); Ok(()) },
                            |k_1| Ok(*blake3_servil_core::convenience::hash_with(blake3_servil_core::Mode::Keyed(k_1), black_box(&msg)).as_bytes()),
                        );
                        assert!(black_box(r).is_ok());
                    }
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if !streaming && len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].imprint(&rng, black_box(&msg))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(blincs_verify::SignetId::from_bytes(black_box(&vks[*idx])).verify(black_box(&msg), black_box(sigs[*idx].as_bytes()))).is_ok()); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::Blincs0x60H15 => {
            blake3_servil_core::initialize();
            let mut sc = Scratch0x60H15::new();
            let sks: Vec<Keypair0x60H15> = seeds.iter().map(Keypair0x60H15::from_seed).collect();
            let vks: Vec<[u8; 32]> = sks.iter().map(|s| s.vk_bytes).collect();
            let salts: Vec<[u8; 32]> = (0..POOL_SIZE).map(|i| make_seed(100 + i)).collect();
            for i in 0..4 {
                let sp = sks[i].sign(b"warmup", &salts[i], &mut sc);
                assert!(verify_0x60_h15(&vks[i], b"warmup", &sp));
            }
            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Keypair0x60H15::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);
            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<[u8; SIG_LEN_H15]> = sks.iter().enumerate().map(|(i, sk)| sk.sign(&msg, &salts[i], &mut sc)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    assert!(verify_0x60_h15(vk, &msg, sig));
                }
                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let idx = si % POOL_SIZE;
                    si += 1;
                    black_box(sks[idx].sign(black_box(&msg), black_box(&salts[idx]), &mut sc));
                });
                emit_batches(c.key(), "sign", label, len, &sb);
                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(verify_0x60_h15(black_box(&vks[idx]), black_box(&msg), black_box(&sigs[idx]))));
                });
                emit_batches(c.key(), "verify", label, len, &vb);
                if len == 64 && idle_batches > 0 {
                    let mut isi = 0usize;
                    let mut idx_slot = 0usize;
                    let isb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = isi % POOL_SIZE; isi += 1; },
                            |idx| { black_box(sks[*idx].sign(black_box(&msg), black_box(&salts[*idx]), &mut sc)); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "sign_idle", label, len, &isb);
                    let mut ivi = 0usize;
                    let ivb: Vec<clocks::PreparedBatch> = (0..idle_batches).map(|_| {
                        clocks::measure_after_gaps_prepared(1, clocks::Gap::Idle, 5_000_000, &mut idx_slot,
                            |slot| { *slot = ivi % POOL_SIZE; ivi += 1; },
                            |idx| { assert!(black_box(verify_0x60_h15(black_box(&vks[*idx]), black_box(&msg), black_box(&sigs[*idx])))); },
                        )
                    }).collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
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

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--self-test" => self_test = true,
            "--when-quiet" => when_quiet = true,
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
            other => panic!("unknown arg: {other}"),
        }
        i += 1;
    }

    if self_test {
        self_test_all();
        return;
    }

    let c = contender.expect(
        "pass --contender signet|bonsai_regular|bonsai_custody|leansphincs|ed25519|ecdsa_p256|ecdsa_secp256k1|rsa2048|ed25519_vg|ecdsa_p256_vg|ecdsa_secp256k1_vg|rsa2048_vg|mldsa44|mldsa44_vg|fndsa512|faest_em_128s|slh_dsa_sha2_128s|slh_dsa_sha2_128f or --self-test",
    );
    if when_quiet {
        clocks::load::wait_until_quiet().expect("machine did not become quiet");
    }
    run_contender(c, batches, batch_ms, idle_batches, layout_pad);
}
