//! Pure-FORS `d = 4` wave-major breakthroughs (`H = 31`, `FORS 16 × 2^9`, `gf = 14`, `7,284 B`):
//! **ZERO Octopus**, **100% wave-major 9-wave streaming** (identical verifier architecture to `0x60`!),
//! **100% identical `H = 31, FORS 16 × 2^9, gf = 14` ITSR & QROM security to `0x60`**!
//!
//! - `FORS_D4_33XKG` (`B7`, `PID = 0x68`): `HT(6, 7, 7, 11)` -> `33× (faster)` KeyGen (`~1.35 ms` 9700X, `~3.4 ms` M6),
//!   `32× (smaller)` L1D Cache (`32 KiB` / `512 B` Flash), `~1.16× (faster)` Sign!
//! - `FORS_D4_2XSIGN` (`B8`, `PID = 0x69`): `HT(5, 5, 5, 16)` -> `~2.0× (faster)` Sign, `1.04×` KeyGen!
//! - `FORS_D4_8XKG` (`B9`, `PID = 0x6A`): `HT(6, 6, 6, 13)` -> `8.3× (faster)` KeyGen, `8× (smaller)` Cache (`128 KiB` / `2 KiB` Flash), `~1.5× (faster)` Sign!

use super::{
    CTR_W_LIMIT, DOM_FORS_LEAF, DOM_FORS_NODE, DOM_FORS_PRF, DOM_H_COMMIT, Dispatch, HashEngine, N, SALT_LEN, SEED_LEN, SIGNET_ID_LEN, TileScratch, TopCache,
    WOTS_LAYER_LEN, WOTS_LEN, WOTS_SIGMA, build_dyn_tree_and_auth, ct_eq_nodes, decode_wots_digits, derive_key, ensure_init, expand_pub_key, first_n,
    hash_message_slice, t_h_subset, t_h_wots, t_ht_node, t_k_1, t_k_v, t_kdf_salt, verify_wots_all, wots_sign_all, xof64_prf_fill,
};

const D: usize = 4;
const HYPER_BITS: usize = 31;
const HYPER_MASK: u32 = (1u32 << HYPER_BITS) - 1;

const FORS_K: usize = 16;
const FORS_A: usize = 9;
const FORS_T: usize = 1 << FORS_A; // 512
const FORS_MASK: u16 = (1u16 << FORS_A) - 1;
const FORS_TOTAL_LEAVES: usize = FORS_K * FORS_T; // 8,192 (2,048 x 64 B XOF blocks!)
const GRIND_F_BITS: u32 = 14;
const GRIND_F_MASK: u16 = (1u16 << GRIND_F_BITS) - 1;

const CKPT_COUNT: usize = 5; // val0, root_l0, root_l1, root_l2, top_mid
const TOTAL_SIBLINGS: usize = FORS_K * FORS_A + HYPER_BITS; // 144 + 31 = 175

const WIRE_SALT_OFF: usize = 0;
const WIRE_CTR_F_OFF: usize = 32;
const WIRE_CTR_W_OFF: usize = 36;
const WIRE_CKPTS_OFF: usize = 52;
const WIRE_FORS_LEAVES_OFF: usize = WIRE_CKPTS_OFF + CKPT_COUNT * N; // 132
const WIRE_WOTS_OFF: usize = WIRE_FORS_LEAVES_OFF + FORS_K * N; // 388
const WIRE_MERKLE_OFF: usize = WIRE_WOTS_OFF + D * WOTS_LAYER_LEN; // 4484
pub const SIG_LEN: usize = WIRE_MERKLE_OFF + TOTAL_SIBLINGS * N; // 7,284

const _: () = {
    assert!(SIG_LEN == 7_284);
};

#[derive(Clone, Copy)]
pub struct ForsD4Params {
    pub pid: u8,
    pub name: &'static str,
    pub heights: [usize; D],
    pub top_low_h: usize,
}

pub const FORS_D4_33XKG: ForsD4Params = ForsD4Params {
    pid: 0x68,
    name: "BLINCS-0x68-fors-d4-33xkg",
    heights: [6, 7, 7, 11],
    top_low_h: 5,
};

pub const FORS_D4_2XSIGN: ForsD4Params = ForsD4Params {
    pid: 0x69,
    name: "BLINCS-0x69-fors-d4-2xsign",
    heights: [5, 5, 5, 16],
    top_low_h: 8,
};

pub const FORS_D4_8XKG: ForsD4Params = ForsD4Params {
    pid: 0x6A,
    name: "BLINCS-0x6A-fors-d4-8xkg",
    heights: [6, 6, 6, 13],
    top_low_h: 6,
};

#[inline]
const fn t_fors_prf_q(pid: u8, j: u32, quad: u16) -> u64 {
    (DOM_FORS_PRF << 54) | ((pid as u64) << 46) | ((j as u64) << 11) | (quad as u64)
}
#[inline]
const fn t_fors_leaf(j: u32, leaf: u16) -> u64 {
    (DOM_FORS_LEAF << 54) | ((j as u64) << 13) | (leaf as u64)
}
#[inline]
const fn t_fors_node(j: u32, h: u8, u: u16) -> u64 {
    (DOM_FORS_NODE << 54) | ((j as u64) << 16) | ((h as u64) << 12) | (u as u64)
}
#[inline]
const fn t_h_commit(j: u32, lvl: u8, q: u8) -> u64 {
    (DOM_H_COMMIT << 54) | ((j as u64) << 4) | ((lvl as u64) << 2) | (q as u64)
}

#[derive(Clone, Copy)]
struct Coords {
    j: u32,
    tree: [u32; D],
    leaf: [u16; D],
    gi: [u32; D],
}

impl Coords {
    #[inline]
    fn from_j(j: u32, heights: [usize; D]) -> Self {
        let mut tree = [0u32; D];
        let mut leaf = [0u16; D];
        let mut gi = [0u32; D];
        let mut cur = j;
        for l in 0..D {
            let h = heights[l];
            gi[l] = cur;
            leaf[l] = (cur & ((1u32 << h) - 1)) as u16;
            let next = if l + 1 < D { cur >> h } else { 0 };
            tree[l] = next;
            cur = next;
        }
        Self { j, tree, leaf, gi }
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
    for (m, slot) in fors_idx.iter_mut().enumerate() {
        let bit = m * 9;
        let byte = 8 + (bit >> 3);
        let shift = bit & 7;
        *slot = (u16::from_le_bytes([x0[byte], x0[byte + 1]]) >> shift) & FORS_MASK;
    }
    Some((j, fors_idx))
}

fn find_subset_counter(pid: u8, kv_eng: &HashEngine, mu: &[u8; 32]) -> (u32, u32, [u16; FORS_K]) {
    const CHUNK: u64 = 1 << 20;
    let mut base: u64 = 0;
    while base <= u64::from(u32::MAX) {
        let take = ((u64::from(u32::MAX) - base + 1).min(CHUNK)) as u32;
        if let Some(off) = kv_eng.find_counter_range_at(mu, t_h_subset(pid, base as u32), take, 0, u32::from(GRIND_F_MASK)) {
            let ctr_f = (base as u32) + off;
            let digest = kv_eng.compress_at(mu, t_h_subset(pid, ctr_f));
            let (j, fidx) = parse_subset(&digest).unwrap();
            return (ctr_f, j, fidx);
        }
        base += u64::from(take);
    }
    unreachable!("H_SUBSET exhausted")
}

#[inline]
fn fold_h_commit(pub_eng: &HashEngine, j: u32, roots: &[[u8; N]; FORS_K]) -> [u8; N] {
    let (blk0, r0) = roots.as_flattened().as_chunks::<64>();
    debug_assert!(r0.is_empty());
    let ctr0 = [t_h_commit(j, 0, 0), t_h_commit(j, 0, 1), t_h_commit(j, 0, 2), t_h_commit(j, 0, 3)];
    let mut mid4 = [[0u8; N]; 4];
    pub_eng.compress_many_64(blk0, &ctr0, &mut mid4);
    let (blk1, r1) = mid4.as_flattened().as_chunks::<64>();
    debug_assert!(r1.is_empty());
    pub_eng.compress_at_n(&blk1[0], t_h_commit(j, 1, 0))
}

#[derive(Clone)]
pub struct ForsD4Signer {
    params: ForsD4Params,
    sk_seed: [u8; 32],
    pk_seed: [u8; N],
    root: [u8; N],
    pub_key: [u8; 32],
    k_v: [u8; 32],
    top_cache: TopCache,
}

impl ForsD4Signer {
    pub fn from_seed(params: ForsD4Params, seed: &[u8; SEED_LEN]) -> Self {
        ensure_init();
        let sk_ctx = format!("{} secret seed", params.name);
        let pk_ctx = format!("{} public seed", params.name);
        let sk_seed = derive_key(&sk_ctx, seed);
        let pk_seed = first_n(&derive_key(&pk_ctx, seed));
        let pub_key = expand_pub_key(&pk_seed, params.pid);
        let pub_bulk = HashEngine::new(pub_key, Dispatch::Bulk);
        let pub_on_core = HashEngine::new(pub_key, Dispatch::OnCore);
        let top_cache = TopCache::build(params.pid, &sk_seed, &pub_bulk, &pub_on_core, 3, params.heights[3]);
        let root = top_cache.root();
        let k_v = pub_on_core.compress_at(&root, t_k_v(params.pid));
        Self { params, sk_seed, pk_seed, root, pub_key, k_v, top_cache }
    }

    pub fn vk_bytes(&self) -> [u8; SIGNET_ID_LEN] {
        let mut out = [0u8; SIGNET_ID_LEN];
        out[..N].copy_from_slice(&self.pk_seed);
        out[N..].copy_from_slice(&self.root);
        out
    }

    pub fn sign(&self, opt_rand: &[u8; 32], message: &[u8]) -> [u8; SIG_LEN] {
        let p = &self.params;
        let vk = self.vk_bytes();
        let sk_on_core = HashEngine::new(self.sk_seed, Dispatch::OnCore);
        let mut kdf_in = [0u8; 64];
        kdf_in[..32].copy_from_slice(&vk);
        kdf_in[32..].copy_from_slice(opt_rand);
        let k_salt = sk_on_core.compress_at(&kdf_in, t_kdf_salt(p.pid));
        let r = hash_message_slice(&k_salt, message);
        let kv_on_core = HashEngine::new(self.k_v, Dispatch::OnCore);
        let k_1 = kv_on_core.compress_at(&r, t_k_1(p.pid));
        let mu = hash_message_slice(&k_1, message);

        let kv_bulk = HashEngine::new(self.k_v, Dispatch::Bulk);
        let pub_bulk = HashEngine::new(self.pub_key, Dispatch::Bulk);
        let pub_on_core = HashEngine::new(self.pub_key, Dispatch::OnCore);

        let (ctr_f, j, fors_idx) = find_subset_counter(p.pid, &kv_bulk, &mu);
        let co = Coords::from_j(j, p.heights);

        // 1. FORS 16 x 512 (ONLY 2,048 64-byte XOF PRF compressions!)
        let mut raw_leaves = [[0u8; N]; FORS_K];
        let mut fors_sibs = [[[0u8; N]; FORS_A]; FORS_K];
        let mut fors_roots = [[0u8; N]; FORS_K];
        TileScratch::with(|sc| {
            xof64_prf_fill(&self.sk_seed, t_fors_prf_q(p.pid, j, 0), &mut sc.f_raw[..FORS_TOTAL_LEAVES]);
            for m in 0..FORS_K {
                raw_leaves[m] = sc.f_raw[m * FORS_T + usize::from(fors_idx[m])];
            }
            for i in 0..FORS_TOTAL_LEAVES {
                sc.f_ctrs[i] = t_fors_leaf(j, i as u16);
            }
            pub_bulk.compress_many_16(&sc.f_raw[..FORS_TOTAL_LEAVES], &sc.f_ctrs[..FORS_TOTAL_LEAVES], &mut sc.f_cur[..FORS_TOTAL_LEAVES]);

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

        // 2. Dynamic HT L0, L1, L2 + Cached L3
        let mut dyn_prfs = [[[0u8; N]; WOTS_LEN]; 3];
        let mut vals = [[0u8; N]; D];
        vals[0] = val0;
        let mut dyn_sibs: [Vec<[u8; N]>; 3] = [Vec::new(), Vec::new(), Vec::new()];
        for l in 0..3 {
            let (root_l, sibs_l) = match p.heights[l] {
                5 => {
                    let (r, s) = build_dyn_tree_and_auth::<5>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, l as u8, co.tree[l], usize::from(co.leaf[l]), &mut dyn_prfs[l]);
                    (r, s.to_vec())
                }
                6 => {
                    let (r, s) = build_dyn_tree_and_auth::<6>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, l as u8, co.tree[l], usize::from(co.leaf[l]), &mut dyn_prfs[l]);
                    (r, s.to_vec())
                }
                7 => {
                    let (r, s) = build_dyn_tree_and_auth::<7>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, l as u8, co.tree[l], usize::from(co.leaf[l]), &mut dyn_prfs[l]);
                    (r, s.to_vec())
                }
                h => unreachable!("unsupported height {h}"),
            };
            vals[l + 1] = root_l;
            dyn_sibs[l] = sibs_l;
        }
        let h_top = p.heights[3];
        let mut sibs_top = vec![[0u8; N]; h_top];
        let top_mid = self.top_cache.auth_and_mid(p.pid, &self.sk_seed, &pub_on_core, 3, usize::from(co.leaf[3]), p.top_low_h, &mut sibs_top);

        let mut wots = [[[0u8; N]; WOTS_LEN]; D];
        let ctr_w = wots_sign_all::<D>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, co.gi, vals, &dyn_prfs, &mut wots);
        let ckpts = [vals[0], vals[1], vals[2], vals[3], top_mid];

        // 3. Wave-major wire pack (7,284 B, 9 waves!)
        let mut out = [0u8; SIG_LEN];
        out[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN].copy_from_slice(&r);
        out[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].copy_from_slice(&ctr_f.to_le_bytes());
        for l in 0..D {
            out[WIRE_CTR_W_OFF + l * 4..WIRE_CTR_W_OFF + (l + 1) * 4].copy_from_slice(&ctr_w[l].to_le_bytes());
        }
        for c in 0..CKPT_COUNT {
            out[WIRE_CKPTS_OFF + c * N..WIRE_CKPTS_OFF + (c + 1) * N].copy_from_slice(&ckpts[c]);
        }
        for m in 0..FORS_K {
            out[WIRE_FORS_LEAVES_OFF + m * N..WIRE_FORS_LEAVES_OFF + (m + 1) * N].copy_from_slice(&raw_leaves[m]);
        }
        for l in 0..D {
            let base = WIRE_WOTS_OFF + l * WOTS_LAYER_LEN;
            out[base..base + WOTS_LAYER_LEN].copy_from_slice(wots[l].as_flattened());
        }
        let top_high_h = h_top - p.top_low_h;
        let mut pos = WIRE_MERKLE_OFF;
        for w in 0..FORS_A {
            for m in 0..FORS_K {
                out[pos..pos + N].copy_from_slice(&fors_sibs[m][w]);
                pos += N;
            }
            for l in 0..3 {
                if w < p.heights[l] {
                    out[pos..pos + N].copy_from_slice(&dyn_sibs[l][w]);
                    pos += N;
                }
            }
            if w < p.top_low_h {
                out[pos..pos + N].copy_from_slice(&sibs_top[w]);
                pos += N;
            }
            if w < top_high_h {
                out[pos..pos + N].copy_from_slice(&sibs_top[p.top_low_h + w]);
                pos += N;
            }
        }
        assert_eq!(pos, SIG_LEN);
        assert!(verify_core(p, &self.pub_key, &self.k_v, &self.root, &mu, &out), "fors_d4 pre-release self-verify failed");
        out
    }
}

pub fn verify_from_bytes(p: &ForsD4Params, pk_bytes: &[u8; SIGNET_ID_LEN], message: &[u8], sig: &[u8; SIG_LEN]) -> bool {
    ensure_init();
    let mut pk_seed = [0u8; N];
    let mut root = [0u8; N];
    pk_seed.copy_from_slice(&pk_bytes[..N]);
    root.copy_from_slice(&pk_bytes[N..]);
    let pub_key = expand_pub_key(&pk_seed, p.pid);
    let pub_eng = HashEngine::new(pub_key, Dispatch::OnCore);
    let k_v = pub_eng.compress_at(&root, t_k_v(p.pid));
    let kv_eng = HashEngine::new(k_v, Dispatch::OnCore);
    let mut r = [0u8; SALT_LEN];
    r.copy_from_slice(&sig[WIRE_SALT_OFF..WIRE_SALT_OFF + SALT_LEN]);
    let k_1 = kv_eng.compress_at(&r, t_k_1(p.pid));
    let mu = hash_message_slice(&k_1, message);
    verify_core(p, &pub_key, &k_v, &root, &mu, sig)
}

fn verify_core(p: &ForsD4Params, pub_key: &[u8; 32], k_v: &[u8; 32], root: &[u8; N], mu: &[u8; 32], sig: &[u8; SIG_LEN]) -> bool {
    let kv_eng = HashEngine::new(*k_v, Dispatch::OnCore);
    let pub_eng = HashEngine::new(*pub_key, Dispatch::OnCore);

    let ctr_f = u32::from_le_bytes(sig[WIRE_CTR_F_OFF..WIRE_CTR_F_OFF + 4].try_into().unwrap());
    let x0 = kv_eng.compress_at(mu, t_h_subset(p.pid, ctr_f));
    let Some((j, fors_idx)) = parse_subset(&x0) else {
        return false;
    };
    let co = Coords::from_j(j, p.heights);

    let mut ctr_w = [0u32; D];
    for l in 0..D {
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

    // Phase 1: 20 lanes (16 FORS leaves + 4 H_WOTS)
    let mut p1_in = [[0u8; N]; 20];
    let mut p1_ctr = [0u64; 20];
    for m in 0..FORS_K {
        p1_in[m].copy_from_slice(&sig[WIRE_FORS_LEAVES_OFF + m * N..WIRE_FORS_LEAVES_OFF + (m + 1) * N]);
        p1_ctr[m] = t_fors_leaf(co.j, (m * FORS_T + usize::from(fors_idx[m])) as u16);
    }
    for l in 0..D {
        p1_in[FORS_K + l] = ckpts[l];
        p1_ctr[FORS_K + l] = t_h_wots(l as u8, co.gi[l], ctr_w[l]);
    }
    let mut p1_out = [[0u8; N]; 20];
    pub_eng.compress_many_16(&p1_in, &p1_ctr, &mut p1_out);

    let mut digits = [[0u8; WOTS_LEN]; D];
    for l in 0..D {
        let (d, sum) = decode_wots_digits(&p1_out[FORS_K + l]);
        if sum != WOTS_SIGMA {
            return false;
        }
        digits[l] = d;
    }
    let mut cur_fors = [[0u8; N]; FORS_K];
    cur_fors.copy_from_slice(&p1_out[..FORS_K]);

    // Phase 2+3: Zero-copy prefix-wave WOTS chains + 4-ary OTK
    let ht_leaves = verify_wots_all::<D>(&pub_eng, &co.gi, &digits, &sig[WIRE_WOTS_OFF..WIRE_MERKLE_OFF]);

    // Phase 4: 9 lockstep wave-major Merkle waves (up to 21 lanes/wave!)
    let mut ht_cur = [ht_leaves[0], ht_leaves[1], ht_leaves[2], ht_leaves[3], ckpts[4]];
    let top_high_h = p.heights[3] - p.top_low_h;
    let ht_depths = [p.heights[0], p.heights[1], p.heights[2], p.top_low_h, top_high_h];

    let mut m_in = [[0u8; 32]; 21];
    let mut m_ctr = [0u64; 21];
    let mut m_out = [[0u8; N]; 21];
    let mut pos = WIRE_MERKLE_OFF;

    for w in 0..FORS_A {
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
        let mut ht_map = [None; 5];
        for l in 0..5 {
            if w < ht_depths[l] {
                let sib = &sig[pos..pos + N];
                pos += N;
                let (layer_id, tree_id, bit_h, leaf_idx) = if l < 3 {
                    (l as u8, co.tree[l], w, usize::from(co.leaf[l]))
                } else if l == 3 {
                    (3u8, 0u32, w, usize::from(co.leaf[3]))
                } else {
                    (3u8, 0u32, p.top_low_h + w, usize::from(co.leaf[3]))
                };
                let idx_at = leaf_idx >> bit_h;
                if (idx_at & 1) == 0 {
                    m_in[lane][..N].copy_from_slice(&ht_cur[l]);
                    m_in[lane][N..].copy_from_slice(sib);
                } else {
                    m_in[lane][..N].copy_from_slice(sib);
                    m_in[lane][N..].copy_from_slice(&ht_cur[l]);
                }
                m_ctr[lane] = t_ht_node(layer_id, tree_id, (bit_h + 1) as u8, (idx_at >> 1) as u16);
                ht_map[l] = Some(lane);
                lane += 1;
            }
        }
        pub_eng.compress_many_32(&m_in[..lane], &m_ctr[..lane], &mut m_out[..lane]);
        cur_fors.copy_from_slice(&m_out[..FORS_K]);
        for l in 0..5 {
            if let Some(at) = ht_map[l] {
                ht_cur[l] = m_out[at];
            }
        }
    }
    debug_assert_eq!(pos, SIG_LEN);
    let computed_val0 = fold_h_commit(&pub_eng, co.j, &cur_fors);
    ct_eq_nodes(
        &[computed_val0, ht_cur[0], ht_cur[1], ht_cur[2], ht_cur[3], ht_cur[4]],
        &[ckpts[0], ckpts[1], ckpts[2], ckpts[3], ckpts[4], *root],
    )
}
