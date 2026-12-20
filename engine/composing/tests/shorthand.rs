//! Production-lexicon integration tests for Sok-phah (速拍, `input_mode = "sh"`).

use composing::api::{Engine, Intent};
use lexicon::{CustomEntry, EngineHandle as LexiconHandle, LearnedEntry};
use phonetics::InputMode;
use protos::engine::AppConfig;

use crate::common::{
    commit_text, config, default_source_toggles, fetch_cells, production_lexicon_ready, Cell, Fetch,
};

fn sh_config(prefer_poj_output: bool) -> AppConfig {
    AppConfig {
        dictionary_sources: Some(default_source_toggles()),
        prefer_poj_output,
        ..config("sh")
    }
}

fn fetch_sh(raw: &str, prefer_poj_output: bool) -> Vec<Cell> {
    fetch_cells(&sh_config(prefer_poj_output), raw, Fetch::default())
}

fn has_hanji(cells: &[Cell], hanji: &str) -> bool {
    cells.iter().any(|c| c.0.as_deref() == Some(hanji))
}

#[test]
fn syllable_inventory_contains_sh_key() {
    if !production_lexicon_ready() {
        eprintln!("production artifacts absent — run `make dict`; skipping.");
        return;
    }
    let present = LexiconHandle::with_state(|state| {
        Ok(state
            .syllable_inventory
            .as_ref()
            .is_some_and(|inv| inv.contains_in(InputMode::Sh, "tj5")))
    })
    .unwrap();
    assert!(present, "syllables.fst must contain sh:tj5");
}

#[test]
fn continuous_sokphah_core_nasals_dialectals_and_boundaries() {
    if !production_lexicon_ready() {
        return;
    }
    for (raw, expected) in [
        ("tjgi", "台語"),
        ("tj5gi2", "台語"),
        ("cqh", "食"),
        ("mm", "毋"),
        ("dd", "黃"),
        ("gd", "用"),
        ("qu", "妖"),
        ("zi", "歪"),
    ] {
        let cells = fetch_sh(raw, false);
        assert!(
            has_hanji(&cells, expected),
            "{raw}: expected {expected}; got {cells:?}"
        );
    }

    // D1 Option A: `-nnh` primary `yh` plus short alias `y`.
    for raw in ["hoy", "hoy4", "hoyh", "hoyh4"] {
        let cells = fetch_sh(raw, false);
        assert!(
            has_hanji(&cells, "乎"),
            "{raw}: expected 乎 (honnh); got {cells:?}"
        );
    }
    let hoy5_cells = fetch_sh("hoy5", false);
    assert!(
        !has_hanji(&hoy5_cells, "乎"),
        "hoy5 must not surface honnh (乎); got {hoy5_cells:?}"
    );
    let hoy_cells = fetch_sh("hoy", false);
    assert!(
        hoy_cells
            .iter()
            .any(|c| c.1.contains("nn") && !c.1.contains("nnh")),
        "hoy should also surface -nn candidates alongside honnh; got {hoy_cells:?}"
    );
    let hzyhi_cells = fetch_sh("hzyhi", false);
    assert!(
        has_hanji(&hzyhi_cells, "歡喜"),
        "hzyhi should surface 歡喜; got {hzyhi_cells:?}"
    );

    // Explicit dialectal `<v>+r` resolves without panicking or dropping lookup.
    let er_cells = fetch_sh("er", false);
    assert!(!er_cells.is_empty(), "er should return candidates");

    // Explicit `-` and `--` boundaries are honored.
    let plain_split = fetch_sh("tj5-gi2", false);
    assert!(
        has_hanji(&plain_split, "台語"),
        "tj5-gi2 should keep 台語; got {plain_split:?}"
    );
    let khinsiann_split = fetch_sh("fi--ah", false);
    assert!(
        khinsiann_split
            .iter()
            .any(|c| c.1.contains("--") && c.0.as_deref() == Some("去矣")),
        "fi--ah should keep 去矣 with --; got {khinsiann_split:?}"
    );
}

#[test]
fn abbreviations_are_disabled_in_sokphah() {
    if !production_lexicon_ready() {
        return;
    }
    // `ss` is a valid TL abbreviation for 鎖匙 (`só-sî`), but Sok-phah disables abbrev lookup.
    let cells = fetch_sh("ss", false);
    assert!(
        !has_hanji(&cells, "鎖匙"),
        "ss must not match TL abbreviation 鎖匙 in Sok-phah; got {cells:?}"
    );
    let tl_cells = fetch_cells(&config("tl"), "ss", Fetch::default());
    assert!(
        has_hanji(&tl_cells, "鎖匙"),
        "control: tl ss still matches 鎖匙"
    );
}

#[test]
fn d7c_tl_vs_poj_output_and_d10_recasing() {
    if !production_lexicon_ready() {
        return;
    }
    let tl_cqh = fetch_sh("cqh", false);
    let poj_cqh = fetch_sh("cqh", true);
    assert!(
        tl_cqh
            .iter()
            .any(|c| c.0.as_deref() == Some("食") && c.1 == "tsia̍h"),
        "TL output should render tsia̍h; got {tl_cqh:?}"
    );
    assert!(
        poj_cqh
            .iter()
            .any(|c| c.0.as_deref() == Some("食") && c.1 == "chia̍h"),
        "POJ output should render chia̍h; got {poj_cqh:?}"
    );

    // D10 recasing: per-syllable and all-caps.
    assert!(fetch_sh("Cqh", false).iter().any(|c| c.1 == "Tsia̍h"));
    assert!(fetch_sh("CQH", false).iter().any(|c| c.1 == "TSIA̍H"));
    assert!(fetch_sh("Tjzn", false).iter().any(|c| c.1 == "Tâi-uân"));
    assert!(fetch_sh("TjZn", false).iter().any(|c| c.1 == "Tâi-Uân"));
    assert!(fetch_sh("TjZn", true).iter().any(|c| c.1 == "Tâi-Oân"));
}

#[test]
fn d7a_raw_preedit_vs_d7b_design_x_commit_raw_and_punctuation() {
    if !production_lexicon_ready() {
        return;
    }
    let tl_cfg = sh_config(false);
    let poj_cfg = sh_config(true);

    for (raw, cfg, expected_commit) in [
        ("xik5", &tl_cfg, "phîk"),
        ("xik5", &poj_cfg, "phêk"),
        ("tj5-xik5", &tl_cfg, "tâi-phîk"),
        ("str", &tl_cfg, "str"),
        ("hoy", &tl_cfg, "honn"),
        ("hoy4", &tl_cfg, "honnh"),
        ("hoy8", &tl_cfg, "ho\u{030d}nnh"),
        ("hoyh", &tl_cfg, "honnh"),
        ("hoyh4", &tl_cfg, "honnh"),
        ("hoyh8", &tl_cfg, "ho\u{030d}nnh"),
        ("hzyhi", &poj_cfg, "hoa\u{207f}hi"),
        ("sqyhb", &poj_cfg, "sia\u{207f}hoe"),
        ("HzyHi", &tl_cfg, "HuannHi"),
    ] {
        let mut engine = Engine::new();
        let start = engine.apply(Intent::Start { text: raw.into() }, cfg);
        assert_eq!(start.preedit.unwrap().display_text, raw, "D7a raw preedit");
        let commit = engine.apply(Intent::CommitRaw, cfg);
        assert_eq!(
            commit_text(&commit).as_deref(),
            Some(expected_commit),
            "D7b CommitRaw for {raw}"
        );
    }

    // OOV + punctuation commits decoded text followed by punctuation.
    let mut engine = Engine::new();
    let start = engine.apply(
        Intent::Start {
            text: "xik5".into(),
        },
        &tl_cfg,
    );
    assert_eq!(start.preedit.unwrap().display_text, "xik5");
    let finished = engine.apply(
        Intent::ConfirmCompositionThenInsert {
            candidate: None,
            text: ".".into(),
            auto_space_enabled: false,
            candidate_spacing_enabled: false,
        },
        &tl_cfg,
    );
    assert_eq!(commit_text(&finished).as_deref(), Some("phîk."));
}

#[test]
fn custom_and_learned_rows_surface_under_sokphah() {
    if !production_lexicon_ready() {
        return;
    }
    let custom_cells = fetch_cells(
        &sh_config(false),
        "tjgi",
        Fetch {
            custom: vec![CustomEntry {
                roman: "tâi-gí".into(),
                hanji: Some("自訂台語".into()),
            }],
            ..Default::default()
        },
    );
    assert!(
        has_hanji(&custom_cells, "自訂台語"),
        "custom entry should surface under sh tjgi; got {custom_cells:?}"
    );

    let learned_cells = fetch_cells(
        &sh_config(false),
        "tjgi",
        Fetch {
            learned: vec![LearnedEntry {
                canonical_tl: "tâi-gí".into(),
                hanji: "學過台語".into(),
            }],
            ..Default::default()
        },
    );
    assert!(
        has_hanji(&learned_cells, "學過台語"),
        "learned entry should surface under sh tjgi; got {learned_cells:?}"
    );

    // D1 Option A: custom -nnh entries surface under both `y` and `yh` (toneless and toned).
    for query in ["hoy", "hoyh", "hoy4", "hoyh4"] {
        let nnh_custom = fetch_cells(
            &sh_config(false),
            query,
            Fetch {
                custom: vec![CustomEntry {
                    roman: "honnh".into(),
                    hanji: Some("呼呼自訂".into()),
                }],
                ..Default::default()
            },
        );
        assert!(
            has_hanji(&nnh_custom, "呼呼自訂"),
            "custom honnh should surface under sh {query}; got {nnh_custom:?}"
        );
    }
}
