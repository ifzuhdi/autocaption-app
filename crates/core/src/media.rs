//! Reads what a video is: its shown size, frame rate, length and codecs.
use crate::error::{AppError, ErrorKind, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MediaInfo {
    /// Size as shown, after any rotation.
    pub width: u32,
    pub height: u32,
    pub vertical: bool,
    /// Exact frame rate as a fraction, such as "30000/1001".
    pub fps: String,
    pub duration: f64,
    pub video_codec: String,
    pub audio_codec: Option<String>,
    pub pix_fmt: String,
    pub color_space: String,
    pub color_range: String,
    pub color_transfer: String,
    /// The built-in web view can play this file directly.
    pub playable: bool,
}

pub fn probe(path: &Path) -> Result<MediaInfo> {
    if !path.is_file() {
        return Err(AppError::new(ErrorKind::FileMissing, format!("The file {} isn't there.", path.display()), "Check that it wasn't moved or deleted, then open it again."));
    }
    let bad = || AppError::new(ErrorKind::NotAVideo, "This file couldn't be read as a video. It may be damaged or unfinished.", "Export it again from DaVinci and open the new file.");
    let out = crate::tools::command("ffprobe")?
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(path)
        .output()
        .map_err(|_| bad())?;
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| bad())?;
    let streams = json["streams"].as_array().ok_or_else(bad)?;
    let video = streams.iter().find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1).ok_or_else(bad)?;
    let text = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
    let (mut width, mut height) = (video["width"].as_u64().ok_or_else(bad)? as u32, video["height"].as_u64().ok_or_else(bad)? as u32);
    let rotation = video["side_data_list"]
        .as_array()
        .and_then(|l| l.iter().find_map(|d| d["rotation"].as_f64()))
        .unwrap_or(0.0);
    if (rotation.abs() as i64) % 180 == 90 {
        std::mem::swap(&mut width, &mut height);
    }
    let duration = text(&json["format"]["duration"]).parse().map_err(|_| bad())?;
    let video_codec = text(&video["codec_name"]);
    let audio_codec = streams.iter().find(|s| s["codec_type"] == "audio").map(|s| text(&s["codec_name"]));
    let pix_fmt = text(&video["pix_fmt"]);
    let container = text(&json["format"]["format_name"]);
    let playable = matches!(video_codec.as_str(), "h264" | "vp8" | "vp9" | "av1")
        && !pix_fmt.contains("10")
        && !pix_fmt.contains("422")
        && !pix_fmt.contains("444")
        && (container.contains("mp4") || container.contains("webm"))
        && audio_codec.as_deref().is_none_or(|a| matches!(a, "aac" | "mp3" | "opus" | "vorbis" | "flac"));
    Ok(MediaInfo {
        width,
        height,
        vertical: height > width,
        fps: text(&video["r_frame_rate"]),
        duration,
        video_codec,
        audio_codec,
        pix_fmt,
        color_space: text(&video["color_space"]),
        color_range: text(&video["color_range"]),
        color_transfer: text(&video["color_transfer"]),
        playable,
    })
}
