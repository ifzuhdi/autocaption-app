#![allow(dead_code)]
use autocaption_core::engine::{Document, Mode, Settings, Shown, Word};

/// "Hello there. Second" spoken back to back, 0.4 s a word; "|1.5" adds a pause of 1.5 s.
pub fn speech(script: &str) -> Vec<Word> {
    let (mut t, mut out) = (0.0, Vec::new());
    for part in script.split_whitespace() {
        if let Some(pause) = part.strip_prefix('|') {
            t += pause.parse::<f64>().unwrap();
        } else {
            out.push(Word::new(part, t, t + 0.4));
            t += 0.4;
        }
    }
    out
}

pub fn settings(mode: Mode) -> Settings {
    Settings { mode, pause_threshold: 3.0, line_chars: 20, duration: 60.0 }
}
pub fn doc(script: &str, mode: Mode) -> Document {
    Document::new(speech(script), settings(mode))
}
pub fn texts(shown: &[Shown]) -> Vec<String> {
    shown.iter().map(|c| c.text.clone()).collect()
}
pub fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}
