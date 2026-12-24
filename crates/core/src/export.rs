//! Burns the captions into a new MP4 with FFmpeg. The original is only ever read, and a
//! file appears under the chosen name only when the export succeeded.
use crate::error::{AppError, ErrorKind, Result};
use crate::media::MediaInfo;
use crate::transcribe::Progress;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    /// Source resolution, visually lossless.
    #[default]
    Best,
    /// The source size at YouTube's recommended bitrate.
    Youtube,
    /// 1080 wide, sized for Instagram.
    Instagram,
    /// Exactly lossless; used to check that the export matches the preview.
    Lossless,
}

pub struct Job {
    pub video: PathBuf,
    pub output: PathBuf,
    pub preset: Preset,
    pub media: MediaInfo,
    /// The ASS document to burn in.
    pub document: String,
    /// The owner agreed to replace an existing file.
    pub overwrite: bool,
}

fn failed(message: impl Into<String>, action: impl Into<String>) -> AppError {
    AppError::new(ErrorKind::Export, message, action)
}

/// The source's name with `_captioned`, beside it.
pub fn default_output(video: &Path, extension: &str) -> PathBuf {
    let mut name = video.file_stem().unwrap_or_default().to_os_string();
    name.push(format!("_captioned.{extension}"));
    video.with_file_name(name)
}

/// Things worth knowing before exporting this video.
pub fn warnings(media: &MediaInfo) -> Vec<String> {
    let mut out = Vec::new();
    if matches!(media.color_transfer.as_str(), "smpte2084" | "arib-std-b67") {
        out.push("This video is HDR. The export is standard H.264, so its colours will look flat. Export a standard (Rec.709) version from DaVinci for true colours.".into());
    } else if media.pix_fmt.contains("10") || media.pix_fmt.contains("12") {
        out.push("This video has 10-bit colour. The export is 8-bit, so smooth gradients may band slightly.".into());
    }
    out
}

fn rate(fps: &str) -> f64 {
    let mut parts = fps.split('/').map(|p| p.parse::<f64>().unwrap_or(0.0));
    let top = parts.next().unwrap_or(0.0);
    top / parts.next().filter(|d| *d > 0.0).unwrap_or(1.0)
}

/// YouTube's recommended SDR upload bitrate, by the shorter side and frame rate.
pub fn youtube_mbps(media: &MediaInfo) -> f64 {
    let high = rate(&media.fps) > 31.0;
    let (standard, fast) = match media.width.min(media.height) {
        2000.. => (40.0, 60.0),
        1300.. => (16.0, 24.0),
        900.. => (8.0, 12.0),
        600.. => (5.0, 7.5),
        420.. => (2.5, 4.0),
        _ => (1.0, 1.5),
    };
    if high { fast } else { standard }
}

/// What to know before exporting with this preset.
pub fn warnings_for(media: &MediaInfo, preset: Preset) -> Vec<String> {
    let mut out = warnings(media);
    if preset == Preset::Instagram {
        if media.duration > 15.0 * 60.0 {
            out.push("This video is longer than 15 minutes, which Instagram won't accept as a reel.".into());
        }
        let shape = f64::from(media.width) / f64::from(media.height.max(1));
        if shape > 1.91 {
            out.push("This video is too wide for Instagram (more than 1.91:1), so Instagram will crop it.".into());
        } else if shape < 9.0 / 16.0 - 0.01 {
            out.push("This video is taller than 9:16, so Instagram will crop it.".into());
        }
    }
    out
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Whether the Intel hardware encoder actually works here.
fn quick_sync() -> bool {
    static WORKS: OnceLock<bool> = OnceLock::new();
    *WORKS.get_or_init(|| {
        crate::tools::command("ffmpeg").is_ok_and(|mut c| {
            c.args(["-v", "error", "-f", "lavfi", "-i", "color=s=320x240:d=0.1", "-c:v", "h264_qsv", "-f", "null", "-"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        })
    })
}

fn video_args(preset: Preset, hardware: bool, media: &MediaInfo) -> Vec<String> {
    let target = match preset {
        Preset::Youtube => Some(youtube_mbps(media)),
        Preset::Instagram => Some(10.0),
        _ => None,
    };
    if let Some(mbps) = target {
        let encoder: &[&str] = if hardware { &["-c:v", "h264_qsv", "-preset", "slower", "-pix_fmt", "nv12"] } else { &["-c:v", "libx264", "-preset", "medium", "-pix_fmt", "yuv420p"] };
        let mut args: Vec<String> = encoder.iter().map(|a| a.to_string()).collect();
        let k = |v: f64| format!("{}k", (v * 1000.0).round() as u64);
        args.extend(["-profile:v".into(), "high".into(), "-b:v".into(), k(mbps), "-maxrate".into(), k(mbps * 1.5), "-bufsize".into(), k(mbps * 2.0)]);
        return args;
    }
    let fixed: Vec<&str> = match (preset, hardware) {
        (Preset::Lossless, _) => vec!["-c:v", "libx264", "-preset", "ultrafast", "-qp", "0", "-pix_fmt", "yuv444p"],
        (Preset::Best, true) => vec!["-c:v", "h264_qsv", "-preset", "slower", "-global_quality", "18", "-pix_fmt", "nv12"],
        _ => vec!["-c:v", "libx264", "-preset", "medium", "-crf", "17", "-pix_fmt", "yuv420p"],
    };
    fixed.into_iter().map(String::from).collect()
}

/// A generous guess at the size of the export, in bytes.
fn expected_size(media: &MediaInfo, preset: Preset) -> u64 {
    let pixels = f64::from(media.width * media.height);
    let per_second = match preset {
        Preset::Lossless => pixels * 30.0,
        Preset::Best => pixels * 30.0 * 0.4 / 8.0,
        Preset::Youtube => youtube_mbps(media) * 1_500_000.0 / 8.0,
        Preset::Instagram => 15_000_000.0 / 8.0,
    };
    (per_second * media.duration) as u64 + 50_000_000
}

/// The file the export writes into until it is finished.
pub fn partial_for(output: &Path) -> PathBuf {
    let mut partial = output.as_os_str().to_owned();
    partial.push(PARTIAL);
    PathBuf::from(partial)
}

const PARTIAL: &str = ".part.mp4";

/// Like [`run`], with the partial file's path kept in `record` while it runs, so that
/// [`clean_up`] can remove it if the app is killed half way.
pub fn run_recorded(job: &Job, record: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<()> {
    if let Some(folder) = record.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let _ = std::fs::write(record, partial_for(&job.output).to_string_lossy().as_bytes());
    let result = run(job, cancel, progress);
    let _ = std::fs::remove_file(record);
    result
}

/// Removes a partial export left on record by an app that didn't finish, then the record.
/// Only a file ending in the partial suffix is ever removed.
pub fn clean_up(record: &Path) {
    if let Ok(text) = std::fs::read_to_string(record) {
        let partial = Path::new(text.trim());
        if partial.to_string_lossy().ends_with(PARTIAL) {
            let _ = std::fs::remove_file(partial);
        }
        let _ = std::fs::remove_file(record);
    }
}

pub fn run(job: &Job, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<()> {
    if same_file(&job.video, &job.output) {
        return Err(failed("That would overwrite the original video.", "Choose another name or folder."));
    }
    if job.output.exists() && !job.overwrite {
        return Err(failed("A file with that name already exists.", "Choose another name, or agree to replace it."));
    }
    let folder = job.output.parent().filter(|p| p.is_dir()).ok_or_else(|| failed("That folder doesn't exist.", "Choose another folder."))?;
    let needed = expected_size(&job.media, job.preset);
    if fs4::available_space(folder).is_ok_and(|free| free < needed) {
        return Err(AppError::new(
            ErrorKind::DiskSpace,
            format!("There isn't enough free space: about {} MB is needed.", needed / 1_000_000),
            "Free some space or choose a folder on another drive.",
        ));
    }
    let work = tempfile::tempdir().map_err(|e| failed(format!("A working folder couldn't be made ({e})."), "Check that your disk isn't full."))?;
    std::fs::write(work.path().join("captions.ass"), &job.document).map_err(|e| failed(format!("The captions couldn't be written ({e})."), "Check that your disk isn't full."))?;
    let partial = partial_for(&job.output);

    let hardware = job.preset != Preset::Lossless && quick_sync();
    let mut result = encode(job, work.path(), &partial, hardware, cancel, progress);
    // The hardware encoder can refuse a size or format that software handles.
    if hardware && result.as_ref().is_err_and(|e| e.kind == ErrorKind::Export) {
        result = encode(job, work.path(), &partial, false, cancel, progress);
    }
    let result = result.and_then(|()| std::fs::rename(&partial, &job.output).map_err(|e| failed(format!("The finished file couldn't be named ({e})."), "Close any program that has the old file open, then export again.")));
    if result.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    result
}

fn encode(job: &Job, work: &Path, partial: &Path, hardware: bool, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<()> {
    if cancel.load(Ordering::Relaxed) {
        return Err(crate::transcribe::cancelled());
    }
    let media = &job.media;
    let matrix = match media.color_space.as_str() {
        "" | "unknown" if media.width.max(media.height) >= 1280 => "bt709",
        "" | "unknown" => "smpte170m",
        other => other,
    };
    let range = if media.color_range == "pc" { "pc" } else { "tv" };
    // Tagging the frames first makes libass convert its colours with the video's own matrix.
    // The lossless check draws at full colour resolution, so 4:2:0 doesn't blur the comparison.
    let full = if job.preset == Preset::Lossless { "format=yuv444p," } else { "" };
    // Captions are drawn at the source size first, so they look as previewed, then resized.
    let resize = if job.preset == Preset::Instagram { ",scale=1080:-2:flags=lanczos" } else { "" };
    let filter = format!("setparams=colorspace={matrix}:range={range},{full}ass=captions.ass{resize}");
    let mut command = crate::tools::command("ffmpeg")?;
    command
        .current_dir(work)
        .args(["-v", "error", "-nostdin", "-y", "-i"])
        .arg(absolute(&job.video))
        .args(["-map", "0:v:0", "-map", "0:a?", "-vf", &filter, "-fps_mode", "passthrough"])
        .args(video_args(job.preset, hardware, media))
        .args(["-colorspace", matrix, "-color_range", range]);
    match media.audio_codec.as_deref() {
        // Instagram wants 48 kHz at most, so only its preset re-encodes AAC.
        Some("aac") if job.preset != Preset::Instagram => command.args(["-c:a", "copy"]),
        _ => command.args(["-c:a", "aac", "-b:a", "320k"]),
    };
    command.args(["-movflags", "+faststart", "-progress", "pipe:1"]).arg(absolute(partial));
    command.stdout(Stdio::piped()).stderr(Stdio::piped()).stdin(Stdio::null());
    let child = command.spawn().map_err(|_| AppError::new(ErrorKind::ToolMissing, "The video exporter couldn't be started.", "Reinstall SubtitleIN."))?;
    // FFmpeg goes when the app goes, even if the app is killed.
    let mut guard = crate::transcribe::Guard::new(child);
    let child = &mut guard.child;
    let stdout = child.stdout.take().expect("piped");
    let mut stderr = child.stderr.take().expect("piped");
    let errors = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    // Progress is read on its own thread, so a cancel is noticed at once, not at the next line.
    let (lines, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(std::result::Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    let started = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(crate::transcribe::cancelled());
        }
        match heard.recv_timeout(std::time::Duration::from_millis(50)) {
            Ok(line) => {
                if let Some(done) = line.strip_prefix("out_time_us=").and_then(|v| v.parse::<f64>().ok()) {
                    let fraction = (done / 1_000_000.0 / media.duration.max(0.001)).clamp(0.0, 1.0);
                    let eta = (fraction > 0.02).then(|| started.elapsed().as_secs_f64() * (1.0 - fraction) / fraction);
                    progress(&Progress { stage: "exporting".into(), fraction, eta });
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = child.wait().map_err(|_| failed("The export stopped unexpectedly.", "Try again."))?;
    if !status.success() {
        let why = errors.join().unwrap_or_default();
        let why = why.lines().last().unwrap_or("unknown reason");
        return Err(failed(format!("The export failed: {why}"), "Check that the video still plays and the disk isn't full, then try again."));
    }
    progress(&Progress { stage: "exporting".into(), fraction: 1.0, eta: Some(0.0) });
    Ok(())
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}
