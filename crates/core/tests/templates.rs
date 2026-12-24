mod words;
use subtitlein_core::engine::{Edit, History, Mode};
use subtitlein_core::style::Style;
use subtitlein_core::templates::{Template, Templates};
use words::*;

fn look(font: &str) -> Template {
    Template { name: font.into(), style: Style { font: font.into(), ..Style::default() }, mode: Mode::Word, pause_threshold: 2.0, line_chars: 30 }
}

#[test]
fn templates_are_saved_renamed_duplicated_and_deleted() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("data/templates.json");
    let mut t = Templates::load(&file);
    t.save(look("Georgia")).unwrap();
    t.duplicate("Georgia").unwrap();
    t.rename("Georgia copy", "Reels").unwrap();
    assert!(t.rename("Reels", "Georgia").is_err(), "no two with one name");
    assert!(t.rename("Reels", "  ").is_err());
    let mut again = Templates::load(&file);
    assert_eq!(again.all.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Georgia", "Reels"]);
    again.delete("Georgia").unwrap();
    assert_eq!(Templates::load(&file).all.len(), 1);
}

#[test]
fn saving_under_an_existing_name_updates_it() {
    let d = tempfile::tempdir().unwrap();
    let mut t = Templates::load(&d.path().join("t.json"));
    t.save(look("Georgia")).unwrap();
    t.save(Template { pause_threshold: 5.0, ..look("Georgia") }).unwrap();
    assert_eq!((t.all.len(), t.all[0].pause_threshold), (1, 5.0));
}

#[test]
fn each_shape_of_video_has_its_own_default() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("t.json");
    let mut t = Templates::load(&file);
    t.save(look("Georgia")).unwrap();
    t.save(look("Verdana")).unwrap();
    t.set_default(true, "Georgia").unwrap();
    t.set_default(false, "Verdana").unwrap();
    t.rename("Georgia", "Tall").unwrap();
    let t = Templates::load(&file);
    assert_eq!(t.default_for(true).unwrap().name, "Tall");
    assert_eq!(t.default_for(false).unwrap().name, "Verdana");
}

#[test]
fn applying_a_template_keeps_single_caption_changes() {
    let mut h = History::new(doc("one. two.", Mode::Three));
    let second = h.present.timeline()[1].id;
    h.apply(Edit::Style { ids: vec![second], patch: serde_json::json!({"color": "#FF0000"}).as_object().unwrap().clone() }).unwrap();
    h.apply(Edit::Template { template: Box::new(Template { mode: Mode::Three, ..look("Georgia") }) }).unwrap();
    let d = &h.present;
    assert_eq!((d.style.font.as_str(), d.settings.pause_threshold, d.settings.line_chars), ("Georgia", 2.0, 30));
    let shown = d.timeline();
    let own = d.style.with(shown[1].style.as_ref().unwrap());
    assert_eq!((own.font.as_str(), own.color.as_str()), ("Georgia", "#FF0000"));
}

#[test]
fn a_template_with_another_mode_switches_mode_and_resets_single_styling() {
    let mut h = History::new(doc("one two.", Mode::Three));
    let first = h.present.timeline()[0].id;
    h.apply(Edit::Style { ids: vec![first], patch: serde_json::json!({"color": "#FF0000"}).as_object().unwrap().clone() }).unwrap();
    h.apply(Edit::Template { template: Box::new(look("Georgia")) }).unwrap();
    assert_eq!(h.present.settings.mode, Mode::Word);
    assert!(h.present.timeline().iter().all(|c| c.style.is_none()));
}

#[test]
fn the_pause_threshold_can_be_changed_and_undone() {
    let mut h = History::new(doc("a |2.5 b", Mode::Word));
    assert!(close(h.present.timeline()[0].end, 2.9));
    h.apply(Edit::Pause { seconds: 1.0 }).unwrap();
    assert!(close(h.present.timeline()[0].end, 1.4));
    assert!(h.undo());
}
