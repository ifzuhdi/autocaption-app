//! Transcribing first writes the video's sound to disk, so it checks the free space before it starts.
mod common;
use common::{make_video, need_models};
use subtitlein_core::error::ErrorKind;
use subtitlein_core::transcribe::{self, Request};

#[test]
fn with_too_little_space_nothing_starts_and_the_message_says_how_much_is_needed() {
    need_models();
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mp4", "320x180", &[]);
    let work = d.path().join("work");
    let mut stages = Vec::new();
    // Ten million hours of sound need far more room than any disk has.
    let e = transcribe::video(&video, 3.6e10, &Request::default(), &work, &Default::default(), &mut |p| stages.push(p.stage.clone())).unwrap_err();
    assert_eq!(e.kind, ErrorKind::DiskSpace);
    assert!(e.message.contains("GB is needed"), "{}", e.message);
    assert!(stages.is_empty() && !work.join("audio.wav").exists());
}

#[test]
fn a_video_without_sound_still_gets_the_audio_message() {
    need_models();
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mp4", "320x180", &["-an"]);
    let e = transcribe::video(&video, 2.0, &Request::default(), &d.path().join("work"), &Default::default(), &mut |_| {}).unwrap_err();
    assert!(e.message.contains("sound couldn't be read"), "{}", e.message);
    assert!(e.action.contains("audio track"), "{}", e.action);
}
