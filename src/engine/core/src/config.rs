use crate::KeyMap;
use fontdb::{Family, Query};
pub use kime_engine_config::*;
use std::{fs, sync::OnceLock};

/// A font named in the config, read from disk on first use. Only the XIM
/// preedit window and the candidate window draw text, but every process that
/// loads the engine (each GTK/Qt app with the im module) builds a `Config`, so
/// reading the fonts eagerly copied them — tens of MB for a CJK font — into
/// every such process.
pub struct LazyFont {
    name: String,
    data: OnceLock<(Vec<u8>, u32)>,
}

impl LazyFont {
    fn new(name: String) -> Self {
        Self {
            name,
            data: OnceLock::new(),
        }
    }

    /// Use the given font data instead of looking `name` up.
    pub fn with_data(data: Vec<u8>, index: u32) -> Self {
        Self {
            name: String::new(),
            data: OnceLock::from((data, index)),
        }
    }

    /// Font data and face index, loaded once and kept for the config's lifetime.
    /// Empty when neither the font nor the fallback is installed.
    pub fn get(&self) -> (&[u8], u32) {
        let (data, index) = self.data.get_or_init(|| load_font(&self.name));
        (data, *index)
    }

    /// Owned font data, without keeping a copy in the config.
    pub fn take(&mut self) -> (Vec<u8>, u32) {
        self.data.take().unwrap_or_else(|| load_font(&self.name))
    }
}

fn load_font(name: &str) -> (Vec<u8>, u32) {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    db.query(&Query {
        families: &[Family::Name(name), Family::Name("D2Coding")],
        ..Default::default()
    })
    .and_then(|id| db.with_face_data(id, |data, index| (data.to_vec(), index)))
    .unwrap_or_default()
}

/// Preprocessed engine config
pub struct Config {
    pub translation_layer: Option<KeyMap<Key>>,
    pub default_category: InputCategory,
    pub global_category_state: bool,
    pub category_hotkeys: EnumMap<InputCategory, Vec<(Key, Hotkey)>>,
    pub mode_hotkeys: EnumMap<InputMode, Vec<(Key, Hotkey)>>,
    pub candidate_font: LazyFont,
    pub xim_preedit_font: LazyFont,
    pub xim_preedit_font_size: f32,
    pub hangul_data: HangulData,
    pub preferred_direct: bool,
    pub latin_data: LatinData,
}

impl Default for Config {
    fn default() -> Self {
        Self::new(EngineConfig::default())
    }
}

impl Config {
    fn new_impl(mut engine: EngineConfig, hangul_data: HangulData) -> Self {
        #[cfg(unix)]
        let translation_layer: Option<KeyMap<Key>> = engine
            .translation_layer
            .and_then(|f| xdg::BaseDirectories::with_prefix("kime").find_config_file(f))
            .as_ref()
            .and_then(|f| fs::read_to_string(f.as_path()).ok())
            .as_ref()
            .and_then(|content| serde_yaml::from_str(content).ok());

        #[cfg(not(unix))]
        let translation_layer = None;

        Self {
            translation_layer: translation_layer,
            default_category: engine.default_category,
            global_category_state: engine.global_category_state,
            category_hotkeys: enum_map! {
                cat => {
                    if let Some(map) = engine.category_hotkeys.get_mut(&cat) { for (k, v) in engine.global_hotkeys.iter() {
                            map.entry(*k).or_insert(*v);
                        }
                        map.iter().map(|(k, v)| (*k, *v)).collect()
                    } else {
                        engine.global_hotkeys.iter().map(|(k, v)| (*k, *v)).collect()
                    }
                }
            },
            mode_hotkeys: enum_map! {
                mode => {
                    if let Some(map) = engine.mode_hotkeys.get_mut(&mode) {
                        for (k, v) in engine.global_hotkeys.iter() {
                            map.entry(*k).or_insert(*v);
                        }
                        map.iter().map(|(k, v)| (*k, *v)).collect()
                    } else {
                        engine.global_hotkeys.iter().map(|(k, v)| (*k, *v)).collect()
                    }
                }
            },
            xim_preedit_font_size: engine.xim_preedit_font.1,
            xim_preedit_font: LazyFont::new(engine.xim_preedit_font.0),
            candidate_font: LazyFont::new(engine.candidate_font),
            preferred_direct: engine.latin.preferred_direct,
            latin_data: LatinData::new(&engine.latin),
            hangul_data,
        }
    }

    pub fn new(engine: EngineConfig) -> Self {
        let hangul_data = HangulData::new(
            &engine.hangul,
            kime_engine_backend_hangul::builtin_layouts(),
        );

        Self::new_impl(engine, hangul_data)
    }

    #[cfg(unix)]
    pub fn from_engine_config_with_dir(engine: EngineConfig, dir: &xdg::BaseDirectories) -> Self {
        let hangul_data = HangulData::from_config_with_dir(&engine.hangul, dir);
        Self::new_impl(engine, hangul_data)
    }
}

#[cfg(unix)]
fn load_raw_config(dir: &xdg::BaseDirectories) -> RawConfig {
    let Some(path) = dir.find_config_file("config.yaml") else {
        return RawConfig::default();
    };

    let file = match std::fs::File::open(&path) {
        Ok(file) => file,
        Err(err) => {
            log::error!(
                "Can't open config file `{}`, falling back to the default config: {err}",
                path.display()
            );
            return RawConfig::default();
        }
    };

    match serde_yaml::from_reader(file) {
        Ok(config) => config,
        Err(err) => {
            log::error!(
                "Can't parse config file `{}`, falling back to the default config: {err}",
                path.display()
            );
            RawConfig::default()
        }
    }
}

#[cfg(unix)]
pub fn load_raw_config_from_config_dir() -> RawConfig {
    let dir = xdg::BaseDirectories::with_prefix("kime");

    load_raw_config(&dir)
}

#[cfg(unix)]
pub fn load_engine_config_from_config_dir() -> Option<Config> {
    let dir = xdg::BaseDirectories::with_prefix("kime");
    let config = load_raw_config(&dir);

    Some(Config::from_engine_config_with_dir(config.engine, &dir))
}

#[cfg(test)]
mod tests {
    use super::Config;

    /// Building a config must not read any font: every app with the im module
    /// builds one, and a CJK font is tens of MB.
    #[test]
    fn config_does_not_load_fonts() {
        let config = Config::default();
        assert!(config.candidate_font.data.get().is_none());
        assert!(config.xim_preedit_font.data.get().is_none());
    }
}
