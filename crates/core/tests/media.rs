mod common;
use autocaption_core::{error::ErrorKind, media::probe};
use common::make_video;

#[test]
fn horizontal_and_vertical_are_detected() {
    let d = tempfile::tempdir().unwrap();
    let h = probe(&make_video(d.path(), "h.mp4", "320x180", &[])).unwrap();
    assert_eq!((h.width, h.height, h.vertical), (320, 180, false));
    assert_eq!(h.fps, "25/1");
    assert!((h.duration - 2.0).abs() < 0.1);
    assert_eq!(h.video_codec, "h264");
    assert_eq!(h.audio_codec.as_deref(), Some("aac"));
    let v = probe(&make_video(d.path(), "v.mp4", "180x320", &[])).unwrap();
    assert!(v.vertical);
}

#[test]
fn rotation_metadata_swaps_the_sides() {
    let d = tempfile::tempdir().unwrap();
    let flat = make_video(d.path(), "flat.mp4", "320x180", &[]);
    let turned = d.path().join("turned.mp4");
    let ok = autocaption_core::tools::command("ffmpeg").unwrap()
        .args(["-v", "error", "-y", "-display_rotation", "90", "-i"]).arg(&flat).args(["-c", "copy"]).arg(&turned)
        .status().unwrap().success();
    assert!(ok);
    let m = probe(&turned).unwrap();
    assert_eq!((m.width, m.height, m.vertical), (180, 320, true));
}

#[test]
fn missing_and_corrupt_files_say_what_to_do() {
    let d = tempfile::tempdir().unwrap();
    let missing = probe(&d.path().join("none.mp4")).unwrap_err();
    assert_eq!(missing.kind, ErrorKind::FileMissing);
    let bad = d.path().join("bad.mp4");
    std::fs::write(&bad, b"not a video").unwrap();
    let corrupt = probe(&bad).unwrap_err();
    assert_eq!(corrupt.kind, ErrorKind::NotAVideo);
    assert!(!corrupt.message.is_empty() && !corrupt.action.is_empty());
}
