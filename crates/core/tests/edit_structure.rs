mod words;
use autocaption_core::engine::{Edit, History, Mode};
use words::*;

fn history() -> History {
    History::new(doc("one two three. four five |6 six", Mode::Three))
}
fn id(h: &History, n: usize) -> u32 {
    h.present.timeline()[n].id
}
fn no_overlap(h: &History) {
    let t = h.present.timeline();
    assert!(t.windows(2).all(|w| w[0].end <= w[1].start + 1e-9), "{t:?}");
    assert!(t.iter().all(|c| c.start < c.end), "{t:?}");
}

#[test]
fn split_at_the_playhead_cuts_before_the_next_word() {
    let mut h = history();
    let first = id(&h, 0);
    h.apply(Edit::Split { id: first, at: 0.5 }).unwrap();
    assert_eq!(texts(&h.present.timeline())[..2], ["one two", "three."]);
    no_overlap(&h);
}

#[test]
fn a_one_word_caption_cannot_be_split() {
    let mut h = history();
    let last = id(&h, 2);
    assert!(h.apply(Edit::Split { id: last, at: 9.0 }).is_err());
}

#[test]
fn merge_joins_a_caption_with_the_one_after_it() {
    let mut h = history();
    let first = id(&h, 0);
    h.apply(Edit::Merge { id: first }).unwrap();
    assert_eq!(texts(&h.present.timeline())[0], "one two three. four five");
    let last = id(&h, 1);
    assert!(h.apply(Edit::Merge { id: last }).is_err());
}

#[test]
fn delete_removes_several_at_once_as_one_undo_step() {
    let mut h = history();
    let ids = vec![id(&h, 0), id(&h, 2)];
    h.apply(Edit::Delete { ids }).unwrap();
    assert_eq!(texts(&h.present.timeline()), ["four five"]);
    assert!(h.undo());
    assert_eq!(h.present.timeline().len(), 3);
}

#[test]
fn a_new_caption_goes_at_the_playhead_without_overlapping() {
    let mut h = history();
    h.apply(Edit::Add { at: 4.0, text: "New words".into() }).unwrap();
    let t = h.present.timeline();
    assert_eq!(texts(&t), ["one two three.", "four five", "New words", "six"]);
    assert!(close(t[2].start, 4.0));
    no_overlap(&h);
    // Over speech, it starts when the speech there ends.
    let mut h = History::new(doc("one two three. |2 four", Mode::Three));
    h.apply(Edit::Add { at: 0.1, text: "late".into() }).unwrap();
    assert!(close(h.present.timeline()[1].start, 1.2));
    no_overlap(&h);
}

#[test]
fn there_must_be_room_for_a_new_caption() {
    let mut h = History::new(doc("a b", Mode::Word));
    assert!(h.apply(Edit::Add { at: 0.1, text: "x".into() }).is_err());
}
