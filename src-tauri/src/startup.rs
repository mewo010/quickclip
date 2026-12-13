//! The "Start QuickClip with Windows" switch uses the current user's Run key.

#[cfg(windows)]
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(windows)]
const VALUE_NAME: &str = "QuickClip";

pub fn set(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        run_key(enabled)
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}

#[cfg(windows)]
fn run_key(enabled: bool) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
    };

    let subkey = wide(RUN_KEY);
    let name = wide(VALUE_NAME);

    let status = if enabled {
        let exe =
            std::env::current_exe().map_err(|error| format!("Cannot find the app: {error}"))?;
        let command = format!("\"{}\"", exe.display());
        let data = wide(&command);
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(name.as_ptr()),
                REG_SZ.0,
                Some(data.as_ptr() as *const core::ffi::c_void),
                (data.len() * std::mem::size_of::<u16>()) as u32,
            )
        }
    } else {
        unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                PCWSTR(name.as_ptr()),
            )
        }
    };

    if status.is_ok() {
        Ok(())
    } else {
        Err(format!("Windows registry error {}.", status.0))
    }
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
