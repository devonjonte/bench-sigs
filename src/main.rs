//! Head-to-head single-core benchmark: Signet BLINCS-128-0x5B, BLINCS-144-0x5C & BLINCS-160-0x5D vs Bonsai (Regular & Custody) vs SLH-DSA-SHA2-128s/128f vs ML-DSA-44 vs FN-DSA-512 vs FAEST-EM-128s.
//! Uses bench-hashes' `clocks` crate (wall time + core cycles + instructions + cache misses + load/power).

use signet::{Context, IMPRINT_LEN, Imprint, Randomness, SEED_LEN, SIGNET_ID_LEN, Signet, SignetId};
use signet144::{
    Context as Context144, IMPRINT_LEN as IMPRINT144_LEN, Imprint as Imprint144, Randomness as Randomness144, SEED_LEN as SEED144_LEN,
    SIGNET_ID_LEN as SIGNET144_ID_LEN, Signet as Signet144, SignetId as SignetId144,
};
use signet160::{
    Context as Context160, IMPRINT_LEN as IMPRINT160_LEN, Imprint as Imprint160, Randomness as Randomness160, SEED_LEN as SEED160_LEN,
    SIGNET_ID_LEN as SIGNET160_ID_LEN, Signet as Signet160, SignetId as SignetId160,
};
use std::env;
use std::fs;
use std::hint::black_box;
use std::process;
use verified_garbage::mldsa44::{SigningKey44 as VgSk44, VerifyingKey44 as VgVk44};
use zpq_sha2_160::{KeyMode as BonsaiMode, PUBLIC_KEY_BYTES as BONSAI_PK_BYTES, SIGNATURE_BYTES as BONSAI_SIG_BYTES, SigningKey as BonsaiSk, verify as bonsai_verify};

const BENCH_CTX_BYTES: &[u8] = b"sig-bench v1";
const BENCH_CTX: Context<'static> = Context::new(BENCH_CTX_BYTES);
const BENCH_CTX144: Context144<'static> = Context144::new(BENCH_CTX_BYTES);
const BENCH_CTX160: Context160<'static> = Context160::new(BENCH_CTX_BYTES);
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
    Signet144,
    Signet160,
    BonsaiRegular,
    BonsaiCustody,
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
            "signet144" => Self::Signet144,
            "signet160" => Self::Signet160,
            "bonsai_regular" => Self::BonsaiRegular,
            "bonsai_custody" => Self::BonsaiCustody,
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
            Self::Signet144 => "signet144",
            Self::Signet160 => "signet160",
            Self::BonsaiRegular => "bonsai_regular",
            Self::BonsaiCustody => "bonsai_custody",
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
                "0.1.0 (BLINCS-128-0x5B, wip/0x5b-016)",
                "a7cdd9dd4db1719c72cf22aff0f5e0c45a7670e5",
                "c2a844c21ab2e15869cb071fdde7f8f37fb32aa2fd769848470473841f8084fa",
            ),
            Self::Signet144 => (
                "https://github.com/devonjonte/signet",
                "0.1.0 (BLINCS-144-0x5C, blincs144-pid5c)",
                "cbc1462cf0272dc8d4d07576eabdae0f6e48b5d5",
                "f1b442bfb61c2ab85c5896ad11fd5a7e36af573d564bbc683093b9234e4511ee",
            ),
            Self::Signet160 => (
                "https://github.com/devonjonte/signet",
                "0.1.0 (BLINCS-160-0x5D, blincs160-pid5d)",
                "4df3b1ae3065959576f34e35bc0441e52a5cb50e",
                "5ed0aee05a2446a2c817a49d97682b11a52da6c98292d673d48523ef6445fbff",
            ),
            Self::BonsaiRegular | Self::BonsaiCustody => (
                "https://github.com/valargroup/bonsai",
                "0.1.0 (PR #14/#15, adam/keystone-sha512-asm)",
                "db950b52933c726dc52ad6c4ae324eba922e8c7d",
                "94b4d0075f7757a353bd46c43ce3d9aead3b65dbb76b1b3ab55fc3ba9facc52a",
            ),
            Self::Mldsa44 => (
                "https://github.com/pq-code-package/mldsa-native",
                "v2.1.0",
                "c9999d77599a9f0f0281ad745ad59a83f177b22c",
                "1ecc48438eab906b00f808196fb90400ff9a4435d251b5a417f14f9f4bd09985",
            ),
            Self::Mldsa44Vg => (
                "https://github.com/pyca/verified-garbage",
                "main (4d377d81)",
                "4d377d816f6d2920de6ba09db61921c40b7a46cc",
                "91077fb389111f59b08a4bd450ac21be901092401b88f927422063abf081827e",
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
            Self::Signet144 => (SIGNET144_ID_LEN, SEED144_LEN, IMPRINT144_LEN),
            Self::Signet160 => (SIGNET160_ID_LEN, SEED160_LEN, IMPRINT160_LEN),
            Self::BonsaiRegular | Self::BonsaiCustody => (BONSAI_PK_BYTES, 60, BONSAI_SIG_BYTES),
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

    // 1b. Signet BLINCS-144-0x5C
    {
        let (pk_b, sk_b, sig_b) = Contender::Signet144.sizes();
        let state144 = dir.join("signet144.salt");
        Randomness144::create(&state144).unwrap();
        let rng144 = Randomness144::initialize(&state144).unwrap();
        let sk = Signet144::from_seed(&seed);
        let vk = SignetId144::from_bytes(sk.id().as_bytes());
        let sig = sk.imprint(&rng144, BENCH_CTX144, &msg);
        vk.verify(BENCH_CTX144, &msg, &sig).expect("signet144 verify ok");
        assert!(vk.verify(BENCH_CTX144, &bad_msg, &sig).is_err(), "signet144 bad msg rejected");
        let mut bad_bytes = *sig.as_bytes();
        bad_bytes[0] ^= 1;
        let bad_sig = Imprint144::try_from(bad_bytes.as_slice()).unwrap();
        assert!(vk.verify(BENCH_CTX144, &msg, &bad_sig).is_err(), "signet144 bad sig rejected");
        eprintln!("SELF-TEST PASS: signet144 (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)", pk_b + sig_b);
    }

    // 1c. Signet BLINCS-160-0x5D
    {
        let (pk_b, sk_b, sig_b) = Contender::Signet160.sizes();
        let state160 = dir.join("signet160.salt");
        Randomness160::create(&state160).unwrap();
        let rng160 = Randomness160::initialize(&state160).unwrap();
        let sk = Signet160::from_seed(&seed);
        let vk = SignetId160::from_bytes(sk.id().as_bytes());
        let sig = sk.imprint(&rng160, BENCH_CTX160, &msg);
        vk.verify(BENCH_CTX160, &msg, &sig).expect("signet160 verify ok");
        assert!(vk.verify(BENCH_CTX160, &bad_msg, &sig).is_err(), "signet160 bad msg rejected");
        let mut bad_bytes = *sig.as_bytes();
        bad_bytes[0] ^= 1;
        let bad_sig = Imprint160::try_from(bad_bytes.as_slice()).unwrap();
        assert!(vk.verify(BENCH_CTX160, &msg, &bad_sig).is_err(), "signet160 bad sig rejected");
        eprintln!("SELF-TEST PASS: signet160 (pk={pk_b} B, sk={sk_b} B, sig={sig_b} B, pk+sig={} B)", pk_b + sig_b);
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
            let vks: Vec<SignetId> = sks.iter().map(|s| SignetId::from_bytes(s.id().as_bytes())).collect();

            // Warmup
            for i in 0..4 {
                let s = sks[i].imprint(&rng, BENCH_CTX, b"warmup");
                vks[i].verify(BENCH_CTX, b"warmup", &s).unwrap();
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
                    vk.verify(BENCH_CTX, &msg, sig).unwrap();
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
                    assert!(black_box(vks[idx].verify(BENCH_CTX, black_box(&msg), black_box(&sigs[idx]))).is_ok());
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
                                    assert!(black_box(vks[*idx].verify(BENCH_CTX, black_box(&msg), black_box(&sigs[*idx]))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::Signet144 => {
            let dir = env::temp_dir().join(format!("bench-sigs-signet144-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("signet144.salt");
            Randomness144::create(&state).unwrap();
            let rng = Randomness144::initialize(&state).unwrap();

            let sks: Vec<Signet144> = seeds.iter().map(Signet144::from_seed).collect();
            let vks: Vec<SignetId144> = sks.iter().map(|s| SignetId144::from_bytes(s.id().as_bytes())).collect();

            // Warmup
            for i in 0..4 {
                let s = sks[i].imprint(&rng, BENCH_CTX144, b"warmup");
                vks[i].verify(BENCH_CTX144, b"warmup", &s).unwrap();
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Signet144::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Imprint144> = sks.iter().map(|sk| sk.imprint(&rng, BENCH_CTX144, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    vk.verify(BENCH_CTX144, &msg, sig).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % POOL_SIZE];
                    si += 1;
                    black_box(sk.imprint(&rng, BENCH_CTX144, black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(vks[idx].verify(BENCH_CTX144, black_box(&msg), black_box(&sigs[idx]))).is_ok());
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
                                    black_box(sks[*idx].imprint(&rng, BENCH_CTX144, black_box(&msg)));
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
                                    assert!(black_box(vks[*idx].verify(BENCH_CTX144, black_box(&msg), black_box(&sigs[*idx]))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Contender::Signet160 => {
            let dir = env::temp_dir().join(format!("bench-sigs-signet160-{}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let state = dir.join("signet160.salt");
            Randomness160::create(&state).unwrap();
            let rng = Randomness160::initialize(&state).unwrap();

            let sks: Vec<Signet160> = seeds.iter().map(Signet160::from_seed).collect();
            let vks: Vec<SignetId160> = sks.iter().map(|s| SignetId160::from_bytes(s.id().as_bytes())).collect();

            // Warmup
            for i in 0..4 {
                let s = sks[i].imprint(&rng, BENCH_CTX160, b"warmup");
                vks[i].verify(BENCH_CTX160, b"warmup", &s).unwrap();
            }

            let mut ki = 0usize;
            let b = clocks::measure(batches, batch_ns, || {
                let s = &seeds[ki % POOL_SIZE];
                ki += 1;
                black_box(Signet160::from_seed(black_box(s)));
            });
            emit_batches(c.key(), "keygen", "seed", 32, &b);

            for &(label, len) in sizes {
                let msg = make_msg(len);
                let sigs: Vec<Imprint160> = sks.iter().map(|sk| sk.imprint(&rng, BENCH_CTX160, &msg)).collect();
                for (vk, sig) in vks.iter().zip(sigs.iter()) {
                    vk.verify(BENCH_CTX160, &msg, sig).unwrap();
                }

                let mut si = 0usize;
                let sb = clocks::measure(batches, batch_ns, || {
                    let sk = &sks[si % POOL_SIZE];
                    si += 1;
                    black_box(sk.imprint(&rng, BENCH_CTX160, black_box(&msg)));
                });
                emit_batches(c.key(), "sign", label, len, &sb);

                let mut vi = 0usize;
                let vb = clocks::measure(batches, batch_ns, || {
                    let idx = vi % POOL_SIZE;
                    vi += 1;
                    assert!(black_box(vks[idx].verify(BENCH_CTX160, black_box(&msg), black_box(&sigs[idx]))).is_ok());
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
                                    black_box(sks[*idx].imprint(&rng, BENCH_CTX160, black_box(&msg)));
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
                                    assert!(black_box(vks[*idx].verify(BENCH_CTX160, black_box(&msg), black_box(&sigs[*idx]))).is_ok());
                                },
                            )
                        })
                        .collect();
                    emit_prepared(c.key(), "verify_idle", label, len, &ivb);
                }
            }
            let _ = fs::remove_dir_all(&dir);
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
            let vks: Vec<VgVk44> = sks.iter().map(|s| VgVk44::from_bytes(s.verifying_key().as_bytes())).collect();

            // Warmup
            for i in 0..8 {
                let s = sks[i].sign_deterministic(b"warmup", BENCH_CTX_BYTES).unwrap();
                vks[i].verify(b"warmup", BENCH_CTX_BYTES, &s).unwrap();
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
                    vk.verify(&msg, BENCH_CTX_BYTES, sig).unwrap();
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
                    assert!(black_box(vks[idx].verify(black_box(&msg), BENCH_CTX_BYTES, black_box(&sigs[idx]))).is_ok());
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
                                    assert!(black_box(vks[*idx].verify(black_box(&msg), BENCH_CTX_BYTES, black_box(&sigs[*idx]))).is_ok());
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
        "pass --contender signet|signet144|signet160|bonsai_regular|bonsai_custody|mldsa44|mldsa44_vg|fndsa512|faest_em_128s|slh_dsa_sha2_128s|slh_dsa_sha2_128f or --self-test",
    );
    if when_quiet {
        clocks::load::wait_until_quiet().expect("machine did not become quiet");
    }
    run_contender(c, batches, batch_ms, idle_batches, layout_pad);
}
