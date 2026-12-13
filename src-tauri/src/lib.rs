mod clip;
mod gamebar;
mod paths;
mod startup;
mod store;
mod upload;

use std::sync::Mutex;

use quickclip_core::gamebar::GameBarReport;
use quickclip_core::settings::Settings;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, State, WindowEvent};

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipInfo {
    pub path: String,
    pub name: String,
    pub size: u64,
}

#[derive(Default)]
pub struct AppState {
    settings: Mutex<Settings>,
    last_clip: Mutex<Option<ClipInfo>>,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            save_clip,
            delete_clip,
            upload_clip,
            hide_window,
            open_settings,
            open_folder,
            gamebar_status,
            last_clip,
        ])
        .setup(|app| {
            let settings = store::load(app.handle());
            let hotkey = settings.hotkey.clone();
            app.manage(AppState {
                settings: Mutex::new(settings),
                last_clip: Mutex::new(None),
            });
            build_tray(app.handle())?;
            if let Err(error) = register_hotkey(app.handle(), &hotkey) {
                eprintln!("{error}");
                let _ = register_hotkey(app.handle(), quickclip_core::settings::DEFAULT_HOTKEY);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("QuickClip could not start")
        .run(|_app, _event| {});
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let clip_item = MenuItem::with_id(app, "clip", "Clip last 30 s", true, None::<&str>)?;
    let open_item = MenuItem::with_id(app, "open", "Open folder", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &clip_item,
            &open_item,
            &separator,
            &settings_item,
            &quit_item,
        ],
    )?;

    let mut builder = TrayIconBuilder::with_id("quickclip")
        .tooltip("QuickClip")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "clip" => clip::start(app.clone()),
            "open" => {
                if let Err(error) = open_folder_for(app) {
                    eprintln!("{error}");
                }
            }
            "settings" => show_window(app, "settings"),
            "quit" => app.exit(0),
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn show_window(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn register_hotkey(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

    let shortcut: Shortcut = hotkey
        .parse()
        .map_err(|error| format!("'{hotkey}' is not a valid hotkey: {error:?}"))?;
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    let handle = app.clone();
    manager
        .on_shortcut(shortcut, move |_app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                clip::start(handle.clone());
            }
        })
        .map_err(|error| format!("Cannot use the hotkey '{hotkey}': {error}"))
}

fn locked_settings(state: &State<'_, AppState>) -> Result<Settings, String> {
    state
        .settings
        .lock()
        .map(|settings| settings.clone())
        .map_err(|_| String::from("The settings are locked. Restart QuickClip."))
}

fn open_folder_for(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let settings = locked_settings(&state)?;
    let dir = paths::save_dir(app, &settings);
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("Cannot make {}: {error}", dir.display()))?;
    tauri_plugin_opener::open_path(dir, None::<&str>)
        .map_err(|error| format!("Cannot open the folder: {error}"))
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    locked_settings(&state).unwrap_or_default()
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let mut next = settings;
    next.hotkey = next.hotkey.trim().to_string();
    next.save_dir = next.save_dir.trim().to_string();

    if next.hotkey.is_empty() {
        return Err(String::from("Type a hotkey, for example Ctrl+Alt+C."));
    }
    if !next.save_dir.is_empty() {
        std::fs::create_dir_all(&next.save_dir)
            .map_err(|error| format!("Cannot use that save folder: {error}"))?;
    }

    register_hotkey(&app, &next.hotkey)?;
    startup::set(next.start_with_windows)?;
    store::save(&app, &next)?;

    *state
        .settings
        .lock()
        .map_err(|_| String::from("The settings are locked. Restart QuickClip."))? = next.clone();

    Ok(next)
}

#[tauri::command]
fn save_clip(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<ClipInfo, String> {
    let source = std::path::PathBuf::from(&path);
    if !source.is_file() {
        return Err(String::from("The clip file is gone."));
    }
    if !paths::is_video(&source) {
        return Err(String::from("Only mp4 and mkv clips can be saved."));
    }

    let settings = locked_settings(&state)?;
    let dir = paths::save_dir(&app, &settings);
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("Cannot make {}: {error}", dir.display()))?;

    let extension = source
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("mp4");
    let (year, month, day, hour, minute, second) = local_time();
    let name =
        quickclip_core::naming::clip_file_name(year, month, day, hour, minute, second, extension);
    let name =
        quickclip_core::naming::unique_file_name(&name, |candidate| dir.join(candidate).exists());
    let target = dir.join(&name);

    if target != source {
        std::fs::copy(&source, &target)
            .map_err(|error| format!("Cannot copy the clip: {error}"))?;
        if !settings.keep_original {
            let _ = std::fs::remove_file(&source);
        }
    }

    let size = std::fs::metadata(&target)
        .map(|meta| meta.len())
        .unwrap_or(0);
    let info = ClipInfo {
        path: target.display().to_string(),
        name,
        size,
    };

    if let Ok(mut last) = state.last_clip.lock() {
        *last = Some(info.clone());
    }

    Ok(info)
}

#[tauri::command]
fn delete_clip(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let target = std::path::PathBuf::from(&path);
    if !paths::is_video(&target) {
        return Err(String::from("This is not a clip file."));
    }
    if target.exists() {
        std::fs::remove_file(&target)
            .map_err(|error| format!("Cannot delete the clip: {error}"))?;
    }
    if let Ok(mut last) = state.last_clip.lock() {
        *last = None;
    }
    Ok(())
}

#[tauri::command]
async fn upload_clip(app: AppHandle, path: String) -> Result<String, String> {
    let target = std::path::PathBuf::from(&path);
    if !target.is_file() {
        return Err(String::from("The clip file is gone."));
    }
    upload::upload(&app, &target).await
}

#[tauri::command]
fn hide_window(app: AppHandle, label: String) {
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.hide();
    }
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_window(&app, "settings");
}

#[tauri::command]
fn open_folder(app: AppHandle) -> Result<(), String> {
    open_folder_for(&app)
}

#[tauri::command]
fn gamebar_status() -> GameBarReport {
    gamebar::report()
}

#[tauri::command]
fn last_clip(state: State<'_, AppState>) -> Option<ClipInfo> {
    state.last_clip.lock().ok().and_then(|last| last.clone())
}

#[cfg(windows)]
fn local_time() -> (i32, u32, u32, u32, u32, u32) {
    use windows::Win32::System::SystemInformation::GetLocalTime;

    let time = unsafe { GetLocalTime() };
    (
        time.wYear as i32,
        time.wMonth as u32,
        time.wDay as u32,
        time.wHour as u32,
        time.wMinute as u32,
        time.wSecond as u32,
    )
}

#[cfg(not(windows))]
fn local_time() -> (i32, u32, u32, u32, u32, u32) {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    (
        year,
        month,
        day,
        (rest / 3600) as u32,
        ((rest % 3600) / 60) as u32,
        (rest % 60) as u32,
    )
}

#[cfg(not(windows))]
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    (year as i32, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::local_time;
    use quickclip_core::naming::clip_file_name;

    #[test]
    fn local_time_builds_a_usable_name() {
        let (year, month, day, hour, minute, second) = local_time();
        let name = clip_file_name(year, month, day, hour, minute, second, "mp4");
        assert!(name.starts_with("clip_"));
        assert!(name.ends_with(".mp4"));
        assert_eq!(name.len(), "clip_0000-00-00_00-00-00.mp4".len());
        assert!((1970..=2100).contains(&year));
        assert!((1..=12).contains(&month));
        assert!((1..=31).contains(&day));
        assert!(hour < 24 && minute < 60 && second < 60);
    }
}
