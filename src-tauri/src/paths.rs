use std::path::{Path, PathBuf};

use quickclip_core::settings::{resolve_save_dir, Settings};
use tauri::{AppHandle, Manager};

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn videos_dir() -> PathBuf {
    home_dir().join("Videos")
}

/// Where Game Bar puts recordings and screenshots.
pub fn captures_dir() -> PathBuf {
    videos_dir().join("Captures")
}

pub fn app_data_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| home_dir().join(".quickclip"))
}

pub fn save_dir(app: &AppHandle, settings: &Settings) -> PathBuf {
    resolve_save_dir(&settings.save_dir, &videos_dir(), &app_data_dir(app))
}

/// Clips must be `mp4` or `mkv` files, so the UI cannot ask us to delete or
/// upload something else.
pub fn is_video(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    ext.eq_ignore_ascii_case("mp4") || ext.eq_ignore_ascii_case("mkv")
}
