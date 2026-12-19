mod common;
use autocaption_core::export::{self, Job, Preset};
use autocaption_core::media::{probe, MediaInfo};
use common::make_video;
use std::sync::atomic::AtomicBool;

fn media(width: u32, height: u32, fps: &str, duration: f64) -> MediaInfo {
    let d = tempfile::tempdir().unwrap();
    let mut m = probe(&make_video(d.path(), "a.mp4", "320x180", &[])).unwrap();
    (m.width, m.height, m.fps, m.duration) = (width, height, fps.into(), duration);
    m
}

#[test]
fn youtube_follows_the_published_bitrates() {
    for (w, h, fps, mbps) in [(1920, 1080, "25/1", 8.0), (1080, 1920, "60/1", 12.0), (3840, 2160, "30000/1001", 40.0), (2560, 1440, "50/1", 24.0), (1280, 720, "24/1", 5.0)] {
        assert_eq!(export::youtube_mbps(&media(w, h, fps, 10.0)), mbps, "{w}x{h} {fps}");
    }
}

#[test]
fn instagram_explains_what_it_would_refuse() {
    assert!(export::warnings_for(&media(1080, 1920, "30/1", 60.0), Preset::Instagram).is_empty());
    assert!(export::warnings_for(&media(1080, 1920, "30/1", 1200.0), Preset::Instagram).iter().any(|w| w.contains("15 minutes")));
    assert!(export::warnings_for(&media(2560, 1080, "30/1", 60.0), Preset::Instagram).iter().any(|w| w.contains("wide")));
    assert!(export::warnings_for(&media(2560, 1080, "30/1", 60.0), Preset::Best).is_empty());
}

#[test]
fn instagram_is_1080_wide_and_every_preset_keeps_the_rate_and_makes_aac() {
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mov", "720x1280", &["-c:a", "pcm_s16le"]);
    let media = probe(&video).unwrap();
    for (preset, width) in [(Preset::Instagram, 1080), (Preset::Youtube, 720)] {
        let out = d.path().join(format!("{preset:?}.mp4"));
        let job = Job { video: video.clone(), output: out.clone(), preset, media: media.clone(), document: String::from("[Script Info]\nScriptType: v4.00+\n"), overwrite: false };
        export::run(&job, &AtomicBool::new(false), &mut |_| {}).unwrap();
        let made = probe(&out).unwrap();
        assert_eq!((made.width, made.fps.as_str(), made.audio_codec.as_deref()), (width, media.fps.as_str(), Some("aac")), "{preset:?}");
        assert!((made.duration - media.duration).abs() < 0.1);
    }
}
