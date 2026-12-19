mod words;
use autocaption_core::engine::{Document, Mode};
use words::*;

#[test]
fn word_mode_shows_one_word_from_the_moment_it_is_spoken() {
    let t = doc("make a nice coffee", Mode::Word).timeline();
    assert_eq!(texts(&t), ["make", "a", "nice", "coffee"]);
    assert!(close(t[2].start, 0.8) && close(t[1].end, 0.8));
}

#[test]
fn three_word_mode_breaks_early_at_sentence_ends_and_commas() {
    let t = doc("one two three four. five, six seven", Mode::Three).timeline();
    assert_eq!(texts(&t), ["one two three", "four.", "five,", "six seven"]);
}

#[test]
fn sentence_mode_splits_long_sentences_into_at_most_two_lines() {
    let script = "here is a really long sentence about coffee, grinding and pouring water slowly over the grounds. Done.";
    for (line_chars, least) in [(20, 3), (42, 2)] {
        let mut s = settings(Mode::Sentence);
        s.line_chars = line_chars;
        let t = Document::new(speech(script), s).timeline();
        assert!(t.len() >= least, "{:?}", texts(&t));
        assert!(t.iter().all(|c| c.lines.len() <= 2 && c.lines.iter().all(|l| l.chars().count() <= line_chars)), "{:?}", t);
        assert_eq!(texts(&t).join(" "), script);
        assert_eq!(t.last().unwrap().text, "Done.");
    }
}

#[test]
fn pauses_up_to_the_threshold_hold_the_caption() {
    for pause in ["2.9", "3.0", "3.1", "3.9"] {
        let t = doc(&format!("hello |{pause} again"), Mode::Word).timeline();
        assert!(close(t[0].end, t[1].start), "pause {pause}: {:?}", t);
    }
}

#[test]
fn a_long_pause_clears_the_caption_after_the_threshold() {
    let t = doc("hello |4.1 again", Mode::Word).timeline();
    assert!(close(t[0].end, 3.4), "{}", t[0].end);
    assert!(t[1].start - t[0].end >= 1.0);
}

#[test]
fn the_last_caption_clears_after_the_threshold_but_not_past_the_video() {
    assert!(close(doc("bye", Mode::Word).timeline()[0].end, 3.4));
    let mut s = settings(Mode::Word);
    s.duration = 2.0;
    assert!(close(Document::new(speech("bye"), s).timeline()[0].end, 2.0));
}

#[test]
fn an_empty_transcript_is_an_empty_track() {
    assert!(doc("", Mode::Sentence).timeline().is_empty());
}
