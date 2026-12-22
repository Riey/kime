//! Hanja sessions shown by `kime-candidate-window`, against a stub binary.
//!
//! `PATH` is process wide, so this file holds a single test.
#![cfg(feature = "hanja")]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use kime_engine_core::{Config, InputCategory, InputEngine, InputResult, Key, KeyCode};
use pretty_assertions::assert_eq;

#[test]
fn preedit_is_empty_while_the_window_is_open() {
    let dir = std::env::temp_dir().join(format!("kime-hanja-window-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let stub = dir.join("kime-candidate-window");
    fs::write(&stub, "#!/bin/sh\nwhile read -r _; do :; done\n").unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("PATH", &dir);

    let config = Config::default();
    let mut engine = InputEngine::new(&config);
    engine.set_input_category(InputCategory::Hangul);
    engine.press_key(Key::normal(KeyCode::R), &config);
    engine.press_key(Key::normal(KeyCode::K), &config);

    let ret = engine.press_key(Key::normal(KeyCode::F9), &config);
    assert!(ret.contains(InputResult::NOT_READY));
    assert_eq!(engine.preedit_str(), "");
    assert_eq!(engine.commit_str(), "");

    let ret = engine.press_key(Key::normal(KeyCode::Down), &config);
    assert!(ret.contains(InputResult::NOT_READY));
    assert_eq!(engine.preedit_str(), "");

    engine.press_key(Key::normal(KeyCode::Esc), &config);
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "가");

    fs::remove_dir_all(&dir).unwrap();
}
