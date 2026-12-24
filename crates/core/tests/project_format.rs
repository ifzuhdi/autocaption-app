//! Projects carry a format number so later versions can open them safely. The fixtures were
//! saved by 0.1.5, before the number existed.
use serde_json::Value;
use std::path::{Path, PathBuf};
use subtitlein_core::engine::Mode;
use subtitlein_core::project::{self, Project};

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/0.1.5").join(format!("{name}.json"))).unwrap()
}

/// Puts the project file next to a video in a fresh folder, as the app would find it.
fn beside_video(bytes: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let video = d.path().join("clip.mp4");
    std::fs::write(project::path_for(&video), bytes).unwrap();
    (d, video)
}

fn open(bytes: &[u8]) -> Project {
    let (_d, video) = beside_video(bytes);
    project::load(&video).unwrap().expect("a project")
}

fn texts(p: &Project) -> Vec<String> {
    p.history.as_ref().unwrap().present.timeline().into_iter().map(|c| c.text).collect()
}

#[test]
fn an_english_project_from_0_1_5_opens_as_it_was() {
    let p = open(&fixture("english"));
    assert_eq!(texts(&p), ["Today we make coffee with fresh water.", "Then we pour it slowly."]);
    let doc = &p.history.as_ref().unwrap().present;
    assert_eq!(doc.settings.mode, Mode::Sentence);
    assert_eq!(doc.style.font, "Arial");
}

#[test]
fn german_and_indonesian_words_from_0_1_5_keep_their_language() {
    let p = open(&fixture("mixed-languages"));
    let doc = &p.history.as_ref().unwrap().present;
    let langs: Vec<&str> = doc.words.iter().map(|w| w.language.as_str()).collect();
    assert_eq!(langs, ["en", "en", "en", "de", "de", "de", "id", "id", "id"]);
    assert_eq!(doc.settings.mode, Mode::Word);
    assert_eq!(texts(&p).len(), 9);
    assert_eq!(p.names, ["Kaffeehaus"]);
}

#[test]
fn hand_edits_from_0_1_5_are_kept() {
    let p = open(&fixture("hand-edits"));
    let doc = &p.history.as_ref().unwrap().present;
    let shown = texts(&p);
    assert_eq!(shown[0], "Today we brew");
    assert!(shown.iter().any(|t| t == "Enjoy"));
    assert!(shown.iter().any(|t| t.contains("Water")));
    assert!(doc.style.uppercase);
    assert_eq!(doc.captions[0].style.as_ref().unwrap()["color"], "#FFD400");
    assert_eq!(doc.settings.line_chars, 32);
    assert_eq!(doc.settings.pause_threshold, 2.0);
    assert_eq!(p.names, ["Barista", "Kaffeehaus"]);
}

#[test]
fn undo_history_from_0_1_5_still_undoes_and_redoes() {
    let mut p = open(&fixture("undo-history"));
    let history = p.history.as_mut().unwrap();
    assert!(history.can_undo() && history.can_redo());
    let before = history.present.clone();
    assert!(history.redo());
    assert!(history.undo());
    assert_eq!(history.present, before);
    while history.undo() {}
    assert_eq!(texts(&p), ["Today we make", "coffee with fresh", "water.", "Then we pour", "it slowly."]);
}

#[test]
fn a_saved_project_carries_format_1() {
    let d = tempfile::tempdir().unwrap();
    let video = d.path().join("clip.mp4");
    project::save(&video, &open(&fixture("english"))).unwrap();
    let saved: Value = serde_json::from_slice(&std::fs::read(project::path_for(&video)).unwrap()).unwrap();
    assert_eq!(saved["format"], 1);
}

#[test]
fn a_project_with_format_1_opens() {
    let mut json: Value = serde_json::from_slice(&fixture("english")).unwrap();
    json["format"] = 1.into();
    let p = open(&serde_json::to_vec(&json).unwrap());
    assert_eq!(texts(&p).len(), 2);
}

#[test]
fn a_project_from_a_newer_version_still_opens_and_ignores_what_it_doesnt_know() {
    let mut json: Value = serde_json::from_slice(&fixture("hand-edits")).unwrap();
    json["format"] = 7.into();
    json["chapters"] = serde_json::json!([{ "title": "Intro", "at": 0.0 }]);
    json["history"]["present"]["style"]["glow"] = 3.into();
    let p = open(&serde_json::to_vec(&json).unwrap());
    assert_eq!(texts(&p)[0], "Today we brew");
}

#[test]
fn a_0_1_5_project_saved_again_keeps_every_field_0_1_5_needs() {
    for name in ["english", "mixed-languages", "hand-edits", "undo-history"] {
        let original: Value = serde_json::from_slice(&fixture(name)).unwrap();
        let (_d, video) = beside_video(&fixture(name));
        project::save(&video, &project::load(&video).unwrap().unwrap()).unwrap();
        let mut again: Value = serde_json::from_slice(&std::fs::read(project::path_for(&video)).unwrap()).unwrap();
        again.as_object_mut().unwrap().remove("format");
        assert_eq!(again, original, "{name} changed when saved again");
    }
}

#[test]
fn the_fixtures_hold_no_private_text_or_paths() {
    for name in ["english", "mixed-languages", "hand-edits", "undo-history"] {
        let text = String::from_utf8(fixture(name)).unwrap();
        for private in ["\\\\", ":/", "Users", "@"] {
            assert!(!text.contains(private), "{name} contains {private}");
        }
    }
}
