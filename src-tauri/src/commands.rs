use subtitlein_core::engine::{Document, Edit, History, Mode, Settings, Shown};
use subtitlein_core::transcribe::{self, Request};
use subtitlein_core::error::{AppError, ErrorKind, Result};
use subtitlein_core::media::{probe, MediaInfo};
use subtitlein_core::render::Renderer;
use subtitlein_core::style::Style;
use subtitlein_core::{ass, fonts, models, names, proxy};
use subtitlein_core::templates::{Template, Templates};
use subtitlein_core::export::{self, Preset};
use subtitlein_core::project::{self, Project, Recent, RecentVideo};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{Emitter, Manager, State};

#[derive(Default)]
pub struct AppState {
    session: Mutex<Option<Session>>,
    /// The cancel switch of the running transcription or export.
    job: Mutex<Option<Arc<AtomicBool>>>,
    /// The cancel switch of the speech model download, which runs beside anything else.
    download: Mutex<Option<Arc<AtomicBool>>>,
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
        Some(ass::build(&doc.timeline(), &doc.style, self.media.width, self.media.height, doc.settings.mode))
    }
}

impl AppState {
    /// Only one long job runs at a time, so only one heavy model is ever loaded.
    fn start_job(&self) -> Result<Arc<AtomicBool>> {
        let mut job = self.job.lock().unwrap_or_else(|p| p.into_inner());
        if job.is_some() {
            return Err(AppError::new(ErrorKind::Internal, "Something is still running.", "Wait for it to finish or cancel it."));
        }
        Ok(job.insert(Arc::new(AtomicBool::new(false))).clone())
    }

    fn end_job(&self) {
        *self.job.lock().unwrap_or_else(|p| p.into_inner()) = None;
    }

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
    style: Style,
    line_chars: usize,
    pause_threshold: f64,
    /// A mode switch would reset hand timing, splits, merges or single-caption styling.
    has_caption_edits: bool,
    /// The transcriber heard no speech, so the editor explains the empty track.
    no_speech: bool,
    can_undo: bool,
    can_redo: bool,
}

fn view(history: &History) -> View {
    let d = &history.present;
    View { captions: d.timeline(), mode: d.settings.mode, style: d.style.clone(), line_chars: d.settings.line_chars, pause_threshold: d.settings.pause_threshold, has_caption_edits: d.has_caption_edits(), no_speech: d.heard_nothing(), can_undo: history.can_undo(), can_redo: history.can_redo() }
}

#[derive(Serialize)]
pub struct OpenedVideo {
    path: PathBuf,
    name: String,
    media: MediaInfo,
    /// The captions saved earlier, when there are any.
    view: Option<View>,
    needs_preview: bool,
    preview: Option<PathBuf>,
}

fn recent(app: &tauri::AppHandle) -> Result<Recent> {
    let dir = app.path().app_data_dir().map_err(|_| AppError::new(ErrorKind::Internal, "Your app data folder wasn't found.", "Restart SubtitleIN."))?;
    Ok(Recent::at(&dir.join("recent.json")))
}

#[tauri::command]
pub fn recent_videos(app: tauri::AppHandle) -> Result<Vec<RecentVideo>> {
    Ok(recent(&app)?.entries())
}

#[tauri::command]
pub async fn open_video(app: tauri::AppHandle, path: PathBuf) -> Result<OpenedVideo> {
    let media = probe(&path)?;
    let project = project::load(&path)?.unwrap_or_default();
    // Heavy or unplayable videos are previewed from a lighter copy, made once.
    let needs_preview = proxy::needed(&media);
    let preview = if needs_preview { proxy::existing(&path, &previews(&app)?) } else { None };
    if let Some(file) = preview.as_deref().or((!needs_preview).then_some(path.as_path())) {
        allow(&app, file)?;
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Losing the list is not worth refusing to open the video.
    let _ = recent(&app)?.add(&path);
    let shown = project.history.as_ref().map(view);
    *app.state::<AppState>().lock() = Some(Session { video: path.clone(), media: media.clone(), project, renderer: None, stale: true });
    Ok(OpenedVideo { path, name, media, view: shown, needs_preview, preview })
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

/// Listens to the video and builds captions. Runs away from the interface, which hears
/// `job` events while it works.
#[tauri::command]
pub async fn transcribe(app: tauri::AppHandle, mut request: Request, mode: Mode, always: Vec<String>) -> Result<View> {
    let state = app.state::<AppState>();
    let (video, media) = {
        let guard = state.lock();
        let session = guard.as_ref().ok_or_else(no_video)?;
        (session.video.clone(), session.media.clone())
    };
    names::save_always(&names_file(&app)?, &always).map_err(|e| AppError::new(ErrorKind::CannotSave, format!("The names list couldn't be saved ({e})."), "Check that your user folder isn't full."))?;
    let typed = names::tidy(&request.names);
    request.names = names::tidy(&[always.clone(), typed.clone()].concat());
    let cancel = state.start_job()?;
    let work = app.path().app_cache_dir().map_err(|_| AppError::new(ErrorKind::Internal, "No working folder was found.", "Restart SubtitleIN."))?.join("work");
    let handle = app.clone();
    let from = video.clone();
    let duration = media.duration;
    let words = tauri::async_runtime::spawn_blocking(move || {
        transcribe::video(&from, duration, &request, &work, &cancel, &mut |p| {
            let _ = handle.emit("job", p);
        })
    })
    .await;
    state.end_job();
    let words = words.map_err(|_| AppError::new(ErrorKind::Internal, "Transcription stopped unexpectedly.", "Try again."))??;
    change(&state, |session| {
        if session.video != video {
            return Err(transcribe::cancelled());
        }
        let mut document = Document::new(words, default_settings(&media, mode));
        // The default template for this shape of video gives the look; the chosen mode stays.
        if let Some(template) = templates(&app)?.default_for(media.vertical) {
            document.apply(&Edit::Template { template: Template { mode, ..template.clone() } })?;
        }
        if let Some(previous) = &session.project.history {
            document.style = previous.present.style.clone();
        }
        session.project.history = Some(History::new(document));
        session.project.names = typed;
        Ok(())
    })
}

#[tauri::command]
pub fn cancel_job(state: State<AppState>) {
    if let Some(cancel) = state.job.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
        cancel.store(true, Ordering::Relaxed);
    }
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

#[derive(Serialize)]
pub struct ExportInfo {
    output: PathBuf,
    exists: bool,
    warnings: Vec<String>,
}

#[tauri::command]
pub fn export_info(state: State<AppState>, output: Option<PathBuf>, preset: Preset) -> Result<ExportInfo> {
    let guard = state.lock();
    let session = guard.as_ref().ok_or_else(no_video)?;
    let output = output.unwrap_or_else(|| export::default_output(&session.video, "mp4"));
    Ok(ExportInfo { exists: output.exists(), warnings: export::warnings_for(&session.media, preset), output })
}

#[tauri::command]
pub async fn export_video(app: tauri::AppHandle, output: PathBuf, preset: Preset, overwrite: bool) -> Result<()> {
    let state = app.state::<AppState>();
    let job = {
        let guard = state.lock();
        let session = guard.as_ref().ok_or_else(no_video)?;
        let document = session.document().ok_or_else(|| AppError::new(ErrorKind::Export, "There are no captions yet.", "Transcribe the video first."))?;
        export::Job { video: session.video.clone(), media: session.media.clone(), output, preset, document, overwrite }
    };
    let record = export_record(&app.path().app_data_dir().map_err(|_| AppError::new(ErrorKind::Internal, "Your app data folder wasn't found.", "Restart SubtitleIN."))?);
    let cancel = state.start_job()?;
    let handle = app.clone();
    let done = tauri::async_runtime::spawn_blocking(move || {
        export::run_recorded(&job, &record, &cancel, &mut |p| {
            let _ = handle.emit("job", p);
        })
    })
    .await;
    state.end_job();
    done.map_err(|_| AppError::new(ErrorKind::Export, "The export stopped unexpectedly.", "Try again."))?
}

fn history(session: &mut Session) -> Result<&mut History> {
    session.project.history.as_mut().ok_or_else(|| AppError::new(ErrorKind::Internal, "There are no captions yet.", "Transcribe the video first."))
}

#[tauri::command]
pub fn edit(state: State<AppState>, edit: Edit) -> Result<View> {
    change(&state, |session| history(session)?.apply(edit))
}

#[tauri::command]
pub fn step(state: State<AppState>, redo: bool) -> Result<View> {
    change(&state, |session| {
        let history = history(session)?;
        if redo { history.redo() } else { history.undo() };
        Ok(())
    })
}

#[tauri::command]
pub async fn list_fonts() -> Vec<String> {
    fonts::families()
}

fn templates(app: &tauri::AppHandle) -> Result<Templates> {
    let dir = app.path().app_data_dir().map_err(|_| AppError::new(ErrorKind::Internal, "Your app data folder wasn't found.", "Restart SubtitleIN."))?;
    Ok(Templates::load(&dir.join("templates.json")))
}

/// One change to the template library.
#[derive(serde::Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum TemplateChange {
    List,
    /// Save the open project's look under a name, adding or updating.
    Save { name: String },
    Duplicate { name: String },
    Rename { name: String, to: String },
    Delete { name: String },
    Default { name: String, vertical: bool },
}

#[tauri::command]
pub fn template_library(app: tauri::AppHandle, state: State<AppState>, change: TemplateChange) -> Result<Templates> {
    let mut library = templates(&app)?;
    match change {
        TemplateChange::List => {}
        TemplateChange::Save { name } => {
            let guard = state.lock();
            let history = guard.as_ref().and_then(|s| s.project.history.as_ref()).ok_or_else(no_video)?;
            let d = &history.present;
            library.save(Template { name, style: d.style.clone(), mode: d.settings.mode, pause_threshold: d.settings.pause_threshold, line_chars: d.settings.line_chars })?;
        }
        TemplateChange::Duplicate { name } => library.duplicate(&name)?,
        TemplateChange::Rename { name, to } => library.rename(&name, &to)?,
        TemplateChange::Delete { name } => library.delete(&name)?,
        TemplateChange::Default { name, vertical } => library.set_default(vertical, &name)?,
    }
    Ok(library)
}

/// Where a running export notes its partial file, so a crash can be cleaned up at the next start.
pub fn export_record(app_data: &std::path::Path) -> std::path::PathBuf {
    app_data.join("exporting.txt")
}

/// When the app is asked to close during an export or transcription: cancels it and says to
/// hold the exit. The app then closes once the export has removed its partial file, within
/// 2 seconds. The main thread isn't blocked, so the job can finish its last progress message.
pub fn stop_before_exit(app: &tauri::AppHandle) -> bool {
    static STOPPING: AtomicBool = AtomicBool::new(false);
    let state = app.state::<AppState>();
    let Some(cancel) = state.job.lock().unwrap_or_else(|p| p.into_inner()).clone() else { return false };
    if STOPPING.swap(true, Ordering::SeqCst) {
        return false;
    }
    cancel.store(true, Ordering::Relaxed);
    let record = app.path().app_data_dir().map(|data| export_record(&data)).ok();
    let app = app.clone();
    std::thread::spawn(move || {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while record.as_ref().is_some_and(|r| r.exists()) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        app.exit(0);
    });
    true
}

fn names_file(app: &tauri::AppHandle) -> Result<std::path::PathBuf> {
    let dir = app.path().app_data_dir().map_err(|_| AppError::new(ErrorKind::Internal, "Your app data folder wasn't found.", "Restart SubtitleIN."))?;
    Ok(dir.join("names.json"))
}

#[derive(Serialize)]
pub struct Names {
    always: Vec<String>,
    video: Vec<String>,
}

#[tauri::command]
pub fn names_list(app: tauri::AppHandle, state: State<AppState>) -> Result<Names> {
    let video = state.lock().as_ref().map(|s| s.project.names.clone()).unwrap_or_default();
    Ok(Names { always: names::load_always(&names_file(&app)?), video })
}

/// Puts a word on the list every new video starts with.
#[tauri::command]
pub fn add_name(app: tauri::AppHandle, name: String) -> Result<()> {
    let file = names_file(&app)?;
    let mut list = names::load_always(&file);
    list.push(name.trim_matches(|c: char| !c.is_alphanumeric()).to_string());
    names::save_always(&file, &list).map_err(|e| AppError::new(ErrorKind::CannotSave, format!("The names list couldn't be saved ({e})."), "Check that your user folder isn't full."))
}

fn previews(app: &tauri::AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_cache_dir().map_err(|_| AppError::new(ErrorKind::Internal, "No working folder was found.", "Restart SubtitleIN."))?;
    Ok(dir.join("previews"))
}

/// Lets the interface play this one file.
fn allow(app: &tauri::AppHandle, file: &std::path::Path) -> Result<()> {
    app.asset_protocol_scope()
        .allow_file(file)
        .map_err(|_| AppError::new(ErrorKind::Internal, "The video couldn't be opened for playback.", "Restart SubtitleIN and try again."))
}

#[tauri::command]
pub async fn make_preview(app: tauri::AppHandle) -> Result<PathBuf> {
    let state = app.state::<AppState>();
    let (video, media) = {
        let guard = state.lock();
        let session = guard.as_ref().ok_or_else(no_video)?;
        (session.video.clone(), session.media.clone())
    };
    let cache = previews(&app)?;
    let cancel = state.start_job()?;
    let handle = app.clone();
    let made = tauri::async_runtime::spawn_blocking(move || {
        proxy::make(&video, &media, &cache, &cancel, &mut |p| {
            let _ = handle.emit("job", p);
        })
    })
    .await;
    state.end_job();
    let copy = made.map_err(|_| AppError::new(ErrorKind::Internal, "The preview stopped unexpectedly.", "Try again."))??;
    allow(&app, &copy)?;
    Ok(copy)
}


#[derive(Serialize)]
pub struct ModelState {
    #[serde(flatten)]
    status: models::Status,
    /// Free space where the models go, when it can be read.
    free: Option<u64>,
    downloading: bool,
}

/// Whether captions can be made yet, and how much of the speech model is here.
#[tauri::command]
pub fn model_status(state: State<AppState>) -> ModelState {
    let downloading = state.download.lock().unwrap_or_else(|p| p.into_inner()).is_some();
    ModelState { status: models::status(), free: models::free_space(), downloading }
}

/// Fetches the speech model into the models folder beside the app. The interface hears `model`
/// events while it works; the start screen and saved projects work meanwhile.
#[tauri::command]
pub async fn download_models(app: tauri::AppHandle) -> Result<()> {
    let state = app.state::<AppState>();
    let cancel = {
        let mut slot = state.download.lock().unwrap_or_else(|p| p.into_inner());
        if slot.is_some() {
            return Err(AppError::new(ErrorKind::Internal, "The download is already running.", "Wait for it to finish."));
        }
        slot.insert(Arc::new(AtomicBool::new(false))).clone()
    };
    let handle = app.clone();
    let done = tauri::async_runtime::spawn_blocking(move || {
        let to = models::folder().ok_or_else(|| AppError::new(ErrorKind::Internal, "The app's folder couldn't be found.", "Reinstall SubtitleIN."))?;
        let status = models::status_of(&to, &models::pinned());
        let needed = status.total - status.have;
        if let Some(free) = models::free_space().filter(|&free| free < needed) {
            let gb = |b: u64| format!("{:.1} GB", b as f64 / 1e9);
            return Err(AppError::new(ErrorKind::DiskSpace, "Not enough disk space", format!("The download needs {} and {} is free. Free {}, then try again.", gb(needed), gb(free), gb(needed - free))));
        }
        // A test server can stand in for the real one.
        let source = std::env::var("SUBTITLEIN_MODEL_SOURCE").unwrap_or_else(|_| models::SOURCE.into());
        models::download(&to, &source, &cancel, &mut |p| {
            let _ = handle.emit("model", p);
        })
    })
    .await;
    *state.download.lock().unwrap_or_else(|p| p.into_inner()) = None;
    done.map_err(|_| AppError::new(ErrorKind::Internal, "The download stopped unexpectedly.", "Try again."))?
}

#[tauri::command]
pub fn cancel_download(state: State<AppState>) {
    if let Some(cancel) = state.download.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
        cancel.store(true, Ordering::Relaxed);
    }
}
