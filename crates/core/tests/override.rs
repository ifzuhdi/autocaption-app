mod words;
use autocaption_core::engine::{Edit, History, Mode};
use autocaption_core::style::Patch;
use words::*;

fn patch(json: serde_json::Value) -> Patch {
    json.as_object().unwrap().clone()
}

#[test]
fn a_single_caption_can_differ_and_be_reset() {
    let mut h = History::new(doc("one. two.", Mode::Three));
    let id = h.present.timeline()[0].id;
    h.apply(Edit::Style { ids: vec![id], patch: patch(serde_json::json!({"size": 120})) }).unwrap();
    let t = h.present.timeline();
    assert!(t[0].style.is_some() && t[1].style.is_none(), "only one is marked");
    assert_eq!(h.present.style.size, 64.0, "the video's look is untouched");
    h.apply(Edit::Style { ids: vec![], patch: patch(serde_json::json!({"size": 90})) }).unwrap();
    assert_eq!(h.present.style.with(h.present.timeline()[0].style.as_ref().unwrap()).size, 120.0);
    h.apply(Edit::ResetStyle { ids: vec![id] }).unwrap();
    assert!(h.present.timeline()[0].style.is_none());
}
