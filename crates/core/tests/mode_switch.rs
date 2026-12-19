mod words;
use autocaption_core::engine::{Edit, History, Mode};
use words::*;

fn history() -> History {
    History::new(doc("one too three. |5 four five six.", Mode::Three))
}
fn id(h: &History, n: usize) -> u32 {
    h.present.timeline()[n].id
}

#[test]
fn text_fixes_deletions_and_additions_survive_a_mode_switch() {
    let mut h = history();
    h.apply(Edit::SetText { id: id(&h, 0), text: "one two three.".into() }).unwrap();
    h.apply(Edit::Delete { ids: vec![id(&h, 1)] }).unwrap();
    h.apply(Edit::Add { at: 4.0, text: "brand new".into() }).unwrap();
    h.apply(Edit::Mode { mode: Mode::Word }).unwrap();
    assert_eq!(texts(&h.present.timeline()), ["one", "two", "three.", "brand new"]);
}

#[test]
fn timing_splits_merges_and_single_styling_are_reset() {
    let mut h = history();
    assert!(!h.present.has_caption_edits());
    let first = id(&h, 0);
    h.apply(Edit::Trim { id: first, start: None, end: Some(0.9) }).unwrap();
    h.apply(Edit::Style { ids: vec![first], patch: serde_json::json!({"size": 120}).as_object().unwrap().clone() }).unwrap();
    assert!(h.present.has_caption_edits());
    h.apply(Edit::Mode { mode: Mode::Sentence }).unwrap();
    let t = h.present.timeline();
    assert!(t.iter().all(|c| !c.manual && c.style.is_none()));
    assert!(!h.present.has_caption_edits());
    assert!(h.undo());
    assert!(h.present.timeline()[0].manual);
}
