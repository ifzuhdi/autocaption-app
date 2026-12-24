//! Runs the Python transcriber: a separate process that is stopped on cancel, crash or
//! when the app goes away, and reported when it stops making progress.
use crate::engine::Word;
use crate::error::{AppError, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Loading large models and decoding one window can take minutes on a slow laptop.
pub const STALL: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Progress {
    pub stage: String,
    pub fraction: f64,
    pub eta: Option<f64>,
}

#[derive(Deserialize)]
struct Heard {
    text: String,
    start: f64,
    end: f64,
    confidence: f32,
    language: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Message {
    Progress(Progress),
    Result {
        #[serde(default)]
        words: Vec<Heard>,
    },
    Error { message: String, action: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Request {
    pub names: Vec<String>,
}

fn failed(message: impl Into<String>, action: impl Into<String>) -> AppError {
    AppError::new(ErrorKind::Transcription, message, action)
}

pub fn cancelled() -> AppError {
    AppError::new(ErrorKind::Cancelled, "Cancelled.", "Start again when you're ready.")
}

/// Kills the process, and anything it started, when this is dropped or the app dies.
pub(crate) struct Guard {
    pub(crate) child: Child,
    #[cfg(windows)]
    _job: Option<win32job::Job>,
}

impl Guard {
    pub(crate) fn new(child: Child) -> Self {
        #[cfg(windows)]
        let job = {
            use std::os::windows::io::AsRawHandle;
            let mut limits = win32job::ExtendedLimitInfo::new();
            limits.limit_kill_on_job_close();
            win32job::Job::create_with_limit_info(&limits).ok().filter(|job| job.assign_process(child.as_raw_handle() as isize).is_ok())
        };
        Self { child, #[cfg(windows)] _job: job }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn run(mut command: Command, stall: Duration, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<Vec<Word>> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    crate::tools::hide_window(&mut command);
    let child = command.spawn().map_err(|_| AppError::new(ErrorKind::ToolMissing, "The transcriber couldn't be started.", "Reinstall SubtitleIN."))?;
    let mut guard = Guard::new(child);
    let stdout = guard.child.stdout.take().expect("piped");
    let mut stderr = guard.child.stderr.take().expect("piped");
    // Drained so a chatty library can't fill the pipe and hang the process.
    std::thread::spawn(move || {
        let mut sink = [0u8; 4096];
        while stderr.read(&mut sink).is_ok_and(|n| n > 0) {}
    });
    let (send, receive) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(std::result::Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let mut heard_at = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(cancelled());
        }
        match receive.recv_timeout(Duration::from_millis(100)) {
            Ok(line) => {
                heard_at = Instant::now();
                match serde_json::from_str::<Message>(&line) {
                    Ok(Message::Progress(p)) => progress(&p),
                    Ok(Message::Result { words }) => {
                        return Ok(words
                            .into_iter()
                            .map(|w| Word { confidence: w.confidence, language: w.language, ..Word::new(&w.text, w.start, w.end) })
                            .collect())
                    }
                    Ok(Message::Error { message, action }) => return Err(failed(message, action)),
                    Err(_) => {} // stray library output
                }
            }
            Err(RecvTimeoutError::Timeout) if heard_at.elapsed() < stall => {}
            Err(RecvTimeoutError::Timeout) => return Err(failed("Transcription stopped making progress.", "Close other programs, then try again.")),
            Err(RecvTimeoutError::Disconnected) => return Err(failed("The transcriber stopped unexpectedly.", "Close other programs to free memory, then try again.")),
        }
    }
}

/// Where Python and a sidecar script are: beside the installed app, else in the checkout.
pub(crate) fn sidecar_script(name: &str) -> Result<(PathBuf, PathBuf)> {
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sidecar");
    let candidates = beside
        .into_iter()
        .map(|d| (d.join("sidecar/python/python.exe"), d.join("sidecar").join(name)))
        .chain([(checkout.join(".venv/Scripts/python.exe"), checkout.join(name))]);
    for (python, script) in candidates {
        if python.is_file() && script.is_file() {
            return Ok((python, script));
        }
    }
    Err(AppError::new(ErrorKind::ToolMissing, "The transcriber is missing.", "Reinstall SubtitleIN."))
}

fn sidecar() -> Result<(PathBuf, PathBuf)> {
    sidecar_script("transcribe.py")
}

/// Running from a developer's checkout, with its own Python, rather than an installed copy.
pub(crate) fn from_checkout() -> bool {
    sidecar().is_ok_and(|(python, _)| !std::env::current_exe().ok().and_then(|e| e.parent().map(|d| python.starts_with(d))).unwrap_or(false))
}

/// Pulls the sound out of the video as the transcriber wants it.
/// The sound as 16 kHz mono.
fn extract_audio(video: &Path, to: &Path) -> Result<()> {
    let mut command = crate::tools::command("ffmpeg")?;
    command.args(["-v", "error", "-y"]);
    let ok = command
        .arg("-i")
        .arg(video)
        .args(["-vn", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"])
        .arg(to)
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    ok.then_some(()).ok_or_else(|| failed("The sound couldn't be read from this video.", "Check that the export has an audio track, then try again."))
}

/// Room the sound of `duration` seconds takes as 16 kHz mono, plus the transcriber's own files.
fn space_needed(duration: f64) -> u64 {
    (duration.max(0.0) * 32_000.0) as u64 + 50_000_000
}

fn amount(bytes: u64) -> String {
    if bytes < 1_000_000_000 {
        format!("{} MB", bytes.div_ceil(1_000_000))
    } else {
        format!("{:.1} GB", bytes as f64 / 1e9)
    }
}

/// The whole video, `duration` seconds long.
pub fn video(video: &Path, duration: f64, request: &Request, work: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<Vec<Word>> {
    let (python, script) = sidecar()?;
    if !crate::models::status().ready {
        let action = if from_checkout() { "Run `npm run models` in the project folder, then try again." } else { "Download it from the start screen, then try again." };
        return Err(AppError::new(ErrorKind::ToolMissing, "The speech model isn't downloaded yet.", action));
    }
    std::fs::create_dir_all(work).map_err(|e| failed(format!("A working folder couldn't be made ({e})."), "Check that your disk isn't full."))?;
    let needed = space_needed(duration);
    if fs4::available_space(work).is_ok_and(|free| free < needed) {
        return Err(AppError::new(
            ErrorKind::DiskSpace,
            format!("There isn't enough free space to transcribe: about {} is needed.", amount(needed)),
            "Free some space on your system drive, then try again.",
        ));
    }
    progress(&Progress { stage: "preparing".into(), fraction: 0.0, eta: None });
    let audio = work.join("audio.wav");
    extract_audio(video, &audio)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(cancelled());
    }
    let mut command = Command::new(python);
    command.arg("-u").arg(script).arg("--audio").arg(&audio);
    command.env("PYTHONUTF8", "1").env("PYTHONDONTWRITEBYTECODE", "1");
    if let Some(models) = crate::models::ready_folder() {
        command.env("SUBTITLEIN_MODELS", models);
    }
    let names = work.join("names.txt");
    if !request.names.is_empty() {
        std::fs::write(&names, request.names.join("\n")).map_err(|e| failed(format!("The names list couldn't be written ({e})."), "Check that your disk isn't full."))?;
        command.arg("--names").arg(&names);
    }
    let words = run(command, STALL, cancel, progress).map(|words| crate::names::correct(words, &request.names));
    let _ = std::fs::remove_file(&audio);
    words
}
