mod common;
use autocaption_core::error::ErrorKind;
use autocaption_core::media::probe;
use autocaption_core::proxy;
use common::make_video;
use std::sync::atomic::AtomicBool;

#[test]
fn only_heavy_or_unplayable_videos_need_a_copy() {
    let d = tempfile::tempdir().unwrap();
    let small = probe(&make_video(d.path(), "a.mp4", "320x180", &[])).unwrap();
    assert!(!proxy::needed(&small));
    let mut big = small.clone();
    (big.width, big.height) = (2160, 3840);
    assert!(proxy::needed(&big));
    let mut odd = small;
    odd.playable = false;
    assert!(proxy::needed(&odd));
}

#[test]
fn the_copy_plays_in_step_with_the_original_and_is_reused() {
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mov", "1280x720", &["-c:v", "libx265", "-c:a", "pcm_s16le"]);
    let media = probe(&video).unwrap();
    assert!(!media.playable);
    let cache = d.path().join("cache");
    let never = AtomicBool::new(false);
    let copy = proxy::make(&video, &media, &cache, &never, &mut |_| {}).unwrap();
    let made = probe(&copy).unwrap();
    assert!(made.playable);
    assert_eq!(made.fps, media.fps);
    assert!((made.duration - media.duration).abs() < 0.1);
    assert_eq!(proxy::existing(&video, &cache), Some(copy.clone()));
    let first = std::fs::metadata(&copy).unwrap().modified().unwrap();
    assert_eq!(proxy::make(&video, &media, &cache, &never, &mut |_| {}).unwrap(), copy);
    assert!(std::fs::metadata(&copy).unwrap().modified().unwrap() >= first);
}

#[test]
fn a_cancelled_copy_leaves_nothing_behind() {
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mp4", "320x180", &[]);
    let cache = d.path().join("cache");
    let e = proxy::make(&video, &probe(&video).unwrap(), &cache, &AtomicBool::new(true), &mut |_| {}).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Cancelled);
    assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 0);
}

#[test]
fn old_copies_are_cleared_so_they_dont_pile_up() {
    let d = tempfile::tempdir().unwrap();
    let cache = d.path().join("cache");
    let never = AtomicBool::new(false);
    for n in 0..7 {
        let video = make_video(d.path(), &format!("{n}.mp4"), "320x180", &[]);
        proxy::make(&video, &probe(&video).unwrap(), &cache, &never, &mut |_| {}).unwrap();
    }
    assert_eq!(std::fs::read_dir(&cache).unwrap().count(), proxy::KEEP);
}
