//! Ask Game Bar for the last seconds, then pick up the new file.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use tauri::{AppHandle, Emitter, Manager};

use crate::paths;
use crate::ClipInfo;

static BUSY: AtomicBool = AtomicBool::new(false);

#[derive(Clone, serde::Serialize)]
struct Status {
    state: &'static str,
    message: &'static str,
}

fn status(app: &AppHandle, state: &'static str, message: &'static str) {
    let _ = app.emit("clip-status", Status { state, message });
}

/// Start a clip in a worker thread. A second call does nothing while the first
/// one runs.
pub fn start(app: AppHandle) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let worker = app.clone();
    let spawned = std::thread::Builder::new()
        .name(String::from("quickclip-clip"))
        .spawn(move || {
            let result = capture(&worker);
            BUSY.store(false, Ordering::SeqCst);
            if let Err(error) = result {
                status(&worker, "failed", "Clip failed");
                let _ = worker.emit("clip-error", error);
            }
        });
    if let Err(error) = spawned {
        BUSY.store(false, Ordering::SeqCst);
        let _ = app.emit(
            "clip-error",
            format!("Cannot start the clip worker: {error}"),
        );
    }
}

fn capture(app: &AppHandle) -> Result<(), String> {
    let dir = paths::captures_dir();
    if !dir.is_dir() {
        return Err(format!(
            "The folder {} does not exist. Turn on Game Bar captures first (Settings > Gaming > Captures).",
            dir.display()
        ));
    }

    status(app, "saving", "Saving clip...");
    let before = video_files(&dir);
    send_game_bar_shortcut()?;

    let path = wait_for_new(&dir, &before, Duration::from_secs(25))?;

    status(app, "saving", "Saving clip...");
    wait_until_stable(&path, Duration::from_secs(30))?;

    let size = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("clip.mp4")
        .to_string();
    let info = ClipInfo {
        path: path.display().to_string(),
        name,
        size,
    };

    if let Some(state) = app.try_state::<crate::AppState>() {
        if let Ok(mut last) = state.last_clip.lock() {
            *last = Some(info.clone());
        }
    }

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    std::thread::sleep(Duration::from_millis(200));

    let _ = app.emit("clip-ready", info);
    status(app, "ready", "Clip ready");
    Ok(())
}

fn video_files(dir: &Path) -> HashSet<PathBuf> {
    let mut files = HashSet::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if paths::is_video(&path) {
                files.insert(path);
            }
        }
    }
    files
}

/// Use the `notify` watcher and a simple folder scan together, so a missed
/// event does not lose the clip.
fn wait_for_new(
    dir: &Path,
    before: &HashSet<PathBuf>,
    timeout: Duration,
) -> Result<PathBuf, String> {
    let (tx, rx) = mpsc::channel::<PathBuf>();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Ok(event) = event {
            for path in event.paths {
                let _ = tx.send(path);
            }
        }
    })
    .map_err(|error| format!("Cannot watch the captures folder: {error}"))?;
    watcher
        .watch(dir, RecursiveMode::NonRecursive)
        .map_err(|error| format!("Cannot watch {}: {error}", dir.display()))?;

    let deadline = Instant::now() + timeout;
    loop {
        if let Ok(path) = rx.recv_timeout(Duration::from_millis(300)) {
            if paths::is_video(&path) && !before.contains(&path) {
                return Ok(path);
            }
        }
        for path in video_files(dir) {
            if !before.contains(&path) {
                return Ok(path);
            }
        }
        if Instant::now() >= deadline {
            return Err(String::from(
                "No new clip appeared in Videos\\Captures. Check that Game Bar background recording is on: Settings > Gaming > Captures.",
            ));
        }
    }
}

/// Wait until the file stops growing, so we never hand out half a file.
fn wait_until_stable(path: &Path, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    let mut last: Option<u64> = None;
    let mut stable_since: Option<Instant> = None;

    loop {
        let len = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
        if len > 0 && last == Some(len) {
            let since = *stable_since.get_or_insert_with(Instant::now);
            if since.elapsed() >= Duration::from_millis(900) {
                return Ok(());
            }
        } else {
            stable_since = None;
        }
        last = Some(len);

        if Instant::now() >= deadline {
            return Err(String::from(
                "The clip file did not finish in time. Try again.",
            ));
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

#[cfg(windows)]
fn send_game_bar_shortcut() -> Result<(), String> {
    use windows::Win32::Foundation::GetLastError;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        VIRTUAL_KEY, VK_G, VK_LWIN, VK_MENU,
    };

    fn key(code: VIRTUAL_KEY, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: code,
                    wScan: 0,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn send(inputs: &[INPUT]) -> Result<(), String> {
        let sent = unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent == 0 {
            let error = unsafe { GetLastError() };
            return Err(format!(
                "Windows did not accept the Game Bar key press (error {}).",
                error.0
            ));
        }
        Ok(())
    }

    // Win+Alt+G is the Game Bar "record the last 30 seconds" shortcut.
    send(&[key(VK_LWIN, false), key(VK_MENU, false), key(VK_G, false)])?;
    std::thread::sleep(Duration::from_millis(40));
    send(&[key(VK_G, true), key(VK_MENU, true), key(VK_LWIN, true)])?;
    Ok(())
}

#[cfg(not(windows))]
fn send_game_bar_shortcut() -> Result<(), String> {
    Err(String::from("Game Bar is only available on Windows."))
}
