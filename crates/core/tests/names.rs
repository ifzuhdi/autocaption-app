mod common;
use subtitlein_core::engine::Word;
use subtitlein_core::names::correct;

fn heard(words: &[(&str, f32)]) -> Vec<Word> {
    words.iter().enumerate().map(|(i, (t, c))| {
        let mut w = Word::new(*t, i as f64, i as f64 + 0.5);
        w.id = i as u32 + 1;
        w.confidence = *c as _;
        w
    }).collect()
}

fn fixed(words: &[(&str, f32)], names: &[&str]) -> Vec<String> {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    correct(heard(words), &names).into_iter().map(|w| w.text).collect()
}

#[test]
fn an_empty_list_changes_nothing() {
    assert_eq!(fixed(&[("hello", 0.9)], &[]), ["hello"]);
}

#[test]
fn casing_and_spacing_follow_the_list() {
    assert_eq!(fixed(&[("the", 1.0), ("aero", 0.9), ("press,", 0.9)], &["AeroPress"]), ["the", "AeroPress,"]);
    assert_eq!(fixed(&[("rozali", 0.9), ("coffee.", 0.9)], &["Rozali Coffee"]), ["Rozali", "Coffee."]);
}

#[test]
fn an_unsure_near_miss_is_corrected() {
    assert_eq!(fixed(&[("Rozalli", 0.4)], &["Rozali"]), ["Rozali"]);
    assert_eq!(fixed(&[("air", 0.5), ("press", 0.5)], &["AeroPress"]), ["AeroPress"]);
}

#[test]
fn a_name_heard_one_slip_from_a_listed_name_is_that_name() {
    // The model was sure, but it wrote a name mid-sentence: it only misspelled the one listed.
    assert_eq!(fixed(&[("my", 0.9), ("friend", 0.9), ("Razali.", 0.79)], &["Rozali"]), ["my", "friend", "Rozali."]);
}

#[test]
fn a_capital_at_the_start_of_a_sentence_is_not_taken_for_a_name() {
    assert_eq!(fixed(&[("Done.", 0.9), ("Rosary", 0.95), ("beads", 0.9)], &["Rozali"]), ["Done.", "Rosary", "beads"]);
    assert_eq!(fixed(&[("Rosaly", 0.95), ("said", 0.9)], &["Rozali"]), ["Rosaly", "said"], "the very first word starts a sentence");
}

#[test]
fn a_confident_ordinary_word_that_only_resembles_a_name_is_left_alone() {
    assert_eq!(fixed(&[("macro", 0.95), ("lens", 0.9)], &["Marco"]), ["macro", "lens"]);
    assert_eq!(fixed(&[("mark", 0.3)], &["Marc"]), ["mark"], "short names are only matched exactly");
}

#[test]
fn a_merged_word_covers_the_time_of_both() {
    let out = correct(heard(&[("aero", 0.9), ("press", 0.9)]), &["AeroPress".to_string()]);
    assert_eq!((out.len(), out[0].start, out[0].end), (1, 0.0, 1.5));
}

#[test]
fn the_always_list_is_kept_tidy_for_the_next_video() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("data/names.json");
    subtitlein_core::names::save_always(&file, &[" Rozali ".into(), "".into(), "rozali".into(), "V60".into()]).unwrap();
    assert_eq!(subtitlein_core::names::load_always(&file), ["Rozali", "V60"]);
}

/// The real transcriber on a clip that says unusual names well after the start.
#[test]
fn unusual_names_late_in_a_clip_are_spelled_as_listed() {
    common::need_models();
    use subtitlein_core::transcribe::{self, Request};
    let clip = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sidecar/tests/fixtures/names.wav");
    let work = tempfile::tempdir().unwrap();
    let request = Request { names: vec!["Rozali".into(), "Zuhdi".into()] };
    let words = transcribe::video(&clip, 20.0, &request, work.path(), &Default::default(), &mut |_| {}).unwrap();
    let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
    assert!(text.contains("Rozali") && text.contains("Zuhdi"), "{text}");
}
