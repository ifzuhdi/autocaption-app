//! The project file beside the video, and the recent-videos list. Writes are atomic.
use crate::engine::History;
use crate::error::{AppError, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The project format this version writes. Files from 0.1.x have no number. Any number is opened,
/// a higher one from a later version too, and fields this version doesn't know are skipped.
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Project {
    /// The transcript, captions and undo steps. Empty until the video is transcribed.
    pub history: Option<History>,
    /// Names and terms typed for this video.
    pub names: Vec<String>,
}

pub fn path_for(video: &Path) -> PathBuf {
    let mut name = video.as_os_str().to_owned();
    name.push(".autocaption.json");
    PathBuf::from(name)
}

/// Writes to a temporary file first and swaps it in, so a crash can't corrupt the old one.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temp = path.as_os_str().to_owned();
    temp.push(".tmp");
    let temp = PathBuf::from(temp);
    let mut file = std::fs::File::create(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temp, path)
}

/// The file as written: the format number first, then the project.
#[derive(Serialize)]
struct Saved<'a> {
    format: u32,
    #[serde(flatten)]
    project: &'a Project,
}

pub fn save(video: &Path, project: &Project) -> Result<()> {
    let path = path_for(video);
    serde_json::to_vec(&Saved { format: FORMAT, project })
        .map_err(std::io::Error::from)
        .and_then(|bytes| write_atomic(&path, &bytes))
        .map_err(|e| {
            AppError::new(
                ErrorKind::CannotSave,
                format!("Your changes couldn't be saved next to the video ({e})."),
                "Move the video to a folder you can write to, then open it from there.",
            )
        })
}

pub fn load(video: &Path) -> Result<Option<Project>> {
    let path = path_for(video);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(unreadable(&path, e.to_string())),
    };
    serde_json::from_slice(&bytes).map(Some).map_err(|e| unreadable(&path, e.to_string()))
}

fn unreadable(path: &Path, why: String) -> AppError {
    AppError::new(
        ErrorKind::CannotSave,
        format!("The saved captions couldn't be read ({why})."),
        format!("Rename {} to keep it, then open the video again.", path.display()),
    )
}

#[derive(Debug, Clone, Serialize)]
pub struct RecentVideo {
    pub path: PathBuf,
    pub name: String,
    pub exists: bool,
}

/// Recently opened videos, newest first.
pub struct Recent {
    file: PathBuf,
}

impl Recent {
    pub fn at(file: &Path) -> Self {
        Self { file: file.to_path_buf() }
    }

    fn paths(&self) -> Vec<PathBuf> {
        std::fs::read(&self.file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn add(&mut self, video: &Path) -> Result<()> {
        let mut paths = self.paths();
        paths.retain(|p| p != video);
        paths.insert(0, video.to_path_buf());
        paths.truncate(12);
        let write = || -> std::io::Result<()> {
            if let Some(dir) = self.file.parent() {
                std::fs::create_dir_all(dir)?;
            }
            write_atomic(&self.file, &serde_json::to_vec(&paths)?)
        };
        write().map_err(|e| AppError::new(ErrorKind::CannotSave, format!("The recent videos list couldn't be saved ({e})."), "Check that your user folder isn't full."))
    }

    pub fn entries(&self) -> Vec<RecentVideo> {
        self.paths()
            .into_iter()
            .map(|path| RecentVideo { name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), exists: path.is_file(), path })
            .collect()
    }
}
