use kime_engine_core::{
    Config, EngineConfig, InputCategory, InputEngine, InputResult, KeyCode, ModifierState,
};
use pretty_assertions::assert_eq;

// X11 hardware keycodes (evdev + 8).
// R key, which is `ㄱ` in dubeolsik (the default hangul layout).
const KEY_R: u16 = 27;

/// Keypad keys that type a character no layout uses: `+ - * / .`.
const TEXT_KEYS: [(u16, KeyCode); 5] = [
    (86, KeyCode::NumPlus),
    (82, KeyCode::NumMinus),
    (63, KeyCode::NumMultiply),
    (106, KeyCode::NumDivide),
    (91, KeyCode::NumPeriod),
];

/// Each key commits the syllable being composed and is then passed on, so the
/// client receives `ㄱ` before the key, as with any other non-layout key. Before
/// they were in the table, Wayland and XIM passed them on ahead of the preedit.
#[test]
fn text_keys_commit_preedit_and_bypass() {
    let config = Config::new(EngineConfig::default());

    for (hwcode, code) in TEXT_KEYS {
        assert_eq!(KeyCode::from_hardware_code(hwcode, true), Some(code));

        let mut engine = InputEngine::new(&config);
        engine.set_input_category(InputCategory::Hangul);

        engine.press_key_code(KEY_R, ModifierState::empty(), true, &config);
        assert_eq!(engine.preedit_str(), "ㄱ");

        let ret = engine.press_key_code(hwcode, ModifierState::empty(), true, &config);
        assert!(ret.contains(InputResult::HAS_COMMIT), "{code}");
        assert!(!ret.contains(InputResult::CONSUMED), "{code}");
        assert!(!ret.contains(InputResult::HAS_PREEDIT), "{code}");
        assert_eq!(engine.commit_str(), "ㄱ", "{code}");
    }
}

/// With NumLock off the keypad digit and `.` keys are navigation keys. They map
/// to the main navigation keys, so they too commit the preedit before they are
/// passed on (keypad 5, KP_Begin, has no main counterpart and stays unmapped).
#[test]
fn keypad_navigation_keys_without_numlock() {
    let config = Config::new(EngineConfig::default());
    let nav_keys: [(u16, KeyCode); 10] = [
        (79, KeyCode::Home),
        (80, KeyCode::Up),
        (81, KeyCode::PageUp),
        (83, KeyCode::Left),
        (85, KeyCode::Right),
        (87, KeyCode::End),
        (88, KeyCode::Down),
        (89, KeyCode::PageDown),
        (90, KeyCode::Insert),
        (91, KeyCode::Delete),
    ];

    for (hwcode, code) in nav_keys {
        assert_eq!(KeyCode::from_hardware_code(hwcode, false), Some(code));

        let mut engine = InputEngine::new(&config);
        engine.set_input_category(InputCategory::Hangul);

        engine.press_key_code(KEY_R, ModifierState::empty(), false, &config);
        let ret = engine.press_key_code(hwcode, ModifierState::empty(), false, &config);
        assert!(ret.contains(InputResult::HAS_COMMIT), "{code}");
        assert!(!ret.contains(InputResult::CONSUMED), "{code}");
        assert_eq!(engine.commit_str(), "ㄱ", "{code}");
    }

    assert_eq!(KeyCode::from_hardware_code(84, false), None);
}
