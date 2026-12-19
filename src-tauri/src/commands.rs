use autocaption_core::engine::{Document, History, Mode, Settings, Shown, Word};
use autocaption_core::error::{AppError, ErrorKind, Result};
use autocaption_core::media::{probe, MediaInfo};
use autocaption_core::render::Renderer;
use autocaption_core::style::Style;
use autocaption_core::ass;
use autocaption_core::project::{self, Project, Recent, RecentVideo};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use tauri::{Manager, State};

#[derive(Default)]
pub struct AppState {
    session: Mutex<Option<Session>>,
}

pub struct Session {
    pub video: PathBuf,
    pub media: MediaInfo,
    pub project: Project,
    /// The libass renderer for the preview, and whether the captions changed since it loaded.
    pub renderer: Option<Renderer>,
    pub stale: bool,
}

impl Session {
    fn document(&self) -> Option<String> {
        let doc = &self.project.history.as_ref()?.present;
        Some(ass::build(&doc.timeline(), &Style::default(), self.media.width, self.media.height, doc.settings.mode))
    }
}

impl AppState {
    fn lock(&self) -> MutexGuard<'_, Option<Session>> {
        self.session.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn no_video() -> AppError {
    AppError::new(ErrorKind::Internal, "No video is open.", "Open a video first.")
}

#[derive(Serialize)]
pub struct View {
    captions: Vec<Shown>,
    mode: Mode,
    can_undo: bool,
    can_redo: bool,
}

fn view(history: &History) -> View {
    View { captions: history.present.timeline(), mode: history.present.settings.mode, can_undo: history.can_undo(), can_redo: history.can_redo() }
}

#[derive(Serialize)]
pub struct OpenedVideo {
    path: PathBuf,
    name: String,
    media: MediaInfo,
    /// The captions saved earlier, when there are any.
    view: Option<View>,
}

fn recent(app: &tauri::AppHandle) -> Result<Recent> {
    let dir = app.path().app_data_dir().map_err(|_| AppError::new(ErrorKind::Internal, "Your app data folder wasn't found.", "Restart Autocaption."))?;
    Ok(Recent::at(&dir.join("recent.json")))
}

#[tauri::command]
pub fn recent_videos(app: tauri::AppHandle) -> Result<Vec<RecentVideo>> {
    Ok(recent(&app)?.entries())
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
    let project = project::load(&path)?.unwrap_or_default();
    app.asset_protocol_scope()
        .allow_file(&path)
        .map_err(|_| AppError::new(ErrorKind::Internal, "The video couldn't be opened for playback.", "Restart Autocaption and try again."))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Losing the list is not worth refusing to open the video.
    let _ = recent(&app)?.add(&path);
    let shown = project.history.as_ref().map(view);
    *app.state::<AppState>().lock() = Some(Session { video: path.clone(), media: media.clone(), project, renderer: None, stale: true });
    Ok(OpenedVideo { path, name, media, view: shown })
}

/// Runs one change on the open project, saves it and returns the new track.
fn change(state: &State<AppState>, edit: impl FnOnce(&mut Session) -> Result<()>) -> Result<View> {
    let mut guard = state.lock();
    let session = guard.as_mut().ok_or_else(no_video)?;
    edit(session)?;
    session.stale = true;
    project::save(&session.video, &session.project)?;
    session.project.history.as_ref().map(view).ok_or_else(no_video)
}

pub fn default_settings(media: &MediaInfo, mode: Mode) -> Settings {
    Settings { mode, pause_threshold: 3.0, line_chars: if media.vertical { 20 } else { 42 }, duration: media.duration }
}

/// A stand-in transcript until transcription is wired up.
#[tauri::command]
pub fn load_sample(state: State<AppState>) -> Result<View> {
    change(&state, |session| {
        let script = "Here's how to make a really nice AeroPress, plus some tips to improve your quality. The dose is 18 grams of coffee.";
        let words = script.split(' ').enumerate().map(|(i, w)| Word::new(w, i as f64 * 0.4, i as f64 * 0.4 + 0.35)).collect();
        session.project.history = Some(History::new(Document::new(words, default_settings(&session.media, Mode::Three))));
        Ok(())
    })
}

/// The caption area for one moment: x, y, width, height as little-endian u32, then RGBA.
/// An empty answer means nothing changed; a zero width means no caption.
#[tauri::command]
pub fn render_frame(state: State<AppState>, time: f64, force: bool) -> Result<tauri::ipc::Response> {
    let mut guard = state.lock();
    let session = guard.as_mut().ok_or_else(no_video)?;
    if session.renderer.is_none() {
        session.renderer = Some(Renderer::new(session.media.width, session.media.height)?);
        session.stale = true;
    }
    let document = session.stale.then(|| session.document()).flatten();
    let Some(renderer) = session.renderer.as_mut() else { return Ok(tauri::ipc::Response::new(Vec::new())) };
    if let Some(document) = document {
        renderer.load(&document)?;
        session.stale = false;
    }
    let drawn = renderer.render(time);
    let mut bytes = Vec::new();
    if drawn.changed || force {
        let (header, pixels) = match drawn.frame {
            Some(f) => ([f.x, f.y, f.w, f.h], f.rgba),
            None => ([0; 4], Vec::new()),
        };
        bytes.extend(header.iter().flat_map(|n| n.to_le_bytes()));
        bytes.extend(pixels);
    }
    Ok(tauri::ipc::Response::new(bytes))
}
