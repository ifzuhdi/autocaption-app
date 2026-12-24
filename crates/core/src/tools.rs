//! Finds the FFmpeg and libass files. The installed app keeps them in `ffmpeg/` beside
//! the program; a development checkout uses MSYS2.
use crate::error::{AppError, ErrorKind, Result};
use std::path::PathBuf;
use std::process::Command;

pub fn ffmpeg_dir() -> Result<PathBuf> {
    let beside_exe = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("ffmpeg")));
    [std::env::var_os("SUBTITLEIN_FFMPEG_DIR").map(PathBuf::from), beside_exe, Some(PathBuf::from("C:/msys64/ucrt64/bin"))]
        .into_iter()
        .flatten()
        .find(|d| d.join("ffmpeg.exe").is_file())
        .ok_or_else(|| AppError::new(ErrorKind::ToolMissing, "The video tools are missing.", "Reinstall SubtitleIN."))
}

/// A command for a bundled tool, with its DLL folder first on the path and no console window.
pub fn command(tool: &str) -> Result<Command> {
    let dir = ffmpeg_dir()?;
    let mut c = Command::new(dir.join(format!("{tool}.exe")));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut parts = vec![dir];
    parts.extend(std::env::split_paths(&path));
    if let Ok(joined) = std::env::join_paths(parts) {
        c.env("PATH", joined);
    }
    hide_window(&mut c);
    Ok(c)
}

/// No console window flashes up for a helper tool.
pub fn hide_window(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000);
}
