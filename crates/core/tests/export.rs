mod common;
mod words;
use subtitlein_core::error::ErrorKind;
use subtitlein_core::export::{self, Job, Preset};
use subtitlein_core::media::probe;
use subtitlein_core::render::Renderer;
use subtitlein_core::tools::command;
use subtitlein_core::{ass, engine::Mode, style::Style};
use common::make_video;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use words::*;

fn captions(w: u32, h: u32) -> String {
    ass::build(&doc("hello there", Mode::Three).timeline(), &Style::default(), w, h, Mode::Three)
}

fn job(video: &Path, out: &Path, preset: Preset) -> Job {
    let media = probe(video).unwrap();
    Job { video: video.into(), output: out.into(), preset, document: captions(media.width, media.height), media, overwrite: false }
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn export_keeps_rate_length_and_audio_and_leaves_the_original() {
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "my é clip.mp4", "320x180", &[]);
    let before = std::fs::read(&video).unwrap();
    let out = export::default_output(&video, "mp4");
    assert_eq!(out.file_name().unwrap(), "my é clip_captioned.mp4");
    let mut fractions = Vec::new();
    export::run(&job(&video, &out, Preset::Best), &AtomicBool::new(false), &mut |p| fractions.push(p.fraction)).unwrap();
    let (a, b) = (probe(&video).unwrap(), probe(&out).unwrap());
    assert_eq!((b.fps.clone(), b.video_codec.as_str(), b.audio_codec.as_deref()), (a.fps.clone(), "h264", Some("aac")));
    assert!((a.duration - b.duration).abs() < 0.1);
    assert_eq!(std::fs::read(&video).unwrap(), before);
    assert_eq!(files(d.path()).len(), 2);
    assert!(fractions.last().is_some_and(|f| *f > 0.99));
}

#[test]
fn the_original_is_never_the_target_and_existing_files_need_a_yes() {
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mp4", "320x180", &[]);
    let never = AtomicBool::new(false);
    let mut same = job(&video, &video, Preset::Best);
    same.overwrite = true;
    assert_eq!(export::run(&same, &never, &mut |_| {}).unwrap_err().kind, ErrorKind::Export);
    let other = d.path().join("b.mp4");
    std::fs::write(&other, b"keep me").unwrap();
    assert!(export::run(&job(&video, &other, Preset::Best), &never, &mut |_| {}).is_err());
    assert_eq!(std::fs::read(&other).unwrap(), b"keep me");
}

#[test]
fn cancel_and_failure_leave_no_broken_file() {
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mp4", "320x180", &[]);
    let out = d.path().join("out.mp4");
    let e = export::run(&job(&video, &out, Preset::Best), &AtomicBool::new(true), &mut |_| {}).unwrap_err();
    assert_eq!(e.kind, ErrorKind::Cancelled);
    assert_eq!(files(d.path()), ["a.mp4"]);
    let mut broken = job(&video, &out, Preset::Best);
    std::fs::write(&video, b"gone bad").unwrap();
    broken.overwrite = true;
    assert_eq!(export::run(&broken, &AtomicBool::new(false), &mut |_| {}).unwrap_err().kind, ErrorKind::Export);
    assert_eq!(files(d.path()), ["a.mp4"]);
}

#[test]
fn the_preview_matches_a_lossless_export() {
    let d = tempfile::tempdir().unwrap();
    for (w, h) in [(720u32, 1280u32), (1280, 720)] {
        let video = d.path().join(format!("flat{w}.mp4"));
        assert!(command("ffmpeg").unwrap()
            .args(["-v", "error", "-f", "lavfi", "-i", &format!("color=c=0x3A6E5A:s={w}x{h}:r=25:d=1"), "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", "-c:v", "libx264", "-qp", "0", "-colorspace", "bt709"])
            .arg(&video).status().unwrap().success());
        let out = d.path().join(format!("out{w}.mp4"));
        let mut j = job(&video, &out, Preset::Lossless);
        let mut style = Style::default();
        style.box_on = true;
        style.highlight_on = true;
        j.document = ass::build(&doc("hello there", Mode::Three).timeline(), &style, w, h, Mode::Three);
        export::run(&j, &AtomicBool::new(false), &mut |_| {}).unwrap();
        let frame = |p: &Path| command("ffmpeg").unwrap().args(["-v", "error", "-i"]).arg(p)
            .args(["-vf", "select=eq(n\\,10),scale=in_color_matrix=bt709:in_range=tv,format=rgb24", "-frames:v", "1", "-f", "rawvideo", "-"])
            .output().unwrap().stdout;
        let (mut expected, exported) = (frame(&video), frame(&out));
        let mut renderer = Renderer::new(w, h).unwrap();
        renderer.load(&j.document).unwrap();
        let drawn = renderer.render(0.4).frame.expect("a caption");
        for y in 0..drawn.h {
            for x in 0..drawn.w {
                let p = &drawn.rgba[((y * drawn.w + x) * 4) as usize..][..4];
                let a = f32::from(p[3]) / 255.0;
                let at = (((y + drawn.y) * w + x + drawn.x) * 3) as usize;
                for c in 0..3 {
                    expected[at + c] = (f32::from(expected[at + c]) * (1.0 - a) + f32::from(p[c]) * a).round() as u8;
                }
            }
        }
        let worst = expected.iter().zip(&exported).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        assert!(worst <= 8, "{w}x{h}: preview and export differ by {worst}");
    }
}

#[test]
fn an_old_project_with_german_and_indonesian_words_still_exports() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/0.1.5/mixed-languages.json");
    let project: subtitlein_core::project::Project = serde_json::from_slice(&std::fs::read(fixture).unwrap()).unwrap();
    let doc = project.history.unwrap().present;
    let d = tempfile::tempdir().unwrap();
    let video = make_video(d.path(), "a.mp4", "320x180", &[]);
    let media = probe(&video).unwrap();
    let document = ass::build(&doc.timeline(), &doc.style, media.width, media.height, doc.settings.mode);
    assert!(document.contains("Morgen") && document.contains("pagi"));
    let out = d.path().join("a_captioned.mp4");
    let job = Job { video: video.clone(), output: out.clone(), preset: Preset::Best, document, media, overwrite: false };
    export::run(&job, &AtomicBool::new(false), &mut |_| {}).unwrap();
    assert!(probe(&out).unwrap().duration > 0.0);
}
