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
    Result { words: Vec<Heard> },
    Error { message: String, action: String },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Request {
    pub language: String,
    pub model: String,
    pub names: Vec<String>,
}

fn failed(message: impl Into<String>, action: impl Into<String>) -> AppError {
    AppError::new(ErrorKind::Transcription, message, action)
}

pub fn cancelled() -> AppError {
    AppError::new(ErrorKind::Cancelled, "Cancelled.", "Start again when you're ready.")
}

/// Kills the process, and anything it started, when this is dropped or the app dies.
struct Guard {
    child: Child,
    #[cfg(windows)]
    _job: Option<win32job::Job>,
}

impl Guard {
    fn new(child: Child) -> Self {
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
    let child = command.spawn().map_err(|_| AppError::new(ErrorKind::ToolMissing, "The transcriber couldn't be started.", "Reinstall Autocaption."))?;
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
            Err(RecvTimeoutError::Timeout) => return Err(failed("Transcription stopped making progress.", "Try again, or choose the fast draft model.")),
            Err(RecvTimeoutError::Disconnected) => return Err(failed("The transcriber stopped unexpectedly.", "Close other programs to free memory, then try again.")),
        }
    }
}

/// Where Python and the transcriber are: beside the installed app, else in the checkout.
fn sidecar() -> Result<(PathBuf, PathBuf)> {
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sidecar");
    let candidates = beside
        .into_iter()
        .map(|d| (d.join("sidecar/python/python.exe"), d.join("sidecar/transcribe.py")))
        .chain([(checkout.join(".venv/Scripts/python.exe"), checkout.join("transcribe.py"))]);
    for (python, script) in candidates {
        if python.is_file() && script.is_file() {
            return Ok((python, script));
        }
    }
    Err(AppError::new(ErrorKind::ToolMissing, "The transcriber is missing.", "Reinstall Autocaption."))
}

/// The models folder shipped beside the installed app, when there is one.
fn models() -> Option<PathBuf> {
    let beside = std::env::current_exe().ok()?.parent()?.join("models");
    beside.is_dir().then_some(beside)
}

/// Pulls the sound out of the video as the transcriber wants it.
/// The sound as 16 kHz mono; `part` is a start and end in seconds, or all of it.
fn extract_audio(video: &Path, to: &Path, part: Option<(f64, f64)>) -> Result<()> {
    let mut command = crate::tools::command("ffmpeg")?;
    command.args(["-v", "error", "-y"]);
    if let Some((from, until)) = part {
        command.args(["-ss", &format!("{from:.3}"), "-t", &format!("{:.3}", until - from)]);
    }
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

/// The whole video.
pub fn video(video: &Path, request: &Request, work: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<Vec<Word>> {
    listen(video, None, request, work, cancel, progress)
}

/// Only the stretch from `from` to `to` seconds; word times are the video's own.
pub fn range(video: &Path, from: f64, to: f64, request: &Request, work: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<Vec<Word>> {
    const AROUND: f64 = 0.2;
    let begin = (from - AROUND).max(0.0);
    let mut words = listen(video, Some((begin, to + AROUND)), request, work, cancel, progress)?;
    for w in &mut words {
        w.start += begin;
        w.end += begin;
    }
    // The extra audio around the edges may hold the neighbours' words.
    words.retain(|w| (from..to).contains(&((w.start + w.end) / 2.0)));
    for w in &mut words {
        w.start = w.start.max(from);
        w.end = w.end.min(to);
    }
    Ok(words)
}

fn listen(video: &Path, part: Option<(f64, f64)>, request: &Request, work: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<Vec<Word>> {
    let (python, script) = sidecar()?;
    // An installed copy carries its own models; say plainly if they didn't arrive whole.
    if let Some(folder) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        if python.starts_with(&folder) {
            crate::models::check(&folder.join("models"))?;
        }
    }
    std::fs::create_dir_all(work).map_err(|e| failed(format!("A working folder couldn't be made ({e})."), "Check that your disk isn't full."))?;
    progress(&Progress { stage: "preparing".into(), fraction: 0.0, eta: None });
    let audio = work.join("audio.wav");
    extract_audio(video, &audio, part)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(cancelled());
    }
    let mut command = Command::new(python);
    command.arg("-u").arg(script).arg("--audio").arg(&audio).args(["--language", &request.language, "--model", &request.model]);
    command.env("PYTHONUTF8", "1").env("PYTHONDONTWRITEBYTECODE", "1");
    if let Some(models) = models() {
        command.env("AUTOCAPTION_MODELS", models);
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
