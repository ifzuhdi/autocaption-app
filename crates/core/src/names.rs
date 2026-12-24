//! Spells the owner's names and terms the way they wrote them, after the model has listened.
use crate::engine::Word;

/// Below this the model was unsure enough for a near miss to be taken as the name.
const UNSURE: f64 = 0.6;

fn bare(text: &str) -> String {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (last + usize::from(ca != *cb)).min(row[j] + 1).min(row[j + 1] + 1);
            last = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// An exact match ignoring case and spaces always counts. A near miss counts when the name is
/// long enough that a slip can't turn it into another word, and the model was unsure or wrote
/// a name itself (`named`).
fn matches(heard: &[Word], name: &str, named: bool) -> bool {
    let said: String = heard.iter().map(|w| bare(&w.text)).collect();
    let wanted = bare(name);
    if said == wanted {
        return true;
    }
    let length = wanted.chars().count();
    let allowed = match length {
        0..=4 => 0,
        5..=8 => 1,
        _ => 2,
    };
    (named || heard.iter().all(|w| f64::from(w.confidence) < UNSURE)) && distance(&said, &wanted) <= allowed
}

/// Capitalised mid-sentence, so the model took these words for a name.
fn written_as_name(words: &[Word], at: usize, count: usize) -> bool {
    let starts_sentence = at == 0 || words[at - 1].text.trim_end_matches(['"', '\'', ')', '”', '’']).ends_with(['.', '?', '!', '…']);
    !starts_sentence && words[at..at + count].iter().all(|w| w.text.chars().find(|c| c.is_alphanumeric()).is_some_and(char::is_uppercase))
}

/// `text` with the punctuation that surrounded `old` and `last`.
fn keep_punctuation(first: &str, last: &str, text: &str) -> String {
    let lead: String = first.chars().take_while(|c| !c.is_alphanumeric()).collect();
    let trail: String = last.chars().rev().take_while(|c| !c.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
    format!("{lead}{text}{trail}")
}

pub fn correct(mut words: Vec<Word>, names: &[String]) -> Vec<Word> {
    // Longer names first, so "Rozali Coffee" wins over "Rozali".
    let mut names: Vec<&String> = names.iter().filter(|n| !bare(n).is_empty()).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    let mut at = 0;
    while at < words.len() {
        let found = names.iter().find_map(|name| {
            let parts: Vec<&str> = name.split_whitespace().collect();
            // The model may also have split one word of the name into two.
            [parts.len(), parts.len() + 1].into_iter().find(|n| at + n <= words.len() && matches(&words[at..at + n], name, written_as_name(&words, at, *n))).map(|n| (n, parts))
        });
        let Some((count, parts)) = found else {
            at += 1;
            continue;
        };
        let (first, last) = (words[at].text.clone(), words[at + count - 1].text.clone());
        if count == parts.len() {
            for (i, part) in parts.iter().enumerate() {
                let old = words[at + i].text.clone();
                words[at + i].text = keep_punctuation(&old, &old, part);
            }
            at += count;
        } else {
            words[at].end = words[at + count - 1].end;
            words[at].text = keep_punctuation(&first, &last, &parts.join(" "));
            words.drain(at + 1..at + count);
            at += 1;
        }
    }
    words
}

/// The list every new video starts with.
pub fn load_always(file: &std::path::Path) -> Vec<String> {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Trims, drops empty lines and repeats, keeping the order.
pub fn tidy(names: &[String]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    names.iter().map(|n| n.trim()).filter(|n| !n.is_empty() && seen.insert(n.to_lowercase())).map(String::from).collect()
}

pub fn save_always(file: &std::path::Path, names: &[String]) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    crate::project::write_atomic(file, &serde_json::to_vec_pretty(&tidy(names))?)
}
