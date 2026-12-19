mod words;
use autocaption_core::engine::{Edit, History, Mode, Word};
use words::*;

fn history() -> History {
    History::new(doc("one two. |5 wrong words here. |9 three", Mode::Three))
}

#[test]
fn new_words_replace_one_caption_and_leave_the_rest_alone() {
    let mut h = history();
    let first = h.present.timeline()[0].id;
    h.apply(Edit::SetText { id: first, text: "ONE two.".into() }).unwrap();
    let middle = h.present.timeline()[1].clone();
    let heard = vec![Word::new("richtige", middle.start, middle.start + 0.3), Word::new("Worte.", middle.start + 0.4, middle.speech_end)];
    h.apply(Edit::Redo { id: middle.id, words: heard }).unwrap();
    let t = h.present.timeline();
    assert_eq!(texts(&t), ["ONE two.", "richtige Worte.", "three"]);
    assert!(close(t[1].start, middle.start) && close(t[1].speech_end, middle.speech_end));
    assert!(h.undo());
    assert_eq!(texts(&h.present.timeline()), ["ONE two.", "wrong words here.", "three"]);
}

#[test]
fn hearing_nothing_keeps_the_caption() {
    let mut h = history();
    let id = h.present.timeline()[1].id;
    assert!(h.apply(Edit::Redo { id, words: vec![] }).is_err());
    assert_eq!(h.present.timeline().len(), 3);
}
