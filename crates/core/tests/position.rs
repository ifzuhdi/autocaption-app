mod words;
use autocaption_core::engine::{Edit, History, Mode};
use autocaption_core::{ass, style::Patch};
use words::*;

fn patch(json: serde_json::Value) -> Patch {
    json.as_object().unwrap().clone()
}

#[test]
fn the_position_is_relative_to_the_frame() {
    let mut h = History::new(doc("hi.", Mode::Three));
    h.apply(Edit::Style { ids: vec![], patch: patch(serde_json::json!({"x": 0.25, "y": 0.5})) }).unwrap();
    for (w, hh, at) in [(1080, 1920, "\\pos(270.0,960.0)"), (1920, 1080, "\\pos(480.0,540.0)")] {
        let out = ass::build(&h.present.timeline(), &h.present.style, w, hh, Mode::Three);
        assert!(out.contains(at), "{out}");
    }
}

#[test]
fn a_position_outside_the_frame_is_pulled_back_in() {
    let mut h = History::new(doc("hi.", Mode::Three));
    h.apply(Edit::Style { ids: vec![], patch: patch(serde_json::json!({"x": 4.0, "y": -1.0})) }).unwrap();
    assert_eq!((h.present.style.x, h.present.style.y), (1.0, 0.0));
}

#[test]
fn line_width_rewraps_the_captions_and_can_be_undone() {
    let mut h = History::new(doc("make a nice coffee today.", Mode::Sentence));
    let lines = |h: &History| h.present.timeline()[0].lines.len();
    assert_eq!(lines(&h), 2);
    h.apply(Edit::LineChars { chars: 40 }).unwrap();
    assert_eq!(lines(&h), 1);
    assert!(h.undo());
    assert_eq!(lines(&h), 2);
}
