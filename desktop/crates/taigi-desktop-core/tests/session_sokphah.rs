//! Sok-phah session integration tests. A binary of its own because the engine
//! keeps one composition per process (`session_language_mode.rs`).

use std::sync::{Arc, Mutex, MutexGuard};

use taigi_desktop_core::composing::{ContextToken, SystemClock};
use taigi_desktop_core::keys::{KeyEventSnapshot, KeyModifiers};
use taigi_desktop_core::platform::DesktopPlatform;
use taigi_desktop_core::runtime::{DesktopRuntime, RuntimeParts};
use taigi_desktop_core::session::{
    end_session, is_composing, process_key, sokphah_keyboard_press, Emit, EngineState,
};
use taigi_desktop_core::settings::{keys, InputMode, SettingsDocument, StaticSettingsProvider};

const TOKEN: ContextToken = ContextToken(1);

static ENGINE: Mutex<()> = Mutex::new(());

struct Fixture {
    runtime: DesktopRuntime,
    state: EngineState,
    _turn: MutexGuard<'static, ()>,
}

impl Fixture {
    fn new() -> Self {
        let turn = ENGINE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut settings = SettingsDocument::default();
        settings.set_choice(&keys::INPUT_MODE, InputMode::SokPhah);
        let runtime = DesktopRuntime::new(RuntimeParts {
            settings: Arc::new(StaticSettingsProvider::new(settings)),
            settings_store: None,
            data_directory: None,
            dictionaries: Box::new(|| None),
            dictionary_version: 1,
            system_locale: Box::new(|| "en-US".to_owned()),
            platform: DesktopPlatform::Linux,
            clock: Arc::new(SystemClock),
        });
        Self {
            runtime,
            state: EngineState::default(),
            _turn: turn,
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        end_session(&self.runtime, TOKEN, &mut self.state);
    }
}

#[test]
fn sokphah_typing_oov_enter_and_mini_keyboard_press() {
    let mut fixture = Fixture::new();

    for ch in ["x", "i", "k", "5"] {
        let reply = process_key(
            &fixture.runtime,
            TOKEN,
            &mut fixture.state,
            &KeyEventSnapshot::text(ch, KeyModifiers::NONE),
        );
        assert!(reply.handled);
        assert!(!fixture.state.is_candidate_list_focused);
        assert!(reply
            .emits
            .iter()
            .any(|emit| matches!(emit, Emit::SokphahKeyboardCapTyped(_))));
    }

    let enter = KeyEventSnapshot {
        characters: Some("\r".into()),
        is_named_special_key: true,
        ..KeyEventSnapshot::default()
    };
    let reply = process_key(&fixture.runtime, TOKEN, &mut fixture.state, &enter);
    assert!(reply.handled);
    assert!(
        reply.emits.contains(&Emit::Commit("phîk".into())),
        "expected Commit(phîk), got {:?}",
        reply.emits
    );
    assert!(!is_composing(&fixture.runtime, TOKEN));

    let emits = sokphah_keyboard_press(&fixture.runtime, TOKEN, &mut fixture.state, "c");
    assert!(emits
        .iter()
        .any(|emit| matches!(emit, Emit::SokphahKeyboardCapTyped(_))));
    assert!(is_composing(&fixture.runtime, TOKEN));
}
