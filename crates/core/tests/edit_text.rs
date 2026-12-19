mod words;
use autocaption_core::engine::{Edit, History, Mode};
use words::*;

fn history(script: &str) -> History {
    History::new(doc(script, Mode::Three))
}

fn set(h: &mut History, caption: usize, text: &str) {
    let id = h.present.timeline()[caption].id;
    h.apply(Edit::SetText { id, text: text.into() }).unwrap();
}

#[test]
fn correcting_a_word_keeps_every_time() {
    let mut h = history("one too three. four");
    let before = h.present.timeline();
    set(&mut h, 0, "one two three.");
    let after = h.present.timeline();
    assert_eq!(texts(&after), ["one two three.", "four"]);
    assert_eq!(after[0].words.iter().map(|w| w.start).collect::<Vec<_>>(), before[0].words.iter().map(|w| w.start).collect::<Vec<_>>());
}

#[test]
fn added_words_share_the_time_of_the_words_they_replace() {
    let mut h = history("I'm gonna. go");
    set(&mut h, 0, "I'm going to.");
    let c = &h.present.timeline()[0];
    assert_eq!(c.text, "I'm going to.");
    assert!(close(c.words[0].start, 0.0) && close(c.speech_end, 0.8));
    assert!(c.words.windows(2).all(|w| w[0].end <= w[1].start + 1e-9 && w[0].start < w[0].end));
}

#[test]
fn emptied_text_removes_the_caption() {
    let mut h = history("one. two.");
    set(&mut h, 0, "  ");
    assert_eq!(texts(&h.present.timeline()), ["two."]);
}

#[test]
fn every_edit_can_be_undone_and_redone() {
    let mut h = history("one too.");
    set(&mut h, 0, "one two.");
    assert!(h.undo());
    assert_eq!(texts(&h.present.timeline()), ["one too."]);
    assert!(!h.can_undo() && h.can_redo());
    assert!(h.redo());
    assert_eq!(texts(&h.present.timeline()), ["one two."]);
}

#[test]
fn an_edit_that_changes_nothing_is_not_an_undo_step() {
    let mut h = history("same.");
    set(&mut h, 0, "same.");
    assert!(!h.can_undo());
}

#[test]
fn editing_a_missing_caption_is_an_error() {
    assert!(history("a.").apply(Edit::SetText { id: 999, text: "b".into() }).is_err());
}
