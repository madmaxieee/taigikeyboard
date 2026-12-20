//! Sok-phah (速拍) shorthand encoder and decoder — single source of truth for
//! the locked 14v (`c = ts`, `r` pure dialectal, physical `-`) layout
//! (`docs/architecture/shorthand-input-roadmap.md`, decisions D1–D5, D6a, D7b, D10).

use std::collections::HashMap;

use once_cell::sync::Lazy;

use crate::case_transform::{apply_nasal_marker_case, raise_case, LetterCase};
use crate::poj::to_poj;
use crate::syllable::{canonicalize_syllable, is_stop_tone, split_initial_final};
use crate::tables::{TL_FINALS, TL_INITIALS};
use crate::tl::to_tl;

/// Canonical TL initial → Sok-phah key (`D5`).
const INITIAL_ENCODE: &[(&str, &str)] = &[
    ("", ""),
    ("p", "p"),
    ("ph", "f"),
    ("m", "m"),
    ("b", "b"),
    ("t", "t"),
    ("th", "v"),
    ("n", "n"),
    ("l", "l"),
    ("k", "k"),
    ("kh", "d"),
    ("ng", "y"),
    ("g", "g"),
    ("ts", "c"),
    ("tsh", "w"),
    ("s", "s"),
    ("j", "j"),
    ("h", "h"),
];

/// Non-syllabic vowel cluster → Sok-phah encoding (`D3`, `D5`).
const VOWEL_ENCODE: &[(&str, &str)] = &[
    // Pure-V 1-key (8)
    ("a", "a"),
    ("e", "e"),
    ("i", "i"),
    ("o", "o"),
    ("u", "u"),
    ("iu", "q"),
    ("ia", "z"),
    ("ua", "x"),
    // Dual I+V 1-key (6)
    ("ue", "b"),
    ("ai", "d"),
    ("oo", "f"),
    ("io", "g"),
    ("ui", "v"),
    ("au", "w"),
    // Dropped 2-key core (2)
    ("iau", "zu"),
    ("uai", "xi"),
    // Dialectal 2-key `<v>+r` (11)
    ("ir", "ir"),
    ("er", "er"),
    ("or", "or"),
    ("ior", "gr"),
    ("ioo", "fr"),
    ("ere", "br"),
    ("ee", "ar"),
    ("iri", "ur"),
    ("ie", "zr"),
    ("iai", "dr"),
    ("oi", "vr"),
];

/// Coda → Sok-phah key (`D1`: primary `-nnh` = `jh`, with per-syllable short alias `j`). Ordered longest-first for suffix splitting.
const CODA_ENCODE: &[(&str, &str)] = &[
    ("nnh", "jh"),
    ("nn", "j"),
    ("ng", "y"),
    ("p", "p"),
    ("t", "t"),
    ("k", "k"),
    ("h", "h"),
    ("m", "m"),
    ("n", "n"),
    ("", ""),
];

fn encode_initial(initial: &str) -> Option<&'static str> {
    INITIAL_ENCODE
        .iter()
        .find_map(|&(tl, sh)| (tl == initial).then_some(sh))
}

fn encode_vowel(vowel: &str) -> Option<&'static str> {
    VOWEL_ENCODE
        .iter()
        .find_map(|&(tl, sh)| (tl == vowel).then_some(sh))
}

fn split_final_coda(final_str: &str) -> Option<(&'static str, &'static str)> {
    for &(coda, sh_coda) in CODA_ENCODE {
        if let Some(vowel) = final_str.strip_suffix(coda) {
            if let Some(sh_vowel) = encode_vowel(vowel) {
                return Some((sh_vowel, sh_coda));
            }
        }
    }
    None
}

fn is_syllabic_nasal(final_str: &str) -> bool {
    matches!(final_str, "m" | "mh" | "ng" | "ngh")
}

/// Impossible `(initial, syllabic_nasal)` pairs excluded to keep the 1-to-1
/// bijection across `TL_INITIALS × TL_FINALS`: `("g", "ng"|"ngh")` would
/// collide on `"gy"` with `("", "iong")` (`用 iōng`).
fn is_excluded_nasal_pair(initial: &str, final_str: &str) -> bool {
    (initial == "m" && matches!(final_str, "m" | "mh"))
        || (matches!(initial, "ng" | "g") && matches!(final_str, "ng" | "ngh"))
}

fn encode_pair(initial: &str, final_str: &str) -> Option<String> {
    if is_syllabic_nasal(final_str) {
        if is_excluded_nasal_pair(initial, final_str) {
            return None;
        }
        let h_suffix = if final_str.ends_with('h') { "h" } else { "" };
        let nasal = if final_str.starts_with('m') { "m" } else { "y" };
        if initial.is_empty() {
            return Some(format!("{nasal}{nasal}{h_suffix}"));
        }
        let sh_init = encode_initial(initial)?;
        return Some(format!("{sh_init}{nasal}{h_suffix}"));
    }
    let sh_init = encode_initial(initial)?;
    let (sh_vowel, sh_coda) = split_final_coda(final_str)?;
    Some(format!("{sh_init}{sh_vowel}{sh_coda}"))
}

/// Reverse lookup built deterministically from `TL_INITIALS × TL_FINALS`.
/// Non-syllabic finals are inserted first so they always win if any future
/// table edit creates an overlap (currently zero overlaps with excluded pairs).
static SH_DECODE_TABLE: Lazy<HashMap<String, (&'static str, &'static str)>> = Lazy::new(|| {
    let mut table = HashMap::new();
    for &init in TL_INITIALS.iter() {
        for &fin in TL_FINALS.iter() {
            if is_syllabic_nasal(fin) {
                continue;
            }
            if let Some(sh) = encode_pair(init, fin) {
                table.entry(sh).or_insert((init, fin));
            }
        }
    }
    for &init in TL_INITIALS.iter() {
        for &fin in TL_FINALS.iter() {
            if !is_syllabic_nasal(fin) {
                continue;
            }
            if let Some(sh) = encode_pair(init, fin) {
                table.entry(sh).or_insert((init, fin));
            }
        }
    }
    table
});

/// Encode one canonical toneless TL syllable plus optional tone digit (`"1"..="9"` or `""`)
/// into Sok-phah shorthand (`"tsiah", "8"` → `"czh8"`).
pub fn encode_tl_syllable(canonical_tl_toneless: &str, tone: &str) -> Option<String> {
    let lowered = canonical_tl_toneless.to_lowercase();
    let (init, fin) = split_initial_final(&lowered)?;
    let mut sh = encode_pair(&init, &fin)?;
    sh.push_str(tone);
    Some(sh)
}

/// Decode one Sok-phah syllable (with optional trailing tone digit `'1'..='9'`)
/// into `(canonical_tl_initial, canonical_tl_final, tone_slice)`.
///
/// Checked tone `'4'` or `'8'` on a `-nn` syllable promotes to `-nnh` when
/// that final exists in `TL_FINALS` (`D1` Option A: `"hoj4"` → `("h", "onnh", "4")`).
pub fn decode_sh_syllable(sh_syllable: &str) -> Option<(&'static str, &'static str, &str)> {
    if sh_syllable.is_empty() || !sh_syllable.is_ascii() {
        return None;
    }
    let (body, tone) = match sh_syllable.as_bytes().last() {
        Some(b @ b'1'..=b'9') => {
            let split = sh_syllable.len() - 1;
            let _ = b;
            (&sh_syllable[..split], &sh_syllable[split..])
        }
        _ => (sh_syllable, ""),
    };
    if body.is_empty() {
        return None;
    }
    let lowered = body.to_ascii_lowercase();
    let &(init, fin) = SH_DECODE_TABLE.get(&lowered)?;
    if fin.ends_with("nn") && matches!(tone, "4" | "8") {
        let nnh_key = format!("{lowered}h");
        if let Some(&(nnh_init, nnh_fin)) = SH_DECODE_TABLE.get(&nnh_key) {
            if nnh_init == init && nnh_fin.ends_with("nnh") {
                return Some((nnh_init, nnh_fin, tone));
            }
        }
    }
    Some((init, fin, tone))
}

/// Per-syllable short alias for a Sok-phah `-nnh` syllable (`D1` Option A):
/// strips the trailing `'h'` after `'j'` (`"hojh"` → `Some("hoj")`). Safe
/// because `V ∩ C = ∅` and initial `'j'` never precedes `'h'`, so `"jh"` at the
/// end of a valid syllable occurs only on `-nnh` syllables.
pub fn sh_nnh_short_alias(sh_toneless_syllable: &str) -> Option<String> {
    sh_toneless_syllable
        .ends_with("jh")
        .then(|| sh_toneless_syllable[..sh_toneless_syllable.len() - 1].to_owned())
}

/// Emit primary (`jh`) and `-nnh` short-alias (`j`) combinations for a sequence
/// of `(primary_toneless_sh, tone)` syllables. Primary (mask `0`) always comes
/// first; emits all `2^k` combinations when `k <= 3`, or `[primary, all-alias]`
/// when `k > 3` to bound fan-out.
fn expand_nnh_variants(syllables: &[(String, String)]) -> Vec<(String, String, Vec<u32>)> {
    let alias_indices: Vec<(usize, String)> = syllables
        .iter()
        .enumerate()
        .filter_map(|(idx, (sh, _))| sh_nnh_short_alias(sh).map(|alias| (idx, alias)))
        .collect();
    let masks: Vec<usize> = if alias_indices.is_empty() {
        vec![0]
    } else if alias_indices.len() <= 3 {
        (0..(1usize << alias_indices.len())).collect()
    } else {
        vec![0, (1usize << alias_indices.len()) - 1]
    };

    let mut out = Vec::with_capacity(masks.len());
    for mask in masks {
        let mut sh_num = String::new();
        let mut sh_notone = String::new();
        let mut ends = Vec::with_capacity(syllables.len());
        let mut alias_pos = 0usize;
        for (idx, (sh, tone)) in syllables.iter().enumerate() {
            let body = if alias_indices
                .get(alias_pos)
                .is_some_and(|(a_idx, _)| *a_idx == idx)
            {
                let use_alias = (mask & (1usize << alias_pos)) != 0;
                let chosen = if use_alias {
                    alias_indices[alias_pos].1.as_str()
                } else {
                    sh.as_str()
                };
                alias_pos += 1;
                chosen
            } else {
                sh.as_str()
            };
            sh_notone.push_str(body);
            sh_num.push_str(body);
            sh_num.push_str(tone);
            ends.push(sh_num.len() as u32);
        }
        out.push((sh_num, sh_notone, ends));
    }
    out
}

/// Encode a canonical TL reading into primary (`jh`) and `-nnh` short-alias
/// (`j`) fused numeric Sok-phah `(sh_num, ends)` variants (`D1` Option A).
/// Primary comes first; byte offsets are recomputed per variant. Unmarked
/// syllables default to tone `'4'` on stop codas and `'1'` otherwise.
pub fn sh_num_syllable_ends_variants_from_tl(record_tl: &str) -> Option<Vec<(String, Vec<u32>)>> {
    let mut syllables = Vec::new();
    for token in crate::tps::tl_syllable_tokens(record_tl) {
        let (canonical, tone) = canonicalize_syllable(token)?;
        let (_, fin) = split_initial_final(&canonical)?;
        let resolved_tone = if tone.is_empty() {
            if is_stop_tone(&fin) {
                "4"
            } else {
                "1"
            }
        } else {
            tone.as_str()
        };
        let sh = encode_tl_syllable(&canonical, "")?;
        syllables.push((sh, resolved_tone.to_owned()));
    }
    if syllables.is_empty() {
        return None;
    }
    Some(
        expand_nnh_variants(&syllables)
            .into_iter()
            .map(|(sh_num, _, ends)| (sh_num, ends))
            .collect(),
    )
}

/// Encode a canonical TL reading into fused numeric Sok-phah (`sh_num`) plus
/// per-syllable end byte offsets (primary `jh` form; see
/// [`sh_num_syllable_ends_variants_from_tl`] for `j` short-alias variants).
pub fn sh_num_syllable_ends_from_tl(record_tl: &str) -> Option<(String, Vec<u32>)> {
    sh_num_syllable_ends_variants_from_tl(record_tl)?
        .into_iter()
        .next()
}

/// Encode a canonical TL reading into primary (`jh`) and `-nnh` short-alias
/// (`j`) fused toneless Sok-phah variants (`D1` Option A). Primary comes first.
pub fn sh_notone_variants_from_tl(record_tl: &str) -> Option<Vec<String>> {
    let mut syllables = Vec::new();
    for token in crate::tps::tl_syllable_tokens(record_tl) {
        let (canonical, _) = canonicalize_syllable(token)?;
        let sh = encode_tl_syllable(&canonical, "")?;
        syllables.push((sh, String::new()));
    }
    if syllables.is_empty() {
        return None;
    }
    Some(
        expand_nnh_variants(&syllables)
            .into_iter()
            .map(|(_, sh_notone, _)| sh_notone)
            .collect(),
    )
}

/// Encode a canonical TL reading into fused toneless Sok-phah (`sh_notone`,
/// primary `jh` form; see [`sh_notone_variants_from_tl`] for `j` aliases).
pub fn sh_notone_from_tl(record_tl: &str) -> Option<String> {
    sh_notone_variants_from_tl(record_tl)?.into_iter().next()
}

/// Split a digit-delimited `tl_num` line (same rule as `fst-builder/src/syllables.rs`:
/// ASCII `'1'..='9'` closes each token) and return primary (`jh`) plus `-nnh`
/// short-alias (`j`) `(sh_num, sh_notone)` variants (`D1` Option A).
pub fn encode_tl_num_line_variants(tl_num: &str) -> Option<Vec<(String, String)>> {
    let mut syllables = Vec::new();
    let mut current = String::new();
    let mut current_has_letter = false;

    for ch in tl_num.chars() {
        if ('1'..='9').contains(&ch) {
            if !current_has_letter {
                return None;
            }
            current.push(ch);
            let (canonical, tone) = canonicalize_syllable(&current)?;
            let encoded_notone = encode_tl_syllable(&canonical, "")?;
            syllables.push((encoded_notone, tone));
            current.clear();
            current_has_letter = false;
        } else {
            if ch.is_alphabetic() {
                current_has_letter = true;
            }
            current.push(ch);
        }
    }
    if !current.is_empty() || syllables.is_empty() {
        return None;
    }
    Some(
        expand_nnh_variants(&syllables)
            .into_iter()
            .map(|(sh_num, sh_notone, _)| (sh_num, sh_notone))
            .collect(),
    )
}

/// Split a digit-delimited `tl_num` line and return the primary `(sh_num, sh_notone)`.
pub fn encode_tl_num_line(tl_num: &str) -> Option<(String, String)> {
    encode_tl_num_line_variants(tl_num)?.into_iter().next()
}

/// Decode a raw Sok-phah buffer (Design X, D7b / D10) into tone-marked TL or POJ.
///
/// Non-alphanumeric separators (`-`, `--`, `' '`, punctuation) pass through
/// verbatim; no hyphens are inserted. Each `[A-Za-z0-9]+` run is parsed by DP
/// over `decode_sh_syllable` spans (respecting the false-toneless-boundary
/// rule before `'1'..='9'`), minimizing `(unparseable_chars, syllable_count, nnh_count)`
/// and breaking ties toward longer earlier syllables (keeping `hxjhi` as `huann-hi`
/// rather than `huannh-i` under `D1` Option A).
pub fn decode_sh_buffer(raw: &str, output_poj: bool, force_lowercase_nasal_marker: bool) -> String {
    decode_sh_buffer_inner(raw, output_poj, force_lowercase_nasal_marker, true)
}

fn decode_sh_buffer_inner(
    raw: &str,
    output_poj: bool,
    force_lowercase_nasal_marker: bool,
    keep_case: bool,
) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    let mut idx = 0usize;
    let bytes = raw.as_bytes();
    while idx < bytes.len() {
        let is_alnum = bytes[idx].is_ascii_alphanumeric();
        let start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_alphanumeric() == is_alnum {
            if bytes[idx].is_ascii() {
                idx += 1;
            } else {
                // Non-ASCII runs are never alphanumeric under our ASCII check.
                let ch = raw[idx..].chars().next().unwrap();
                idx += ch.len_utf8();
            }
        }
        let chunk = &raw[start..idx];
        if is_alnum {
            decode_alnum_run(
                chunk,
                output_poj,
                force_lowercase_nasal_marker,
                keep_case,
                &mut out,
            );
        } else {
            out.push_str(chunk);
        }
    }
    out
}

/// Canonical TL form of a raw Sok-phah buffer for NextWord learning on Design X commits.
/// Parsed syllables are lowercased; unparseable stretches stay verbatim (`"Czh8"` → `"tsia̍h"`,
/// `"iPhone"` → `"iPhone"`).
pub fn sh_canonical_tl_from_raw(raw: &str) -> String {
    decode_sh_buffer_inner(raw, false, false, false)
}

/// Recase a canonical TL `roman` string per syllable from a raw Sok-phah segment (D10),
/// using `typed_syllable_walk(InputMode::Sh, ..)` on the alphanumeric-fused raw slice.
/// Returns `None` when the raw slice cannot align to at least one syllable of `canonical_tl`
/// (e.g. a 1-key prefix such as `"C"` for `"tsia̍h"`), letting the caller fall back.
pub fn recase_sh_roman(roman: &str, canonical_tl: &str, raw_seg: &str) -> Option<String> {
    let fused_raw: String = raw_seg
        .chars()
        .filter(|c| !matches!(c, '-' | ' '))
        .collect();
    if fused_raw.is_empty() {
        return None;
    }
    let walk =
        crate::syllable::typed_syllable_walk(crate::InputMode::Sh, &fused_raw, canonical_tl)?;
    if walk.ends.is_empty() {
        return None;
    }
    let run_all_caps = is_run_all_caps(&fused_raw);
    let mut out = String::with_capacity(roman.len());
    let mut syll_idx = 0usize;
    let mut raw_start = 0usize;
    for piece in roman.split_inclusive(['-', ' ']) {
        let has_alpha = piece.chars().any(char::is_alphabetic);
        if !has_alpha {
            out.push_str(piece);
            continue;
        }
        if let Some(&raw_end) = walk.ends.get(syll_idx) {
            if let Some(raw_slice) = fused_raw.get(raw_start..raw_end) {
                let case = sh_syllable_letter_case(raw_slice, run_all_caps);
                out.push_str(&raise_case(piece, case));
            } else {
                out.push_str(piece);
            }
            raw_start = raw_end;
        } else {
            out.push_str(piece);
        }
        syll_idx += 1;
    }
    Some(out)
}

/// Compute D10 `LetterCase` for one raw syllable slice inside a run whose
/// `run_all_caps` says whether the whole run has ≥2 alphabetic chars all uppercase.
pub(crate) fn sh_syllable_letter_case(raw_slice: &str, run_all_caps: bool) -> LetterCase {
    let mut alphas = raw_slice.chars().filter(|c| c.is_alphabetic());
    let Some(first) = alphas.next() else {
        return LetterCase::Lowercased;
    };
    let rest: Vec<char> = alphas.collect();
    if !first.is_uppercase() {
        return LetterCase::Lowercased;
    }
    if rest.is_empty() {
        if run_all_caps {
            LetterCase::CapsLocked
        } else {
            LetterCase::Uppercased
        }
    } else if rest.iter().all(|c| c.is_uppercase()) {
        LetterCase::CapsLocked
    } else {
        LetterCase::Uppercased
    }
}

/// Whether `raw` has at least two alphabetic chars and every one of them is uppercase.
pub(crate) fn is_run_all_caps(raw: &str) -> bool {
    let mut count = 0usize;
    for ch in raw.chars().filter(|c| c.is_alphabetic()) {
        if !ch.is_uppercase() {
            return false;
        }
        count += 1;
    }
    count >= 2
}

/// Max byte length of one encoded Sok-phah syllable: init(1) + vowel(2) + coda(2) + tone(1) = 6.
const MAX_SH_SYLLABLE_BYTES: usize = 6;

fn is_sh_tone_digit(b: u8) -> bool {
    matches!(b, b'1'..=b'9')
}

fn decode_alnum_run(
    run: &str,
    output_poj: bool,
    force_lowercase_nasal_marker: bool,
    keep_case: bool,
    out: &mut String,
) {
    let n = run.len();
    let bytes = run.as_bytes();
    // DP cost from offset i to end: (unparseable_chars, syllable_count, nnh_count).
    let mut best_cost = vec![(usize::MAX, usize::MAX, usize::MAX); n + 1];
    // Next step from i: None = raw char at i; Some(end) = decoded syllable run[i..end].
    let mut next_step: Vec<Option<usize>> = vec![None; n];
    best_cost[n] = (0, 0, 0);

    for i in (0..n).rev() {
        let mut best = (
            best_cost[i + 1].0 + 1,
            best_cost[i + 1].1,
            best_cost[i + 1].2,
        );
        let mut choice: Option<usize> = None;

        // Try longest syllable spans first; strict `<` keeps longer earlier syllables on ties.
        let max_end = (i + MAX_SH_SYLLABLE_BYTES).min(n);
        for end in (i + 1..=max_end).rev() {
            let last_is_tone = is_sh_tone_digit(bytes[end - 1]);
            // False-toneless-boundary rule: never cut a toneless syllable right before `1..=9`.
            if !last_is_tone && bytes.get(end).is_some_and(|&b| is_sh_tone_digit(b)) {
                continue;
            }
            if let Some((_, fin, _)) = decode_sh_syllable(&run[i..end]) {
                let nnh = usize::from(fin.ends_with("nnh"));
                let candidate = (
                    best_cost[end].0,
                    best_cost[end].1 + 1,
                    best_cost[end].2 + nnh,
                );
                if candidate < best {
                    best = candidate;
                    choice = Some(end);
                }
            }
        }
        best_cost[i] = best;
        next_step[i] = choice;
    }

    let run_all_caps = is_run_all_caps(run);
    let mut i = 0;
    while i < n {
        if let Some(end) = next_step[i] {
            let slice = &run[i..end];
            if let Some((init, fin, tone)) = decode_sh_syllable(slice) {
                let rendered = if output_poj {
                    to_poj(init, fin, tone)
                } else {
                    to_tl(init, fin, tone)
                };
                if keep_case {
                    let case = sh_syllable_letter_case(slice, run_all_caps);
                    let recased = raise_case(&rendered, case);
                    let cased = apply_nasal_marker_case(&recased, force_lowercase_nasal_marker);
                    out.push_str(&cased);
                } else {
                    out.push_str(&rendered);
                }
            }
            i = end;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_table_bijection_zero_collisions() {
        let mut seen: HashMap<String, (&str, &str)> = HashMap::new();
        let mut encoded_count = 0usize;
        for &init in TL_INITIALS.iter() {
            for &fin in TL_FINALS.iter() {
                if is_excluded_nasal_pair(init, fin) {
                    assert!(encode_pair(init, fin).is_none());
                    continue;
                }
                let sh = encode_pair(init, fin)
                    .unwrap_or_else(|| panic!("missing sh encoding for ({init:?}, {fin:?})"));
                if let Some(prev) = seen.insert(sh.clone(), (init, fin)) {
                    panic!("collision on {sh:?}: {prev:?} vs ({init:?}, {fin:?})");
                }
                let decoded = decode_sh_syllable(&sh)
                    .unwrap_or_else(|| panic!("failed to decode {sh:?} for ({init:?}, {fin:?})"));
                assert_eq!(decoded, (init, fin, ""));
                encoded_count += 1;
            }
        }
        // 18 * 124 = 2232 minus 6 excluded nasal pairs: (m,m/mh), (ng,ng/ngh), (g,ng/ngh).
        assert_eq!(encoded_count, 2226);
        assert_eq!(decode_sh_syllable("gy"), Some(("", "iong", "")));
    }

    #[test]
    fn locked_encoding_examples_round_trip() {
        let cases = [
            // D1 Option A: -nnh = jh (primary) + j short alias
            ("honnh", "4", "hojh4"),
            // D2/D4: 3A syllabic nasals
            ("m", "7", "mm7"),
            ("mh", "4", "mmh4"),
            ("ng", "5", "yy5"),
            ("ngh", "8", "yyh8"),
            ("hm", "1", "hm1"),
            ("tng", "7", "ty7"),
            ("mng", "5", "my5"),
            // D3: dropped 2-key core + 11 <v>+r dialectals
            ("iau", "2", "zu2"),
            ("uai", "3", "xi3"),
            ("ir", "1", "ir1"),
            ("er", "5", "er5"),
            ("or", "2", "or2"),
            ("ior", "7", "gr7"),
            ("ioo", "1", "fr1"),
            ("ere", "3", "br3"),
            ("ee", "5", "ar5"),
            ("iri", "1", "ur1"),
            ("ie", "2", "zr2"),
            ("iai", "5", "dr5"),
            ("oi", "2", "vr2"),
            // D5: core examples
            ("tai", "5", "td5"),
            ("gi", "2", "gi2"),
            ("tsiah", "8", "czh8"),
            ("gua", "2", "gx2"),
            ("tshiu", "2", "wq2"),
            ("phoo", "2", "ff2"),
            ("khui", "1", "dv1"),
            ("thau", "5", "vw5"),
            ("bue", "2", "bb2"),
        ];
        for (tl, tone, expected_sh) in cases {
            assert_eq!(
                encode_tl_syllable(tl, tone).as_deref(),
                Some(expected_sh),
                "encode ({tl}, {tone})"
            );
            let (init, fin, dec_tone) =
                decode_sh_syllable(expected_sh).unwrap_or_else(|| panic!("decode {expected_sh}"));
            assert_eq!(format!("{init}{fin}"), tl, "decode {expected_sh}");
            assert_eq!(dec_tone, tone, "tone {expected_sh}");
        }
    }

    #[test]
    fn encode_tl_num_line_handles_non_ascii_and_rejects_bad_lines() {
        assert_eq!(
            encode_tl_num_line("tai5gi2"),
            Some(("td5gi2".into(), "tdgi".into()))
        );
        assert_eq!(
            encode_tl_num_line("so\u{0358}3choa7"),
            Some(("sf3cx7".into(), "sfcx".into()))
        );
        assert_eq!(
            encode_tl_num_line("pe\u{207f}5"),
            Some(("pej5".into(), "pej".into()))
        );
        assert_eq!(encode_tl_num_line("tai"), None);
        assert_eq!(encode_tl_num_line("5tai"), None);
    }

    #[test]
    fn sh_num_syllable_ends_and_notone() {
        assert_eq!(
            sh_num_syllable_ends_from_tl("tâi-gí"),
            Some(("td5gi2".into(), vec![3, 6]))
        );
        assert_eq!(
            sh_num_syllable_ends_from_tl("tsia̍h-pn̄g"),
            Some(("czh8py7".into(), vec![4, 7]))
        );
        // Unmarked stop coda defaults to tone 4; open defaults to tone 1.
        assert_eq!(
            sh_num_syllable_ends_from_tl("ah-kau"),
            Some(("ah4kw1".into(), vec![3, 6]))
        );
        assert_eq!(sh_notone_from_tl("tâi-gí"), Some("tdgi".into()));
        assert_eq!(sh_notone_from_tl(""), None);
    }

    #[test]
    fn decode_sh_buffer_design_x_and_recasing() {
        assert_eq!(decode_sh_buffer("fik5", false, false), "phîk");
        assert_eq!(decode_sh_buffer("fik5", true, false), "phêk");
        assert_eq!(decode_sh_buffer("td5-fik5", false, false), "tâi-phîk");
        assert_eq!(decode_sh_buffer("td5-fik5", true, false), "tâi-phêk");
        assert_eq!(decode_sh_buffer("code", false, false), "tsokhe");
        assert_eq!(decode_sh_buffer("face", false, false), "phatse");
        assert_eq!(decode_sh_buffer("java", false, false), "jatha");
        assert_eq!(decode_sh_buffer("str", false, false), "str");
        // D10 recasing
        assert_eq!(decode_sh_buffer("Czh8", false, false), "Tsia̍h");
        assert_eq!(decode_sh_buffer("Czh8", true, false), "Chia̍h");
        assert_eq!(decode_sh_buffer("CZH8", false, false), "TSIA̍H");
        assert_eq!(decode_sh_buffer("CZH8", true, false), "CHIA̍H");
        assert_eq!(decode_sh_buffer("Td5-Xn5", false, false), "Tâi-Uân");
        assert_eq!(decode_sh_buffer("Z", false, false), "Ia");
        assert_eq!(decode_sh_buffer("ZH4", false, false), "IAH");
        // Nasal marker case in POJ Caps Lock follows force_lowercase_nasal_marker
        assert_eq!(decode_sh_buffer("SAJ", true, false), "SA\u{1d3a}");
        assert_eq!(decode_sh_buffer("SAJ", true, true), "SA\u{207f}");
        // sh_canonical_tl_from_raw lowercases parsed syllables, leaves unparseable verbatim
        assert_eq!(sh_canonical_tl_from_raw("Czh8"), "tsia̍h");
        assert_eq!(sh_canonical_tl_from_raw("CZH8"), "tsia̍h");
        assert_eq!(sh_canonical_tl_from_raw("Td5-Xn5"), "tâi-uân");
        assert_eq!(sh_canonical_tl_from_raw("str"), "str");
        // recase_sh_roman handles D10 per-syllable recasing
        assert_eq!(
            recase_sh_roman("tâi-uân", "tâi-uân", "Tdxn").as_deref(),
            Some("Tâi-uân")
        );
        assert_eq!(
            recase_sh_roman("tâi-uân", "tâi-uân", "TdXn").as_deref(),
            Some("Tâi-Uân")
        );
        assert_eq!(
            recase_sh_roman("tâi-uân", "tâi-uân", "TDXN").as_deref(),
            Some("TÂI-UÂN")
        );
        assert_eq!(recase_sh_roman("tsia̍h", "tsia̍h", "C"), None);
    }

    #[test]
    fn nnh_option_a_jh_primary_j_alias_and_dp_tie_break() {
        assert_eq!(decode_sh_syllable("hoj"), Some(("h", "onn", "")));
        assert_eq!(decode_sh_syllable("hoj4"), Some(("h", "onnh", "4")));
        assert_eq!(decode_sh_syllable("hoj8"), Some(("h", "onnh", "8")));
        assert_eq!(decode_sh_syllable("hojh"), Some(("h", "onnh", "")));
        assert_eq!(decode_sh_syllable("hojh4"), Some(("h", "onnh", "4")));
        assert_eq!(decode_sh_syllable("hojh8"), Some(("h", "onnh", "8")));
        assert_eq!(decode_sh_syllable("hoj5"), Some(("h", "onn", "5")));

        assert_eq!(decode_sh_buffer("hoj", false, false), "honn");
        assert_eq!(decode_sh_buffer("hoj4", false, false), "honnh");
        assert_eq!(decode_sh_buffer("hoj8", false, false), "ho\u{030d}nnh");
        assert_eq!(decode_sh_buffer("hojh", false, false), "honnh");
        assert_eq!(decode_sh_buffer("hojh4", false, false), "honnh");
        assert_eq!(decode_sh_buffer("hojh8", false, false), "ho\u{030d}nnh");
        assert_eq!(decode_sh_buffer("hxjhi", true, false), "hoa\u{207f}hi");
        assert_eq!(decode_sh_buffer("szjhb", true, false), "sia\u{207f}hoe");
        assert_eq!(decode_sh_buffer("HxjHi", false, false), "HuannHi");
        assert_eq!(decode_sh_buffer("dejhvam", false, false), "khennhtham");

        assert_eq!(sh_nnh_short_alias("hojh"), Some("hoj".into()));
        assert_eq!(sh_nnh_short_alias("hoj"), None);

        assert_eq!(
            encode_tl_num_line_variants("honnh4"),
            Some(vec![
                ("hojh4".into(), "hojh".into()),
                ("hoj4".into(), "hoj".into()),
            ])
        );
        assert_eq!(
            encode_tl_num_line_variants("khennh8khennh8"),
            Some(vec![
                ("dejh8dejh8".into(), "dejhdejh".into()),
                ("dej8dejh8".into(), "dejdejh".into()),
                ("dejh8dej8".into(), "dejhdej".into()),
                ("dej8dej8".into(), "dejdej".into()),
            ])
        );
        assert_eq!(
            encode_tl_num_line_variants("tai5gi2"),
            Some(vec![("td5gi2".into(), "tdgi".into())])
        );

        assert_eq!(
            sh_num_syllable_ends_variants_from_tl("honnh"),
            Some(vec![("hojh4".into(), vec![5]), ("hoj4".into(), vec![4]),])
        );
        assert_eq!(
            sh_num_syllable_ends_variants_from_tl("khe\u{030d}nnh-khe\u{030d}nnh"),
            Some(vec![
                ("dejh8dejh8".into(), vec![5, 10]),
                ("dej8dejh8".into(), vec![4, 9]),
                ("dejh8dej8".into(), vec![5, 9]),
                ("dej8dej8".into(), vec![4, 8]),
            ])
        );
        assert_eq!(
            sh_notone_variants_from_tl("huann-hí"),
            Some(vec!["hxjhi".into()])
        );
        assert_eq!(
            sh_notone_variants_from_tl("honnh"),
            Some(vec!["hojh".into(), "hoj".into()])
        );
    }
}
