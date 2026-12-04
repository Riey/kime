//! Leaving a hanja session without picking gives the syllable back to the
//! hangul composer; picking a hanja uses it up.
#![cfg(feature = "hanja")]

use kime_engine_core::{
    Config, InputCategory, InputEngine, InputMode, InputResult, Key, KeyCode,
};
use pretty_assertions::assert_eq;

/// Start a hanja session for `가`. The frontend draws the list, so no
/// kime-candidate-window is spawned.
fn session(config: &Config) -> InputEngine {
    let mut engine = InputEngine::new(config);
    engine.set_frontend_draws_candidates(true);
    engine.set_input_category(InputCategory::Hangul);
    engine.press_key(Key::normal(KeyCode::R), config);
    engine.press_key(Key::normal(KeyCode::K), config);
    assert!(engine.set_input_mode(InputMode::Hanja));
    assert!(engine.candidates().is_some());
    engine
}

#[test]
fn esc_cancels_and_composition_resumes() {
    let config = Config::default();
    let mut engine = session(&config);

    let ret = engine.press_key(Key::normal(KeyCode::Esc), &config);
    assert!(ret.contains(InputResult::CONSUMED));
    assert!(!ret.contains(InputResult::HAS_COMMIT));
    assert!(engine.candidates().is_none());
    assert_eq!(engine.category(), InputCategory::Hangul);
    assert_eq!(engine.preedit_str(), "가");

    engine.press_key(Key::normal(KeyCode::R), &config);
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "각");
}

#[test]
fn an_unhandled_key_closes_the_list_and_composes() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.press_key(Key::normal(KeyCode::R), &config);
    assert!(engine.candidates().is_none());
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "각");
}

#[test]
fn picking_a_hanja_uses_the_syllable_up() {
    let config = Config::default();
    let mut engine = session(&config);
    let expected = engine.candidates().unwrap().key_at(0).unwrap();

    engine.press_key(Key::normal(KeyCode::One), &config);
    assert_eq!(engine.commit_str(), expected);
    assert_eq!(engine.preedit_str(), "");

    engine.clear_commit();
    engine.press_key(Key::normal(KeyCode::R), &config);
    assert_eq!(engine.commit_str(), "");
    assert_eq!(engine.preedit_str(), "ㄱ");
}

#[test]
fn commit_hotkey_commits_the_highlight_only() {
    let config = Config::default();
    let mut engine = session(&config);
    let expected = engine.candidates().unwrap().selected();

    engine.press_key(Key::normal(KeyCode::Enter), &config);
    assert_eq!(engine.commit_str(), expected);
    assert_eq!(engine.preedit_str(), "");
}

#[test]
fn switching_category_commits_the_syllable_not_the_highlight() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.set_input_category(InputCategory::Latin);
    assert!(engine.candidates().is_none());
    assert_eq!(engine.commit_str(), "가");
    assert_eq!(engine.preedit_str(), "");
}

#[test]
fn reset_clears_the_held_syllable() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.reset();
    assert!(engine.candidates().is_none());
    assert_eq!(engine.preedit_str(), "");

    engine.press_key(Key::normal(KeyCode::R), &config);
    assert_eq!(engine.preedit_str(), "ㄱ");
}
