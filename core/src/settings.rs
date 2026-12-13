//! Settings that QuickClip stores as JSON in the app data folder.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+C";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Key combination, for example `Ctrl+Alt+C`.
    pub hotkey: String,
    /// Empty means: use `Videos\QuickClip`.
    pub save_dir: String,
    /// Keep the file that Game Bar made in `Videos\Captures`.
    pub keep_original: bool,
    pub start_with_windows: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: String::from(DEFAULT_HOTKEY),
            save_dir: String::new(),
            keep_original: true,
            start_with_windows: false,
        }
    }
}

/// Where `Save to PC` puts clips. Empty and blank values fall back to
/// `Videos\QuickClip`.
pub fn resolve_save_dir(configured: &str, videos_dir: &Path, app_data_dir: &Path) -> PathBuf {
    let trimmed = configured.trim();
    if !trimmed.is_empty() {
        return PathBuf::from(trimmed);
    }
    if videos_dir.as_os_str().is_empty() {
        app_data_dir.join("clips")
    } else {
        videos_dir.join("QuickClip")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_stable() {
        let settings = Settings::default();
        assert_eq!(settings.hotkey, "Ctrl+Alt+C");
        assert!(settings.save_dir.is_empty());
        assert!(settings.keep_original);
        assert!(!settings.start_with_windows);
    }

    #[test]
    fn json_round_trip_uses_camel_case() {
        let settings = Settings {
            hotkey: String::from("Ctrl+Shift+F9"),
            save_dir: String::from("D:/clips"),
            keep_original: false,
            start_with_windows: true,
        };
        let text = serde_json::to_string(&settings).expect("json");
        assert!(text.contains("\"saveDir\":\"D:/clips\""));
        assert!(text.contains("\"keepOriginal\":false"));
        let again: Settings = serde_json::from_str(&text).expect("json");
        assert_eq!(settings, again);
    }

    #[test]
    fn empty_json_keeps_defaults() {
        let settings: Settings = serde_json::from_str("{}").expect("json");
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn save_dir_uses_the_videos_folder_by_default() {
        let dir = resolve_save_dir("", Path::new("C:/Users/mewo/Videos"), Path::new("C:/data"));
        assert_eq!(dir, PathBuf::from("C:/Users/mewo/Videos/QuickClip"));
    }

    #[test]
    fn save_dir_follows_the_setting() {
        let dir = resolve_save_dir(
            "  D:/GameClips  ",
            Path::new("C:/Users/mewo/Videos"),
            Path::new("C:/data"),
        );
        assert_eq!(dir, PathBuf::from("D:/GameClips"));
    }

    #[test]
    fn save_dir_falls_back_without_a_videos_folder() {
        let dir = resolve_save_dir("", Path::new(""), Path::new("C:/data"));
        assert_eq!(dir, PathBuf::from("C:/data/clips"));
    }
}
