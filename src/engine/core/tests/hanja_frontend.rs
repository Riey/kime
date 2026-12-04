//! A frontend that draws the hanja candidate list itself
//! (`set_frontend_draws_candidates`) drives selection through the engine API.
#![cfg(feature = "hanja")]

use kime_engine_core::{
    Config, InputCategory, InputEngine, InputMode, InputResult, Key, KeyCode, CANDIDATE_PAGE_SIZE,
};
use pretty_assertions::assert_eq;

/// Start a hanja session for `가` without spawning kime-candidate-window.
fn session(config: &Config) -> InputEngine {
    let mut engine = InputEngine::new(config);
    engine.set_frontend_draws_candidates(true);
    engine.set_input_category(InputCategory::Hangul);
    engine.press_key(Key::normal(KeyCode::R), config);
    engine.press_key(Key::normal(KeyCode::K), config);
    assert_eq!(engine.preedit_str(), "가");
    assert!(engine.set_input_mode(InputMode::Hanja));
    engine
}

#[test]
fn frontend_session_is_ready_and_exposes_candidates() {
    let config = Config::default();
    let engine = session(&config);
    assert!(engine.check_ready());
    let candidates = engine.candidates().expect("live session");
    assert!(candidates.page_count() > 1, "가 should span several pages");
    assert_eq!(candidates.cursor(), 0);
}

#[test]
fn select_candidate_commits_it_and_ends_the_session() {
    let config = Config::default();
    let mut engine = session(&config);
    let candidates = *engine.candidates().unwrap();
    let index = CANDIDATE_PAGE_SIZE + 2;
    let expected = candidates.key_at(index).unwrap();

    let ret = engine.select_candidate(index);

    assert!(ret.contains(InputResult::HAS_COMMIT));
    assert!(!ret.contains(InputResult::HAS_PREEDIT));
    assert_eq!(engine.commit_str(), expected);
    assert!(engine.candidates().is_none());
}

#[test]
fn select_candidate_out_of_range_keeps_the_session() {
    let config = Config::default();
    let mut engine = session(&config);

    let ret = engine.select_candidate(usize::MAX);

    assert!(!ret.contains(InputResult::HAS_COMMIT));
    assert!(engine.candidates().is_some());
}

#[test]
fn move_candidate_page_pages_and_clamps() {
    let config = Config::default();
    let mut engine = session(&config);

    engine.move_candidate_page(1);
    assert_eq!(engine.candidates().unwrap().page(), 1);
    assert_eq!(engine.candidates().unwrap().cursor(), CANDIDATE_PAGE_SIZE);

    engine.move_candidate_page(-5);
    assert_eq!(engine.candidates().unwrap().page(), 0);
}
