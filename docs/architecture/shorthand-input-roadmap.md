# Shorthand Input Mode — 速拍 (Sok-phah)

> **Type**: Design record + roadmap
> **Keywords**: `shorthand`, `sok-phah`, `input mode`, `phonetics`, `syllabifier`, `boundary inference`, `keymap`
> **Status**: Design complete (D1–D12 locked; Phase 1 Engine + Web dogfood implemented)
> **Related**: [`../phonetics/taigi-phonetics-reference.md`](../phonetics/taigi-phonetics-reference.md), [`../engine/syllabifier.md`](../engine/syllabifier.md), [`../engine/composing.md`](../engine/composing.md), [`behavioral-invariants.md`](behavioral-invariants.md)

---

## Summary

- **Goal**: A new ground-up shorthand input method frontend for Taiwanese inspired by Chữ Việt Nhanh, compressing syllables to **`[Initial] + VowelCluster + [Coda] + [Tone]`** to save keystrokes while preserving TaigiKeyboard's continuous typing model.
- **Estimated payoff**: Moving from multi-letter TL spellings to a 1-key Initial + 1-key Vowel Cluster + 1-key Coda layout reduces frequency-weighted toneless keystrokes from **3.22 → 2.35 per syllable (−27.1%)** before tones (measured over `dictionary/output/dictionary.csv`).
- **Scope**:
  - Numeric tones (`1`–`9`), keeping tone digits disjoint from letter keys.
  - Continuous hyphenless syllable-boundary inference via the existing BFS syllabifier pattern (`engine/composing/src/syllabifier/tl.rs`, `syllables.fst`).
  - Explicit `-` acts as a syllable barrier (matching [`behavioral-invariants.md`](behavioral-invariants.md) §52).
  - Abbreviations are disabled in Phase 1: **explicit-boundary whole-buffer abbreviations (`k-i-p`)** are planned next (see [§ Planned Follow-ups](#planned-follow-ups)), while unhyphenated / cluster abbreviations (`kip`, `k--dl`) stay deferred (see [§ Deferred — Unhyphenated & Cluster Whole-Buffer Abbreviations](#deferred--unhyphenated--cluster-whole-buffer-abbreviations)).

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
| Nasalized checked (composed) | `-nnh` | 182 | 5,842 | Primary `yh` (`<nn> + <h>`) + per-syllable short alias `y` (see Decision **D1**) |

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

### D1 — Nasalized checked `-nnh` is `jh` (primary) with per-syllable `j` alias (Option A)

- **Choice**: Revise D1 from backwards `hy` to **primary `-nnh = jh`** (matching TL order `<nn> + <h>`, e.g. `honnh` → `h` + `o` + `j` + `h`) **plus per-syllable shorter alias `j`** (`<nn>`), with **`j` as Dual `I+C` (`j / -nn`)** so `"jh"` occurs at the end of a valid syllable only on `-nnh` syllables (`V ∩ C = ∅` and initial `j` never precedes `h`).
  - **Normal composing / candidates**: typing `hoj` surfaces both `honn` and `honnh` (ranked by frequency); typing `hoj4` / `hoj8` surfaces `honnh` only (`0.00%` real toned collisions because `-nn` takes tones `1,2,3,5,6,7,9` while `-nnh` takes only `4,8`); typing `hojh` / `hojh4` / `hojh8` narrows explicitly to `honnh` only.
  - **`Shift+Enter` (`decode_sh_buffer`, Design X)**: `hoj` → `honn`, `hoj4` / `hoj8` → `honnh` / `ho̍nnh` (checked tone `4`/`8` promotes `-nn` to `-nnh` when present in `TL_FINALS`), `hojh` / `hojh4` / `hojh8` → `honnh` / `honnh` / `ho̍nnh`, and the DP tie-breaker `(unparseable_chars, syllable_count, nnh_count)` keeps `hxjhi` (`歡喜`) as `huann-hi` / `hoaⁿhi` rather than `huannh-i`.
- **Benchmark (historical E1–E3 verification, 15,523 clauses)**:

| Variant | Corp ks/syl | Dict Coll (notone / toned) | Clause DAG mean | Viterbi Words / Clauses |
|---|---:|---:|---:|---:|
| `14v_hy` (old D1) | 2.307 | 0.64% / 0.00% | 30.84 | 99.10% / 95.25% |
| `14v_nnh_2key` (primary `<nn>+h`) | 2.307 | 0.64% / 0.00% | 30.91 (+0.07) | 99.10% / 95.24% (−0.01 pp) |
| `14v_nnh_1key` (short `<nn>`) | 2.306 | 0.70% / 0.00% | 30.94 (+0.10) | 99.10% / 95.25% (tie) |

- **Why Option A**: Backwards `hy` is hard to remember; only **172** rows in `dictionary.csv` contain `-nnh` (46 single-syllable, 126 multi-syllable), so dual-emitting `jh` + `j` adds only ~344 FST entries out of ~338k (~0.1%). The short alias adds 17 single-syllable and 32 multi-syllable toneless `-nn`/`-nnh` overlaps (intended so `hoj` surfaces `honnh`) with **0** real toned collisions. Adding `nnh_count` as the 3rd DP tie-breaker fixes 918/940 toneless `nn + h` words (`hxjhi` → `huann-hi`, `szjhb` → `siann-hue`, `dejhvam` → `khennh-tham`) with 0/940 and 0/172 errors when toned or hyphenated.

### D2 — Syllabic `m` and `ng` reuse shared consonant keys via double-tap

- **Choice**: One shared consonant key `M` serves initial and coda `m`; one shared consonant key `Ŋ` serves initial and coda `ng`. Standalone syllabic `m`/`ng` double-tap (`MM`, `MMh`, `ŊŊ`, `ŊŊh`) rather than occupying vowel-cluster keys.
- **Why**: Because bare `M` and bare `Ŋ` are never legal standalone syllables, `kam` (`kaM`) cannot split into `ka|m` (13.6k entries) and `kang` (`kaŊ`) cannot split into `ka|ng` (45.5k entries).
- **D2 edge cases measured in E1**:
  - `coda_m + init_m`: 182 words (e.g. `啥物 sím-mih`, `這馬 tsím-má`)
  - `coda_ng + init_ng`: 56 words (e.g. `上午 siōng-ngóo`, `中午 tiong-ngóo`)
  - `coda + init_ng`: 122 words (e.g. `一五 it-ngóo`, `不雅 put-ngá`)
  - `open + init + syllabic m/ng`: 2,089 adjacent pairs (e.g. `昨昏 tsa-hng`, `下昏 e-hng`)
  - Sub-fork **3A vs 3B** resolved in **D4** below.

### D3 — Vowel-cluster tiering: Version A — 14v (`V ∩ C = ∅`, `r` dialectal modifier, 0 triple keys)

- **Choice**: Adopt **Version A — 14v**: 14 core 1-key vowels (`a, e, i, o, oo, u, ai, au, ia, io, iu, ua, ue, ui`), dropping `uai` (`<ua>+i`) and `iau` (`<ia>+u`) to 2-key combos, with all 11 dialectal clusters encoded via the pure dialectal modifier `r` (never `r`-initial, `V ∩ C = ∅`, 0 triple-overloaded keys).
- **Why not Version B or full Version A+**:
  - Version B's 4 triple-overloaded `I+V+C` keys explode everyday clause DAG branching by **10×–104×** vs Version A (`253.5 → 2,594–26,451`) for `0.000` corpus keystroke savings and `−0.009` `dict_w`.
  - Full Version A+ (`ir:r, er:x`) takes **100%** of its everyday ambiguity penalty (`corpW amb`: `78.16% → 81.96%`, clause DAG mean `253.5 → 414.8`) from overloading `kh` (`x`) with `er`.
- **Why 14v over 16v / 12v / 10v**:
  - Keeps `ts, s, l` all Pure-I (the 3 most toxic initials in E3), cutting everyday clause DAG mean **4.5×** (`134 → 30`) for only `+0.016` corpus ks/syl (`2.307` vs `3.096` TL, **−25.5%**).
  - Achieves **`99.09%` word / `94.75%` clause** Viterbi boundary accuracy (vs TL `98.00%` / `88.41%`).
  - Avoids the **10v Viterbi cliff** (`−0.84 pp` clause accuracy when `au → a+u` and `ue → u+e` collapse `ná ū` → `nau` and `ū ê` → `ue`).

### D4 — Post-initial syllabic `m`/`ng` rule: `3A`

- **Choice**: Adopt **`3A`** — double standalone `MM` / `ŊŊ` (`m̄`, `n̂g`, `mh`, `ngh`), single consonant after an initial (`tŊ`, `MŊ`, `hM`, `MŊh`).
- **Why**: Strictly beats `3B` (lower keystrokes, **`0.00%` collisions** and **`100.00%` word accuracy** on `standalone_m_ng` vs `3B`'s `1.32%` / `98.15%`, and avoids `tshâ-hng` → `qah|ww` splits because post-initial `hw` is decoupled from standalone `ww`). Strictly beats dedicated `ng` on `kh` (`3C_dedicated_ng`: +29 collision groups, 31 clause regressions) and the bare non-doubled negative control (`standalone_m_ng` clause Viterbi collapses `95.51% → 77.37%` on `sī-m̄-sī` → `simsi`).

### D5 — 14v QWERTY keymap (`c = ts`, `r` pure, physical `-` key)

- **Choice**: Lock the **14v (`c = ts`, `r` pure, physical `-` key)** ANSI QWERTY layout (scheme comparison: [`../reports/2026-12-20-sokphah-scheme-comparison.md`](../reports/2026-12-20-sokphah-scheme-comparison.md)):

```text
+--------+--------+--------+--------+--------+--------+--------+--------+--------+--------+
| Q      | W      | E      | R      | T      | Y      | U      | I      | O      | P      |
|  V:iu  | tsh/au |  V:e   | r*mod  |  t/-t  | ng/-ng |  V:u   |  V:i   |  V:o   |  p/-p  |
+--------+--------+--------+--------+--------+--------+--------+--------+--------+--------+
  +--------+--------+--------+--------+--------+--------+--------+--------+--------+
  | A      | S      | D      | F      | G      | H      | J      | K      | L      |
  |  V:a   |  I:s   | kh/ai  | ph/oo  |  g/io  |  h/-h  | j/-nn  |  k/-k  |  I:l   |
  +--------+--------+--------+--------+--------+--------+--------+--------+--------+
    +--------+--------+--------+--------+--------+--------+--------+
    | Z      | X      | C      | V      | B      | N      | M      |
    |  V:ia  |  V:ua  |  I:ts  | th/ui  |  b/ue  |  n/-n  |  m/-m  |
    +--------+--------+--------+--------+--------+--------+--------+
```

- **Role maps**:
  - **Pure-V (8)**: `a, e, i, o, u, q=iu, z=ia, x=ua`
  - **Dual `I+V` (6)**: `b:b/ue, d:kh/ai, f:ph/oo, g:g/io, v:th/ui, w:tsh/au`
  - **Dual `I+C` (8)**: `h, j:j/-nn, k, m, n, p, t, y:ng/-ng`
  - **Pure-I (3)**: `c:ts, l, s` · **Dialectal mod (1)**: `r`
  - **Dropped 2-key core (2)**: `iau = zu`, `uai = xi`
  - **Dialectal 2-key (11, all `<v>+r`)**: `ir=ir, er=er, or=or, ior=gr, ioo=fr, ere=br, ee=ar, iri=ur, ie=zr, iai=dr, oi=vr`
- **Metrics (vs `TL_BASELINE`, 15,889 clauses / 169,696 dict entries)**: `2.384` `dict_w` / `2.306` corpus keystrokes/syllable (**−25.5%** vs `3.094`), `0.64% / 0.00%` multi-syllable dict collisions (vs `1.23% / 0.00%`), `40.9` raw clause DAG mean (vs `3,690.7` raw / `530.6` engine TL), `92.75%` unigram clause boundary accuracy (vs `85.93%` raw TL), `38.98%` home row, **`55.55%`** hand alternation (vs `54.50%` TL), `8.32%` non-repeat SFB, **`2.00%`** repeat-key (vs `4.55%` TL), **`10.32%`** toneless total SFB (**−1.31 pp** vs `11.63%` TL), **`12.57%`** full-toned total SFB (vs `12.71%` TL). End-to-end word-commit simulation (`83,834` corpus words ranked by `dictionary.bin` `walker_cost`, toneless → `Space` if Top-1, else tone → `Space` / `;` / `'` / `Tab+4..9` / page): **`4.47` keys/word (`3.13` keys/syllable, −20.1%; ideal Top-1 ceiling `4.30` keys/word / `3.00` keys/syllable, −20.8%)** vs Simple Number Tone's `5.60` keys/word (`3.91` keys/syllable).
- **Why**: Keeps `c = ts, s, l` Pure-I (holding clause DAG branching low and avoiding the `3×` blowup of overloading `c = ts`), pairs `-nn` onto `j`'s empty coda slot (`j / -nn`) to eliminate the lone Pure-C key and gain an 8th Pure-V slot (`iu, ia, ua`, keeping `V ∩ C = ∅` and 0 single-syllable collisions across all `2,226` legal pairs), places `ng / -ng` on right-hand `y` (`55.55%` hand alternation), places common diphthongs (`q=iu, d=ai, v=ui, x=ua`, with `z=ia` adjacent) on positions familiar from established shuangpin schemes, keeps transparent `<v>+r` dialectals, and keeps physical `-`.

### D6a — Reject `o`/`oo` before-coda aliasing

- **Choice**: Keep `o` and `oo` strict (do **not** alias `oo` before `-m, -ng, -p, -k, -nn, -nnh`).
- **Why**: E2 showed aliasing adds **36 alias-vs-canonical word collisions** (e.g. `國恩 kok-un` vs `孤軍 koo-kun`, `博愛 phok-ài` vs `舖蓋 phoo-kài`) and **6 everyday clause Viterbi regressions** (`kòo-ke` mis-split as `kvk|e`).

### D6b — `--` khinsiann neutral tone

- **Choice**: Follow existing TL/POJ [`behavioral-invariants.md`](behavioral-invariants.md) §52 and §55 behavior verbatim (`-` = plain syllable boundary, `--` = khinsiann boundary; no Sok-phah-specific divergence).

### D7a — Inline preedit

- **Choice**: Show raw shorthand letters in the inline preedit + Model B candidates in the strip/window (slot 0 = walker's best Hanji/romanization), reusing the existing TL/POJ Model B composing state machine with zero preedit flicker.

### D7b — `Enter` / `Shift+Enter` & OOV valid syllables (Design X)

- **Choice**: Adopt **Design X** (`Shift+Enter` = phonotactic decode to TL/POJ), mirroring TL/POJ `CommitLiteral` ("Output What You Are Typing").
  - `Enter` / `Space` commits the highlighted candidate (slot 0 — walker's best Hanji / TL / POJ; falls back to phonotactic decode when no dictionary candidate exists).
  - `Shift+Enter` decodes any phonotactically valid Sok-phah syllable (`TL_INITIALS × TL_FINALS`, exact 1-to-1 bijection, whether in `dictionary.csv` or OOV — e.g. `fik5` → `phîk`, `td5-fik5` → `tâi-phîk`) into tone-marked TL/POJ (respecting D7c output script and D10 recasing), falling back to raw ASCII only on unparseable stretches.
- **Trade-off**: English words that accidentally match valid Sok-phah syllables also decode (`code` → `tsokhe`, `face` → `phatse`, `java` → `jatha`), so typing English relies on the Shift-tap English mode toggle.
- **Alternative rejected**: Design Y (synthesizing a phonotactic OOV candidate in slot 0 / `Enter` while keeping `Shift+Enter` as raw ASCII).

### D7c — Output script

- **Choice**: Frontend over the user's active output script — respects `Input Script` (**Tâi-lô** or **Pe̍h-ōe-jī**), Candidate Display, and Hanji-Roman swap settings; renders romanization, predictions, `Shift+Enter` phonotactic decodes, and custom-dictionary displays in the selected **TL or POJ** script. See **D12** for the orthogonal toggle model.

### D8 — FST / lookup architecture (Option A)

- **Choice**: Add a new `sh:` key family (`sh:<sh_num>` + `sh:<sh_notone>`, no `-abbrev:`, no `oonn` alias, plus `-nnh` `yh`/`y` dual-emit adding ~344 entries per **D1**) directly to `dictionary.fst` (~338k entries, +~2.7 MB on top of the current 15.0 MB; mmap'd read-only on native platforms) and `syllables.fst` (+~4 KB).
- **Why**:
  - Single-syllable D5 encoding is a verified **1-to-1 bijection** (1,177/1,177 toneless, 3,790/3,790 toned, 0 collisions).
  - Reuses `PrefixIndex`, the BFS syllabifier (`engine/composing/src/syllabifier/tl.rs`), §52/§55 barriers, walker, and `typed_syllable_walk` directly; custom dictionary and learned phrases encode on the fly via a shared Rust `phonetics::shorthand` module.
  - Option B (runtime shorthand→TL expansion over `tl:`) was rejected because partial-prefix scans suffer heavy false-positive inflation (`tl:t*` matches 50,350 vs 16,843 real `sh:t*` = 3.0×; `tl:i*` 2.4×; `tl:a*` 1.35×) plus 2-way fan-out on Dual `I+V` keys (`b, f, g, j, v, w, x`).

### D9 — Mode name & rollout order

- **Choice**: Named **速拍 (Sok-phah)**.
- **Rollout order**: **Engine + Web dogfood first** → **Desktop** (`taigi-desktop-core`: macOS, Windows, Linux, ChromeOS, browser extension) → **Mobile** (iOS, Android).

### D10 — Capitalization

- **Choice**: Per-syllable recasing (`Czh` → `Tsia̍h`, `CZH` → `TSIA̍H`, `Tdxn` → `Tâi-uân`), because Sok-phah keys map 1→many letters (`c` → `ts`, `z` → `ia`).

### D11 — Candidate-window interaction (Option 1)

- **Desktop & Web**: Passive live candidate window while typing (`a`–`z`, `1`–`9`, `-` always type). **`Space`** or **`Enter`** commits slot 0 in 1 key. While unfocused, bare **`;`** directly picks the 2nd keyed candidate (slot 1) and bare **`'`** directly picks the 3rd (slot 2) — drawn as `["", ";", "'", "", "", "", "", "", ""]` (shifting right by 1 when an unkeyed §34 literal leads); on shorter lists, pressing `;` or `'` is consumed as a safe no-op matching `BareKeys`. **`↓`** or **`Tab`** focuses the candidate window and arms **`1`–`9`** for direct slot picking (`Shift+1..9` flips Hanji↔Roman, arrows / PageUp / PageDown navigate, **`Esc`** unfocuses back to passive `;` / `'`, 2nd `Esc` cancels). Mouse click always picks directly.
  - *Trade-off*: Across `dictionary.csv` toneless homophone groups, **`52.8%`** of frequency-weighted non-slot-1 picks sit in slot 2 (`34.6%`) or slot 3 (`18.2%`), while `;` / `；` occurs in only `0.3%` (`26 / 7,787`) of corpus sentences (`exampleSentences.js`).
  - *Punctuation entry (matching Number Tone Mode `BareKeys`)*: When idle (after `Space`, `Enter`, or a slot pick) or when `Show Candidate Window` is off / 0 candidates, bare `;` (`；` / `;`) and bare `'` (`、` / `'`) type punctuation normally, with `swap_auto_space` attaching them without a stray space. Mid-composition `Shift+;` (`：` / `:`), `Shift+'` (`"`), and `\` (`、` under full-width Hanji-first) remain 1-key `CommitThenInsert`.
- **Mobile**: Direct tap on smartbar / expanded candidate strip; reuses existing TL/POJ numeric-tone touch layouts for `1`–`9` and `-`.

### D12 — Orthogonal Sok-phah toggle (`sokphahEnabled`) alongside `Input Script`

- **Choice**: Model Sok-phah as a boolean toggle (`sokphahEnabled`, default `false`) orthogonal to `Input Script` (`Tâi-lô` / `Pe̍h-ōe-jī` / `Phonetic Symbols`), rather than a 4th `Input Script` option.
- **Behavior & interactions**:
  - `Input Script` (`Tâi-lô` | `Pe̍h-ōe-jī`) directly controls romanization output (candidates, predictions, `Shift+Enter` phonotactic decode, custom-dictionary display, and mode indicator). **`ToggleRomanization`** (`Ctrl+Alt+C`) flips TL ↔ POJ while staying in Sok-phah.
  - Pure POJ (`Output Script = Romanization` or `Candidate Display = Romanization Only`) and Hanji+POJ mixed (`Candidate Display = Hanji with Romanization` or `Romanized Words as Candidates`) use the exact same controls as full-spelling TL/POJ.
  - Under `Phonetic Symbols` (`tps`), the Sok-phah toggle greys out while preserving its stored boolean (`is_typing_sokphah = !is_typing_tps && sokphahEnabled`). While Sok-phah is active, `Tone Keys`, `Type ts / ch with c`, `Type - with f`, `Keyboard Layout` (QWERTY-fixed), and the Telex guide grey out.
  - `lastRomanizationMode` stays solely TPS's return-romanization memory; no redundant `Romanization` dropdown appears in General.
  - Mode labels append `· Sok-phah` (`· 速拍`) to the active romanization label (e.g. `Tâi-lô · Sok-phah`, `Pe̍h-ōe-jī · Sok-phah`).
  - Engine wire contract (`AppConfig.input_mode = "sh"`, `AppConfig.prefer_poj_output`) is unchanged; `taigi-desktop-core` derives both from `(inputMode, sokphahEnabled)`.
- **Alternative rejected**: Adding `Sok-phah` as a 4th `Input Script` item and repurposing `lastRomanizationMode` as an extra General `Romanization` dropdown. Rejected because it conflates *target romanization system* (TL vs POJ) with *keystroke frontend* (full spelling vs shorthand), overloads TPS's return memory, and makes `ToggleRomanization` exit Sok-phah instead of flipping TL ↔ POJ output.

---

## 26-Key Slot-Partition Versions

Fixed consonant footprint on 26 letters:
- **7 keys** are `Initial + Coda`: `p, t, k, h, m, n, ng`
- **1 key** is `Coda-only`: `nn`
- **10 keys** are `Initial-only` (never codas): `b, g, l, s, j, ts, tsh, ph, th, kh`
- **8 keys** are completely free (`Pure V` candidates): `26 − 18 = 8`

That leaves **18 keys that are never codas** (8 pure + 10 non-coda initials):

| | **Version A — 14v (Selected, D3)** | **Version A — 16v (1-key core)** | **Version A+ — 18v (`ir, er`)** | **Version B — 22v (Kautian 6)** |
|---|---|---|---|---|
| **1-key vowel clusters** | **14** (`a, e, i, o, oo, u, ai, au, ia, io, iu, ua, ue, ui`); `uai, iau` 2-key | **16** (Core 16) — 98.98% freq | **18** (Core 16 + `ir, er`) — 99.64% freq | **22** (Core 16 + `ir, er, or, ere, ior, ioo`) — 99.96% freq |
| **2-key dialectal clusters** | **11** via pure modifier `r` (`<core_v>+r`) | **11** via pure modifier `r` | **9** (`or, ere, ior, ioo` + rare 5) via 2-key combos | **5** rare only (`ee, iri, ie, iai, oi`) |
| **26-key slot partition** *(all 17 initials)* | • `8` Pure `V`<br>• `6` Dual `I+V` (never coda)<br>• `3` Pure `I` (`ts, s, l`)<br>• `1` Pure dialectal key (`r`)<br>• `8` Dual `I+C` (`j:j/-nn, y:ng/-ng`) | • `7` Pure `V`<br>• `9` Dual `I+V` (never coda)<br>• `1` Pure `I`<br>• `1` Pure dialectal key (`r`)<br>• `7` Dual `I+C`<br>• `1` Pure `C` (`nn`) | • `8` Pure `V`<br>• `10` Dual `I+V`<br>• `7` Dual `I+C`<br>• `1` Pure `C` (`nn`) | • `8` Pure `V`<br>• `10` Dual `I+V`<br>• **`4` Triple `I+V+C`** *(forced by `22 + 8 = 30 > 26`)*<br>• `3` Dual `I+C`<br>• `1` Pure `C` (`nn`) |
| **`Vowel ∩ Coda` overlap** | **0 keys** (disjoint) | **0 keys** (disjoint) | **0 keys** (disjoint) | **≥ 4 keys** (3-way `I+V+C`) |
| **Boundary ambiguity sources** | 1. `I∩C` (7 keys, same class as TL)<br>2. `I∩V` (7 keys; `ts, s, l` protected) | 1. `I∩C` (7 keys)<br>2. `I∩V` (9 keys) | Same as A-16v, with `I∩V = 10` (`er:x` regression) | Everything in A+, plus **3-way splits** on the 4 `I+V+C` keys |

---

## Open Decisions

None for Phase 1 — core design decisions (**D1–D12**) are locked; Phase 1 (Engine + Web dogfood) uses Option A (`-nnh = jh / j`) and the orthogonal `sokphahEnabled` toggle. Follow-up items **F1–F3** (including experiment-gated **F2**) are tracked below.

---

## Planned Follow-ups

| # | Item | Gate | Scope |
|---|---|---|---|
| **F1** | **Explicit-boundary whole-buffer abbreviations (`k-i-p`)** | Design ready | `dictionary/`, `engine/phonetics`, `engine/lexicon`, `engine/composing`, `engine/userdata` (`make dict` + `make build`) |
| **F2** | **Additional passive punctuation selection keys (`/`, `.`, `,`, etc.)** | **Needs experiments first** | Full-sentence net-keystroke benchmark + ergonomics audit + Web dogfood prototype → `desktop/crates/taigi-desktop-core`, `web/` |
| **F3** | **Desktop & Mobile platform rollout (`D9`)** | After Web dogfood | Desktop (`taigi-desktop-core` → macOS, Windows, Linux, ChromeOS, browser extension) → Mobile (iOS, Android) |

### F1 — Explicit-boundary whole-buffer abbreviations (`k-i-p`, `t-x`, `c-p`, `k--d-l`)

- **Goal**: Support multi-syllable acronym input where **every syllable boundary is explicitly typed with `-` (or `--`+ for khinsiann)** and every chunk is a **single Sok-phah leading letter (`a–z \ {r}`)** (`≥ 2` chunks; optional leading `-` / `--`+ per [`behavioral-invariants.md`](behavioral-invariants.md) §52 boundary-0 polarity) — e.g. `k-i-p` → `教育部` (`kàu-io̍k-pōo`), `t-x` → `台灣` (`tâi-uân`), `c-p` → `食飯` (`tsia̍h-pn̄g`), `w-d` → `出去` (`tshut-khì`), `k-a-j` → `今仔日` (`kin-á-ji̍t`), `k--d-l` → `記起來` (`kì--khí-lâi`), `--d-l` → `--起來` (`--khí-lâi`), `m-s` → `毋是` / `馬上`, `y-b` → `向望`, `z-b` → `猶未`.
- **Why explicit boundaries ship cleanly while unhyphenated `kip` stays deferred**:
  1. **`0.0%` mid-typing hijacks on continuous Sok-phah**: normal continuous Sok-phah uses no hyphens, and multi-letter phonetic chunks (`td-gi`, `si-k`, `ki-p`, `k-ip`, `k--dl`) are rejected because every chunk must be strictly 1 letter (`AbbrevSegment::Unit`, no multi-letter `Cluster`).
  2. **Eliminates `C1` / `C2` phonetic collisions on almost all acronyms**: in **D5**, `11` of the `25` non-`r` letters (`c, l, s, h, j, k, m, n, p, t, y`) are never valid standalone 1-key syllables, so any `c₁-c₂-...` containing at least one consonant-only chunk has zero `FULL` or multi-word `walker_slot0` parse (`sh-abbrev:` lands directly at slot 0); pure-vowel sequences (`a-e-a` `紅嬰仔`, `i-i-i` `育幼院`) coexist with phonetic readings identically to TL/POJ §46.
  3. **1-to-1 syllable pinning with zero digraph ambiguity**: unlike TL (`ts-h` vs `t-s-h`, `ng-hk` vs `n-g-h-k`), every Sok-phah syllable's leading key (`encode_sh_syllable(syl)[0]`, Rule A — including `m` for `mm`/`mmh`, `y` for `yy`/`yyh`, `z` for `zu`, `x` for `xi`) is a single ASCII letter, so `N` hyphen-separated 1-letter chunks pin exact `N`-syllable readings.
- **Implementation plan**:
  1. **Dictionary & FST (`dictionary/common/abbrev.py`, `dictionary/build/create_fst.py`)**: derive `sh_abbrev` (`encode_sh_syllable(syl)[0]` per syllable, ≥ 2 syllables) and emit `sh-abbrev:<joined>` in `dictionary.fst` (`+~1.2–1.5 MB`, `~144k` multi-syllable rows → `15,751` distinct keys, `0` containing `'r'`).
  2. **Whole-tail gate (`engine/composing/src/shadow/keys.rs` `abbrev_query`)**: under `InputMode::Sh`, match optional leading `-` / `--`+ followed by `≥ 2` chunks separated by `-` or `--`+ where every chunk is strictly 1 ASCII letter `≠ 'r'` (all `AbbrevSegment::Unit`; reject unhyphenated `kip`, multi-letter `ki-p` / `k--dl`, trailing `-`, digits, and `'r'`).
  3. **Reading filter & user data (`engine/lexicon/src/continuous/abbrev.rs`, `engine/phonetics/src/custom_search.rs`, `engine/userdata`)**: implement `InputMode::Sh` in `AbbrevQuery::admits_tl_reading` (syllable count `== parts.len()`, per-syllable `encode_sh_syllable(syl)[0] == unit`, `--` khinsiann boundary flags, and leading `-` / `--` polarity), and index custom dictionary entries and learned phrases under the same `sh_abbrev` face (sharing `user_frequency.abbrev_count` per §46).
  4. **D10 per-syllable recasing (`engine/composing/src/continuous/recase.rs`)**: recase each output syllable from its corresponding 1-letter chunk in `raw` (`K-I-P` → `KÀU-IO̍K-PŌO`, `t-X` → `tâi-Uân`), respecting **D7c** TL/POJ output script and skipping Step 5 §55 `render_typed_separators` on `COVERAGE_KIND_ABBREV` rows.

### F2 — Additional passive punctuation selection keys (`/`, `.`, `,`, etc. — experiment-gated)

- **Motivation**: Under **D11**, passive `;` (slot 1 / 2nd candidate) and `'` (slot 2 / 3rd candidate) cover `91.5%` of toned non-Top-1 Page-1 picks (`68.3%` toneless), while slots 4–9 require 2 keys (`Tab + 4..9`). Recruiting additional right-hand punctuation keys (`/`, `.`, `,`, or `[` / `]`) could extend 1-key passive selection to slots 4–6+ (or 1-key paging).
- **Core trade-off (why experiments are required before locking)**:
  - Mid-composition punctuation keys that are *not* passive pickers execute 1-key **`CommitThenInsert`** (`desktop/crates/taigi-desktop-core/src/keys/intent.rs`) — committing slot 0 and inserting the punctuation mark (`，` / `。` / `／` / `「` / `」`) in a single keystroke without an intermediate `Space`.
  - Because `,` (`，`) and `.` (`。`) terminate almost every clause and sentence in Taiwanese prose, turning `,` or `.` into passive candidate pickers while candidates are visible forces `Space + ,` / `Space + .` (`+1` keystroke per clause/sentence) at punctuation boundaries — which can outweigh the `1`-key savings over `Tab + 4..9` on slots 4+, whereas rare mid-composition keys like `/` (or `[` / `]`) carry negligible `CommitThenInsert` tax.
- **Required experiments before deciding**:
  1. **Full-sentence net-keystroke benchmark** (`corpus/taigi-typing/exampleSentences.js`, retaining clause/sentence punctuation tokens `，`, `。`, `？`, `！`, `／`, `「`, `」`): measure net keystrokes per sentence across candidate key sets (e.g. `; '` baseline vs. `; ' /` vs. `; ' , . /` vs. `; ' [ ] /`, plus `, .` as page keys) under both the normal toneless→tone→pick flow and toneless Page-1 scanning.
  2. **Ergonomics & modifier parity check**: evaluate right-hand finger reach and same-finger bigrams after Sok-phah codas and tone digits, confirm shifted forms (`Shift+,`, `Shift+.`, `Shift+/`) remain 1-key `CommitThenInsert` (matching `Shift+;` `：` and `Shift+'` `"`), and verify idle / `swap_auto_space` attachment parity (`desktop/crates/taigi-desktop-core/src/keys/slot_key_set.rs`).
  3. **Web dogfood trial**: test shortlisted sets in real prose typing to measure clause-end mistype rate (`，` / `。` muscle memory accidentally picking slots 4–5) before committing to `taigi-desktop-core`.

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
| **E4** | Ergonomics & mnemonic QWERTY candidates | 3 concrete 14v QWERTY keymaps (`14V_MNEMONIC`, `14V_BALANCED`, `14V_ERGO_OPT`) vs `TL_BASELINE` (home-row %, hand alternation, non-repeat SFB, repeat-key, scissors, `MM`/`ŊŊ`/`h<nn>`/`<v>+r` comfort) | What concrete 14v layouts balance memorability, speed, and low ambiguity? |
| **E5** | Human feel test (real sentences) | Side-by-side encoding of 28 diverse sentences from `corpus/taigi-typing/exampleSentences.js` + 4 Kautian examples from `dictionary/output/dictionary.csv` | How does typing feel on everyday Taiwanese text, compounds, syllabic `m`/`ng`, `-nn`/`-nnh`, dropped triphthongs, khinsiann, and dialectal words? |

---

## Experiment Results (E1–E3)

Measured over **169,763/169,767** parsed rows in `dictionary/output/dictionary.csv` and **14,715 unique (15,523 total)** clauses / **11,220 unique (32,097 total)** multi-syllable words in `corpus/taigi-typing/exampleSentences.js` (**99.99%** token parse coverage). Note: `corpus/taigi-typing/exampleSentences.js` contains 0 Tier 2/3 dialectal vowels, so Kautian metrics come from `dictionary/output/dictionary.csv` (4,490 multi-syllable Kautian readings).

| Variant | `dict_w` / `corp` ks/syl | Dict Coll% (notone / toned) | Clause DAG mean (notone) | Vit Words% | Vit Clauses% |
|---|---:|---:|---:|---:|---:|
| **`TL_BASELINE`** | 3.218 / 3.096 | 1.23% / 0.00% | 530.6 | 98.00% | 88.41% |
| `Version_A_3A` (default 16v seed) | 2.366 / 2.291 | 0.71% / 0.00% | 253.5 | 99.06% | 94.33% |
| `Version_A_3B` | 2.380 / 2.305 | 0.73% / 0.00% | 258.7 | 99.06% | 94.33% |
| `Version_A_no_double` (neg ctrl) | 2.358 / 2.280 | 0.74% / 0.00% | 1,035.7 | 98.99% | 92.86% |
| `Version_A_plus_3A` (`ir:r, er:x`) | 2.360 / 2.291 | 0.71% / 0.00% | 414.8 | 99.06% | 94.31% |
| `Version_B_smart_3A` (`m, n, p, t`) | 2.357 / 2.291 | 0.73% / 0.00% | 2,594.0 | 99.05% | 94.29% |
| `Version_B_naive_3A` (`h, k, n, t`) | 2.357 / 2.291 | 0.74% / 0.00% | 26,450.8 | 99.06% | 94.25% |
| `Version_A_oo_alias_3A` | 2.366 / 2.291 | 0.71% *(+36 alias pairs)* | 260.2 | 99.05% | 94.29% |
| `MNEM_OPT_16` (`r` reserved) | 2.366 / 2.291 | 0.62% / 0.00% | 134 | 99.08% | 95.25% |
| `MNEM_OPT_16_NO_R` (`8V+8IV+2I`) | 2.366 / 2.291 | 0.57% / 0.00% | 52 | 99.14% | 95.64% |
| **`MNEM_14`** (`r` reserved, drop `uai, iau`) | **2.384 / 2.307** | **0.61% / 0.00%** | **30** | **99.09%** | **94.75%** |
| `MNEM_12` (`r` reserved, +drop `ui, iu`) | 2.435 / 2.342 | 0.58% / 0.00% | 14 | 99.10% | 94.61% |
| `MNEM_10` (`r` reserved, +drop `au, ue`) | 2.497 / 2.391 | 0.57% / 0.00% | 11 | 99.12% | 93.77% |

### Key takeaways
- **E1 (Syllabic `m`/`ng`)**: `3A` strictly beats `3B` (`tshâ-hng` stays `qa|hw` instead of `qah|ww`; `standalone_m_ng` hits `0.00%` collisions / `100.00%` word accuracy), beats `3C_dedicated_ng` (+29 collisions, 31 clause regressions from overloading `kh`), and beats `no_double` (`standalone_m_ng` clause accuracy crashes `95.51% → 77.37%` on `sī-m̄-sī` → `simsi`).
- **E2 (Vowel tiering & `o`/`oo` alias)**: Version B's 4 triple keys blow up clause DAG branching **10×–104×** vs Version A for 0.000 corpus savings; `Version_A_plus_3A` gets 100% of its everyday penalty from `er:x` (`ir:r` alone is neutral); `o`/`oo` before-coda aliasing adds 36 word collisions and 6 everyday clause regressions (`kòo-ke` → `kvk|e`).
- **E3 (`I ∩ V` optimization & Pareto sweep)**:
  - Keeping `{a, e, i, o, u}` as Pure-V matches or beats unconstrained SA within 0.2 pp (`MNEM_12 == UNCON_12`, `MNEM_16_NO_R == UNCON_16_NO_R`).
  - All 10 most toxic `(initial, vowel)` pairs involve `s` or `ts` (worst: `(s, i)` `−3.44 pp` / `(ts, i)` `−2.87 pp` clause Viterbi); 8/10 cause exact 1-syllable `3A` `ng` collisions (`sǹg == ìng/iōng`, `tsng == âng/iōng`), the only source of non-zero toned collisions (`0.03%`).
  - Cleanest pairs: `j` + non-`i` diphthongs, `ph` + `{ui, ai, uai}`, `g` + `{io, oo, au}`, `b` + `{ua, io, au}`, `th` + `{iu, ue}`.
  - **14v** (`r` reserved, drop `uai → <ua>+i` and `iau → <ia>+u`) keeps `ts, s, l` all Pure-I and sits right before the **10v** Viterbi cliff.

---

## Experiment Results (E4–E5) & Alternatives Considered

Physical ANSI QWERTY ergonomics measured over all **15,523** running-text clauses in `corpus/taigi-typing/exampleSentences.js` (toneless and toned). All 14v/13v candidates enforced `V ∩ C = ∅`, `3A` syllabic nasals, `nnh = h + <nn>` (originally `hy` in E4; revised to `yh` / `y` Option A in **D1**), and `0.00%` toned dictionary collisions.

| Candidate | Corp ks/syl | Coll (n / t) | Clause DAG mean | Vit W / C | Home% | Alt% | NR-SFB% | TotSFB% | Toned TotSFB% | Status / Notes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **`TL_BASELINE`** | 3.096 | 1.23% / 0.00% | 530.6 | 98.00% / 88.41% | 43.02% | 54.49% | 7.09% | 11.65% | 12.69% | Baseline |
| **Locked 14v (`c = ts`, `-` key)** | **2.306** | 0.64% / 0.00% | 40.9 *(raw)* | — / 92.75% *(unigram)* | 38.98% | **55.55%** | 8.32% | 10.32% | 12.57% | **Locked (D5)**; `2.00%` repeat; full breakdown in [`reports/2026-12-20-sokphah-scheme-comparison.md`](../reports/2026-12-20-sokphah-scheme-comparison.md) |
| `14V_ERGO_OPT` (`f = ts`) | 2.307 | 0.63% / 0.00% | 30.9 | 99.09% / 94.95% | 41.12% | 54.74% | **6.98%** | **9.03%** | 12.43% | Lowest NR-SFB; traded `+0.77 pp` for `c = ts`, `+0.30 pp` Vit C, lower toned SFB |
| `14V_BALANCED` (`y=ia, w=ua, d=ng, f=ts`) | 2.307 | 0.63% / 0.00% | — | 99.07% / 95.14% | **41.97%** | 52.29% | 10.50% | 12.45% | 15.21% | Right-index `y=ia` bottleneck (`yh/yu/yn/ym` = 2.37% of bigrams) |
| `14V_MNEMONIC` (`v=ng, z=nn`) | 2.307 | 0.62% / 0.00% | — | 99.14% / 94.85% | 34.60% | 51.82% | 11.74% | 13.82% | 15.51% | Beat `z=ng, v=nn` on 2,160/2,160 pairings; highest NR-SFB & lowest home row |
| **H-C** (`14v`, reclaim `r`, `v = -`) | 2.307 | 0.63% / 0.00% | 30.9 | 99.09% / 94.95% | 39.53% | 54.74% | 7.86% | 9.90% | 12.03% | Rejected: opaque 2-key dialectals (loses `<v>+r`) |
| **H-B** (`13v`, keep `r`, drop `ui`, `v = -`) | 2.324 | 0.65% / 0.00% | 37.3 | 99.06% / 95.04% | 40.30% | 54.64% | 8.07% | 10.69% | 12.54% | Rejected: drops 1-key `ui`, `guá=gg` lifts repeat to `2.62%` |
| **H-A** (`14v`, keep `r`, `l/ue`, `v = -`) | 2.307 | 0.67% / 0.00% | 73.7 | 99.06% / 94.79% | 40.38% | 54.72% | 8.70% | 10.79% | — | Rejected: `l/ue` inflates clause DAG mean `30.8 → 73.7` |

- **A–Z hyphen key sweep**: Across `H-A`, `H-B`, and `H-C` (all with `c = ts`), `v` beat `f` and every other spare key because Left Index is already crowded by fixed literal keys `t, g, b` (`f` trades `−3.07 pp` home row and `+1.07 pp` scissors vs `v`). Dropped once physical `-` proved cleaner.
- **E5 real-sentence UX notes** (32 items from `corpus/taigi-typing/exampleSentences.js` and `dictionary/output/dictionary.csv`, tested on the E4 trio):
  - On repeated-syllable words like `oo-oo`, a single `-` severs the word edge and forces 2 hyphens, whereas **1 tone digit** (`oo1`) keeps the word edge intact and restores the full clause in 1 keystroke.
  - The `--` khinsiann barrier resolves `uē|ah → bah` (肉) when omitted, but inserting `--` inside an anchoring compound like `uá--lâi` splits the compound and triggers `tshih|ua → tshi|hua` across all layouts (including `TL_BASELINE`).
  - *Note*: The 32-item E5 run preceded the final `c = ts, j/ai` layout lock; re-running E5 on the locked D5 layout is optional before engine implementation.

---

## Deferred — Unhyphenated & Cluster Whole-Buffer Abbreviations

> **Status**: Unhyphenated (`kip`, `tx`) and multi-letter cluster (`k--dl`) abbreviations remain deferred. Full explicit-boundary 1-letter-per-syllable abbreviations (`k-i-p`, `t-x`, `c-p`, `k--d-l`) are promoted to [§ Planned Follow-ups (F1)](#f1--explicit-boundary-whole-buffer-abbreviations-k-i-p-t-x-c-p-k--d-l). Experiment run on 2026-12-20; recorded here so future work on unhyphenated abbreviations does not re-measure from scratch.

### Payoff & footprint

Measured over **169,696** parsed rows (**144,129** multi-syllable rows → **15,751** distinct `sh-abbrev:` keys, **`0`** containing `r`) in `dictionary/output/dictionary.csv` and **7,787 sentences** (**15,485** multi-word clauses, **32,101** multi-syllable word tokens = **40.2%** of words) in `corpus/taigi-typing/exampleSentences.js`:

- **Keystroke savings**: **−8.3%** of all corpus body keystrokes (top-1 only, 0 extra pick keys) → **−12.5%** (top-3, compounding with `;` / `'`) → **−35.6%** theoretical ceiling across all multi-syllable words.
- **FST cost**: `+~1.2–1.5 MB` in `dictionary.fst` (`~144k` entries).
- **Architectural boundary**: Must stay **whole-buffer Step 4c** (`engine/composing/src/continuous/assemble.rs`), never continuous lattice walker edges — allowing 1-key-per-syllable edges in the walker would collapse multi-word boundary inference.

### 4-regime collision taxonomy (`sh-abbrev:` keys, 1 char per syllable)

| Regime | Distinct keys | Weighted freq share | Buffer behavior | Examples |
|---|---:|---:|---|---|
| **`C4` Pure dead buffer** *(0 syllable parse, 0 `sh:` prefix)* | `9,314` (`59.1%`) | `48.6%` | `sh-abbrev:` is the only source → lands at slot 0 | `sm` `啥物`, `tc` `代誌`, `sc` `所在`, `cp` `食飯`, `mk` `物件`, `knj` `今仔日` |
| **`C3` Partial-prefix only** *(0 full parse, matches `sh:<raw>*`)* | `1,282` (`8.1%`) | `16.3%` | Competes with Step 4b `PARTIAL_PREFIX` *(Edge case 1)* | `gn` `囝仔`, `zs` `也是`, `bs`/`es` `會使`, `dk` `看見` |
| **`C1` Exact dict word** *(matches `sh:<raw>` 1- or 2+-syl word)* | `1,702` (`10.8%`) *(522 1-syl, 1,180 2+-syl)* | `29.7%` | `abbreviation` keeps full reading at slot 0; `;` picks abbrev | `tx` `大` vs `台灣`, `ww` `草` vs `親像`, `ld` `來` vs `來去`, `iv` `以為` vs `因為` |
| **`C2` Multi-word walker only** *(≥2 valid syllables, no single dict word)* | `3,453` (`21.9%`) | `5.4%` | Multi-edge `walker_slot0` locks slot 0 *(Edge case 2)* | `kaj` `"共愛"` vs `今仔日`, `pbj` `"飛愛"` vs `白話字`, `ab` `"仔話"` vs `猶未`, `jw` `"愛後"` vs `而且` |

### Five edge cases & required fixes before enabling

1. **Mid-typing partial-prefix hijack (`P1` ranking fix)**:
   - TL's `coverage_kind_rank(ABBREV) < PARTIAL_PREFIX` (`engine/ranking/src/sort_key.rs`) hijacks **`25.7%` (`2,385 / 9,291`)** of corpus intermediate prefix states where Step 4b already places the target word at slot 0 (`tdc` while typing `代誌 tdci` → `大日子`, `ann` → `暗貓貓`, `takk` → `大頷頸管`, `anc` → `案內狀`).
   - Tying `PARTIAL_PREFIX` with `ABBREV` in `coverage_kind_rank` under Sok-phah so `walker_cost` / `score` / `frequency` decides (`P1`, `PARTIAL_PREFIX` winning ties) cuts hijacks **40×** to **`0.6%` (`59 / 9,291`)** — leaving desirable high-frequency abbreviations (`txl` `台灣人`, `ac` `按怎`, `wl` `出來`, `wp` `厝邊`) — while preserving **`14.2%`** whole-word slot-0 accuracy (vs `14.5%` under `P0`, `11.8%` under `P2`).
2. **`C2` learned-abbreviation graduation**:
   - Keeping multi-edge `walker_slot0` ahead of unpicked `sh-abbrev:` gives **`0.00%` (`0 / 15,485`)** continuous clause Viterbi regressions (only `6 / 15,485` short clauses like `ài ū` = `ju` and `sī ē` = `sie` match an `sh-abbrev:` key).
   - However, `picked_extension_outranks_sentence` (`engine/composing/src/continuous/assemble.rs`) currently checks only `COVERAGE_KIND_PARTIAL_PREFIX`; it must also admit `COVERAGE_KIND_ABBREV` so a single user pick on `kaj` → `今仔日` (`abbrev_count`) promotes it over `"共愛"`.
3. **`3A` syllabic nasals & 2-key vowels**:
   - Rule A (`sh_syl[0]`, strictly 1 char/syllable) vs Rule B (whole onset/vowel cluster: `mm`, `yy`, `zu`, `xi`, `<v>r`) differs on **`1,678 / 144,129` (`1.16%`)** multi-syllable rows (mostly `m̄-*` like `毋是` `ms` vs `mms`, `ǹg-*` `向望` `yb` vs `yyb`, `iáu-*` `猶未` `zb` vs `zub`).
   - Recommended: Rule A primary, optionally dual-emitting `mm` / `yy` Rule B aliases (`+~400` FST keys, `<0.1%`, mirroring D1's `-nnh` dual-emit). Reject buffers containing `r` upfront in `abbrev_query`.
4. **Hyphenated disambiguation (`t-x`, `k-a-j`, `w-f`, `--fl`)**:
   - Lifts whole-word slot-0 accuracy from **`14.2% → 22.4%`** with **`0.0%`** mid-typing hijacks because non-vowel chunks eliminate `FULL` and `walker_slot0`.
   - Strict 1-letter-per-syllable explicit boundaries (`k-i-p`, `t-x`, `k-a-j`, `k--d-l`, all `Unit` chunks) are promoted to **F1** above; allowing multi-char `Cluster` chunks (`--fl`, `k--dl`, accepted iff not a valid single Sok-phah syllable so phonetic `si-k` is never hijacked) remains deferred with unhyphenated abbreviations.
5. **D10 per-syllable recasing**:
   - Step 4c currently runs whole-segment `recase_all` (`engine/composing/src/continuous/recase.rs`). For Sok-phah abbreviations under Rule A (1 letter per syllable), recase each output syllable from its corresponding raw letter index (`tX` → `tâi-Uân`, `CP` → `TSIA̍H-PN̄G`).
