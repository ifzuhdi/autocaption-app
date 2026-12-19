mod words;
use autocaption_core::engine::{Edit, History, Mode};
use autocaption_core::style::{Patch, Style};
use autocaption_core::{ass, fonts};
use words::*;

fn patch(json: serde_json::Value) -> Patch {
    json.as_object().unwrap().clone()
}

fn built(h: &History) -> String {
    let d = &h.present;
    ass::build(&d.timeline(), &d.style, 1080, 1920, d.settings.mode)
}

#[test]
fn a_style_change_reaches_the_document_and_can_be_undone() {
    let mut h = History::new(doc("hello there.", Mode::Three));
    h.apply(Edit::Style { ids: vec![], patch: patch(serde_json::json!({"font": "Georgia", "size": 80, "color": "#FF0000", "uppercase": true})) }).unwrap();
    let out = built(&h);
    assert!(out.contains("Georgia,80.00,&H000000FF"), "{out}");
    assert!(out.contains("HELLO THERE."));
    assert!(h.undo());
    assert_eq!(h.present.style, Style::default());
}

#[test]
fn box_outline_and_shadow_are_separate_layers() {
    let mut h = History::new(doc("hi.", Mode::Three));
    h.apply(Edit::Style { ids: vec![], patch: patch(serde_json::json!({"box_on": true})) }).unwrap();
    let out = built(&h);
    assert_eq!(out.matches("Dialogue: ").count(), 3, "{out}");
}

#[test]
fn a_value_of_the_wrong_kind_is_refused() {
    let mut h = History::new(doc("hi.", Mode::Three));
    assert!(h.apply(Edit::Style { ids: vec![], patch: patch(serde_json::json!({"size": "huge"})) }).is_err());
    assert!(!h.can_undo());
}

#[test]
fn installed_fonts_are_listed() {
    let names = fonts::families();
    assert!(names.iter().any(|n| n == "Arial"), "{} fonts", names.len());
}
