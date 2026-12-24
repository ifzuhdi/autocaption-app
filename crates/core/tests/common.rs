#![allow(dead_code)]
use std::path::{Path, PathBuf};

/// Tests that run the real transcriber need the pinned models in the project's `models` folder.
pub fn need_models() {
    assert!(subtitlein_core::models::status().ready, "The speech models are missing. Run `npm run models` first.");
}

/// Makes a small real video with FFmpeg.
pub fn make_video(dir: &Path, name: &str, size: &str, extra: &[&str]) -> PathBuf {
    let out = dir.join(name);
    let status = subtitlein_core::tools::command("ffmpeg")
        .unwrap()
        .args(["-v", "error", "-y", "-f", "lavfi", "-i", &format!("testsrc2=s={size}:r=25:d=2"), "-f", "lavfi", "-i", "sine=f=440:d=2"])
        .args(["-pix_fmt", "yuv420p", "-c:v", "libx264", "-c:a", "aac", "-shortest"])
        .args(extra)
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success());
    out
}
