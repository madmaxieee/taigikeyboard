//! The on-screen Sok-phah (速拍) mini keyboard hint panel's rows: the four
//! main-block rows of a US keyboard, each key cap carrying its locked D5
//! initial, vowel/tone/boundary, and coda mappings
//! (`docs/architecture/shorthand-input-roadmap.md` § D5,
//! `engine/phonetics/src/shorthand.rs`).

use super::tps_keyboard_rows::TpsKeyCapIndex;

/// One Sok-phah key cap: the key label printed on the cap, the character it
/// types, and its initial, vowel (or tone digit / `-`), and coda labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SokphahKeyCap {
    /// Printed cap label (uppercase for letters, literal for digits and `-`).
    pub label: char,
    /// Lowercase ASCII character sent to the composing engine on click.
    pub key: char,
    /// Initial consonant(s) this key encodes, if any.
    pub initial: Option<&'static str>,
    /// Vowel cluster, dialectal modifier (`+r`), tone digit, or `-`, if any.
    pub vowel: Option<&'static str>,
    /// Coda consonant(s) this key encodes (prefixed with `-`), if any.
    pub coda: Option<&'static str>,
}

/// One row of Sok-phah caps and its horizontal stagger in key widths.
#[derive(Clone, Debug, PartialEq)]
pub struct SokphahKeyboardRow {
    /// Left stagger in key widths (physical ANSI keyboard offset).
    pub indent: f32,
    /// Caps in left-to-right order.
    pub caps: Vec<SokphahKeyCap>,
}

const fn cap(
    key: char,
    initial: Option<&'static str>,
    vowel: Option<&'static str>,
    coda: Option<&'static str>,
) -> SokphahKeyCap {
    SokphahKeyCap {
        label: key.to_ascii_uppercase(),
        key,
        initial,
        vowel,
        coda,
    }
}

const ROW_0: [SokphahKeyCap; 10] = [
    cap('1', None, Some("1"), None),
    cap('2', None, Some("2"), None),
    cap('3', None, Some("3"), None),
    cap('4', None, Some("4"), None),
    cap('5', None, Some("5"), None),
    cap('6', None, Some("6"), None),
    cap('7', None, Some("7"), None),
    cap('8', None, Some("8"), None),
    cap('9', None, Some("9"), None),
    cap('-', None, Some("-"), None),
];

const ROW_1: [SokphahKeyCap; 10] = [
    cap('q', None, Some("iu"), None),
    cap('w', Some("tsh"), Some("au"), None),
    cap('e', None, Some("e"), None),
    cap('r', None, Some("+r"), None),
    cap('t', Some("t"), None, Some("-t")),
    cap('y', Some("ng"), None, Some("-ng")),
    cap('u', None, Some("u"), None),
    cap('i', None, Some("i"), None),
    cap('o', None, Some("o"), None),
    cap('p', Some("p"), None, Some("-p")),
];

const ROW_2: [SokphahKeyCap; 9] = [
    cap('a', None, Some("a"), None),
    cap('s', Some("s"), None, None),
    cap('d', Some("kh"), Some("ai"), None),
    cap('f', Some("ph"), Some("oo"), None),
    cap('g', Some("g"), Some("io"), None),
    cap('h', Some("h"), None, Some("-h")),
    cap('j', Some("j"), None, Some("-nn")),
    cap('k', Some("k"), None, Some("-k")),
    cap('l', Some("l"), None, None),
];

const ROW_3: [SokphahKeyCap; 7] = [
    cap('z', None, Some("ia"), None),
    cap('x', None, Some("ua"), None),
    cap('c', Some("ts"), None, None),
    cap('v', Some("th"), Some("ui"), None),
    cap('b', Some("b"), Some("ue"), None),
    cap('n', Some("n"), None, Some("-n")),
    cap('m', Some("m"), None, Some("-m")),
];

const ROWS: [(f32, &[SokphahKeyCap]); 4] =
    [(0.0, &ROW_0), (0.5, &ROW_1), (0.75, &ROW_2), (1.25, &ROW_3)];

/// The Sok-phah mini keyboard's four rows, top to bottom (36 caps total).
pub fn sokphah_keyboard_rows() -> Vec<SokphahKeyboardRow> {
    ROWS.iter()
        .map(|&(indent, caps)| SokphahKeyboardRow {
            indent,
            caps: caps.to_vec(),
        })
        .collect()
}

/// The cap index that types `ch` (case-insensitive for ASCII letters), or
/// `None` if no cap carries it.
pub fn sokphah_keyboard_cap_of(ch: char) -> Option<TpsKeyCapIndex> {
    let key = ch.to_ascii_lowercase();
    ROWS.iter().enumerate().find_map(|(row_index, &(_, caps))| {
        caps.iter()
            .position(|cap| cap.key == key)
            .map(|cap_index| TpsKeyCapIndex {
                row: row_index,
                cap: cap_index,
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn find_cap(label: char) -> SokphahKeyCap {
        sokphah_keyboard_rows()
            .into_iter()
            .flat_map(|row| row.caps)
            .find(|cap| cap.label == label)
            .expect("cap should exist")
    }

    #[test]
    fn rows_match_d5_shape_and_stagger() {
        let rows = sokphah_keyboard_rows();
        let lengths: Vec<usize> = rows.iter().map(|row| row.caps.len()).collect();
        let indents: Vec<f32> = rows.iter().map(|row| row.indent).collect();
        assert_eq!(lengths, [10, 10, 9, 7]);
        assert_eq!(indents, [0.0, 0.5, 0.75, 1.25]);
    }

    #[test]
    fn every_letter_digit_and_hyphen_appears_once() {
        let keys: Vec<char> = sokphah_keyboard_rows()
            .into_iter()
            .flat_map(|row| row.caps)
            .map(|cap| cap.key)
            .collect();
        let unique: HashSet<char> = keys.iter().copied().collect();
        assert_eq!(keys.len(), 36);
        assert_eq!(unique.len(), 36);
        for ch in ('a'..='z').chain('1'..='9').chain(['-']) {
            assert!(unique.contains(&ch), "missing key {ch:?}");
        }
    }

    #[test]
    fn representative_caps_match_locked_d5_table() {
        assert_eq!(find_cap('Q').initial, None);
        assert_eq!(find_cap('Q').vowel, Some("iu"));
        assert_eq!(find_cap('C').initial, Some("ts"));
        assert_eq!(find_cap('C').vowel, None);
        assert_eq!(find_cap('C').coda, None);
        assert_eq!(find_cap('W').initial, Some("tsh"));
        assert_eq!(find_cap('W').vowel, Some("au"));
        assert_eq!(find_cap('Y').initial, Some("ng"));
        assert_eq!(find_cap('Y').coda, Some("-ng"));
        assert_eq!(find_cap('J').initial, Some("j"));
        assert_eq!(find_cap('J').coda, Some("-nn"));
        assert_eq!(find_cap('R').vowel, Some("+r"));
        assert_eq!(find_cap('D').initial, Some("kh"));
        assert_eq!(find_cap('D').vowel, Some("ai"));
        assert_eq!(find_cap('F').initial, Some("ph"));
        assert_eq!(find_cap('F').vowel, Some("oo"));
        assert_eq!(find_cap('Z').initial, None);
        assert_eq!(find_cap('Z').vowel, Some("ia"));
        assert_eq!(find_cap('X').initial, None);
        assert_eq!(find_cap('X').vowel, Some("ua"));
        assert_eq!(find_cap('-').vowel, Some("-"));
    }

    #[test]
    fn plain_vowel_keys_populate_only_vowel_slot() {
        for (label, expected) in [('A', "a"), ('E', "e"), ('I', "i"), ('O', "o"), ('U', "u")] {
            let cap = find_cap(label);
            assert_eq!(cap.initial, None, "cap {label} should have no initial");
            assert_eq!(
                cap.vowel,
                Some(expected),
                "cap {label} should have vowel {expected}"
            );
            assert_eq!(cap.coda, None, "cap {label} should have no coda");
        }
    }

    #[test]
    fn cap_lookup_is_case_insensitive_and_ignores_unmapped_chars() {
        assert_eq!(
            sokphah_keyboard_cap_of('1'),
            Some(TpsKeyCapIndex { row: 0, cap: 0 })
        );
        assert_eq!(
            sokphah_keyboard_cap_of('-'),
            Some(TpsKeyCapIndex { row: 0, cap: 9 })
        );
        assert_eq!(
            sokphah_keyboard_cap_of('C'),
            Some(TpsKeyCapIndex { row: 3, cap: 2 })
        );
        assert_eq!(
            sokphah_keyboard_cap_of('c'),
            Some(TpsKeyCapIndex { row: 3, cap: 2 })
        );
        assert_eq!(sokphah_keyboard_cap_of('0'), None);
        assert_eq!(sokphah_keyboard_cap_of(' '), None);
    }
}
