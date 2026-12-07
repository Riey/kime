use std::{fmt, str::FromStr};

use enum_map::Enum;
use serde::{
    de::{Error, Unexpected},
    Deserialize, Serialize,
};
use strum::{Display, EnumString};

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct ModifierState: u32 {
        const SHIFT = 0x1;
        const CONTROL = 0x2;
        const SUPER = 0x4;
        const ALT = 0x8;
    }
}

// TODO: complete
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, EnumString, Display, Enum)]
pub enum KeyCode {
    #[strum(to_string = "1")]
    One,
    #[strum(to_string = "2")]
    Two,
    #[strum(to_string = "3")]
    Three,
    #[strum(to_string = "4")]
    Four,
    #[strum(to_string = "5")]
    Five,
    #[strum(to_string = "6")]
    Six,
    #[strum(to_string = "7")]
    Seven,
    #[strum(to_string = "8")]
    Eight,
    #[strum(to_string = "9")]
    Nine,
    #[strum(to_string = "0")]
    Zero,

    #[strum(to_string = "N1")]
    NumOne,
    #[strum(to_string = "N2")]
    NumTwo,
    #[strum(to_string = "N3")]
    NumThree,
    #[strum(to_string = "N4")]
    NumFour,
    #[strum(to_string = "N5")]
    NumFive,
    #[strum(to_string = "N6")]
    NumSix,
    #[strum(to_string = "N7")]
    NumSeven,
    #[strum(to_string = "N8")]
    NumEight,
    #[strum(to_string = "N9")]
    NumNine,
    #[strum(to_string = "N0")]
    NumZero,

    Minus,
    Equal,
    Backslash,
    Grave,
    OpenBracket,
    CloseBracket,
    Space,

    Comma,
    Period,
    SemiColon,
    Quote,
    Slash,

    Q,
    W,
    E,
    R,
    T,
    Y,
    U,
    I,
    O,
    P,

    A,
    S,
    D,
    F,
    G,
    H,
    J,
    K,
    L,

    Z,
    X,
    C,
    V,
    B,
    N,
    M,

    Esc,
    Shift,
    Backspace,
    Enter,
    Tab,
    ControlL,
    ControlR,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Muhenkan,
    Henkan,
    AltL,
    AltR,
    SuperL,
    SuperR,
    Hangul,
    HangulHanja,

    Left,
    Right,
    Up,
    Down,

    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    NumPlus,
    NumMinus,
    NumMultiply,
    NumDivide,
    NumPeriod,
}

impl KeyCode {
    pub const fn from_hardware_code(code: u16, numlock: bool) -> Option<Self> {
        match code {
            10 => Some(Self::One),
            87 if numlock => Some(Self::NumOne),
            11 => Some(Self::Two),
            88 if numlock => Some(Self::NumTwo),
            12 => Some(Self::Three),
            89 if numlock => Some(Self::NumThree),
            13 => Some(Self::Four),
            83 if numlock => Some(Self::NumFour),
            14 => Some(Self::Five),
            84 if numlock => Some(Self::NumFive),
            15 => Some(Self::Six),
            85 if numlock => Some(Self::NumSix),
            16 => Some(Self::Seven),
            79 if numlock => Some(Self::NumSeven),
            17 => Some(Self::Eight),
            80 if numlock => Some(Self::NumEight),
            18 => Some(Self::Nine),
            81 if numlock => Some(Self::NumNine),
            19 => Some(Self::Zero),
            90 if numlock => Some(Self::NumZero),
            20 => Some(Self::Minus),
            21 => Some(Self::Equal),
            34 => Some(Self::OpenBracket),
            35 => Some(Self::CloseBracket),
            // Shift_L, Shift_R
            50 | 62 => Some(Self::Shift),
            51 => Some(Self::Backslash),
            61 => Some(Self::Slash),
            47 => Some(Self::SemiColon),
            48 => Some(Self::Quote),
            49 => Some(Self::Grave),
            59 => Some(Self::Comma),
            60 => Some(Self::Period),

            24 => Some(Self::Q),
            25 => Some(Self::W),
            26 => Some(Self::E),
            27 => Some(Self::R),
            28 => Some(Self::T),
            29 => Some(Self::Y),
            30 => Some(Self::U),
            31 => Some(Self::I),
            32 => Some(Self::O),
            33 => Some(Self::P),

            38 => Some(Self::A),
            39 => Some(Self::S),
            40 => Some(Self::D),
            41 => Some(Self::F),
            42 => Some(Self::G),
            43 => Some(Self::H),
            44 => Some(Self::J),
            45 => Some(Self::K),
            46 => Some(Self::L),

            52 => Some(Self::Z),
            53 => Some(Self::X),
            54 => Some(Self::C),
            55 => Some(Self::V),
            56 => Some(Self::B),
            57 => Some(Self::N),
            58 => Some(Self::M),

            22 => Some(Self::Backspace),
            65 => Some(Self::Space),
            36 => Some(Self::Enter),
            // Keypad Enter (evdev KEY_KPENTER 96 + 8) acts as Enter
            104 => Some(Self::Enter),
            23 => Some(Self::Tab),
            37 => Some(Self::ControlL),
            105 => Some(Self::ControlR),
            118 => Some(Self::Insert),
            119 => Some(Self::Delete),
            110 => Some(Self::Home),
            115 => Some(Self::End),
            112 => Some(Self::PageUp),
            117 => Some(Self::PageDown),

            9 => Some(Self::Esc),
            100 => Some(Self::Henkan),
            102 => Some(Self::Muhenkan),
            64 => Some(Self::AltL),
            108 => Some(Self::AltR),
            133 => Some(Self::SuperL),
            134 => Some(Self::SuperR),
            130 => Some(Self::Hangul),
            131 => Some(Self::HangulHanja),

            113 => Some(Self::Left),
            114 => Some(Self::Right),
            111 => Some(Self::Up),
            116 => Some(Self::Down),

            67 => Some(Self::F1),
            68 => Some(Self::F2),
            69 => Some(Self::F3),
            70 => Some(Self::F4),
            71 => Some(Self::F5),
            72 => Some(Self::F6),
            73 => Some(Self::F7),
            74 => Some(Self::F8),
            75 => Some(Self::F9),
            76 => Some(Self::F10),

            95 => Some(Self::F11),
            96 => Some(Self::F12),

            // Keys that type a character but no layout uses: mapping them makes
            // the engine commit the preedit before the key reaches the client.
            86 => Some(Self::NumPlus),
            82 => Some(Self::NumMinus),
            63 => Some(Self::NumMultiply),
            106 => Some(Self::NumDivide),
            91 if numlock => Some(Self::NumPeriod),

            // With NumLock off the keypad keys are navigation keys: map them to
            // the main ones so they commit the preedit the same way.
            79 => Some(Self::Home),
            80 => Some(Self::Up),
            81 => Some(Self::PageUp),
            83 => Some(Self::Left),
            85 => Some(Self::Right),
            87 => Some(Self::End),
            88 => Some(Self::Down),
            89 => Some(Self::PageDown),
            90 => Some(Self::Insert),
            91 => Some(Self::Delete),

            _ => None,
        }
    }

    /// The modifier bit this key sets while held, if it is a modifier key.
    pub const fn self_modifier(self) -> Option<ModifierState> {
        match self {
            Self::Shift => Some(ModifierState::SHIFT),
            Self::ControlL | Self::ControlR => Some(ModifierState::CONTROL),
            Self::AltL | Self::AltR => Some(ModifierState::ALT),
            Self::SuperL | Self::SuperR => Some(ModifierState::SUPER),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub code: KeyCode,
    pub state: ModifierState,
}

impl Key {
    pub const fn new(code: KeyCode, state: ModifierState) -> Self {
        Self { code, state }
    }

    pub const fn normal(code: KeyCode) -> Self {
        Self::new(code, ModifierState::empty())
    }

    pub const fn shift(code: KeyCode) -> Self {
        Self::new(code, ModifierState::SHIFT)
    }

    pub const fn alt(code: KeyCode) -> Self {
        Self::new(code, ModifierState::ALT)
    }

    pub const fn ctrl(code: KeyCode) -> Self {
        Self::new(code, ModifierState::CONTROL)
    }

    pub const fn super_(code: KeyCode) -> Self {
        Self::new(code, ModifierState::SUPER)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.state.contains(ModifierState::SUPER) {
            f.write_str("Super-")?;
        }

        if self.state.contains(ModifierState::ALT) {
            f.write_str("M-")?;
        }

        if self.state.contains(ModifierState::CONTROL) {
            f.write_str("C-")?;
        }

        if self.state.contains(ModifierState::SHIFT) {
            f.write_str("S-")?;
        }

        write!(f, "{}", self.code)
    }
}

impl FromStr for Key {
    type Err = <KeyCode as FromStr>::Err;

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        let mut state = ModifierState::empty();

        loop {
            if let Some(n) = s.strip_prefix("Super-") {
                s = n;
                state |= ModifierState::SUPER;
                continue;
            }

            if let Some(n) = s.strip_prefix("M-") {
                s = n;
                state |= ModifierState::ALT;
                continue;
            }

            if let Some(n) = s.strip_prefix("C-") {
                s = n;
                state |= ModifierState::CONTROL;
                continue;
            }

            if let Some(n) = s.strip_prefix("S-") {
                s = n;
                state |= ModifierState::SHIFT;
                continue;
            }

            break;
        }

        Ok(Self::new(s.parse()?, state))
    }
}

impl Serialize for Key {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let s = self.to_string();
        serializer.serialize_str(&s)
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;

        Self::from_str(&s).map_err(|_e| D::Error::invalid_value(Unexpected::Str(&s), &"Key"))
    }
}

#[test]
fn key_parse() {
    assert_eq!(
        "Super-Space".parse::<Key>().unwrap(),
        Key::super_(KeyCode::Space)
    );
    assert_eq!("S-4".parse::<Key>().unwrap(), Key::shift(KeyCode::Four));
    assert_eq!("C-Space".parse::<Key>().unwrap(), Key::ctrl(KeyCode::Space));
    assert_eq!("M-X".parse::<Key>().unwrap(), Key::alt(KeyCode::X));
}

#[test]
fn super_keys() {
    // X11 hardware keycodes for Super_L (133) / Super_R (134),
    // e.g. Apple right-command, so they can be bound as a category toggle.
    assert_eq!(
        KeyCode::from_hardware_code(133, false),
        Some(KeyCode::SuperL)
    );
    assert_eq!(
        KeyCode::from_hardware_code(134, false),
        Some(KeyCode::SuperR)
    );

    // The variants must round-trip through their string form so they can be
    // written in the config like the existing AltR toggle.
    assert_eq!("SuperL".parse::<KeyCode>().unwrap(), KeyCode::SuperL);
    assert_eq!("SuperR".parse::<KeyCode>().unwrap(), KeyCode::SuperR);
    assert_eq!(
        "SuperR".parse::<Key>().unwrap(),
        Key::normal(KeyCode::SuperR)
    );
}

#[test]
fn hangul_hanja_keys() {
    // X11 hardware keycodes for Hangul (130, <HNGL>) / Hangul_Hanja (131, <HJCV>).
    assert_eq!(
        KeyCode::from_hardware_code(130, false),
        Some(KeyCode::Hangul)
    );
    assert_eq!(
        KeyCode::from_hardware_code(131, false),
        Some(KeyCode::HangulHanja)
    );

    // 121/122/123 are XF86AudioMute/LowerVolume/RaiseVolume in X11 keycode
    // space (evdev + 8). They were added as raw evdev values by mistake and
    // must not map to Hangul/HangulHanja, or volume keys trigger the IME.
    assert_eq!(KeyCode::from_hardware_code(121, false), None);
    assert_eq!(KeyCode::from_hardware_code(122, false), None);
    assert_eq!(KeyCode::from_hardware_code(123, false), None);
}

#[test]
fn keypad_enter_is_enter() {
    // X11 hardware keycodes: Return (36) and KP_Enter (104, evdev 96 + 8).
    // KP_Enter must reach the engine like Return so the preedit is committed
    // before the key is passed on.
    assert_eq!(KeyCode::from_hardware_code(36, false), Some(KeyCode::Enter));
    assert_eq!(
        KeyCode::from_hardware_code(104, false),
        Some(KeyCode::Enter)
    );
}
