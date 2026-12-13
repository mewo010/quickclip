//! Upload a clip to catbox.moe. A direct `.mp4` link shows as a video player in
//! Discord.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use quickclip_core::catbox::parse_response;
use reqwest::multipart::{Form, Part};
use reqwest::Body;
use tauri::{AppHandle, Emitter};
use tokio_util::io::ReaderStream;

pub const HOST_NAME: &str = "catbox.moe";

const ENDPOINT: &str = "https://catbox.moe/user/api.php";

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct UploadProgress {
    sent: u64,
    total: u64,
}

pub async fn upload(app: &AppHandle, path: &Path) -> Result<String, String> {
    let file = tokio::fs::File::open(path)
        .await
        .map_err(|error| format!("Cannot open the clip: {error}"))?;
    let total = file.metadata().await.map(|meta| meta.len()).unwrap_or(0);
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("clip.mp4")
        .to_string();

    let sent = Arc::new(AtomicU64::new(0));
    let finished = Arc::new(AtomicBool::new(false));

    let counter = Arc::clone(&sent);
    let stream = ReaderStream::new(file).map(move |chunk| {
        if let Ok(bytes) = &chunk {
            counter.fetch_add(bytes.len() as u64, Ordering::Relaxed);
        }
        chunk
    });

    let part = Part::stream_with_length(Body::wrap_stream(stream), total)
        .file_name(file_name)
        .mime_str("video/mp4")
        .map_err(|error| format!("Cannot prepare the upload: {error}"))?;
    let form = Form::new()
        .text("reqtype", "fileupload")
        .part("fileToUpload", part);

    let ticker_app = app.clone();
    let ticker_sent = Arc::clone(&sent);
    let ticker_done = Arc::clone(&finished);
    let ticker = tauri::async_runtime::spawn(async move {
        while !ticker_done.load(Ordering::Relaxed) {
            let _ = ticker_app.emit(
                "upload-progress",
                UploadProgress {
                    sent: ticker_sent.load(Ordering::Relaxed),
                    total,
                },
            );
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
        let _ = ticker_app.emit(
            "upload-progress",
            UploadProgress {
                sent: ticker_sent.load(Ordering::Relaxed),
                total,
            },
        );
    });

    let client = reqwest::Client::builder()
        .user_agent(concat!("QuickClip/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(900))
        .build()
        .map_err(|error| format!("Cannot start the upload: {error}"))?;

    let response = client.post(ENDPOINT).multipart(form).send().await;
    finished.store(true, Ordering::Relaxed);
    let _ = ticker.await;

    let response = response.map_err(|error| format!("Upload failed: {error}"))?;
    let status = response.status().as_u16();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Upload failed while reading the answer: {error}"))?;

    parse_response(status, &body)
}
