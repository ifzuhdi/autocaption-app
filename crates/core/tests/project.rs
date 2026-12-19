mod words;
use autocaption_core::engine::{History, Mode};
use autocaption_core::error::ErrorKind;
use autocaption_core::project::{self, Project, Recent};
use words::*;

fn sample() -> Project {
    let mut history = History::new(doc("one two three. four", Mode::Three));
    history.change(|d| {
        d.settings.mode = Mode::Word;
        Ok(())
    }).unwrap();
    Project { history: Some(history), ..Project::default() }
}

#[test]
fn a_saved_project_comes_back_with_its_edit_history() {
    let d = tempfile::tempdir().unwrap();
    let video = d.path().join("clip.mp4");
    project::save(&video, &sample()).unwrap();
    assert!(d.path().join("clip.mp4.autocaption.json").is_file());
    let mut back = project::load(&video).unwrap().expect("a project");
    assert_eq!(back, sample());
    let history = back.history.as_mut().unwrap();
    assert!(history.undo());
    assert_eq!(history.present.settings.mode, Mode::Three);
}

#[test]
fn no_project_yet_is_not_an_error() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(project::load(&d.path().join("new.mp4")).unwrap(), None);
}

#[test]
fn an_interrupted_save_leaves_the_last_good_version() {
    let d = tempfile::tempdir().unwrap();
    let video = d.path().join("clip.mp4");
    project::save(&video, &sample()).unwrap();
    // A crash mid-save leaves a half-written temporary file behind.
    std::fs::write(d.path().join("clip.mp4.autocaption.json.tmp"), b"{\"histo").unwrap();
    assert_eq!(project::load(&video).unwrap(), Some(sample()));
    project::save(&video, &sample()).unwrap();
    assert_eq!(project::load(&video).unwrap(), Some(sample()));
}

#[test]
fn a_place_that_cannot_be_written_says_so() {
    let d = tempfile::tempdir().unwrap();
    let not_a_folder = d.path().join("file");
    std::fs::write(&not_a_folder, b"x").unwrap();
    let e = project::save(&not_a_folder.join("clip.mp4"), &sample()).unwrap_err();
    assert_eq!(e.kind, ErrorKind::CannotSave);
}

#[test]
fn recent_videos_are_newest_first_and_missing_ones_are_marked() {
    let d = tempfile::tempdir().unwrap();
    let list = d.path().join("data/recent.json");
    let (a, b) = (d.path().join("a.mp4"), d.path().join("b.mp4"));
    std::fs::write(&a, b"x").unwrap();
    let mut recent = Recent::at(&list);
    recent.add(&a).unwrap();
    recent.add(&b).unwrap();
    recent.add(&a).unwrap();
    let shown = Recent::at(&list).entries();
    assert_eq!(shown.iter().map(|r| (r.name.as_str(), r.exists)).collect::<Vec<_>>(), [("a.mp4", true), ("b.mp4", false)]);
}
