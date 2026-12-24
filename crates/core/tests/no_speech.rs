//! When the transcriber heard nothing, the editor says so instead of showing an empty track.
mod words;
use subtitlein_core::engine::{Document, Edit, History, Mode};
use words::*;

#[test]
fn a_video_with_no_speech_heard_nothing() {
    let d = Document::new(vec![], settings(Mode::Three));
    assert!(d.heard_nothing() && d.timeline().is_empty());
}

#[test]
fn one_word_heard_gives_one_caption() {
    let d = doc("Coffee.", Mode::Three);
    assert!(!d.heard_nothing());
    assert_eq!(texts(&d.timeline()), ["Coffee."]);
}

#[test]
fn a_caption_added_by_hand_shows_up_but_nothing_was_heard() {
    let mut h = History::new(Document::new(vec![], settings(Mode::Three)));
    h.apply(Edit::Add { at: 1.0, text: "Intro music".into() }).unwrap();
    assert!(h.present.heard_nothing());
    assert_eq!(texts(&h.present.timeline()), ["Intro music"]);
}

#[test]
fn deleting_every_caption_of_real_speech_is_not_no_speech() {
    let mut h = History::new(doc("one two. |5 three four.", Mode::Sentence));
    let ids = h.present.timeline().iter().map(|c| c.id).collect();
    h.apply(Edit::Delete { ids }).unwrap();
    assert!(h.present.timeline().is_empty() && !h.present.heard_nothing());
}
