use anyhow::Result;
use serde::{Deserialize, Serialize};
use crate::i18n::Language;
use crate::storage::config::ensure_data_dir;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct AppSettings {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub theme: Theme,
}

pub fn load_settings() -> AppSettings {
    let data_dir = match ensure_data_dir() {
        Ok(dir) => dir,
        Err(_) => return AppSettings::default(),
    };

    let settings_path = data_dir.join("settings.json");

    if let Ok(content) = std::fs::read_to_string(&settings_path) {
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        AppSettings::default()
    }
}

pub fn save_settings(settings: &AppSettings) -> Result<()> {
    let data_dir = ensure_data_dir()?;
    let settings_path = data_dir.join("settings.json");

    let json = serde_json::to_string_pretty(settings)?;
    std::fs::write(&settings_path, json)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_json() {
        let s = AppSettings {
            language: Language::Th,
            theme: Theme::Dark,
        };
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(json, r#"{"language":"th","theme":"dark"}"#);
        let parsed: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, s);

        // Backward-compatible with older settings.json without theme
        let legacy: AppSettings = serde_json::from_str(r#"{"language":"th"}"#).unwrap();
        assert_eq!(legacy.language, Language::Th);
        assert_eq!(legacy.theme, Theme::Light);

        let empty_parsed: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(empty_parsed.language, Language::En);
        assert_eq!(empty_parsed.theme, Theme::Light);
    }
}
