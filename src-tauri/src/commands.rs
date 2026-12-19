use autocaption_core::error::{AppError, ErrorKind, Result};
use autocaption_core::engine::{Document, Mode, Settings, Shown, Word};
use autocaption_core::media::{probe, MediaInfo};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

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
    *app.state::<AppState>().session.lock().expect("session lock") = Some(Session { media: media.clone(), doc: None });
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(OpenedVideo { path, name, media })
}

#[derive(Default)]
pub struct AppState {
    session: Mutex<Option<Session>>,
}

struct Session {
    media: MediaInfo,
    doc: Option<Document>,
}

#[derive(Serialize)]
pub struct View {
    captions: Vec<Shown>,
    mode: Mode,
}

fn view(doc: &Document) -> View {
    View { captions: doc.timeline(), mode: doc.settings.mode }
}

fn no_video() -> AppError {
    AppError::new(ErrorKind::Internal, "No video is open.", "Open a video first.")
}

fn default_settings(media: &MediaInfo, mode: Mode) -> Settings {
    Settings { mode, pause_threshold: 3.0, line_chars: if media.vertical { 20 } else { 42 }, duration: media.duration }
}

/// A stand-in transcript until transcription is wired up.
#[tauri::command]
pub fn load_sample(state: State<AppState>) -> Result<View> {
    let mut guard = state.session.lock().expect("session lock");
    let session = guard.as_mut().ok_or_else(no_video)?;
    let script = "Here's how to make a really nice AeroPress, plus some tips to improve your quality. The dose is 18 grams of coffee.";
    let words = script.split(' ').enumerate().map(|(i, w)| Word::new(w, i as f64 * 0.4, i as f64 * 0.4 + 0.35)).collect();
    let doc = session.doc.insert(Document::new(words, default_settings(&session.media, Mode::Three)));
    Ok(view(doc))
}
