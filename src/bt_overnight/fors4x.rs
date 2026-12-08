//! Breakthrough #2 (`B2`, `PID = 0x61`): Pure-FORS `HT(7, 8, 14)`, `FORS(16 × 2^10)`, `gf = 11`.
//!
//! 4-parameter revision of `0x60` (`h_2: 16->14`, `a: 9->10`, `gf: 14->11`, `PID: 0x61`):
//! - KeyGen: `4.00× (faster)` (`4.03M` vs `16.12M` comps)
//! - Host Key Cache: `4.00× (smaller)` (`256 KiB` L2-resident vs `1,024 KiB`); Flash cache `4 KiB` vs `16 KiB`
//! - Exact-rational security (`q = 10^9`): `U=1 = 131.15 b`, `U=2^40 = 124.51 b` (`+1.42 b` STRONGER than `0x60`!)
//! - Wave-major streaming wire layout: `6,464 B` (`+224 B` = `+3.6%`), `10` lockstep waves `[20×7, 17, 16, 16]`,
//!   ZERO Octopus complexity, `484` Verify compressions (`+3.0%`).

use super::{
    CTR_W_LIMIT, DOM_FORS_LEAF, DOM_FORS_NODE, DOM_FORS_PRF, DOM_H_COMMIT, Dispatch, HashEngine, N, SALT_LEN, SEED_LEN, SIGNET_ID_LEN, TileScratch, TopCache,
    WOTS_LAYER_LEN, WOTS_LEN, WOTS_PAIRS, WOTS_SIGMA, build_dyn_tree_and_auth, ct_eq_nodes, decode_wots_digits, derive_key, ensure_init, expand_pub_key,
    first_n, hash_message_slice, t_h_subset, t_h_wots, t_ht_node, t_k_1, t_k_v, t_kdf_salt, verify_wots_all, wots_sign_all,
};

pub const PID: u8 = 0x61;
const PID_SH: u64 = (PID as u64) << 46;

const HT_LAYERS: usize = 3;
const H_L0: usize = 7;
const H_L1: usize = 8;
const H_L2: usize = 14;
const TOP_LOW_H: usize = 7;
const TOP_HIGH_H: usize = 7;
const HYPER_BITS: usize = H_L0 + H_L1 + H_L2; // 29
const HYPER_MASK: u32 = (1u32 << HYPER_BITS) - 1;

const FORS_K: usize = 16;
const FORS_A: usize = 10;
const FORS_T: usize = 1 << FORS_A; // 1,024
const FORS_MASK: u16 = (1u16 << FORS_A) - 1;
const FORS_TOTAL_LEAVES: usize = FORS_K * FORS_T; // 16,384
const FORS_TOTAL_PAIRS: usize = FORS_TOTAL_LEAVES / 2; // 8,192
const GRIND_F_BITS: u32 = 11;
const GRIND_F_MASK: u16 = (1u16 << GRIND_F_BITS) - 1;

const CKPT_COUNT: usize = 4;
const WAVE_LANES: [usize; FORS_A] = [20, 20, 20, 20, 20, 20, 20, 17, 16, 16];
const TOTAL_SIBLINGS: usize = FORS_K * FORS_A + HYPER_BITS; // 160 + 29 = 189

const WIRE_SALT_OFF: usize = 0;
const WIRE_CTR_F_OFF: usize = 32;
const WIRE_CTR_W_OFF: usize = 36;
const WIRE_CKPTS_OFF: usize = 48;
const WIRE_FORS_LEAVES_OFF: usize = 112;
const WIRE_WOTS_OFF: usize = WIRE_FORS_LEAVES_OFF + FORS_K * N; // 368
const WIRE_MERKLE_OFF: usize = WIRE_WOTS_OFF + HT_LAYERS * WOTS_LAYER_LEN; // 3440
pub const SIG_LEN: usize = WIRE_MERKLE_OFF + TOTAL_SIBLINGS * N; // 6,464

const _: () = {
    assert!(SIG_LEN == 6_464);
    let mut sum = 0;
    let mut i = 0;
    while i < FORS_A {
        sum += WAVE_LANES[i];
        i += 1;
    }
    assert!(sum == TOTAL_SIBLINGS);
};

#[inline]
const fn t_fors_prf(j: u32, pair: u16) -> u64 {
    (DOM_FORS_PRF << 54) | PID_SH | ((j as u64) << 13) | (pair as u64)
}
#[inline]
const fn t_fors_leaf(j: u32, leaf: u16) -> u64 {
    (DOM_FORS_LEAF << 54) | ((j as u64) << 14) | (leaf as u64)
}
#[inline]
const fn t_fors_node(j: u32, h: u8, u: u16) -> u64 {
    (DOM_FORS_NODE << 54) | ((j as u64) << 17) | ((h as u64) << 13) | (u as u64)
}
#[inline]
const fn t_h_commit(j: u32, lvl: u8, q: u8) -> u64 {
    (DOM_H_COMMIT << 54) | ((j as u64) << 4) | ((lvl as u64) << 2) | (q as u64)
}

#[derive(Clone, Copy)]
struct Coords {
    j: u32,
    tree: [u32; HT_LAYERS],
    leaf: [u16; HT_LAYERS],
    gi: [u32; HT_LAYERS],
}

impl Coords {
    #[inline]
    fn from_j(j: u32) -> Self {
        let leaf0 = (j & ((1 << H_L0) - 1)) as u16;
        let tree0 = j >> H_L0;
        let leaf1 = (tree0 & ((1 << H_L1) - 1)) as u16;
        let tree1 = tree0 >> H_L1;
        let leaf2 = (tree1 & ((1 << H_L2) - 1)) as u16;
        Self {
            j,
            tree: [tree0, tree1, 0],
            leaf: [leaf0, leaf1, leaf2],
            gi: [j, tree0, tree1],
        }
    }
}

#[inline]
fn parse_subset(x0: &[u8; 32]) -> Option<(u32, [u16; FORS_K])> {
    let gf = u16::from_le_bytes([x0[4], x0[5]]) & GRIND_F_MASK;
    if gf != 0 {
        return None;
    }
    let j = u32::from_le_bytes([x0[0], x0[1], x0[2], x0[3]]) & HYPER_MASK;
    let mut fors_idx = [0u16; FORS_K];
    // 16 x 10 = 160 bits = 20 bytes in x0[12..32]
    for (m, slot) in fors_idx.iter_mut().enumerate() {
        let bit = m * 10;
        let byte = 12 + (bit >> 3);
        let shift = bit & 7;
        let lo = x0[byte];
        let hi = if byte + 1 < 32 { x0[byte + 1] } else { 0 };
        *slot = (u16::from_le_bytes([lo, hi]) >> shift) & FORS_MASK;
    }
    Some((j, fors_idx))
}

fn find_subset_counter(kv_eng: &HashEngine, mu: &[u8; 32]) -> (u32, u32, [u16; FORS_K]) {
    const CHUNK: u64 = 1 << 18;
    let mut base: u64 = 0;
    while base <= u64::from(u32::MAX) {
        let take = ((u64::from(u32::MAX) - base + 1).min(CHUNK)) as u32;
        if let Some(off) = kv_eng.find_counter_range_at(mu, t_h_subset(PID, base as u32), take, 0, u32::from(GRIND_F_MASK)) {
            let ctr_f = (base as u32) + off;
            let digest = kv_eng.compress_at(mu, t_h_subset(PID, ctr_f));
            let (j, fidx) = parse_subset(&digest).unwrap();
            return (ctr_f, j, fidx);
        }
        base += u64::from(take);
    }
    unreachable!("H_SUBSET exhausted")
}

#[inline]
fn fold_h_commit(pub_eng: &HashEngine, j: u32, roots: &[[u8; N]; FORS_K]) -> [u8; N] {
    let mut in0 = [[0u8; 64]; 4];
    let mut ctr0 = [0u64; 4];
    for q in 0..4 {
        for k in 0..4 {
            in0[q][k * N..(k + 1) * N].copy_from_slice(&roots[4 * q + k]);
        }
        ctr0[q] = t_h_commit(j, 0, q as u8);
    }
    let mut mid4 = [[0u8; N]; 4];
    pub_eng.compress_many_64(&in0, &ctr0, &mut mid4);
    let mut in1 = [0u8; 64];
    for k in 0..4 {
        in1[k * N..(k + 1) * N].copy_from_slice(&mid4[k]);
    }
    pub_eng.compress_at_n(&in1, t_h_commit(j, 1, 0))
}

#[derive(Clone)]
pub struct Signer {
    sk_seed: [u8; 32],
    pk_seed: [u8; N],
    root: [u8; N],
    pub_key: [u8; 32],
    k_v: [u8; 32],
    top_cache: TopCache,
}

impl Signer {
    pub fn from_seed(seed: &[u8; SEED_LEN]) -> Self {
        ensure_init();
        let sk_seed = derive_key("BLINCS-0x61-fors4x secret seed", seed);
        let pk_seed = first_n(&derive_key("BLINCS-0x61-fors4x public seed", seed));
        let pub_key = expand_pub_key(&pk_seed, PID);
        let sk_bulk = HashEngine::new(sk_seed, Dispatch::Bulk);
        let pub_bulk = HashEngine::new(pub_key, Dispatch::Bulk);
        let pub_on_core = HashEngine::new(pub_key, Dispatch::OnCore);
        let top_cache = TopCache::build(PID, &sk_bulk, &pub_bulk, &pub_on_core, 2, H_L2);
        let root = top_cache.root();
        let k_v = pub_on_core.compress_at(&root, t_k_v(PID));
        Self { sk_seed, pk_seed, root, pub_key, k_v, top_cache }
    }

    pub fn vk_bytes(&self) -> [u8; SIGNET_ID_LEN] {
        let mut out = [0u8; SIGNET_ID_LEN];
        out[..N].copy_from_slice(&self.pk_seed);
        out[N..].copy_from_slice(&self.root);
        out
    }

    pub fn sign(&self, opt_rand: &[u8; 32], message: &[u8]) -> [u8; SIG_LEN] {
        let vk = self.vk_bytes();
        let sk_on_core = HashEngine::new(self.sk_seed, Dispatch::OnCore);
        let mut kdf_in = [0u8; 64];
        kdf_in[..32].copy_from_slice(&vk);
        kdf_in[32..].copy_from_slice(opt_rand);
        let k_salt = sk_on_core.compress_at(&kdf_in, t_kdf_salt(PID));
        let r = hash_message_slice(&k_salt, message);
        let kv_on_core = HashEngine::new(self.k_v, Dispatch::OnCore);
        let k_1 = kv_on_core.compress_at(&r, t_k_1(PID));
        let mu = hash_message_slice(&k_1, message);

        let kv_bulk = HashEngine::new(self.k_v, Dispatch::Bulk);
        let sk_bulk = HashEngine::new(self.sk_seed, Dispatch::Bulk);
        let pub_bulk = HashEngine::new(self.pub_key, Dispatch::Bulk);
        let pub_on_core = HashEngine::new(self.pub_key, Dispatch::OnCore);

        let (ctr_f, j, fors_idx) = find_subset_counter(&kv_bulk, &mu);
        let co = Coords::from_j(j);

        // 1. FORS sign (16 x 1,024 = 16,384 leaves, 8,192 PRF pairs; zero per-call heap alloc via TileScratch!)
        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut fors_sibs = [[[0u8; N]; FORS_A]; FORS_K];
        let mut fors_roots = [[0u8; N]; FORS_K];
        TileScratch::with(|sc| {
            sk_bulk.compress_counter_range(&[], t_fors_prf(j, 0), &mut sc.f_prf[..FORS_TOTAL_PAIRS]);
            let (raw_all, rem_r) = sc.f_prf[..FORS_TOTAL_PAIRS].as_flattened().as_chunks::<N>();
            assert!(rem_r.is_empty());
            for m in 0..FORS_K {
                raw_leaves[m] = raw_all[m * FORS_T + usize::from(fors_idx[m])];
            }
            for i in 0..FORS_TOTAL_LEAVES {
                sc.f_ctrs[i] = t_fors_leaf(j, i as u16);
            }
            pub_bulk.compress_many_16(raw_all, &sc.f_ctrs[..FORS_TOTAL_LEAVES], &mut sc.f_cur[..FORS_TOTAL_LEAVES]);

            let mut stride = FORS_T;
            for h in 0..FORS_A {
                for m in 0..FORS_K {
                    let idx = usize::from(fors_idx[m]) >> h;
                    fors_sibs[m][h] = sc.f_cur[m * stride + (idx ^ 1)];
                }
                let total_parents = FORS_K * (stride / 2);
                let (pairs, rem) = sc.f_cur[..FORS_K * stride].as_flattened().as_chunks::<32>();
                assert!(rem.is_empty());
                let eng = if total_parents >= 32 { &pub_bulk } else { &pub_on_core };
                eng.compress_many_32_seq(pairs, t_fors_node(j, (h + 1) as u8, 0), &mut sc.f_next[..total_parents]);
                sc.f_cur[..total_parents].copy_from_slice(&sc.f_next[..total_parents]);
                stride /= 2;
            }
            fors_roots.copy_from_slice(&sc.f_cur[..FORS_K]);
        });
        let val0 = fold_h_commit(&pub_on_core, j, &fors_roots);

        // 2. Dynamic HT L0 (128 leaves) & L1 (256 leaves) + Cached L2 (256 KiB TopCache)
        let mut prf_l0 = [[0u8; 32]; WOTS_PAIRS];
        let mut prf_l1 = [[0u8; 32]; WOTS_PAIRS];
        let (root_l0, sibs_l0) = build_dyn_tree_and_auth::<H_L0>(PID, &sk_bulk, &pub_bulk, &pub_on_core, 0, co.tree[0], usize::from(co.leaf[0]), &mut prf_l0);
        let (root_l1, sibs_l1) = build_dyn_tree_and_auth::<H_L1>(PID, &sk_bulk, &pub_bulk, &pub_on_core, 1, co.tree[1], usize::from(co.leaf[1]), &mut prf_l1);
        let mut sibs_l2 = [[0u8; N]; H_L2];
        let top_mid = self.top_cache.auth_and_mid(PID, &sk_on_core, &pub_on_core, 2, usize::from(co.leaf[2]), TOP_LOW_H, &mut sibs_l2);

        let mut wots = [[[0u8; N]; WOTS_LEN]; HT_LAYERS];
        let ctr_w = wots_sign_all::<HT_LAYERS>(PID, &sk_on_core, &pub_bulk, &pub_on_core, co.gi, [val0, root_l0, root_l1], &[prf_l0, prf_l1], &mut wots);
        let ckpts = [val0, root_l0, root_l1, top_mid];

        // 3. Wave-major wire pack (6,464 B)
        let mut out = [0u8; SIG_LEN];
        out[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN].copy_from_slice(&r);
        out[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].copy_from_slice(&ctr_f.to_le_bytes());
        for l in 0..HT_LAYERS {
            out[WIRE_CTR_W_OFF + l * 4..WIRE_CTR_W_OFF + (l + 1) * 4].copy_from_slice(&ctr_w[l].to_le_bytes());
        }
        for c in 0..CKPT_COUNT {
            out[WIRE_CKPTS_OFF + c * N..WIRE_CKPTS_OFF + (c + 1) * N].copy_from_slice(&ckpts[c]);
        }
        for m in 0..FORS_K {
            out[WIRE_FORS_LEAVES_OFF + m * N..WIRE_FORS_LEAVES_OFF + (m + 1) * N].copy_from_slice(&raw_leaves[m]);
        }
        for l in 0..HT_LAYERS {
            let base = WIRE_WOTS_OFF + l * WOTS_LAYER_LEN;
            out[base..base + WOTS_LAYER_LEN].copy_from_slice(wots[l].as_flattened());
        }
        let mut pos = WIRE_MERKLE_OFF;
        for w in 0..FORS_A {
            for m in 0..FORS_K {
                out[pos..pos + N].copy_from_slice(&fors_sibs[m][w]);
                pos += N;
            }
            if w < H_L0 {
                out[pos..pos + N].copy_from_slice(&sibs_l0[w]);
                pos += N;
            }
            if w < H_L1 {
                out[pos..pos + N].copy_from_slice(&sibs_l1[w]);
                pos += N;
            }
            if w < TOP_LOW_H {
                out[pos..pos + N].copy_from_slice(&sibs_l2[w]);
                pos += N;
            }
            if w < TOP_HIGH_H {
                out[pos..pos + N].copy_from_slice(&sibs_l2[TOP_LOW_H + w]);
                pos += N;
            }
        }
        assert_eq!(pos, SIG_LEN);
        assert!(verify_core(&self.pub_key, &self.k_v, &self.root, &mu, &out), "fors4x pre-release self-verify failed");
        out
    }
}

pub fn verify_from_bytes(pk_bytes: &[u8; SIGNET_ID_LEN], message: &[u8], sig: &[u8; SIG_LEN]) -> bool {
    ensure_init();
    let mut pk_seed = [0u8; N];
    let mut root = [0u8; N];
    pk_seed.copy_from_slice(&pk_bytes[..N]);
    root.copy_from_slice(&pk_bytes[N..]);
    let pub_key = expand_pub_key(&pk_seed, PID);
    let pub_eng = HashEngine::new(pub_key, Dispatch::OnCore);
    let k_v = pub_eng.compress_at(&root, t_k_v(PID));
    let kv_eng = HashEngine::new(k_v, Dispatch::OnCore);
    let mut r = [0u8; SALT_LEN];
    r.copy_from_slice(&sig[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
    let k_1 = kv_eng.compress_at(&r, t_k_1(PID));
    let mu = hash_message_slice(&k_1, message);
    verify_core(&pub_key, &k_v, &root, &mu, sig)
}

fn verify_core(pub_key: &[u8; 32], k_v: &[u8; 32], root: &[u8; N], mu: &[u8; 32], sig: &[u8; SIG_LEN]) -> bool {
    let kv_eng = HashEngine::new(*k_v, Dispatch::OnCore);
    let pub_eng = HashEngine::new(*pub_key, Dispatch::OnCore);

    let ctr_f = u32::from_le_bytes(sig[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
    let x0 = kv_eng.compress_at(mu, t_h_subset(PID, ctr_f));
    let Some((j, fors_idx)) = parse_subset(&x0) else {
        return false;
    };
    let co = Coords::from_j(j);

    let mut ctr_w = [0u32; HT_LAYERS];
    for l in 0..HT_LAYERS {
        let off = WIRE_CTR_W_OFF + l * 4;
        ctr_w[l] = u32::from_le_bytes(sig[off..off + 4].try_into().unwrap());
        if ctr_w[l] >= CTR_W_LIMIT {
            return false;
        }
    }
    let mut ckpts = [[0u8; N]; CKPT_COUNT];
    for c in 0..CKPT_COUNT {
        ckpts[c].copy_from_slice(&sig[WIRE_CKPTS_OFF + c * N..WIRE_CKPTS_OFF + (c + 1) * N]);
    }

    // Phase 1: 19 lanes (16 FORS leaves + 3 H_WOTS)
    let mut p1_in = [[0u8; N]; 19];
    let mut p1_ctr = [0u64; 19];
    for m in 0..FORS_K {
        p1_in[m].copy_from_slice(&sig[WIRE_FORS_LEAVES_OFF + m * N..WIRE_FORS_LEAVES_OFF + (m + 1) * N]);
        p1_ctr[m] = t_fors_leaf(co.j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
    }
    for l in 0..HT_LAYERS {
        p1_in[FORS_K + l] = ckpts[l];
        p1_ctr[FORS_K + l] = t_h_wots(l as u8, co.gi[l], ctr_w[l]);
    }
    let mut p1_out = [[0u8; N]; 19];
    pub_eng.compress_many_16(&p1_in, &p1_ctr, &mut p1_out);

    let mut digits = [[0u8; WOTS_LEN]; HT_LAYERS];
    for l in 0..HT_LAYERS {
        let (d, sum) = decode_wots_digits(&p1_out[FORS_K + l]);
        if sum != WOTS_SIGMA {
            return false;
        }
        digits[l] = d;
    }
    let mut cur_fors = [[0u8; N]; FORS_K];
    cur_fors.copy_from_slice(&p1_out[..FORS_K]);

    // Phase 2+3: WOTS chains + 4-ary OTK
    let ht_leaves = verify_wots_all::<HT_LAYERS>(&pub_eng, &co.gi, &digits, &sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF]);

    // Phase 4: 10 lockstep wave-major Merkle waves [20 x 7, 17, 16, 16]
    let mut cur_l0 = ht_leaves[0];
    let mut cur_l1 = ht_leaves[1];
    let mut cur_l2_lo = ht_leaves[2];
    let mut cur_l2_hi = ckpts[3];
    let mut m_in = [[0u8; 32]; 20];
    let mut m_ctr = [0u64; 20];
    let mut m_out = [[0u8; N]; 20];
    let mut pos = WIRE_MERKLE_OFF;

    for (w, &expected) in WAVE_LANES.iter().enumerate() {
        let mut lane = 0usize;
        let h_u8 = (w + 1) as u8;
        for m in 0..FORS_K {
            let sib = &sig[pos..pos + N];
            pos += N;
            let idx = usize::from(fors_idx[m]) >> w;
            if (idx & 1) == 0 {
                m_in[lane][..N].copy_from_slice(&cur_fors[m]);
                m_in[lane][N..].copy_from_slice(sib);
            } else {
                m_in[lane][..N].copy_from_slice(sib);
                m_in[lane][N..].copy_from_slice(&cur_fors[m]);
            }
            let u_global = (m << (FORS_A - 1 - w)) + (idx >> 1);
            m_ctr[lane] = t_fors_node(co.j, h_u8, u_global as u16);
            lane += 1;
        }
        let l0_at = if w < H_L0 {
            let sib = &sig[pos..pos + N];
            pos += N;
            let idx = usize::from(co.leaf[0]) >> w;
            if (idx & 1) == 0 {
                m_in[lane][..N].copy_from_slice(&cur_l0);
                m_in[lane][N..].copy_from_slice(sib);
            } else {
                m_in[lane][..N].copy_from_slice(sib);
                m_in[lane][N..].copy_from_slice(&cur_l0);
            }
            m_ctr[lane] = t_ht_node(0, co.tree[0], h_u8, (idx >> 1) as u16);
            let at = lane;
            lane += 1;
            Some(at)
        } else {
            None
        };
        let l1_at = if w < H_L1 {
            let sib = &sig[pos..pos + N];
            pos += N;
            let idx = usize::from(co.leaf[1]) >> w;
            if (idx & 1) == 0 {
                m_in[lane][..N].copy_from_slice(&cur_l1);
                m_in[lane][N..].copy_from_slice(sib);
            } else {
                m_in[lane][..N].copy_from_slice(sib);
                m_in[lane][N..].copy_from_slice(&cur_l1);
            }
            m_ctr[lane] = t_ht_node(1, co.tree[1], h_u8, (idx >> 1) as u16);
            let at = lane;
            lane += 1;
            Some(at)
        } else {
            None
        };
        let l2_lo_at = if w < TOP_LOW_H {
            let sib = &sig[pos..pos + N];
            pos += N;
            let idx = usize::from(co.leaf[2]) >> w;
            if (idx & 1) == 0 {
                m_in[lane][..N].copy_from_slice(&cur_l2_lo);
                m_in[lane][N..].copy_from_slice(sib);
            } else {
                m_in[lane][..N].copy_from_slice(sib);
                m_in[lane][N..].copy_from_slice(&cur_l2_lo);
            }
            m_ctr[lane] = t_ht_node(2, 0, h_u8, (idx >> 1) as u16);
            let at = lane;
            lane += 1;
            Some(at)
        } else {
            None
        };
        let l2_hi_at = if w < TOP_HIGH_H {
            let sib = &sig[pos..pos + N];
            pos += N;
            let hi_h = TOP_LOW_H + w;
            let idx = usize::from(co.leaf[2]) >> hi_h;
            if (idx & 1) == 0 {
                m_in[lane][..N].copy_from_slice(&cur_l2_hi);
                m_in[lane][N..].copy_from_slice(sib);
            } else {
                m_in[lane][..N].copy_from_slice(sib);
                m_in[lane][N..].copy_from_slice(&cur_l2_hi);
            }
            m_ctr[lane] = t_ht_node(2, 0, (hi_h + 1) as u8, (idx >> 1) as u16);
            let at = lane;
            lane += 1;
            Some(at)
        } else {
            None
        };
        assert_eq!(lane, expected);
        pub_eng.compress_many_32(&m_in[..lane], &m_ctr[..lane], &mut m_out[..lane]);
        cur_fors.copy_from_slice(&m_out[..FORS_K]);
        if let Some(at) = l0_at {
            cur_l0 = m_out[at];
        }
        if let Some(at) = l1_at {
            cur_l1 = m_out[at];
        }
        if let Some(at) = l2_lo_at {
            cur_l2_lo = m_out[at];
        }
        if let Some(at) = l2_hi_at {
            cur_l2_hi = m_out[at];
        }
    }
    assert_eq!(pos, SIG_LEN);
    let computed_val0 = fold_h_commit(&pub_eng, co.j, &cur_fors);
    ct_eq_nodes(&[computed_val0, cur_l0, cur_l1, cur_l2_lo, cur_l2_hi], &[ckpts[0], ckpts[1], ckpts[2], ckpts[3], *root])
}
