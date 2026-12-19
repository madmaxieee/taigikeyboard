# Shorthand Input Mode

> **Type**: Design record + roadmap
> **Keywords**: `shorthand`, `input mode`, `phonetics`, `syllabifier`, `boundary inference`, `keymap`
> **Status**: Design / Experiments (E1–E3 in progress)
> **Related**: [`../phonetics/taigi-phonetics-reference.md`](../phonetics/taigi-phonetics-reference.md), [`../engine/syllabifier.md`](../engine/syllabifier.md), [`../engine/composing.md`](../engine/composing.md), [`behavioral-invariants.md`](behavioral-invariants.md)

---

## Summary

- **Goal**: A new ground-up shorthand input method frontend for Taiwanese inspired by Chữ Việt Nhanh, compressing syllables to **`[Initial] + VowelCluster + [Coda] + [Tone]`** to save keystrokes while preserving TaigiKeyboard's continuous typing model.
- **Estimated payoff**: Moving from multi-letter TL spellings to a 1-key Initial + 1-key Vowel Cluster + 1-key Coda layout reduces frequency-weighted toneless keystrokes from **3.22 → 2.35 per syllable (−27.1%)** before tones (measured over `dictionary/output/dictionary.csv`).
- **Scope**:
  - Numeric tones (`1`–`9`), keeping tone digits disjoint from letter keys.
  - Continuous hyphenless syllable-boundary inference via the existing BFS syllabifier pattern (`engine/composing/src/syllabifier/tl.rs`, `syllables.fst`).
  - Explicit `-` acts as a syllable barrier (matching [`behavioral-invariants.md`](behavioral-invariants.md) §52).
  - Abbreviations are disabled in this mode for simplicity.

---

## Phoneme Inventory

Grounded in `engine/phonetics/src/tables.rs` (18 `TL_INITIALS`, 124 `TL_FINALS`), [`../phonetics/taigi-phonetics-reference.md`](../phonetics/taigi-phonetics-reference.md), and frequency counts across **169,767 entries** (**384,562 syllable occurrences**; **1,177 toneless / 3,781 toned** distinct syllables) in `dictionary/output/dictionary.csv`.

### Initials (聲母) — 17 consonants + `∅` (18 total)

| Group | TL Initials | Count | Dictionary entry occurrences (high → low) |
|---|---|---:|---|
| Single-letter in TL | `k, s, t, h, l, p, b, g, j, m, n` | 11 | `k` (43.2k), `s` (40.3k), `t` (37.0k), `h` (32.2k), `l` (27.1k), `p` (21.0k), `b` (18.3k), `g` (9.1k), `j` (5.7k), `m` (4.8k), `n` (4.5k) |
| Multi-letter in TL | `ts, tsh, kh, th, ph, ng` | 6 | `ts` (35.1k), `tsh` (22.4k), `kh` (18.4k), `th` (15.3k), `ph` (8.7k), `ng` (1.2k) |
| Zero initial | `∅` | 1 | `∅` (40.2k — #3 overall, highest weighted freq) |

All 17 consonant initials fit on single A–Z keys (even inside the 21 consonant letters alone, with 4 spare).

### Codas (韻尾 + nasalization) — 8 single keys + `∅`

Nasalization (`-nn`, `-nnh`) is mutually exclusive with `-m, -n, -ng, -p, -t, -k`, so placing `-nn` in the coda slot avoids doubling the vowel-cluster inventory.

| Category | TL Coda | Entry occurrences | Weighted freq | Notes |
|---|---|---:|---:|---|
| Open | `∅` | 193,382 | 8,990,515 | All 29 cores |
| Nasal stops (3) | `-ng`, `-n`, `-m` | 45,462 / 43,485 / 13,610 | 1,892,092 / 1,871,785 / 489,744 | Only after monophthongs and `ia, io, ua, ir, er` |
| Checked stops (4) | `-h`, `-k`, `-t`, `-p` | 22,256 / 17,378 / 16,103 / 6,526 | 1,287,758 / 652,985 / 762,530 / 215,078 | `-h` attaches to almost all cores; `-p/-t/-k` mirror `-m/-n/-ng` |
| Nasalization (1) | `-nn` | 26,139 | 969,773 | Coda-only key (never an initial or vowel) |
| Nasalized checked (composed) | `-nnh` | 182 | 5,842 | Typed as `<h> + <nn>` (see Decision **D1**) |

### Vowel Clusters (韻頭 + 韻腹 + offglides) — 27 non-syllabic cores across 3 tiers

Diphthongs and triphthongs stay together in the vowel-cluster slot so the coda slot remains flat and `iau`/`uai` compress from 3 keys to 1. With syllabic `m` and `ng` handled by consonant keys (Decision **D2**), decomposing all 124 `TL_FINALS` yields **27 non-syllabic vowel clusters** (29 total including `m` and `ng`):

| Tier | Cores | Count | Entries (incl. `m`/`ng` for Tier 1) | Freq share |
|---|---|---:|---:|---:|
| **Tier 1 — Core MOE (75 standard finals)** | Monophthongs (6): `a, e, i, o, oo, u`<br>Diphthongs (8): `ai, au, ia, io, iu, ua, ue, ui`<br>Triphthongs (2): `iau, uai` | 16 *(+2 syllabic)* | 377,785 | 98.98% |
| **Tier 2 — Kautian dialectal** | `ir` [ɨ], `er` [ə], `or` [ə/o], `ere` [əe], `ior` [iə/io], `ioo` [iɔ] | 6 | 6,602 | 0.98% |
| **Tier 3 — Rare dialectal in `TL_FINALS`** | `ee` (68), `iri` (60), `ie` (7), `iai` (1), `oi` (0) | 5 | 136 | 0.04% |

#### `Core × Coda` co-occurrence matrix

`*` = MOE 75 standard finals, `+` = extended finals in `TL_FINALS`, `0+` = in `TL_FINALS` with 0 occurrences in `dictionary/output/dictionary.csv`, `·` = absent from `TL_FINALS`.

```text
Core   |  ∅  |  h  |  m  |  n  | ng  |  p  |  t  |  k  | nn  | nnh |
-------+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+
i,a,ia |  *  |  *  |  *  |  *  |  *  |  *  |  *  |  *  |  *  |  *  |
o      |  *  |  *  |  *  |  ·  |  *  |  *  |  ·  |  *  |  *  |  +  |
ua     |  *  |  *  |  ·  |  *  |  +  |  ·  |  *  |  +  |  *  |  +  |
io     |  *  |  *  |  ·  |  ·  |  *  |  ·  |  ·  |  *  |  +  |  ·  |
u      |  *  |  *  |  ·  |  *  |  ·  |  ·  |  *  |  ·  |  ·  |  ·  |
e      |  *  |  *  |  ·  |  ·  |  +  |  ·  |  ·  |  ·  |  *  |  *  |
iu     |  *  |  *  |  ·  |  ·  |  ·  |  ·  | 0+  |  ·  |  *  |  +  |
ai     |  *  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  *  |  +  |
au     |  *  |  *  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  +  |  +  |
ue     |  *  |  *  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  +  | 0+  |
ui     |  *  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  +  |  +  |
iau    |  *  |  *  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  *  |  +  |
uai    |  *  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  *  |  +  |
oo     |  *  |  *  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
m,ng   |  *  |  *  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
-------+-----+-----+-----+-----+-----+-----+-----+-----+-----+-----+
ir     |  +  |  +  | 0+  |  +  | 0+  | 0+  | 0+  | 0+  |  ·  |  ·  |
er     |  +  |  +  |  +  |  ·  |  ·  |  ·  |  ·  |  +  |  ·  |  ·  |
or     |  +  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
ere    |  +  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
ior    |  +  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
ioo    |  +  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
ee     |  +  |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
iri    |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  +  |  ·  |
ie     |  +  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
iai    |  +  | 0+  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
oi     | 0+  | 0+  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |  ·  |
```

**Notes on asymmetries and reference differences:**
- **`o` vs `oo` before codas**: Open/`-h` contrasts `o` vs `oo` (`ko` 哥 vs `koo` 姑; `io` vs `ioo`), while before `-m, -ng, -p, -k, -nn` TL writes only `o` (`om, ong, op, ok, onn, iong, iok, ionn`) even though phonetically the vowel is `[ɔ]`. Aliasing `oo` before codas is an open decision (**D6**).
- **Reference vs table note**: `unn` (§3.2.2) and `uap` (§3.2.4) appear in [`../phonetics/taigi-phonetics-reference.md`](../phonetics/taigi-phonetics-reference.md) (and `unn` in `ZHUYIN_VOWELS`), but neither is present in `TL_FINALS` (`engine/phonetics/src/tables.rs`) or in `dictionary/output/dictionary.csv`.
- **Syllabic nasals**: `m`/`mh` (595 entries) occur with `∅` and `h`; `ng`/`ngh` (6,860 entries) occur with 13 initials (`∅, t, m, s, n, k, th, ts, p, tsh, h, kh, ph`) + optional `-h`.

### Tones (聲調) — Digits `1`–`9`

- **Unchecked codas (`∅, -m, -n, -ng, -nn`)**: tones `1, 2, 3, 5, 7` (plus `6` Lukang/Quanzhou: 2,060 entries; `9` contracted/triplicated forms: 186 entries).
- **Checked codas (`-p, -t, -k, -h, -nnh`)**: tones `4, 8` (34,821 and 27,608 entries).
- Digits `1`–`9` are disjoint from A–Z, so any typed tone digit unambiguously terminates a syllable in the BFS syllabifier (`engine/composing/src/syllabifier/tl.rs`). Neutral tone `--` (khinsiann) handling stays open under **D6**.

---

## Decided

### D1 — Nasalized checked `-nnh` is typed `<h> + <nn>`

- **Choice**: Compose `-nnh` (182 dictionary entries) as `<h> + <nn>` (e.g. `honnh` → `h` + `o` + `h` + `<nn>`, matching POJ `hohⁿ`), keeping `<nn>` as a single **coda-only** key.
- **Why**: In `dictionary/output/dictionary.csv`, **950 words** have coda `-nn` followed immediately by initial `h-` (e.g. `歡喜 huann-hí`, `啥貨 siánn-huè`). Typing `<nn> + <h>` would collide with all 950; because `<nn>` is coda-only (never an initial or vowel), `<h><nn>` can never start a new syllable and introduces zero cross-syllable collisions.

### D2 — Syllabic `m` and `ng` reuse shared consonant keys via double-tap

- **Choice**: One shared consonant key `M` serves initial and coda `m`; one shared consonant key `Ŋ` serves initial and coda `ng`. Standalone syllabic `m`/`ng` double-tap (`MM`, `MMh`, `ŊŊ`, `ŊŊh`) rather than occupying vowel-cluster keys.
- **Why**: Because bare `M` and bare `Ŋ` are never legal standalone syllables, `kam` (`kaM`) cannot split into `ka|m` (13.6k entries) and `kang` (`kaŊ`) cannot split into `ka|ng` (45.5k entries).
- **Known edge cases to measure in E1**:
  - `coda_m + init_m`: 182 words (e.g. `啥物 sím-mih`, `這馬 tsím-má`)
  - `coda_ng + init_ng`: 56 words (e.g. `上午 siōng-ngóo`, `中午 tiong-ngóo`)
  - `coda + init_ng`: 122 words (e.g. `一五 it-ngóo`, `不雅 put-ngá`)
  - `open + init + syllabic m/ng`: 2,089 adjacent pairs (e.g. `昨昏 tsa-hng`, `下昏 e-hng`)
  - Sub-fork **3A vs 3B** (single vs doubled post-initial syllabic `m`/`ng`) is open under **D4**.

---

## 26-Key Slot-Partition Versions (Open Decision D3)

Fixed consonant footprint on 26 letters:
- **7 keys** are `Initial + Coda`: `p, t, k, h, m, n, ng`
- **1 key** is `Coda-only`: `nn`
- **10 keys** are `Initial-only` (never codas): `b, g, l, s, j, ts, tsh, ph, th, kh`
- **8 keys** are completely free (`Pure V` candidates): `26 − 18 = 8`

That leaves **18 keys that are never codas** (8 pure + 10 non-coda initials):

| | **Version A — Core 16 (1-key)** | **Version A+ — Core 16 + `ir, er` (1-key)** | **Version B — Core 16 + Kautian 6 (1-key)** |
|---|---|---|---|
| **1-key vowel clusters** | **16** (`a, e, i, o, oo, u, ai, au, ia, io, iu, ua, ue, ui, iau, uai`) — 98.98% freq | **18** (Core 16 + `ir, er`) — 99.64% freq | **22** (Core 16 + `ir, er, or, ere, ior, ioo`) — 99.96% freq |
| **2-key dialectal clusters** | **11** via dedicated modifier key (e.g. `r`, never I/V/C): `ir, er, or, ior, ere, ioo` + rare 5 (`ee, iri, ie, iai, oi`) | **9** (`or, ere, ior, ioo` + rare 5) via 2-key combos (no dedicated spare `r` key) | **5** rare only (`ee, iri, ie, iai, oi`) |
| **26-key slot partition** | • `8` Pure `V`<br>• `8` Dual `I+V` (never coda)<br>• `1` Pure dialectal key (`r`)<br>• `1` Pure `I`<br>• `7` Dual `I+C` (never vowel)<br>• `1` Pure `C` (`nn`) | • `8` Pure `V`<br>• `10` Dual `I+V`<br>• `7` Dual `I+C`<br>• `1` Pure `C` (`nn`) | • `8` Pure `V`<br>• `10` Dual `I+V`<br>• **`4` Triple `I+V+C`** *(forced by `22 + 8 = 30 > 26`)*<br>• `3` Dual `I+C`<br>• `1` Pure `C` (`nn`) |
| **`Vowel ∩ Coda` overlap** | **0 keys** (disjoint) | **0 keys** (disjoint) | **≥ 4 keys** (3-way `I+V+C`) |
| **Boundary ambiguity sources** | 1. `I∩C` (7 keys, same class as TL)<br>2. `I∩V` (8 keys) | Same as A, with `I∩V = 10` | Everything in A+, plus **3-way splits** on the 4 `I+V+C` keys |

---

## Open Decisions

- **D3 — Vowel-cluster tiering**: Version **A** (16 core + `r` modifier) vs **A+** (18 = core + `ir, er`) vs **B** (22 = core + 6 Kautian, 4 triple `I+V+C` keys). Informed by **E2**.
- **D4 — Post-initial syllabic `m`/`ng` rule**:
  - **3A** (double standalone only; single after initial: `MM`, `ŊŊ`, but `tŊ`, `MŊ`, `hM`, `MŊh` — saves 1 keystroke on 6,335 entries).
  - **3B** (always double when syllabic: `tŊŊ`, `MŊŊ`, `hMM` — uniform rule, avoids `it-ngóo` style `coda + init_ng` ambiguity).
  - Informed by **E1**.
- **D5 — Cross-slot `I ∩ V` overlap & QWERTY keymap**: Exact pairing of non-coda initials with vowel clusters, whether to reduce the 1-key vowel set (e.g. 14/12/10 vowels) to shrink `I ∩ V`, and final QWERTY ergonomic assignment. Informed by **E3–E5**.
- **D6 — `o`/`oo` coda aliasing & `--` khinsiann neutral tone**: Whether to accept `oo` before `-m, -ng, -p, -k, -nn, -nnh` as an alias for `o` (tested in **E2**), and whether `--` remains the neutral-tone marker in this mode.
- **D7 — Preedit display & commit UX**: Whether preedit displays raw shorthand letters, expanded TL/POJ, or live Hanji conversion, and which engine/platform surfaces expose the mode.

---

## Experiment Plan (E1–E5)

### Datasets & baseline
- **Lexicon**: `dictionary/output/dictionary.csv` (169,767 entries; 144,173 multi-syllable words).
- **Running text**: `corpus/taigi-typing/exampleSentences.js` (7,787 real 教典 example sentences).
- **Baseline**: Canonical **TL** (same BFS syllabification semantics as `engine/composing/src/syllabifier/tl.rs`, including rejecting a toneless syllable boundary immediately before a tone digit `1`–`9`).

### Shared metrics
1. **Keystrokes per syllable** — toneless & toned; dictionary unweighted, dictionary frequency-weighted, and corpus raw.
2. **Word homograph collision rate** — distinct multi-syllable readings collapsing onto the same encoded string (unweighted & frequency-weighted), plus top colliding word pairs.
3. **Syllable-DAG segmentation ambiguity** — `% num_segs > 1`, mean / p95 `num_segs`, and `%` where the true split is not the unique minimum-hop segmentation (dictionary words, corpus words, corpus clauses across toneless / partial-tone / full-tone).
4. **Word-lattice Viterbi boundary accuracy** — `%` of corpus words and continuous clauses where Viterbi top-1 (dictionary words + OOV single-syllable backoff) recovers exact true syllable boundaries, plus top mis-segmented examples.

### Experiments

| # | Experiment | Variants | Question answered |
|---|---|---|---|
| **E1** | Syllabic `m`/`ng` rule | `TL_BASELINE`, `3A`, `3B`, dedicated `ng` vowel-key control (`3C`), bare non-doubled negative control | Does `3A` cause meaningful collisions on `coda_m + init_m`, `coda_ng + init_ng`, or `coda + init_ng`, or is `3A` strictly better than `3B`? |
| **E2** | Vowel-cluster tiering & `o`/`oo` alias | `TL_BASELINE`, Version **A**, Version **A+**, Version **B (naive)**, Version **B (smart)**, Version **A + `o`/`oo` coda alias** (plus `3B` cross-check) | How much everyday ambiguity do Version B's 4 triple-overloaded `I+V+C` keys add vs ~1% dialectal keystroke savings? Does `o`/`oo` coda aliasing add ambiguity? |
| **E3** | Slot-overlap & pairing optimization | Zero-initial frequency analysis; random (10×) vs frequency-heuristic vs mnemonic-constrained SA vs unconstrained SA on 16 vowels; Pareto sweep (16/14/12/10 1-key vowels); pair toxicity matrix | How sensitive is hyphenless ambiguity to `I ∩ V` pairing? Can a well-paired shorthand match or beat TL ambiguity? |
| **E4** | Ergonomics & mnemonic QWERTY candidates | 2–3 concrete QWERTY keymaps combining E1–E3 findings (home-row %, hand alternation, same-finger bigrams, `MM`/`ŊŊ` & `h<nn>` comfort, TL/POJ mnemonic distance) | What concrete layouts balance memorability, speed, and low ambiguity? |
| **E5** | Human feel test (real sentences) | Side-by-side encoding of ~25 diverse sentences from `corpus/taigi-typing/exampleSentences.js` | How does typing feel on everyday Taiwanese text, compounds, syllabic `m`/`ng`, `-nn`/`-nnh`, dialectal words, and khinsiann? |
