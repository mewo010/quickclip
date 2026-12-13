//! Read the Game Bar registry values and turn them into a clear answer.

use quickclip_core::gamebar::{evaluate, GameBarInputs, GameBarReport};

pub const GAME_CONFIG_STORE: &str = "System\\GameConfigStore";
pub const GAME_BAR: &str = "Software\\Microsoft\\GameBar";
pub const GAME_DVR: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR";

pub fn report() -> GameBarReport {
    evaluate(&read_inputs())
}

#[cfg(windows)]
fn read_inputs() -> GameBarInputs {
    GameBarInputs {
        game_dvr_enabled: read_dword(GAME_CONFIG_STORE, "GameDVR_Enabled"),
        allow_game_dvr: read_dword(GAME_BAR, "AllowGameDVR"),
        app_capture_enabled: read_dword(GAME_DVR, "AppCaptureEnabled"),
        historical_capture_enabled: read_dword(GAME_DVR, "HistoricalCaptureEnabled"),
        historical_seconds: read_dword(GAME_DVR, "HistoricalCaptureDuration")
            .or_else(|| read_dword(GAME_DVR, "HistoricalBufferDuration")),
    }
}

#[cfg(not(windows))]
fn read_inputs() -> GameBarInputs {
    GameBarInputs::default()
}

#[cfg(windows)]
fn read_dword(subkey: &str, name: &str) -> Option<u32> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    let subkey = wide(subkey);
    let name = wide(name);
    let mut value = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;

    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut core::ffi::c_void),
            Some(&mut size),
        )
    };

    if status.is_ok() && size == std::mem::size_of::<u32>() as u32 {
        Some(value)
    } else {
        None
    }
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
