//! Upload hosts. Catbox is the first one. To add another host, copy
//! `catbox.rs` and pick it here.

mod catbox;

use std::path::Path;

use tauri::AppHandle;

pub const HOST_NAME: &str = catbox::HOST_NAME;

pub async fn upload(app: &AppHandle, path: &Path) -> Result<String, String> {
    catbox::upload(app, path).await
}
