mod words;
use autocaption_core::engine::{Edit, History, Mode};
use words::*;

#[test]
fn every_occurrence_is_replaced_as_whole_words_in_one_step() {
    let mut h = History::new(doc("Rosaly, the Rosalyn and rosaly. |5 Rosaly!", Mode::Sentence));
    h.apply(Edit::ReplaceAll { find: "rosaly".into(), with: "Rozali".into() }).unwrap();
    assert_eq!(texts(&h.present.timeline()), ["Rozali, the Rosalyn and Rozali.", "Rozali!"]);
    assert!(h.undo());
    assert!(!h.can_undo());
}

#[test]
fn a_replaced_word_is_no_longer_flagged() {
    let mut d = doc("Rosaly.", Mode::Three);
    d.words[0].confidence = 0.2;
    let mut h = History::new(d);
    h.apply(Edit::ReplaceAll { find: "Rosaly".into(), with: "Rosaly".into() }).unwrap();
    assert_eq!(h.present.timeline()[0].words[0].confidence, 1.0);
}

#[test]
fn replacing_needs_both_words() {
    let mut h = History::new(doc("a.", Mode::Three));
    assert!(h.apply(Edit::ReplaceAll { find: "a".into(), with: " ".into() }).is_err());
}
