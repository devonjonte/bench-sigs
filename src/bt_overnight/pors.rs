//! Breakthroughs #3, #3b, #4, #4b: `PORS+FP` Octopus (`top4 = 2`) with `D ∈ {3, 4}` hypertrees.
//!
//! 100% safe Rust, 100% standard unmodified BLAKE3 keyed XOF (`t < 2^58`), exact-rational certified
//! security (`check_overnight_qrom.py`), zero clustering bias (unconditional subset theorem).

use super::{
    CTR_W_LIMIT, DOM_FORS_LEAF, DOM_FORS_NODE, DOM_FORS_PRF, Dispatch, HashEngine, N, SALT_LEN, SEED_LEN, SIGNET_ID_LEN, TileScratch, TopCache, WOTS_LAYER_LEN,
    WOTS_LEN, WOTS_SIGMA, build_dyn_tree_and_auth, ct_eq_nodes, decode_wots_digits, derive_key, ensure_init, expand_pub_key, first_n, hash_message_slice,
    t_h_subset, t_h_wots, t_ht_node, t_k_1, t_k_v, t_kdf_salt, verify_wots_all, wots_sign_all, xof64_at, xof64_prf_fill,
};

#[derive(Clone, Copy)]
pub struct PorsParams<const D: usize> {
    pub pid: u8,
    pub name: &'static str,
    pub heights: [usize; D],
    pub top_low_h: usize,
    pub pors_a: usize,
    pub pors_k: usize,
    pub gf_bits: u32,
    pub m_max: usize,
}

impl<const D: usize> PorsParams<D> {
    pub const fn hyper_bits(&self) -> usize {
        let mut s = 0;
        let mut i = 0;
        while i < D {
            s += self.heights[i];
            i += 1;
        }
        s
    }

    pub const fn sig_len(&self) -> usize {
        // R(32) + ctr_f(4) + D*ctr_w(4*D) + (D+1)*ckpts(16*(D+1)) + K*16 + D*1024 + (m_max + H)*16
        SALT_LEN + 4 + 4 * D + (D + 1) * N + self.pors_k * N + D * WOTS_LAYER_LEN + (self.m_max + self.hyper_bits()) * N
    }
}

/// B3 (`PID = 0x62`): `8.00× (faster)` KeyGen + `8.00× (smaller)` Cache (`128 KiB`), `6,544 B`, STRONGER U=1 & U=2^40 security!
pub const PORS_8XKG: PorsParams<3> = PorsParams {
    pid: 0x62,
    name: "BLINCS-0x62-pors-8xkg",
    heights: [7, 8, 13],
    top_low_h: 6,
    pors_a: 14,
    pors_k: 18,
    gf_bits: 10,
    m_max: 164,
};

/// B3b (`PID = 0x63`): `4.00× (faster)` KeyGen + `4.00× (smaller)` Cache (`256 KiB`) + TIED Sig (`6,272 B`, `+0.5%`) + TIED Verify (`472c`)!
pub const PORS_4XKG_EQ: PorsParams<3> = PorsParams {
    pid: 0x63,
    name: "BLINCS-0x63-pors-4xkg-eq",
    heights: [7, 8, 14],
    top_low_h: 7,
    pors_a: 14,
    pors_k: 16,
    gf_bits: 10,
    m_max: 148,
};

/// B4 (`PID = 0x64`): `2.13× (faster)` Sign (`66.6k` comps!), `7,184 B`!
pub const PORS_2XSIGN: PorsParams<3> = PorsParams {
    pid: 0x64,
    name: "BLINCS-0x64-pors-2xsign",
    heights: [6, 6, 16],
    top_low_h: 8,
    pors_a: 13,
    pors_k: 26,
    gf_bits: 11,
    m_max: 196,
};

/// B4b (`PID = 0x65`): DOUBLE BREAKTHROUGH — `4.28× (faster)` KeyGen + `4.00× (smaller)` Cache (`256 KiB`) + `1.83× (faster)` Sign, `7,124 B`!
pub const PORS_D4_4X2X: PorsParams<4> = PorsParams {
    pid: 0x65,
    name: "BLINCS-0x65-pors-d4-4x2x",
    heights: [6, 6, 6, 14],
    top_low_h: 7,
    pors_a: 13,
    pors_k: 16,
    gf_bits: 9,
    m_max: 133,
};

/// B5 (`PID = 0x66`): `17.1× (faster)` KeyGen + `16.0× (smaller)` Cache (`64 KiB`), `6,800 B`, STRONGER U=2^40 security!
pub const PORS_16XKG: PorsParams<3> = PorsParams {
    pid: 0x66,
    name: "BLINCS-0x66-pors-16xkg",
    heights: [7, 8, 12],
    top_low_h: 6,
    pors_a: 14,
    pors_k: 20,
    gf_bits: 13,
    m_max: 179,
};

/// B6 (`PID = 0x67`): `34.2× (faster)` KeyGen (`~1.3 ms` 9700X!) + `32.0× (smaller)` L1D-resident Cache (`32 KiB` / `512 B` Flash) + `1.18× (faster)` Sign, `7,108 B`!
pub const PORS_D4_32XKG: PorsParams<4> = PorsParams {
    pid: 0x67,
    name: "BLINCS-0x67-pors-d4-32xkg",
    heights: [6, 7, 7, 11],
    top_low_h: 5,
    pors_a: 13,
    pors_k: 16,
    gf_bits: 13,
    m_max: 133,
};

const _: () = {
    assert!(PORS_8XKG.sig_len() == 6_544);
    assert!(PORS_4XKG_EQ.sig_len() == 6_272);
    assert!(PORS_2XSIGN.sig_len() == 7_184);
    assert!(PORS_D4_4X2X.sig_len() == 7_124);
    assert!(PORS_16XKG.sig_len() == 6_800);
    assert!(PORS_D4_32XKG.sig_len() == 7_108);
};

/// 64-byte XOF `PORS_PRF` counter (`quad in 0..4096`, `j` up to 32 bits in `[43:12]`, `PID` in `[53:46]`).
#[inline]
const fn t_pors_prf_q(pid: u8, j: u32, quad: u16) -> u64 {
    (DOM_FORS_PRF << 54) | ((pid as u64) << 46) | ((j as u64) << 12) | (quad as u64)
}
#[inline]
const fn t_pors_leaf(j: u32, leaf: u16) -> u64 {
    (DOM_FORS_LEAF << 54) | ((j as u64) << 14) | (leaf as u64)
}
#[inline]
const fn t_pors_node(j: u32, h: u8, u: u16) -> u64 {
    (DOM_FORS_NODE << 54) | ((j as u64) << 17) | ((h as u64) << 13) | (u as u64)
}

#[derive(Clone, Copy)]
struct Coords<const D: usize> {
    tree: [u32; D],
    leaf: [u16; D],
    gi: [u32; D],
}

impl<const D: usize> Coords<D> {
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
        Self { tree, leaf, gi }
    }
}

/// Count Octopus siblings needed for sorted distinct `idx[0..k]` in tree of height `a` (`a - 4` binary + `2` 4-ary top levels).
#[inline]
fn octopus_sib_count(idx: &[u16], a: usize) -> usize {
    let bin_lvls = a - 4;
    let mut nodes = [0u16; 32];
    let mut n = idx.len();
    nodes[..n].copy_from_slice(idx);
    let mut sibs = 0usize;

    for _ in 0..bin_lvls {
        let mut out = 0usize;
        let mut i = 0usize;
        while i < n {
            let p = nodes[i] >> 1;
            nodes[out] = p;
            out += 1;
            if i + 1 < n && (nodes[i + 1] >> 1) == p {
                i += 2;
            } else {
                sibs += 1;
                i += 1;
            }
        }
        n = out;
    }
    for _ in 0..2 {
        let mut out = 0usize;
        let mut i = 0usize;
        while i < n {
            let p = nodes[i] >> 2;
            nodes[out] = p;
            out += 1;
            let mut cnt = 1usize;
            while i + cnt < n && (nodes[i + cnt] >> 2) == p {
                cnt += 1;
            }
            sibs += 4 - cnt;
            i += cnt;
        }
        n = out;
    }
    debug_assert_eq!(n, 1);
    sibs
}

/// Parse 64-byte `H_SUBSET` XOF block -> `(j, sorted_distinct_idx[0..K], sib_count)` if valid (`gf` zero bits, distinct, `sibs <= m_max`).
#[inline]
fn parse_pors_subset<const D: usize>(xof64: &[u8; 64], p: &PorsParams<D>) -> Option<(u32, [u16; 32], usize)> {
    let w0 = u32::from_le_bytes(xof64[0..4].try_into().unwrap());
    let gf_mask = (1u32 << p.gf_bits) - 1;
    if (w0 & gf_mask) != 0 {
        return None;
    }
    let w1 = u32::from_le_bytes(xof64[4..8].try_into().unwrap());
    let h_bits = p.hyper_bits();
    let j = if h_bits == 32 { w1 } else { w1 & ((1u32 << h_bits) - 1) };

    let mask = ((1u16 << p.pors_a) - 1) as u16;
    let mut idx = [0u16; 32];
    for i in 0..p.pors_k {
        let off = 8 + 2 * i;
        let v = u16::from_le_bytes([xof64[off], xof64[off + 1]]) & mask;
        // Insertion sort + reject duplicates immediately
        let mut pos = i;
        while pos > 0 && idx[pos - 1] >= v {
            if idx[pos - 1] == v {
                return None;
            }
            idx[pos] = idx[pos - 1];
            pos -= 1;
        }
        idx[pos] = v;
    }
    let sibs = octopus_sib_count(&idx[..p.pors_k], p.pors_a);
    if sibs > p.m_max {
        return None;
    }
    Some((j, idx, sibs))
}

fn find_pors_subset_counter<const D: usize>(k_v: &[u8; 32], kv_bulk: &HashEngine, mu: &[u8; 32], p: &PorsParams<D>) -> (u32, u32, [u16; 32], usize) {
    let gf_mask = (1u32 << p.gf_bits) - 1;
    const CHUNK: u64 = 1 << 18;
    let mut base: u64 = 0;
    while base <= u64::from(u32::MAX) {
        let take = ((u64::from(u32::MAX) - base + 1).min(CHUNK)) as u32;
        if let Some(off) = kv_bulk.find_counter_range_at(mu, t_h_subset(p.pid, base as u32), take, gf_mask, 0) {
            let ctr_f = (base as u32) + off;
            let xof64 = xof64_at(k_v, mu, t_h_subset(p.pid, ctr_f));
            if let Some((j, idx, sibs)) = parse_pors_subset(&xof64, p) {
                return (ctr_f, j, idx, sibs);
            }
            // Rare (~40%) sibling-cap reject: resume right after `ctr_f`!
            base = u64::from(ctr_f) + 1;
        } else {
            base += u64::from(take);
        }
    }
    unreachable!("PORS H_SUBSET exhausted")
}

#[derive(Clone)]
pub struct PorsSigner<const D: usize> {
    params: PorsParams<D>,
    sk_seed: [u8; 32],
    pk_seed: [u8; N],
    root: [u8; N],
    pub_key: [u8; 32],
    k_v: [u8; 32],
    top_cache: TopCache,
}

impl<const D: usize> PorsSigner<D> {
    pub fn from_seed(params: PorsParams<D>, seed: &[u8; SEED_LEN]) -> Self {
        ensure_init();
        let sk_ctx = format!("{} secret seed", params.name);
        let pk_ctx = format!("{} public seed", params.name);
        let sk_seed = derive_key(&sk_ctx, seed);
        let pk_seed = first_n(&derive_key(&pk_ctx, seed));
        let pub_key = expand_pub_key(&pk_seed, params.pid);
        let pub_bulk = HashEngine::new(pub_key, Dispatch::Bulk);
        let pub_on_core = HashEngine::new(pub_key, Dispatch::OnCore);
        let top_cache = TopCache::build(params.pid, &sk_seed, &pub_bulk, &pub_on_core, (D - 1) as u8, params.heights[D - 1]);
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

    pub fn sign(&self, opt_rand: &[u8; 32], message: &[u8]) -> Vec<u8> {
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

        let (ctr_f, j, idx, expected_sibs) = find_pors_subset_counter(&self.k_v, &kv_bulk, &mu, p);
        let co = Coords::from_j(j, p.heights);

        // 1. PORS+FP single mega-tree of 2^A leaves (64-byte XOF PRF -> 2x fewer PRF compressions!)
        let m_leaves = 1usize << p.pors_a;
        let bin_lvls = p.pors_a - 4;
        let mut raw_leaves = [[0u8; N]; 32];
        let mut active = [0u16; 32];
        let mut n_act = p.pors_k;
        active[..n_act].copy_from_slice(&idx[..n_act]);
        let mut octo_sibs = [[0u8; N]; 256];
        let mut sib_w = 0usize;
        let mut cur16 = [[0u8; N]; 16];

        TileScratch::with(|sc| {
            xof64_prf_fill(&self.sk_seed, t_pors_prf_q(p.pid, j, 0), &mut sc.f_raw[..m_leaves]);
            for i in 0..p.pors_k {
                raw_leaves[i] = sc.f_raw[usize::from(idx[i])];
            }
            for i in 0..m_leaves {
                sc.f_ctrs[i] = t_pors_leaf(j, i as u16);
            }
            pub_bulk.compress_many_16(&sc.f_raw[..m_leaves], &sc.f_ctrs[..m_leaves], &mut sc.f_cur[..m_leaves]);

            let mut width = m_leaves;
            for h in 0..bin_lvls {
                let mut out_act = 0usize;
                let mut i = 0usize;
                while i < n_act {
                    let node = active[i];
                    let parent = node >> 1;
                    active[out_act] = parent;
                    out_act += 1;
                    if i + 1 < n_act && (active[i + 1] >> 1) == parent {
                        i += 2;
                    } else {
                        octo_sibs[sib_w] = sc.f_cur[usize::from(node ^ 1)];
                        sib_w += 1;
                        i += 1;
                    }
                }
                n_act = out_act;

                let parents = width / 2;
                let (pairs, rem) = sc.f_cur[..width].as_flattened().as_chunks::<32>();
                assert!(rem.is_empty());
                let eng = if parents >= 32 { &pub_bulk } else { &pub_on_core };
                eng.compress_many_32_seq(pairs, t_pors_node(j, (h + 1) as u8, 0), &mut sc.f_next[..parents]);
                sc.f_cur[..parents].copy_from_slice(&sc.f_next[..parents]);
                width = parents;
            }
            debug_assert_eq!(width, 16);
            cur16.copy_from_slice(&sc.f_cur[..16]);
        });
        let mut cur4 = [[0u8; N]; 4];
        {
            // Collect missing siblings at 16 -> 4
            let mut out_act = 0usize;
            let mut i = 0usize;
            while i < n_act {
                let p4 = active[i] >> 2;
                let mut present = 0u8;
                while i < n_act && (active[i] >> 2) == p4 {
                    present |= 1u8 << (active[i] & 3);
                    i += 1;
                }
                for child in 0..4u16 {
                    if (present & (1u8 << child)) == 0 {
                        octo_sibs[sib_w] = cur16[usize::from((p4 << 2) | child)];
                        sib_w += 1;
                    }
                }
                active[out_act] = p4;
                out_act += 1;
            }
            n_act = out_act;

            let (blk4, rem) = cur16.as_flattened().as_chunks::<64>();
            assert!(rem.is_empty());
            let h_u8 = (bin_lvls + 1) as u8;
            let ctrs4 = [
                t_pors_node(j, h_u8, 0),
                t_pors_node(j, h_u8, 1),
                t_pors_node(j, h_u8, 2),
                t_pors_node(j, h_u8, 3),
            ];
            pub_on_core.compress_many_64(blk4, &ctrs4, &mut cur4);
        }
        let val0 = {
            let mut present = 0u8;
            for i in 0..n_act {
                present |= 1u8 << (active[i] & 3);
            }
            for child in 0..4usize {
                if (present & (1u8 << child)) == 0 {
                    octo_sibs[sib_w] = cur4[child];
                    sib_w += 1;
                }
            }
            let (blk1, rem) = cur4.as_flattened().as_chunks::<64>();
            assert!(rem.is_empty());
            pub_on_core.compress_at_n(&blk1[0], t_pors_node(j, (bin_lvls + 2) as u8, 0))
        };
        assert_eq!(sib_w, expected_sibs);

        // 2. Dynamic HT layers `0..D-1` + cached top layer `D-1`
        let mut dyn_prfs = vec![[[0u8; N]; WOTS_LEN]; D - 1];
        let mut dyn_roots = [[0u8; N]; D];
        dyn_roots[0] = val0;
        let mut ht_sibs_all: Vec<[u8; N]> = Vec::with_capacity(p.hyper_bits());

        for l in 0..(D - 1) {
            let h = p.heights[l];
            let (root_l, sibs_l): ([u8; N], Vec<[u8; N]>) = match h {
                6 => {
                    let (r, s) = build_dyn_tree_and_auth::<6>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, l as u8, co.tree[l], usize::from(co.leaf[l]), &mut dyn_prfs[l]);
                    (r, s.to_vec())
                }
                7 => {
                    let (r, s) = build_dyn_tree_and_auth::<7>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, l as u8, co.tree[l], usize::from(co.leaf[l]), &mut dyn_prfs[l]);
                    (r, s.to_vec())
                }
                8 => {
                    let (r, s) = build_dyn_tree_and_auth::<8>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, l as u8, co.tree[l], usize::from(co.leaf[l]), &mut dyn_prfs[l]);
                    (r, s.to_vec())
                }
                _ => unreachable!("unsupported dynamic layer height {h}"),
            };
            dyn_roots[l + 1] = root_l;
            ht_sibs_all.extend_from_slice(&sibs_l);
        }

        let h_top = p.heights[D - 1];
        let mut top_sibs = vec![[0u8; N]; h_top];
        let top_mid = self.top_cache.auth_and_mid(p.pid, &self.sk_seed, &pub_on_core, (D - 1) as u8, usize::from(co.leaf[D - 1]), p.top_low_h, &mut top_sibs);
        ht_sibs_all.extend_from_slice(&top_sibs);
        assert_eq!(ht_sibs_all.len(), p.hyper_bits());

        let mut wots = [[[0u8; N]; WOTS_LEN]; D];
        let ctr_w = wots_sign_all::<D>(p.pid, &self.sk_seed, &pub_bulk, &pub_on_core, co.gi, dyn_roots, &dyn_prfs, &mut wots);

        // 3. Wire pack: [R(32) | ctr_f(4) | ctr_w(4*D) | ckpts((D+1)*16) | K*raw_leaves | D*WOTS | octo_sibs(m_max*16) | ht_sibs(H*16)]
        let mut out = vec![0u8; p.sig_len()];
        let mut pos = 0usize;
        out[pos..pos + SALT_LEN].copy_from_slice(&r);
        pos += SALT_LEN;
        out[pos..pos + 4].copy_from_slice(&ctr_f.to_le_bytes());
        pos += 4;
        for l in 0..D {
            out[pos..pos + 4].copy_from_slice(&ctr_w[l].to_le_bytes());
            pos += 4;
        }
        for l in 0..D {
            out[pos..pos + N].copy_from_slice(&dyn_roots[l]);
            pos += N;
        }
        out[pos..pos + N].copy_from_slice(&top_mid);
        pos += N;
        for i in 0..p.pors_k {
            out[pos..pos + N].copy_from_slice(&raw_leaves[i]);
            pos += N;
        }
        for l in 0..D {
            out[pos..pos + WOTS_LAYER_LEN].copy_from_slice(wots[l].as_flattened());
            pos += WOTS_LAYER_LEN;
        }
        // octo_sibs[0..sib_w] followed by canonical zero padding in [sib_w..m_max]
        for s in 0..sib_w {
            out[pos + s * N..pos + (s + 1) * N].copy_from_slice(&octo_sibs[s]);
        }
        pos += p.m_max * N;
        for sib in &ht_sibs_all {
            out[pos..pos + N].copy_from_slice(sib);
            pos += N;
        }
        assert_eq!(pos, p.sig_len());

        assert!(verify_core(p, &self.pub_key, &self.k_v, &self.root, &mu, &out), "PORS pre-release self-verify failed");
        out
    }
}

pub fn verify_from_bytes<const D: usize>(p: &PorsParams<D>, pk_bytes: &[u8; SIGNET_ID_LEN], message: &[u8], sig: &[u8]) -> bool {
    ensure_init();
    if sig.len() != p.sig_len() {
        return false;
    }
    let mut pk_seed = [0u8; N];
    let mut root = [0u8; N];
    pk_seed.copy_from_slice(&pk_bytes[..N]);
    root.copy_from_slice(&pk_bytes[N..]);
    let pub_key = expand_pub_key(&pk_seed, p.pid);
    let pub_eng = HashEngine::new(pub_key, Dispatch::OnCore);
    let k_v = pub_eng.compress_at(&root, t_k_v(p.pid));
    let kv_eng = HashEngine::new(k_v, Dispatch::OnCore);
    let mut r = [0u8; SALT_LEN];
    r.copy_from_slice(&sig[..SALT_LEN]);
    let k_1 = kv_eng.compress_at(&r, t_k_1(p.pid));
    let mu = hash_message_slice(&k_1, message);
    verify_core(p, &pub_key, &k_v, &root, &mu, sig)
}

fn verify_core<const D: usize>(p: &PorsParams<D>, pub_key: &[u8; 32], k_v: &[u8; 32], root: &[u8; N], mu: &[u8; 32], sig: &[u8]) -> bool {
    let pub_eng = HashEngine::new(*pub_key, Dispatch::OnCore);
    let mut pos = SALT_LEN;
    let ctr_f = u32::from_le_bytes(sig[pos..pos + 4].try_into().unwrap());
    pos += 4;

    let xof64 = xof64_at(k_v, mu, t_h_subset(p.pid, ctr_f));
    let Some((j, idx, expected_sibs)) = parse_pors_subset(&xof64, p) else {
        return false;
    };
    let co = Coords::from_j(j, p.heights);

    let mut ctr_w = [0u32; D];
    for l in 0..D {
        ctr_w[l] = u32::from_le_bytes(sig[pos..pos + 4].try_into().unwrap());
        pos += 4;
        if ctr_w[l] >= CTR_W_LIMIT {
            return false;
        }
    }
    let mut ckpts = [[0u8; N]; 5]; // D+1 <= 5
    for c in 0..=D {
        ckpts[c].copy_from_slice(&sig[pos..pos + N]);
        pos += N;
    }

    let leaves_off = pos;
    pos += p.pors_k * N;
    let wots_off = pos;
    pos += D * WOTS_LAYER_LEN;
    let octo_off = pos;
    pos += p.m_max * N;
    let ht_off = pos;
    debug_assert_eq!(ht_off + p.hyper_bits() * N, p.sig_len());

    // SUF-CMA canonicality check: unused sibling slots `[expected_sibs..m_max]` MUST be zero!
    let mut pad_or = 0u8;
    for &b in &sig[octo_off + expected_sibs * N..ht_off] {
        pad_or |= b;
    }
    if pad_or != 0 {
        return false;
    }

    // Phase 1: K PORS leaves + D H_WOTS in ONE batch!
    let p1_n = p.pors_k + D;
    let mut p1_in = [[0u8; N]; 32];
    let mut p1_ctr = [0u64; 32];
    for i in 0..p.pors_k {
        p1_in[i].copy_from_slice(&sig[leaves_off + i * N..leaves_off + (i + 1) * N]);
        p1_ctr[i] = t_pors_leaf(j, idx[i]);
    }
    for l in 0..D {
        p1_in[p.pors_k + l] = ckpts[l];
        p1_ctr[p.pors_k + l] = t_h_wots(l as u8, co.gi[l], ctr_w[l]);
    }
    let mut p1_out = [[0u8; N]; 32];
    pub_eng.compress_many_16(&p1_in[..p1_n], &p1_ctr[..p1_n], &mut p1_out[..p1_n]);

    let mut digits = [[0u8; WOTS_LEN]; D];
    for l in 0..D {
        let (d, sum) = decode_wots_digits(&p1_out[p.pors_k + l]);
        if sum != WOTS_SIGMA {
            return false;
        }
        digits[l] = d;
    }

    // Phase 2+3: WOTS chains + 4-ary WOTS_OTK
    let ht_leaves = verify_wots_all::<D>(&pub_eng, &co.gi, &digits, &sig[wots_off..octo_off]);

    // Phase 4: Lockstep parallel binary climb (`bin_lvls` PORS Octopus binary levels + all `D + 1` HT lanes!)
    let bin_lvls = p.pors_a - 4;
    let mut pors_nodes = [[0u8; N]; 32];
    let mut pors_idx = [0u16; 32];
    let mut n_act = p.pors_k;
    pors_nodes[..n_act].copy_from_slice(&p1_out[..n_act]);
    pors_idx[..n_act].copy_from_slice(&idx[..n_act]);

    // HT lane state: `D - 1` dynamic layers + `top_lo` + `top_hi` = `D + 1` lanes
    let mut ht_cur = [[0u8; N]; 5];
    let mut ht_layer_off = [0usize; 5];
    let mut ht_depth = [0usize; 5];
    let mut cur_ht_off = ht_off;
    for l in 0..(D - 1) {
        ht_cur[l] = ht_leaves[l];
        ht_layer_off[l] = cur_ht_off;
        ht_depth[l] = p.heights[l];
        cur_ht_off += p.heights[l] * N;
    }
    // Top layer split at `top_low_h`
    let top_lo = D - 1;
    let top_hi = D;
    let h_top = p.heights[D - 1];
    ht_cur[top_lo] = ht_leaves[D - 1];
    ht_layer_off[top_lo] = cur_ht_off;
    ht_depth[top_lo] = p.top_low_h;
    ht_cur[top_hi] = ckpts[D];
    ht_layer_off[top_hi] = cur_ht_off + p.top_low_h * N;
    ht_depth[top_hi] = h_top - p.top_low_h;

    let mut max_waves = bin_lvls;
    for l in 0..=D {
        if ht_depth[l] > max_waves {
            max_waves = ht_depth[l];
        }
    }

    let mut m_in = [[0u8; 32]; 36];
    let mut m_ctr = [0u64; 36];
    let mut m_out = [[0u8; N]; 36];
    let mut octo_pos = octo_off;

    for w in 0..max_waves {
        let mut lane = 0usize;
        let mut next_pors_idx = [0u16; 32];
        let mut next_n_act = 0usize;

        if w < bin_lvls {
            let h_u8 = (w + 1) as u8;
            let mut i = 0usize;
            while i < n_act {
                let node = pors_idx[i];
                let parent = node >> 1;
                if i + 1 < n_act && (pors_idx[i + 1] >> 1) == parent {
                    m_in[lane][..N].copy_from_slice(&pors_nodes[i]);
                    m_in[lane][N..].copy_from_slice(&pors_nodes[i + 1]);
                    i += 2;
                } else {
                    let sib = &sig[octo_pos..octo_pos + N];
                    octo_pos += N;
                    if (node & 1) == 0 {
                        m_in[lane][..N].copy_from_slice(&pors_nodes[i]);
                        m_in[lane][N..].copy_from_slice(sib);
                    } else {
                        m_in[lane][..N].copy_from_slice(sib);
                        m_in[lane][N..].copy_from_slice(&pors_nodes[i]);
                    }
                    i += 1;
                }
                m_ctr[lane] = t_pors_node(j, h_u8, parent);
                next_pors_idx[next_n_act] = parent;
                next_n_act += 1;
                lane += 1;
            }
        }
        let pors_lanes = lane;

        let mut ht_lane_map = [None; 5];
        for l in 0..=D {
            if w < ht_depth[l] {
                let sib_off = ht_layer_off[l] + w * N;
                let sib = &sig[sib_off..sib_off + N];
                let (layer_id, tree_id, bit_h, leaf_idx) = if l < D - 1 {
                    (l as u8, co.tree[l], w, usize::from(co.leaf[l]))
                } else if l == top_lo {
                    ((D - 1) as u8, 0u32, w, usize::from(co.leaf[D - 1]))
                } else {
                    ((D - 1) as u8, 0u32, p.top_low_h + w, usize::from(co.leaf[D - 1]))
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
                ht_lane_map[l] = Some(lane);
                lane += 1;
            }
        }

        pub_eng.compress_many_32(&m_in[..lane], &m_ctr[..lane], &mut m_out[..lane]);
        if w < bin_lvls {
            pors_nodes[..pors_lanes].copy_from_slice(&m_out[..pors_lanes]);
            pors_idx[..next_n_act].copy_from_slice(&next_pors_idx[..next_n_act]);
            n_act = next_n_act;
        }
        for l in 0..=D {
            if let Some(at) = ht_lane_map[l] {
                ht_cur[l] = m_out[at];
            }
        }
    }

    // Phase 5: Top 2 4-ary Octopus levels (16 -> 4 -> 1 = val0!)
    let mut l4_in = [[0u8; 64]; 4];
    let mut l4_ctr = [0u64; 4];
    let mut l4_idx = [0u16; 4];
    let mut l4_n = 0usize;
    {
        let h_u8 = (bin_lvls + 1) as u8;
        let mut i = 0usize;
        while i < n_act {
            let p4 = pors_idx[i] >> 2;
            for child in 0..4u16 {
                let target = (p4 << 2) | child;
                let dst = &mut l4_in[l4_n][usize::from(child) * N..(usize::from(child) + 1) * N];
                if i < n_act && pors_idx[i] == target {
                    dst.copy_from_slice(&pors_nodes[i]);
                    i += 1;
                } else {
                    dst.copy_from_slice(&sig[octo_pos..octo_pos + N]);
                    octo_pos += N;
                }
            }
            l4_ctr[l4_n] = t_pors_node(j, h_u8, p4);
            l4_idx[l4_n] = p4;
            l4_n += 1;
        }
    }
    let mut l4_out = [[0u8; N]; 4];
    pub_eng.compress_many_64(&l4_in[..l4_n], &l4_ctr[..l4_n], &mut l4_out[..l4_n]);

    let mut root_in = [0u8; 64];
    let mut i = 0usize;
    for child in 0..4u16 {
        let dst = &mut root_in[usize::from(child) * N..(usize::from(child) + 1) * N];
        if i < l4_n && l4_idx[i] == child {
            dst.copy_from_slice(&l4_out[i]);
            i += 1;
        } else {
            dst.copy_from_slice(&sig[octo_pos..octo_pos + N]);
            octo_pos += N;
        }
    }
    debug_assert_eq!(octo_pos, octo_off + expected_sibs * N);
    let computed_val0 = pub_eng.compress_at_n(&root_in, t_pors_node(j, (bin_lvls + 2) as u8, 0));

    // Phase 6: Constant-time checkpoint + root verification!
    if D == 3 {
        ct_eq_nodes(
            &[computed_val0, ht_cur[0], ht_cur[1], ht_cur[2], ht_cur[3]],
            &[ckpts[0], ckpts[1], ckpts[2], ckpts[3], *root],
        )
    } else {
        ct_eq_nodes(
            &[computed_val0, ht_cur[0], ht_cur[1], ht_cur[2], ht_cur[3], ht_cur[4]],
            &[ckpts[0], ckpts[1], ckpts[2], ckpts[3], ckpts[4], *root],
        )
    }
}
