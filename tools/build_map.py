#!/usr/bin/env python3
"""Parse sig-bench-v1 fleet stdout.txt files and generate a detailed, explorable
HTML benchmark map (sig-bench.map.html) styled in bench-hashes' visual language."""

import json
import math
import os
import statistics
import sys
from pathlib import Path

HOST_META = {
    "apple-m6": {
        "short": "Apple M6",
        "arch": "ARM64 · SME2 + NEON + SHA3",
        "kind": "Desktop",
    },
    "apple-m4": {
        "short": "Apple M4",
        "arch": "ARM64 · SME + NEON + SHA3",
        "kind": "Desktop",
    },
    "x86-9700x": {
        "short": "Ryzen 7 9700X",
        "arch": "Zen 5 · AVX-512 + VAES",
        "kind": "Desktop",
    },
    "x86-epyc-9255": {
        "short": "EPYC 9255",
        "arch": "Zen 5 · AVX-512 + VAES",
        "kind": "Server",
    },
    "x86-icelake": {
        "short": "Xeon Ice Lake",
        "arch": "Ice Lake · AVX-512 + VAES",
        "kind": "Server",
    },
    "x86-avx2": {
        "short": "2x EPYC 7443",
        "arch": "Zen 3 · AVX2 + AES-NI",
        "kind": "Server",
    },
    "arm-vm": {
        "short": "AmpereOne (VM)",
        "arch": "ARM64 · NEON + Crypto (Linux VM)",
        "kind": "VM",
    },
}

CONTENDER_INFO = {
    "signet": {
        "name": "BLINCS-128-0x58",
        "short": "BLINCS-128-0x58",
        "color": "#6d28d9",
        "param": "BLINCS-BLAKE3-q40-128-hc16-7-7-7-7-14 (PID = 0x58, 128-bit HC16)",
        "impl": "servil-software-factory/signet (blincs-pid58, 05933b60) + blake3-servil-core =0.15.0",
        "repo_url": "https://github.com/devonjonte/signet",
        "commit": "05933b60d3bb2a51e3bc5757239d26e6d02600cc",
        "assumption": "Hash-only (BLAKE3, N = 16 B, 128-bit, HC16, q ≤ 2⁴⁰)",
        "pk_bytes": 32,
        "sk_bytes": 32,
        "sig_bytes": 6720,
        "wire_bytes": 6752,
    },
    "signet144": {
        "name": "BLINCS-144-0x59",
        "short": "BLINCS-144-0x59",
        "color": "#4f46e5",
        "param": "BLINCS-BLAKE3-q40-160-hc16-7-7-7-7-14 (PID = 0x59, 144-bit HC16)",
        "impl": "servil-software-factory/signet (blincs144-pid59, fff5f24d) + blake3-servil-core =0.15.0",
        "repo_url": "https://github.com/devonjonte/signet",
        "commit": "fff5f24d5fe39d6e7979180bcf91dac4e86f17ce",
        "assumption": "Hash-only (BLAKE3, N = 20 B, 144-bit, HC16, q ≤ 2⁴⁰)",
        "pk_bytes": 40,
        "sk_bytes": 32,
        "sig_bytes": 9712,
        "wire_bytes": 9752,
    },
    "mldsa44": {
        "name": "ML-DSA-44 (mldsa-native)",
        "short": "ML-DSA-44",
        "color": "#0284c7",
        "param": "FIPS 204 ML-DSA-44 (Cat. 2)",
        "impl": "pq-code-package/mldsa-native v2.1.0 (native AVX2/AVX-512/NEON C90 + asm)",
        "repo_url": "https://github.com/pq-code-package/mldsa-native",
        "commit": "c9999d77599a9f0f0281ad745ad59a83f177b22c",
        "assumption": "Module-LWE / Module-SIS lattices",
        "pk_bytes": 1312,
        "sk_bytes": 2560,
        "sig_bytes": 2420,
        "wire_bytes": 3732,
    },
    "mldsa44_vg": {
        "name": "ML-DSA-44 (VG)",
        "short": "ML-DSA-44 (VG)",
        "color": "#db2777",
        "param": "FIPS 204 ML-DSA-44 (Cat. 2)",
        "impl": "pyca/verified-garbage (Lean-verified Rust + AVX2/NEON/SHA3 asm)",
        "repo_url": "https://github.com/pyca/verified-garbage",
        "commit": "4d377d816f6d2920de6ba09db61921c40b7a46cc",
        "assumption": "Module-LWE / Module-SIS lattices",
        "pk_bytes": 1312,
        "sk_bytes": 2560,
        "sig_bytes": 2420,
        "wire_bytes": 3732,
    },
    "faest_em_128s": {
        "name": "FAEST-EM-128s",
        "short": "FAEST-EM-128s",
        "color": "#d97706",
        "param": "FAEST v3.0.0 EM-128s (Cat. 1)",
        "impl": "faest-sign/faest-arch-opt v3.0.0 (AVX2/VAES/ARMv8-crypto) + XKCP eb5244d6",
        "repo_url": "https://github.com/faest-sign/faest-arch-opt",
        "commit": "1d8330979cb467c54edac43ffe695da249fa3417",
        "assumption": "AES-128 (Even-Mansour) + VOLE-in-the-head",
        "pk_bytes": 32,
        "sk_bytes": 32,
        "sig_bytes": 3466,
        "wire_bytes": 3498,
    },
    "slh_dsa_sha2_128s": {
        "name": "SLH-DSA-SHA2-128s",
        "short": "SLH-DSA-128s",
        "color": "#059669",
        "param": "FIPS 205 SHA2-128s (Cat. 1)",
        "impl": "sphincs/sphincsplus (sha2-avx2 on x86-64, ref on ARM64; thash_sha2_simple)",
        "repo_url": "https://github.com/sphincs/sphincsplus",
        "commit": "7ec789ace6874d875f4bb84cb61b81155398167e",
        "assumption": "Hash-only (SHA-256, q ≤ 2⁶⁴)",
        "pk_bytes": 32,
        "sk_bytes": 64,
        "sig_bytes": 7856,
        "wire_bytes": 7888,
    },
}


def parse_host_stdout(host_key: str, path: Path):
    text = path.read_text(encoding="utf-8", errors="replace")
    meta = {
        "host": host_key,
        **HOST_META.get(host_key, {"short": host_key, "arch": "", "kind": "Host"}),
        "cpu": "",
        "governor": "",
        "wall_clock": "",
        "counter_overhead": "",
    }
    # cells[(contender, workload, point)] -> list of sample dicts
    cells = {}
    cur_round = -1
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if line.startswith("=== BEGIN_RUN "):
            for tok in line.split():
                if tok.startswith("round="):
                    cur_round = int(tok.split("=", 1)[1])
            continue
        if line.startswith("#meta\t"):
            parts = line.split("\t", 2)
            if len(parts) == 3:
                k, v = parts[1], parts[2]
                if k in ("cpu", "governor", "wall_clock", "counter_overhead") and not meta[k]:
                    meta[k] = v
            continue
        if not line or line.startswith("===") or line.startswith("contender\t") or line.startswith("SELF-TEST"):
            continue
        parts = line.split("\t")
        if len(parts) != 11:
            continue
        contender, workload, point = parts[0], parts[1], parts[2]
        if contender not in CONTENDER_INFO:
            continue
        try:
            nbytes = int(parts[3])
            calls = int(parts[4])
            wall_ns = int(parts[5])
            cycles = int(parts[6])
            insns = int(parts[7])
            cm = int(parts[8])
            mhz = int(parts[9])
            e_pct = int(parts[10])
        except ValueError:
            continue
        if calls <= 0:
            continue
        key = (contender, workload, point)
        cells.setdefault(key, []).append(
            {
                "round": cur_round,
                "bytes": nbytes,
                "calls": calls,
                "ns": wall_ns / calls,
                "cyc": cycles / calls if cycles > 0 else 0.0,
                "ins": insns / calls if insns > 0 else 0.0,
                "cm": cm / calls if cm > 0 else 0.0,
                "mhz": mhz,
                "e_pct": e_pct,
            }
        )

    summary = {}
    for (contender, workload, point), samples in cells.items():
        ns_vals = sorted(s["ns"] for s in samples)
        cyc_vals = [s["cyc"] for s in samples if s["cyc"] > 0]
        ins_vals = [s["ins"] for s in samples if s["ins"] > 0]
        cm_vals = [s["cm"] for s in samples if s["cm"] > 0]
        mhz_vals = [s["mhz"] for s in samples if s["mhz"] > 0]
        med_ns = statistics.median(ns_vals)
        q1_ns = ns_vals[len(ns_vals) // 4]
        q3_ns = ns_vals[(3 * len(ns_vals)) // 4]
        med_cyc = statistics.median(cyc_vals) if cyc_vals else 0.0
        med_ins = statistics.median(ins_vals) if ins_vals else 0.0
        med_cm = statistics.median(cm_vals) if cm_vals else 0.0
        med_mhz = statistics.median(mhz_vals) if mhz_vals else 0.0
        ipc = (med_ins / med_cyc) if med_cyc > 0 else 0.0
        nbytes = samples[0]["bytes"]
        summary.setdefault(workload, {}).setdefault(point, {})[contender] = {
            "bytes": nbytes,
            "n_batches": len(samples),
            "total_calls": sum(s["calls"] for s in samples),
            "median_ns": round(med_ns, 2),
            "q1_ns": round(q1_ns, 2),
            "q3_ns": round(q3_ns, 2),
            "min_ns": round(ns_vals[0], 2),
            "max_ns": round(ns_vals[-1], 2),
            "cycles": round(med_cyc, 1),
            "insns": round(med_ins, 1),
            "cache_misses": round(med_cm, 1),
            "ipc": round(ipc, 2),
            "mhz": round(med_mhz),
            "samples": [
                {"r": s["round"], "ns": round(s["ns"], 2), "cyc": round(s["cyc"], 1)}
                for s in samples
            ],
        }
    return {"meta": meta, "data": summary}


HTML_TEMPLATE = r"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>BLINCS-128 &amp; BLINCS-144 vs SLH-DSA-128s vs ML-DSA-44 vs FAEST-EM-128s — Benchmark Map</title>
<style>
:root {
  --bg: #fdfdfc;
  --card: #ffffff;
  --ink: #111827;
  --ink2: #374151;
  --muted: #6b7280;
  --line: #e5e7eb;
  --accent: #4c1d95;
  --accent-bright: #6d28d9;
  --accent-bg: #f5f3ff;
  --accent-border: #c4b5fd;
}
* { box-sizing: border-box; }
body {
  font: 14px/1.5 -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  color: var(--ink);
  background: var(--bg);
  margin: 0;
  padding: 24px 28px 64px;
  max-width: 1240px;
}
h1 { font-size: 21px; margin: 0 0 6px; letter-spacing: -0.01em; }
h2 { font-size: 16px; margin: 30px 0 8px; color: var(--ink); }
h3 { font-size: 13px; margin: 0 0 8px; color: var(--ink2); font-weight: 600; }
.sub { color: var(--muted); margin: 0 0 12px; max-width: 960px; }
.mono { font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; font-variant-numeric: tabular-nums; }
.run { color: var(--ink2); font-size: 13px; margin: 0 0 14px; }
.run summary { cursor: pointer; width: fit-content; color: var(--muted); font-size: 12px; }
.run dl { display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: 5px 16px; margin: 8px 0 10px 12px; max-width: 980px; font-size: 12px; }
.run dt { color: #4b5563; font-weight: 500; }
.run dd { margin: 0; overflow-wrap: anywhere; }

/* Sticky control bar matching bench-hashes */
.bar {
  position: sticky; top: 0; z-index: 20;
  background: rgba(253, 253, 252, 0.96);
  backdrop-filter: blur(6px);
  border-bottom: 1px solid var(--line);
  padding: 8px 0 10px;
  margin: 0 0 18px;
  display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: center;
}
.bar-group { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
.bar-label { font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin-right: 2px; }
.pill {
  font: 12px inherit; border: 1px solid #d1d5db; background: #fff; color: var(--ink2);
  border-radius: 14px; padding: 4px 11px; cursor: pointer; transition: all .12s;
  display: inline-flex; align-items: center; gap: 6px;
}
.pill:hover { border-color: var(--accent-border); background: var(--accent-bg); }
.pill.active { border-color: var(--accent-border); background: var(--accent-bg); color: var(--accent); font-weight: 600; }
.pill.off { opacity: 0.35; text-decoration: line-through; }
.sw { display: inline-block; width: 9px; height: 9px; border-radius: 2px; flex-shrink: 0; }

/* Cards & layout grids */
.two-col { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 16px; }
@media (max-width: 860px) { .two-col { grid-template-columns: 1fr; } body { padding: 14px; } }
.panel {
  background: var(--card); border: 1px solid var(--line); border-radius: 10px;
  padding: 14px 16px;
}
.panel-head { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; margin-bottom: 10px; }
.panel-note { font-size: 11px; color: var(--muted); }

/* Horizontal metric bars */
.bar-row { display: grid; grid-template-columns: 118px minmax(0, 1fr) 122px; gap: 8px; align-items: center; margin: 7px 0; }
.bar-name { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; display: flex; align-items: center; gap: 6px; }
.bar-track { height: 18px; background: #f3f4f6; border-radius: 4px; overflow: hidden; position: relative; }
.bar-fill { height: 100%; border-radius: 4px 0 0 4px; transition: width .2s ease; }
.bar-fill.solo { border-radius: 4px; }
.bar-fill.split-pk {
  position: absolute; top: 0; border-radius: 0 4px 4px 0;
  border-left: 1.5px solid #fff;
  background-image: repeating-linear-gradient(135deg, rgba(255,255,255,0.45) 0 3px, transparent 3px 6px);
  opacity: 0.72;
}
.wire-legend { display: flex; gap: 14px; font-size: 11px; color: var(--muted); margin: -2px 0 8px; }
.wire-legend span { display: inline-flex; align-items: center; gap: 5px; }
.wire-legend i { display: inline-block; width: 12px; height: 9px; border-radius: 2px; background: #4b5563; }
.wire-legend i.pk { opacity: 0.65; background-image: repeating-linear-gradient(135deg, rgba(255,255,255,0.55) 0 2px, transparent 2px 4px); }
.bar-val { font-size: 12px; text-align: right; color: var(--ink); white-space: nowrap; }
.bar-sub { font-size: 11px; color: var(--muted); margin-top: -2px; margin-bottom: 8px; padding-left: 126px; }

/* Contender profile strip (clickable on/off toggles) */
.profiles { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; margin-bottom: 18px; }
@media (max-width: 860px) { .profiles { grid-template-columns: repeat(auto-fit, minmax(215px, 1fr)); } }
.prof {
  background: var(--card); border: 1px solid var(--line); border-top: 3px solid var(--c);
  border-radius: 8px; padding: 10px 12px; cursor: pointer; user-select: none;
  transition: opacity .15s, border-color .15s, box-shadow .15s, filter .15s;
}
.prof:hover { border-color: var(--c); box-shadow: 0 3px 12px rgba(17,24,39,.08); }
.prof:focus-visible { outline: 2px solid var(--c); outline-offset: 2px; }
.prof.off { opacity: 0.36; filter: grayscale(0.6); }
.prof.off:hover { opacity: 0.6; }
.prof-title { font-weight: 700; font-size: 14px; display: flex; justify-content: space-between; align-items: baseline; gap: 6px; }
.prof-state { font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em; padding: 1px 6px; border-radius: 9px; background: #f3f4f6; color: var(--ink2); flex-shrink: 0; }
.prof.off .prof-state { text-decoration: line-through; color: var(--muted); }
.prof-param { font-size: 11px; color: var(--muted); font-weight: 500; margin-top: 2px; }
.prof-meta { font-size: 12px; color: var(--ink2); margin-top: 4px; }
.prof-sizes {
  display: flex; flex-wrap: wrap; gap: 8px 12px; margin-top: 7px; padding-top: 7px;
  border-top: 1px solid #f3f4f6; font-size: 12px;
}
.prof-sizes b { color: var(--ink); }

/* Detail cards grid */
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 10px; }
.mcard {
  background: var(--card); border: 1px solid var(--line); border-radius: 8px;
  padding: 10px 12px; cursor: zoom-in; transition: border-color .12s, box-shadow .12s;
}
.mcard:hover { border-color: var(--accent-border); box-shadow: 0 3px 12px rgba(76,29,149,.07); }
.mcard.open { border-color: var(--accent-bright); background: var(--accent-bg); }
.mcard-title { font-size: 12px; font-weight: 600; color: var(--ink2); margin-bottom: 6px; display: flex; justify-content: space-between; }
.mcard-row { display: flex; justify-content: space-between; align-items: baseline; font-size: 12px; margin: 3px 0; }
.mcard-row .left { display: flex; align-items: center; gap: 5px; }

/* Expanded detail drawer */
#drawer {
  display: none; margin-top: 12px; background: var(--card);
  border: 1px solid var(--accent-border); border-radius: 10px;
  box-shadow: 0 8px 28px rgba(0,0,0,.09); padding: 14px 16px;
}
#drawer.show { display: block; }
.drawer-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
.drawer-close {
  font: 12px inherit; border: 1px solid var(--line); background: #f3f4f6;
  color: var(--ink2); border-radius: 12px; padding: 3px 10px; cursor: pointer;
}
table.tbl { width: 100%; border-collapse: collapse; font-size: 12px; }
table.tbl th, table.tbl td { padding: 6px 8px; border-bottom: 1px solid var(--line); text-align: right; }
table.tbl th:first-child, table.tbl td:first-child { text-align: left; }
table.tbl th { color: var(--muted); font-weight: 600; font-size: 11px; text-transform: uppercase; letter-spacing: 0.03em; }
table.tbl tr.clickable { cursor: pointer; }
table.tbl tr.clickable:hover { background: var(--accent-bg); }
table.tbl tr.active-host { background: var(--accent-bg); font-weight: 600; }

/* Floating tooltip matching bench-hashes */
#tip {
  position: fixed; pointer-events: none; background: #111827; color: #fff;
  font-size: 12px; padding: 7px 9px; border-radius: 6px; display: none; z-index: 40;
  max-width: min(34em, calc(100vw - 12px)); line-height: 1.45;
  box-shadow: 0 6px 20px rgba(0,0,0,.22);
}
#tip .row { display: flex; align-items: center; gap: 6px; }
svg text { user-select: none; }
</style>
</head>
<body>
<h1>Post-quantum signatures: BLINCS-128, BLINCS-144, SLH-DSA-128s, ML-DSA-44, and FAEST-EM-128s</h1>
<p class="sub">
  Single-core, bare-metal head-to-head comparison of post-quantum signature schemes (128-bit class + 144-bit BLINCS-144) —
  weighting <b>signature &amp; verifying-key wire size</b> alongside verification latency, signing latency, key generation, and large-message scaling.
  Switch machines or wire-size modes in the bar below; click any scheme card to toggle it on or off, and click any workload card to inspect all raw per-layout batch samples, cycles, and IPC.
</p>

<details class="run">
  <summary>About this run — exact implementations, parameters, and measurement discipline</summary>
  <dl id="prov-dl"></dl>
</details>

<div class="bar">
  <div class="bar-group" id="host-pills"><span class="bar-label">Machine</span></div>
  <div class="bar-group" id="wire-pills">
    <span class="bar-label">Wire Size</span>
    <button class="pill active" data-wire="total">Verifying key + Signature</button>
    <button class="pill" data-wire="sig">Signature only</button>
  </div>
</div>

<div class="profiles" id="profiles"></div>

<h2>1. Wire footprint &amp; core 64 B latency</h2>
<div class="two-col">
  <div class="panel">
    <div class="panel-head">
      <h3 id="wire-panel-title">Fixed Wire Footprint (bytes — lower is better)</h3>
      <span class="panel-note">Exact protocol constants</span>
    </div>
    <div id="wire-bars"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3 id="speed-panel-title">Core Latency — 64 B message (1 core, median)</h3>
      <span class="panel-note" id="host-badge"></span>
    </div>
    <div id="speed-bars"></div>
  </div>
</div>

<h2>2. Size × Speed trade-off explorer (Pareto frontier)</h2>
<p class="sub" style="margin-bottom:10px">
  Bottom-left is smaller and faster. Toggle <b>Signature only</b> vs <b>Public key + Signature</b> in the sticky bar to see how ML-DSA-44's 1,312 B public key shifts the total wire comparison. Hover any point for cycles, IPC, and assumptions.
</p>
<div class="two-col">
  <div class="panel">
    <div class="panel-head">
      <h3>Wire size vs. Verify time (64 B, log scale)</h3>
      <span class="panel-note">Lower &amp; left = better</span>
    </div>
    <div id="pareto-verify"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3>Wire size vs. Sign time (64 B, log scale)</h3>
      <span class="panel-note">Lower &amp; left = better</span>
    </div>
    <div id="pareto-sign"></div>
  </div>
</div>

<h2>3. Message-size scaling (64 B → 16 MiB)</h2>
<p class="sub" style="margin-bottom:10px">
  How verify and sign latency scale from small 64 B hashes/headers up to 16 MiB release artifacts across BLAKE3, SHA-256, SHAKE256, and AES-based post-quantum signatures. Hover any column to read exact latency and throughput.
</p>
<div class="two-col">
  <div class="panel">
    <div class="panel-head">
      <h3>Verify latency by message size (log-log)</h3>
      <span class="panel-note">16 distinct keys &amp; valid signatures</span>
    </div>
    <div id="scale-verify"></div>
  </div>
  <div class="panel">
    <div class="panel-head">
      <h3>Sign latency by message size (log-log)</h3>
      <span class="panel-note">16 distinct keys, fresh randomness</span>
    </div>
    <div id="scale-sign"></div>
  </div>
</div>

<h2>4. Explorable workload cards — click any card for raw layout samples &amp; hardware counters</h2>
<div class="cards" id="detail-cards"></div>
<div id="drawer"></div>

<h2>5. All bare-metal machines side by side</h2>
<p class="sub" style="margin-bottom:8px">Click any machine row to switch all charts above to that CPU.</p>
<div class="panel" style="overflow-x:auto">
  <table class="tbl" id="host-table"></table>
</div>

<div id="tip"></div>

<script>
const REPORT = @REPORT_JSON@;
const ORDER = ["signet", "signet144", "slh_dsa_sha2_128s", "mldsa44", "mldsa44_vg", "faest_em_128s"].filter(k => REPORT.contenders[k]);
const MSG_POINTS = ["64 B", "1 KiB", "64 KiB", "1 MiB", "16 MiB"];
const MSG_BYTES = { "64 B": 64, "1 KiB": 1024, "64 KiB": 65536, "1 MiB": 1048576, "16 MiB": 16777216 };

let state = {
  host: REPORT.host_order[0],
  wire: "total", // "total" (pk + sig stacked) or "sig"
  enabled: Object.fromEntries(ORDER.map(k => [k, true])),
  openCard: null,
};

function fmtTime(ns) {
  if (!ns || !isFinite(ns)) return "—";
  if (ns >= 1e9) return (ns / 1e9).toFixed(2) + " s";
  if (ns >= 1e6) return (ns / 1e6).toFixed(2) + " ms";
  if (ns >= 1e3) return (ns / 1e3).toFixed(1) + " µs";
  return Math.round(ns) + " ns";
}
function fmtInt(n) { return Math.round(n).toLocaleString("en-US"); }
function fmtBytes(b) { return fmtInt(b) + " B"; }
function wireVal(cKey) {
  const info = REPORT.contenders[cKey];
  return state.wire === "sig" ? info.sig_bytes : info.wire_bytes;
}
function wireLabel() {
  return state.wire === "sig" ? "Signature size" : "Verifying key + Signature";
}
function activeContenders() {
  return ORDER.filter(k => state.enabled[k]);
}
function cell(hostKey, workload, point, cKey) {
  const h = REPORT.hosts[hostKey];
  return h && h.data[workload] && h.data[workload][point] && h.data[workload][point][cKey];
}

const tip = document.getElementById("tip");
function showTip(ev, html) {
  tip.innerHTML = html;
  tip.style.display = "block";
  const r = tip.getBoundingClientRect();
  let x = ev.clientX + 14, y = ev.clientY + 14;
  if (x + r.width > window.innerWidth - 8) x = Math.max(8, ev.clientX - r.width - 14);
  if (y + r.height > window.innerHeight - 8) y = Math.max(8, ev.clientY - r.height - 14);
  tip.style.left = x + "px";
  tip.style.top = y + "px";
}
function hideTip() { tip.style.display = "none"; }

function renderProvenance() {
  const h = REPORT.hosts[state.host];
  const dl = document.getElementById("prov-dl");
  const contenderHtml = ORDER.map(k => {
    const c = REPORT.contenders[k];
    const link = c.repo_url && c.commit
      ? `<a href="${c.repo_url}/tree/${c.commit}" target="_blank" rel="noopener"><code>${c.commit}</code></a>`
      : "";
    return `<div><b>${c.name}</b> — ${c.impl} ${link}</div>`;
  }).join("");
  const repoBase = "https://github.com/devonjonte/bench-sigs";
  const rows = [
    ["Contenders", contenderHtml],
    ["Harness & raw data", `<a href="${repoBase}" target="_blank" rel="noopener">devonjonte/bench-sigs</a> · <a href="${repoBase}/tree/main/results/2026-12-04-blincs144" target="_blank" rel="noopener">raw TSVs, SHA256SUMS &amp; BLAKE3SUMS</a> · <a href="${repoBase}/blob/main/build.rs" target="_blank" rel="noopener">build.rs compiler flags</a>`],
    ["Selected host", `${h.meta.short} (${h.meta.cpu || h.meta.host}) · governor: ${h.meta.governor || "unknown"} · ${h.meta.arch}`],
    ["Methodology", "4 alternating fresh-process rounds per host (stack-offset layout variation, --when-quiet load gating via bench-hashes clocks crate, self-verification before timing, 16-key pools, 5 ms idle-gap cells)."],
    ["Clock & counters", `${h.meta.wall_clock || "CLOCK_MONOTONIC_RAW"} · ${h.meta.counter_overhead || ""}`],
    ["Reproduce", `<code>sh tools/fetch_deps.sh &amp;&amp; BENCH_SIGS_DEPS="$PWD/deps" cargo build --release &amp;&amp; ./target/release/bench-sigs --self-test</code>`],
    ["Generated", REPORT.generated_utc],
  ];
  dl.innerHTML = rows.map(([k, v]) => `<dt>${k}</dt><dd>${v}</dd>`).join("");
}

function renderBar() {
  const hp = document.getElementById("host-pills");
  hp.innerHTML = `<span class="bar-label">Machine</span>` + REPORT.host_order.map(hk => {
    const m = REPORT.hosts[hk].meta;
    return `<button class="pill ${state.host === hk ? "active" : ""}" data-host="${hk}">${m.short}</button>`;
  }).join("");
  hp.querySelectorAll("button").forEach(btn => {
    btn.onclick = () => { state.host = btn.dataset.host; renderAll(); };
  });

  document.querySelectorAll("#wire-pills button").forEach(btn => {
    btn.classList.toggle("active", btn.dataset.wire === state.wire);
    btn.onclick = () => { state.wire = btn.dataset.wire; renderAll(); };
  });
}

function toggleContender(ck) {
  if (state.enabled[ck] && activeContenders().length === 1) return;
  state.enabled[ck] = !state.enabled[ck];
  renderAll();
}

function renderProfiles() {
  const el = document.getElementById("profiles");
  el.innerHTML = ORDER.map(ck => {
    const info = REPORT.contenders[ck];
    const on = state.enabled[ck];
    return `<div class="prof ${on ? "" : "off"}" role="button" tabindex="0" aria-pressed="${on}" data-c="${ck}" style="--c:${info.color}" title="Click to ${on ? "hide" : "show"} ${info.short}">
      <div class="prof-title"><span>${info.name}</span><span class="prof-state">${on ? "on" : "off"}</span></div>
      <div class="prof-param">${info.param}</div>
      <div class="prof-meta">${info.assumption}</div>
      <div class="prof-sizes mono">
        <span>Sig <b>${fmtBytes(info.sig_bytes)}</b></span>
        <span>PK <b>${fmtBytes(info.pk_bytes)}</b></span>
        <span>PK+Sig <b>${fmtBytes(info.wire_bytes)}</b></span>
        <span>SK/Seed <b>${fmtBytes(info.sk_bytes)}</b></span>
      </div>
    </div>`;
  }).join("");
  el.querySelectorAll(".prof").forEach(card => {
    const ck = card.dataset.c;
    card.onclick = () => toggleContender(ck);
    card.onkeydown = ev => {
      if (ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        toggleContender(ck);
      }
    };
  });
}

function renderHeroBars() {
  const cs = activeContenders();
  // 1. Wire footprint panel
  const maxWire = Math.max(...cs.map(ck => REPORT.contenders[ck].wire_bytes), 1);
  const wTitle = state.wire === "sig"
    ? "Signature Size (bytes — smaller is better)"
    : "Wire Footprint = Signature + Verifying Key (bytes — smaller is better)";
  document.getElementById("wire-panel-title").textContent = wTitle;

  const legendHtml = state.wire === "total"
    ? `<div class="wire-legend"><span><i></i>Signature</span><span><i class="pk"></i>Verifying key (stacked)</span></div>`
    : "";

  const wireHtml = legendHtml + cs.map(ck => {
    const info = REPORT.contenders[ck];
    const sigPct = (info.sig_bytes / maxWire) * 100;
    const pkPct = Math.max((info.pk_bytes / maxWire) * 100, 1.0); // keep 32 B visibly present
    const val = state.wire === "sig" ? info.sig_bytes : info.wire_bytes;
    const extra = state.wire === "sig"
      ? `VK ${fmtBytes(info.pk_bytes)} · VK+Sig ${fmtBytes(info.wire_bytes)} · Base64 ${fmtBytes(Math.ceil(info.sig_bytes / 3) * 4)}`
      : `${fmtBytes(info.sig_bytes)} sig + ${fmtBytes(info.pk_bytes)} verifying key = ${fmtBytes(info.wire_bytes)}`;
    const barInner = state.wire === "sig"
      ? `<div class="bar-fill solo" style="width:${(info.sig_bytes / Math.max(...cs.map(x => REPORT.contenders[x].sig_bytes))) * 100}%;background:${info.color}"></div>`
      : `<div class="bar-fill" style="width:${sigPct}%;background:${info.color}"></div><div class="bar-fill split-pk" style="left:${sigPct}%;width:${pkPct}%;background-color:${info.color}"></div>`;
    return `<div class="bar-row">
      <div class="bar-name"><span class="sw" style="background:${info.color}"></span>${info.short}</div>
      <div class="bar-track">${barInner}</div>
      <div class="bar-val mono"><b>${fmtBytes(val)}</b></div>
    </div>
    <div class="bar-sub mono">${extra}</div>`;
  }).join("");
  document.getElementById("wire-bars").innerHTML = wireHtml;

  // 2. Speed summary panel
  const h = REPORT.hosts[state.host];
  document.getElementById("host-badge").textContent = `${h.meta.short} · ${h.meta.arch}`;
  const ops = [
    ["verify", "64 B", "Verify (64 B)"],
    ["sign", "64 B", "Sign (64 B)"],
    ["keygen", "seed", "Keygen / Load"],
  ];
  let speedHtml = "";
  for (const [wl, pt, label] of ops) {
    const vals = cs.map(ck => cell(state.host, wl, pt, ck)?.median_ns || 0);
    const maxV = Math.max(...vals, 1);
    const minV = Math.min(...vals.filter(v => v > 0));
    speedHtml += `<div style="font-size:11px;font-weight:600;color:#4b5563;margin:8px 0 3px;text-transform:uppercase;letter-spacing:.03em">${label}</div>`;
    for (const ck of cs) {
      const info = REPORT.contenders[ck];
      const d = cell(state.host, wl, pt, ck);
      if (!d) continue;
      // Log-scaled width so 30 us and 10 ms are both legible
      const lo = Math.log10(Math.max(minV * 0.5, 100));
      const hi = Math.log10(Math.max(maxV * 1.15, minV * 2));
      const pct = Math.max(8, Math.min(100, ((Math.log10(Math.max(d.median_ns, 1)) - lo) / (hi - lo)) * 100));
      const ratio = d.median_ns / minV;
      const ratioStr = ratio < 1.03 ? "fastest"
        : ratio >= 1e6 ? (ratio / 1e6).toFixed(1) + "M×"
        : ratio >= 1e3 ? (ratio / 1e3).toFixed(1) + "k×"
        : ratio.toFixed(1) + "×";
      speedHtml += `<div class="bar-row" style="margin:4px 0">
        <div class="bar-name"><span class="sw" style="background:${info.color}"></span>${info.short}</div>
        <div class="bar-track"><div class="bar-fill" style="width:${pct}%;background:${info.color}"></div></div>
        <div class="bar-val mono"><b>${fmtTime(d.median_ns)}</b> <span style="color:#6b7280;font-size:10px">${ratioStr}</span></div>
      </div>`;
    }
  }
  document.getElementById("speed-bars").innerHTML = speedHtml;
}

function renderPareto(containerId, workload) {
  const cs = activeContenders();
  const W = 520, H = 250, ml = 62, mr = 26, mt = 20, mb = 40;
  const pw = W - ml - mr, ph = H - mt - mb;
  const pts = cs.map(ck => {
    const d = cell(state.host, workload, "64 B", ck);
    return d ? { ck, info: REPORT.contenders[ck], x: wireVal(ck), y: d.median_ns, d } : null;
  }).filter(Boolean);
  if (!pts.length) { document.getElementById(containerId).innerHTML = "<p class='panel-note'>No data</p>"; return; }

  const minX = Math.min(...pts.map(p => p.x)) * 0.85;
  const maxX = Math.max(...pts.map(p => p.x)) * 1.12;
  const logMinY = Math.floor(Math.log10(Math.min(...pts.map(p => p.y)) * 0.6));
  const logMaxY = Math.ceil(Math.log10(Math.max(...pts.map(p => p.y)) * 1.6));
  const sx = x => ml + ((x - minX) / Math.max(maxX - minX, 1)) * pw;
  const sy = y => mt + ph - ((Math.log10(Math.max(y, 1)) - logMinY) / Math.max(logMaxY - logMinY, 1)) * ph;

  let svg = `<svg viewBox="0 0 ${W} ${H}" width="100%" style="display:block">`;
  // Subtle "better" corner hint
  svg += `<rect x="${ml}" y="${mt}" width="${pw}" height="${ph}" fill="#fafaf9" stroke="#e5e7eb"/>`;
  svg += `<text x="${ml + 8}" y="${mt + ph - 8}" font-size="10" fill="#9ca3af">↙ smaller &amp; faster</text>`;

  // Y grid (powers of 10)
  for (let e = logMinY; e <= logMaxY; e++) {
    const y = sy(Math.pow(10, e));
    svg += `<line x1="${ml}" y1="${y}" x2="${ml + pw}" y2="${y}" stroke="#e5e7eb" stroke-dasharray="2,3"/>`;
    svg += `<text x="${ml - 6}" y="${y + 3}" text-anchor="end" font-size="10" fill="#6b7280" class="mono">${fmtTime(Math.pow(10, e))}</text>`;
  }
  // X ticks
  for (let i = 0; i <= 4; i++) {
    const xv = minX + (maxX - minX) * (i / 4);
    const x = sx(xv);
    svg += `<line x1="${x}" y1="${mt}" x2="${x}" y2="${mt + ph}" stroke="#f1f1ef"/>`;
    svg += `<text x="${x}" y="${mt + ph + 16}" text-anchor="middle" font-size="10" fill="#6b7280" class="mono">${Math.round(xv)} B</text>`;
  }
  svg += `<text x="${ml + pw / 2}" y="${H - 6}" text-anchor="middle" font-size="11" fill="#4b5563">${wireLabel()} (bytes)</text>`;

  // Plot points
  for (const p of pts) {
    const cx = sx(p.x), cy = sy(p.y);
    const anchor = cx > ml + pw * 0.72 ? "end" : "start";
    const dx = anchor === "end" ? -10 : 10;
    svg += `<g class="pt" data-ck="${p.ck}" style="cursor:pointer">`;
    svg += `<circle cx="${cx}" cy="${cy}" r="7.5" fill="${p.info.color}" stroke="#fff" stroke-width="2"/>`;
    svg += `<text x="${cx + dx}" y="${cy - 3}" text-anchor="${anchor}" font-size="11" font-weight="600" fill="${p.info.color}">${p.info.short}</text>`;
    svg += `<text x="${cx + dx}" y="${cy + 10}" text-anchor="${anchor}" font-size="10" fill="#6b7280" class="mono">${fmtBytes(p.x)} · ${fmtTime(p.y)}</text>`;
    svg += `</g>`;
  }
  svg += `</svg>`;
  const el = document.getElementById(containerId);
  el.innerHTML = svg;
  el.querySelectorAll(".pt").forEach(g => {
    const ck = g.dataset.ck;
    const p = pts.find(z => z.ck === ck);
    g.onmousemove = ev => showTip(ev, `
      <div><b>${p.info.name}</b> (${p.info.param})</div>
      <div class="mono">Sig: ${fmtBytes(p.info.sig_bytes)} · PK: ${fmtBytes(p.info.pk_bytes)} · PK+Sig: ${fmtBytes(p.info.wire_bytes)}</div>
      <div class="mono">${workload} 64 B: <b>${fmtTime(p.d.median_ns)}</b> (IQR ${fmtTime(p.d.q1_ns)}–${fmtTime(p.d.q3_ns)})</div>
      <div class="mono">${fmtInt(p.d.cycles)} cyc · ${p.d.ipc} IPC · ${p.d.mhz} MHz</div>
      <div style="color:#d1d5db;margin-top:2px">${p.info.assumption}</div>
    `);
    g.onmouseleave = hideTip;
  });
}

function renderScaling(containerId, workload) {
  const cs = activeContenders();
  const W = 520, H = 240, ml = 62, mr = 20, mt = 18, mb = 36;
  const pw = W - ml - mr, ph = H - mt - mb;
  const allVals = [];
  for (const ck of cs) for (const pt of MSG_POINTS) {
    const d = cell(state.host, workload, pt, ck);
    if (d) allVals.push(d.median_ns);
  }
  if (!allVals.length) { document.getElementById(containerId).innerHTML = "<p class='panel-note'>No data</p>"; return; }
  const logMinY = Math.floor(Math.log10(Math.min(...allVals) * 0.7));
  const logMaxY = Math.ceil(Math.log10(Math.max(...allVals) * 1.4));
  const sx = i => ml + (i / (MSG_POINTS.length - 1)) * pw;
  const sy = y => mt + ph - ((Math.log10(Math.max(y, 1)) - logMinY) / Math.max(logMaxY - logMinY, 1)) * ph;

  let svg = `<svg viewBox="0 0 ${W} ${H}" width="100%" style="display:block">`;
  svg += `<rect x="${ml}" y="${mt}" width="${pw}" height="${ph}" fill="#fafaf9" stroke="#e5e7eb"/>`;
  for (let e = logMinY; e <= logMaxY; e++) {
    const y = sy(Math.pow(10, e));
    svg += `<line x1="${ml}" y1="${y}" x2="${ml + pw}" y2="${y}" stroke="#e5e7eb" stroke-dasharray="2,3"/>`;
    svg += `<text x="${ml - 6}" y="${y + 3}" text-anchor="end" font-size="10" fill="#6b7280" class="mono">${fmtTime(Math.pow(10, e))}</text>`;
  }
  MSG_POINTS.forEach((pt, i) => {
    const x = sx(i);
    svg += `<line x1="${x}" y1="${mt}" x2="${x}" y2="${mt + ph}" stroke="#f1f1ef"/>`;
    svg += `<text x="${x}" y="${mt + ph + 16}" text-anchor="middle" font-size="10" fill="#6b7280" class="mono">${pt}</text>`;
  });

  for (const ck of cs) {
    const info = REPORT.contenders[ck];
    const coords = [];
    MSG_POINTS.forEach((pt, i) => {
      const d = cell(state.host, workload, pt, ck);
      if (d) coords.push([sx(i), sy(d.median_ns)]);
    });
    if (coords.length > 1) {
      svg += `<polyline fill="none" stroke="${info.color}" stroke-width="2.4" points="${coords.map(c => c.join(",")).join(" ")}"/>`;
    }
    for (const [cx, cy] of coords) {
      svg += `<circle cx="${cx}" cy="${cy}" r="3.8" fill="${info.color}" stroke="#fff" stroke-width="1.2"/>`;
    }
  }

  // Hover bands per message size
  const bandW = pw / (MSG_POINTS.length - 1);
  MSG_POINTS.forEach((pt, i) => {
    const x0 = Math.max(ml, sx(i) - bandW / 2);
    const x1 = Math.min(ml + pw, sx(i) + bandW / 2);
    svg += `<rect class="band" data-pt="${pt}" x="${x0}" y="${mt}" width="${x1 - x0}" height="${ph}" fill="transparent" style="cursor:crosshair"/>`;
  });
  svg += `</svg>`;

  const el = document.getElementById(containerId);
  el.innerHTML = svg;
  el.querySelectorAll(".band").forEach(r => {
    const pt = r.dataset.pt;
    const nb = MSG_BYTES[pt];
    r.onmousemove = ev => {
      const rows = cs.map(ck => {
        const info = REPORT.contenders[ck];
        const d = cell(state.host, workload, pt, ck);
        if (!d) return "";
        const mbs = nb >= 65536 ? ` · ${((nb / 1e6) / (d.median_ns / 1e9)).toFixed(0)} MB/s` : "";
        return `<div class="row mono"><span class="sw" style="background:${info.color}"></span>${info.short}: <b>${fmtTime(d.median_ns)}</b>${mbs} (${d.ipc} IPC)</div>`;
      }).join("");
      showTip(ev, `<div style="margin-bottom:3px"><b>${workload} — ${pt}</b></div>${rows}`);
    };
    r.onmouseleave = hideTip;
  });
}

const CARD_SPECS = [
  ["keygen", "seed", "Keygen / Load (seed)"],
  ["verify", "64 B", "Verify · 64 B (warm)"],
  ["verify_idle", "64 B", "Verify · 64 B (5 ms idle)"],
  ["sign", "64 B", "Sign · 64 B (warm)"],
  ["sign_idle", "64 B", "Sign · 64 B (5 ms idle)"],
  ["verify", "1 MiB", "Verify · 1 MiB"],
  ["sign", "1 MiB", "Sign · 1 MiB"],
  ["verify", "16 MiB", "Verify · 16 MiB"],
  ["sign", "16 MiB", "Sign · 16 MiB"],
];

function renderCards() {
  const cs = activeContenders();
  const el = document.getElementById("detail-cards");
  el.innerHTML = CARD_SPECS.map(([wl, pt, title], idx) => {
    const key = `${wl}|${pt}`;
    const isOpen = state.openCard === key;
    const rows = cs.map(ck => {
      const info = REPORT.contenders[ck];
      const d = cell(state.host, wl, pt, ck);
      return `<div class="mcard-row">
        <span class="left"><span class="sw" style="background:${info.color}"></span>${info.short}</span>
        <span class="mono"><b>${d ? fmtTime(d.median_ns) : "—"}</b></span>
      </div>`;
    }).join("");
    return `<div class="mcard ${isOpen ? "open" : ""}" data-key="${key}">
      <div class="mcard-title"><span>${title}</span><span style="color:#9ca3af;font-weight:400">${isOpen ? "open" : "inspect ▾"}</span></div>
      ${rows}
    </div>`;
  }).join("");

  el.querySelectorAll(".mcard").forEach(card => {
    card.onclick = () => {
      state.openCard = state.openCard === card.dataset.key ? null : card.dataset.key;
      renderCards();
      renderDrawer();
    };
  });
}

function renderDrawer() {
  const drawer = document.getElementById("drawer");
  if (!state.openCard) { drawer.className = ""; drawer.innerHTML = ""; return; }
  const [wl, pt] = state.openCard.split("|");
  const spec = CARD_SPECS.find(s => s[0] === wl && s[1] === pt);
  const cs = activeContenders();

  // Build SVG strip plot of all raw per-layout batch samples
  const allNs = [];
  for (const ck of cs) {
    const d = cell(state.host, wl, pt, ck);
    if (d) d.samples.forEach(s => allNs.push(s.ns));
  }
  const minNs = allNs.length ? Math.min(...allNs) : 1;
  const maxNs = allNs.length ? Math.max(...allNs, minNs * 1.1) : 10;
  const logLo = Math.log10(minNs * 0.85);
  const logHi = Math.log10(maxNs * 1.18);
  const W = 720, rowH = 34, ml = 120, mr = 24, mt = 14, mb = 24;
  const H = mt + cs.length * rowH + mb;
  const sx = ns => ml + ((Math.log10(Math.max(ns, 1)) - logLo) / Math.max(logHi - logLo, 0.01)) * (W - ml - mr);

  let stripSvg = `<svg viewBox="0 0 ${W} ${H}" width="100%" style="display:block;max-width:860px;margin-bottom:10px">`;
  cs.forEach((ck, i) => {
    const info = REPORT.contenders[ck];
    const d = cell(state.host, wl, pt, ck);
    const cy = mt + i * rowH + rowH / 2;
    stripSvg += `<text x="${ml - 10}" y="${cy + 4}" text-anchor="end" font-size="12" font-weight="600" fill="${info.color}">${info.short}</text>`;
    stripSvg += `<line x1="${ml}" y1="${cy}" x2="${W - mr}" y2="${cy}" stroke="#f3f4f6" stroke-width="6" stroke-linecap="round"/>`;
    if (d) {
      for (const s of d.samples) {
        const x = sx(s.ns);
        const jitter = ((s.r - 1.5) * 3.0);
        stripSvg += `<circle cx="${x}" cy="${cy + jitter}" r="3.2" fill="${info.color}" opacity="0.55"/>`;
      }
      const mx = sx(d.median_ns);
      stripSvg += `<line x1="${mx}" y1="${cy - 9}" x2="${mx}" y2="${cy + 9}" stroke="#111827" stroke-width="2"/>`;
    }
  });
  stripSvg += `<text x="${ml}" y="${H - 5}" font-size="10" fill="#6b7280" class="mono">${fmtTime(minNs)}</text>`;
  stripSvg += `<text x="${W - mr}" y="${H - 5}" text-anchor="end" font-size="10" fill="#6b7280" class="mono">${fmtTime(maxNs)} (log scale · vertical tick = median across 4 layouts)</text>`;
  stripSvg += `</svg>`;

  const tblRows = cs.map(ck => {
    const info = REPORT.contenders[ck];
    const d = cell(state.host, wl, pt, ck);
    if (!d) return "";
    return `<tr>
      <td><span class="sw" style="background:${info.color};margin-right:6px"></span><b>${info.name}</b></td>
      <td class="mono"><b>${fmtTime(d.median_ns)}</b></td>
      <td class="mono">${fmtTime(d.q1_ns)} – ${fmtTime(d.q3_ns)}</td>
      <td class="mono">${fmtTime(d.min_ns)} – ${fmtTime(d.max_ns)}</td>
      <td class="mono">${fmtInt(d.cycles)}</td>
      <td class="mono">${fmtInt(d.insns)}</td>
      <td class="mono">${d.ipc}</td>
      <td class="mono">${fmtInt(d.cache_misses)}</td>
      <td class="mono">${d.mhz} MHz</td>
      <td class="mono">${d.n_batches} (${fmtInt(d.total_calls)})</td>
    </tr>`;
  }).join("");

  drawer.className = "show";
  drawer.innerHTML = `
    <div class="drawer-head">
      <h3 style="margin:0">${spec ? spec[2] : state.openCard} — ${REPORT.hosts[state.host].meta.short}</h3>
      <button class="drawer-close" id="close-drawer">Close ✕</button>
    </div>
    ${stripSvg}
    <div style="overflow-x:auto">
      <table class="tbl">
        <thead><tr>
          <th>Scheme</th><th>Median</th><th>IQR (Q1–Q3)</th><th>Min–Max</th>
          <th>Cycles</th><th>Insns</th><th>IPC</th><th>Cache Misses</th><th>Clock</th><th>Batches (Calls)</th>
        </tr></thead>
        <tbody>${tblRows}</tbody>
      </table>
    </div>
  `;
  document.getElementById("close-drawer").onclick = () => { state.openCard = null; renderCards(); renderDrawer(); };
}

function renderHostTable() {
  const el = document.getElementById("host-table");
  const head = `<thead><tr>
    <th>Bare-metal Machine</th>
    <th>Verify 64 B (${ORDER.map(k => REPORT.contenders[k].short).join(" / ")})</th>
    <th>Sign 64 B (${ORDER.map(k => REPORT.contenders[k].short).join(" / ")})</th>
    <th>Keygen (${ORDER.map(k => REPORT.contenders[k].short).join(" / ")})</th>
    <th>Verify 16 MiB (${ORDER.map(k => REPORT.contenders[k].short).join(" / ")})</th>
  </tr></thead>`;
  const rows = REPORT.host_order.map(hk => {
    const m = REPORT.hosts[hk].meta;
    const triple = (wl, pt) => ORDER.map(ck => {
      const d = cell(hk, wl, pt, ck);
      return `<span style="color:${REPORT.contenders[ck].color};font-weight:600">${d ? fmtTime(d.median_ns) : "—"}</span>`;
    }).join(" / ");
    return `<tr class="clickable ${state.host === hk ? "active-host" : ""}" data-host="${hk}">
      <td><b>${m.short}</b><div style="font-size:11px;color:#6b7280;font-weight:400">${m.arch}</div></td>
      <td class="mono">${triple("verify", "64 B")}</td>
      <td class="mono">${triple("sign", "64 B")}</td>
      <td class="mono">${triple("keygen", "seed")}</td>
      <td class="mono">${triple("verify", "16 MiB")}</td>
    </tr>`;
  }).join("");
  el.innerHTML = head + `<tbody>${rows}</tbody>`;
  el.querySelectorAll("tr.clickable").forEach(tr => {
    tr.onclick = () => { state.host = tr.dataset.host; renderAll(); };
  });
}

function renderAll() {
  renderBar();
  renderProvenance();
  renderProfiles();
  renderHeroBars();
  renderPareto("pareto-verify", "verify");
  renderPareto("pareto-sign", "sign");
  renderScaling("scale-verify", "verify");
  renderScaling("scale-sign", "sign");
  renderCards();
  renderDrawer();
  renderHostTable();
}

renderAll();
</script>
</body>
</html>
"""


def main():
    if len(sys.argv) < 3:
        sys.exit("usage: build_map.py <out_html> <host:stdout_path> [...]")
    out_html = Path(sys.argv[1])
    hosts = {}
    host_order = []
    for spec in sys.argv[2:]:
        host_key, path_str = spec.split(":", 1)
        p = Path(path_str)
        if not p.exists():
            sys.exit(f"missing stdout file: {p}")
        hosts[host_key] = parse_host_stdout(host_key, p)
        host_order.append(host_key)

    from datetime import datetime, timezone
    report = {
        "generated_utc": datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC"),
        "contenders": CONTENDER_INFO,
        "host_order": host_order,
        "hosts": hosts,
    }
    html = HTML_TEMPLATE.replace("@REPORT_JSON@", json.dumps(report, separators=(",", ":")))
    out_html.parent.mkdir(parents=True, exist_ok=True)
    out_html.write_text(html, encoding="utf-8")
    print(f"Wrote {out_html} ({len(html):,} bytes) covering {len(host_order)} hosts: {', '.join(host_order)}")


if __name__ == "__main__":
    main()
