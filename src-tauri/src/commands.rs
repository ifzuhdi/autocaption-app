use autocaption_core::error::{AppError, ErrorKind, Result};
use autocaption_core::media::{probe, MediaInfo};
use serde::Serialize;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Serialize)]
pub struct OpenedVideo {
    path: PathBuf,
    name: String,
    media: MediaInfo,
}

#[tauri::command]
pub async fn open_video(app: tauri::AppHandle, path: PathBuf) -> Result<OpenedVideo> {
    let media = probe(&path)?;
    if !media.playable {
        return Err(AppError::new(
            ErrorKind::Unsupported,
            format!("This video ({}) can't be played inside the app yet.", media.video_codec),
            "Export it from DaVinci as H.264 MP4 and open that file.",
        ));
    }
    app.asset_protocol_scope()
        .allow_file(&path)
        .map_err(|_| AppError::new(ErrorKind::Internal, "The video couldn't be opened for playback.", "Restart Autocaption and try again."))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(OpenedVideo { path, name, media })
}
