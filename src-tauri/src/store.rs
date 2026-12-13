use std::fs;
use std::path::PathBuf;

use quickclip_core::settings::Settings;
use tauri::{AppHandle, Manager};

fn settings_file(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .map(|dir| dir.join("settings.json"))
        .unwrap_or_else(|_| {
            crate::paths::home_dir()
                .join(".quickclip")
                .join("settings.json")
        })
}

pub fn load(app: &AppHandle) -> Settings {
    let Ok(text) = fs::read_to_string(settings_file(app)) else {
        return Settings::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = settings_file(app);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|error| format!("Cannot make {}: {error}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("Cannot write settings: {error}"))?;
    fs::write(&path, text).map_err(|error| format!("Cannot save {}: {error}", path.display()))
}
