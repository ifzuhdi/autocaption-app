use std::fs;
use subtitlein_core::carry::carry_over;

const FILES: [(&str, &str); 3] = [("recent.json", r#"["a.mp4"]"#), ("templates.json", r#"{"all":[]}"#), ("names.json", r#"["Maya"]"#)];

fn with_old() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let (old, new) = (root.path().join("old"), root.path().join("new"));
    fs::create_dir(&old).unwrap();
    for (name, text) in FILES {
        fs::write(old.join(name), text).unwrap();
    }
    (root, old, new)
}

#[test]
fn recents_templates_and_names_are_copied_and_the_old_folder_is_left_alone() {
    let (_root, old, new) = with_old();
    carry_over(&old, &new);
    for (name, text) in FILES {
        assert_eq!(fs::read_to_string(new.join(name)).unwrap(), text);
        assert_eq!(fs::read_to_string(old.join(name)).unwrap(), text);
    }
    assert_eq!(fs::read_dir(&old).unwrap().count(), 3);
}

#[test]
fn a_file_already_there_is_kept() {
    let (_root, old, new) = with_old();
    fs::create_dir(&new).unwrap();
    fs::write(new.join("names.json"), r#"["Noor"]"#).unwrap();
    carry_over(&old, &new);
    assert_eq!(fs::read_to_string(new.join("names.json")).unwrap(), r#"["Noor"]"#);
    assert_eq!(fs::read_to_string(new.join("recent.json")).unwrap(), r#"["a.mp4"]"#);
}

#[test]
fn it_only_happens_once() {
    let (_root, old, new) = with_old();
    fs::remove_file(old.join("names.json")).unwrap();
    carry_over(&old, &new);
    fs::write(old.join("names.json"), "[]").unwrap();
    fs::remove_file(new.join("recent.json")).unwrap();
    carry_over(&old, &new);
    assert!(!new.join("names.json").exists());
    assert!(!new.join("recent.json").exists());
}

#[test]
fn a_missing_or_unreadable_old_file_does_not_stop_the_others() {
    let (_root, old, new) = with_old();
    fs::remove_file(old.join("recent.json")).unwrap();
    fs::create_dir(old.join("recent.json")).unwrap(); // Something that can't be read as a file.
    fs::remove_file(old.join("templates.json")).unwrap();
    carry_over(&old, &new);
    assert!(new.join("names.json").is_file());
    assert!(!new.join("recent.json").exists());
    assert!(!new.join("templates.json").exists());
}

#[test]
fn a_pc_without_the_old_app_gets_nothing() {
    let root = tempfile::tempdir().unwrap();
    carry_over(&root.path().join("old"), &root.path().join("new"));
    assert!(!root.path().join("new").exists());
}
