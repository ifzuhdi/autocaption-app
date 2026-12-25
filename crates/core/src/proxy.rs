//! A lighter copy to preview videos that are too heavy or that the app can't play. Export and
//! transcription always read the original.
use crate::error::{AppError, ErrorKind, Result};
use crate::media::MediaInfo;
use crate::transcribe::{cancelled, Progress};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// How many copies are kept; the least recently used are removed first.
pub const KEEP: usize = 5;

pub fn needed(media: &MediaInfo) -> bool {
    !media.playable || media.width.min(media.height) >= 2160
}

/// A name that changes when the video does.
fn place(video: &Path, cache: &Path) -> PathBuf {
    let meta = std::fs::metadata(video).ok();
    let changed = meta.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    let identity = format!("{}|{}|{changed}", video.display(), meta.map_or(0, |m| m.len()));
    let hash = identity.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    cache.join(format!("{hash:016x}.mp4"))
}

fn touch(file: &Path) {
    if let Ok(f) = std::fs::File::options().write(true).open(file) {
        let _ = f.set_modified(SystemTime::now());
    }
}

pub fn existing(video: &Path, cache: &Path) -> Option<PathBuf> {
    let copy = place(video, cache);
    copy.is_file().then(|| {
        touch(&copy);
        copy
    })
}

/// Removes all but the newest copies from the app's own cache folder.
fn prune(cache: &Path) {
    let Ok(entries) = std::fs::read_dir(cache) else { return };
    let mut copies: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "mp4"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    copies.sort_by_key(|c| std::cmp::Reverse(c.0));
    for (_, old) in copies.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(old);
    }
}

fn failed(message: impl Into<String>) -> AppError {
    AppError::new(ErrorKind::Unsupported, message, "Export the video from DaVinci as H.264 MP4 and open that file.")
}

pub fn make(video: &Path, media: &MediaInfo, cache: &Path, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<PathBuf> {
    if let Some(copy) = existing(video, cache) {
        return Ok(copy);
    }
    std::fs::create_dir_all(cache).map_err(|e| failed(format!("A folder for the preview couldn't be made ({e}).")))?;
    if cancel.load(Ordering::Relaxed) {
        return Err(cancelled());
    }
    // About 5 Mbit/s at this size.
    let needed = (media.duration * 650_000.0) as u64 + 50_000_000;
    if fs4::available_space(cache).is_ok_and(|free| free < needed) {
        return Err(AppError::new(ErrorKind::DiskSpace, format!("There isn't enough free space for the preview: about {} MB is needed.", needed / 1_000_000), "Free some space on your system drive."));
    }
    let copy = place(video, cache);
    let partial = copy.with_extension("part");
    let mut command = crate::tools::command("ffmpeg")?;
    command
        .args(["-v", "error", "-nostdin", "-y", "-i"])
        .arg(video)
        .args(["-map", "0:v:0", "-map", "0:a:0?"])
        .args(["-vf", "scale='if(gt(iw,ih),-2,min(720,iw))':'if(gt(iw,ih),min(720,ih),-2)'", "-fps_mode", "passthrough"])
        .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "23", "-g", "30", "-pix_fmt", "yuv420p"])
        .args(["-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart", "-f", "mp4", "-progress", "pipe:1"])
        .arg(&partial)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|_| AppError::new(ErrorKind::ToolMissing, "The preview couldn't be made.", "Reinstall SubtitleIN."))?;
    let started = Instant::now();
    for line in BufReader::new(child.stdout.take().expect("piped")).lines().map_while(std::result::Result::ok) {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&partial);
            return Err(cancelled());
        }
        if let Some(done) = line.strip_prefix("out_time_us=").and_then(|v| v.parse::<f64>().ok()) {
            let fraction = (done / 1_000_000.0 / media.duration.max(0.001)).clamp(0.0, 1.0);
            let eta = (fraction > 0.02).then(|| started.elapsed().as_secs_f64() * (1.0 - fraction) / fraction);
            progress(&Progress { stage: "preview".into(), fraction, eta });
        }
    }
    let finished = child.wait().is_ok_and(|s| s.success()) && std::fs::rename(&partial, &copy).is_ok();
    if !finished {
        let _ = std::fs::remove_file(&partial);
        return Err(failed("This video couldn't be converted for preview."));
    }
    touch(&copy);
    prune(cache);
    Ok(copy)
}
