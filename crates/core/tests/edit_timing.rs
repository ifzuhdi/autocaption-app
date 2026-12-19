mod words;
use autocaption_core::engine::{Edit, History, Mode};
use words::*;

fn history() -> History {
    // one: 0.0, two: 0.4, three (after a 5 s pause): 5.8
    History::new(doc("one two |5 three", Mode::Word))
}
fn id(h: &History, n: usize) -> u32 {
    h.present.timeline()[n].id
}

#[test]
fn a_hand_set_end_is_never_changed_by_the_pause_rule() {
    let mut h = history();
    let second = id(&h, 1);
    h.apply(Edit::Trim { id: second, start: None, end: Some(5.5) }).unwrap();
    let t = h.present.timeline();
    assert!(close(t[1].end, 5.5), "even though it leaves a blank shorter than 1 s: {:?}", t[1]);
    assert!(t[1].manual);
}

#[test]
fn edges_stop_at_the_neighbours() {
    let mut h = history();
    let second = id(&h, 1);
    h.apply(Edit::Trim { id: second, start: Some(-3.0), end: Some(30.0) }).unwrap();
    let t = h.present.timeline();
    assert!(t[1].start >= t[0].start + 0.04 && close(t[0].end, t[1].start));
    assert!(close(t[1].end, t[2].start));
}

#[test]
fn a_moved_caption_keeps_its_length_and_takes_its_words_along() {
    let mut h = history();
    let third = id(&h, 2);
    let before = h.present.timeline()[2].clone();
    h.apply(Edit::Move { id: third, start: 8.0 }).unwrap();
    let after = h.present.timeline()[2].clone();
    assert!(close(after.start, 8.0) && close(after.end - after.start, before.end - before.start));
    assert!(close(after.words[0].start, 8.0));
}

#[test]
fn moving_into_a_neighbour_stops_before_it_and_nothing_overlaps() {
    let mut h = history();
    let third = id(&h, 2);
    h.apply(Edit::Move { id: third, start: 0.0 }).unwrap();
    let t = h.present.timeline();
    assert!(t.windows(2).all(|w| w[0].end <= w[1].start + 1e-9 && w[0].start < w[0].end), "{t:?}");
}
