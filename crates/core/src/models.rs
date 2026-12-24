//! The speech models: the pinned files, whether all of them are there, and the download.
use crate::error::{AppError, ErrorKind, Result};
use crate::transcribe::Progress;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Where the models are downloaded from, as plain files with no account.
pub const SOURCE: &str = "https://huggingface.co";

#[derive(Debug, Clone, Deserialize)]
pub struct Pinned {
    pub folder: String,
    pub file: String,
    pub bytes: u64,
}

#[derive(Deserialize)]
struct Row {
    folder: String,
    repository: String,
    commit: String,
    file: String,
    bytes: u64,
}

const LIST: &str = include_str!("../../../sidecar/models.json");

fn rows() -> Vec<Row> {
    serde_json::from_str(LIST).expect("sidecar/models.json is valid")
}

/// The 11 files the transcriber needs, with their exact sizes.
pub fn pinned() -> Vec<Pinned> {
    rows().into_iter().map(|r| Pinned { folder: r.folder, file: r.file, bytes: r.bytes }).collect()
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Status {
    pub ready: bool,
    /// Bytes of whole files already there, of half-downloaded ones to continue, and of all of them.
    pub have: u64,
    pub saved: u64,
    pub total: u64,
}

/// Counts the files present with their exact size. Hashing 3.5 GB at every start would be slow;
/// the download checks each file's SHA-256 before it is put in place.
pub fn status_of(folder: &Path, files: &[Pinned]) -> Status {
    let total = files.iter().map(|f| f.bytes).sum();
    let size = |f: &Pinned, end: &str| std::fs::metadata(folder.join(&f.folder).join(format!("{}{end}", f.file))).map(|m| m.len()).ok();
    let have = files.iter().filter(|f| size(f, "") == Some(f.bytes)).map(|f| f.bytes).sum();
    // The downloader starts over a part longer than its file.
    let saved = files.iter().filter(|f| size(f, "") != Some(f.bytes)).filter_map(|f| size(f, ".part").filter(|&n| n <= f.bytes)).sum();
    Status { ready: have == total, have, saved, total }
}

/// Why the rest of the download wouldn't fit in `free` bytes, if it wouldn't.
pub fn short_of_space(status: &Status, free: u64) -> Option<AppError> {
    let needed = status.total - status.have - status.saved;
    let gb = |b: u64| format!("{:.1} GB", b as f64 / 1e9);
    (free < needed).then(|| AppError::new(ErrorKind::DiskSpace, "Not enough disk space", format!("The download needs {} and {} is free. Free {}, then try again.", gb(needed), gb(free), gb(needed - free))))
}

/// The models folder beside the app, where the transcriber looks.
pub fn folder() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("models"))
}

/// Free space on the disk the models go to, when it can be read.
pub fn free_space() -> Option<u64> {
    let folder = folder()?;
    folder.ancestors().find(|f| f.exists()).and_then(|f| fs4::available_space(f).ok())
}

/// A developer's copy finds the pinned models in the download cache of the Python libraries.
fn in_cache() -> bool {
    let Some(home) = std::env::var_os("USERPROFILE") else { return false };
    let hub = Path::new(&home).join(".cache/huggingface/hub");
    rows().iter().all(|r| {
        let file = hub.join(format!("models--{}", r.repository.replace('/', "--"))).join("snapshots").join(&r.commit).join(&r.file);
        std::fs::metadata(file).is_ok_and(|m| m.len() == r.bytes)
    })
}

/// Whether captions can be made: the models folder is whole, or a developer's copy has them cached.
pub fn status() -> Status {
    let files = pinned();
    let mut status = folder().map(|f| status_of(&f, &files)).unwrap_or_else(|| status_of(Path::new(""), &files));
    if !status.ready && crate::transcribe::from_checkout() && in_cache() {
        status = Status { ready: true, have: status.total, saved: 0, total: status.total };
    }
    status
}

/// The folder the transcriber should load from, when it is whole.
pub fn ready_folder() -> Option<PathBuf> {
    folder().filter(|f| status_of(f, &pinned()).ready)
}

/// Fetches whatever is missing into `to` from `source`. Progress stages are "downloading" and
/// "damaged" (a file failed its check and is being fetched again).
pub fn download(to: &Path, source: &str, cancel: &AtomicBool, progress: &mut dyn FnMut(&Progress)) -> Result<()> {
    let (python, script) = crate::transcribe::sidecar_script("download.py")?;
    std::fs::create_dir_all(to).map_err(|e| AppError::new(ErrorKind::CannotSave, format!("The models folder couldn't be made ({e})."), "Check that the disk isn't full, then try again."))?;
    let mut command = Command::new(python);
    command.arg("-u").arg(script).arg("--to").arg(to).arg("--source").arg(source);
    command.env("PYTHONUTF8", "1").env("PYTHONDONTWRITEBYTECODE", "1");
    // A connection that goes quiet is given up by the downloader itself after 30 s.
    crate::transcribe::run(command, Duration::from_secs(120), cancel, progress).map(|_| ())
}
