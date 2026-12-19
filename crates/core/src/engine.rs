//! The caption engine: a word-timed transcript and settings go in, the caption track comes
//! out. Pure and deterministic: no files, video or clock.
use crate::error::{AppError, ErrorKind, Result};
use crate::style::Patch;
use serde::{Deserialize, Serialize};

/// The smallest blank the pause rule may leave between two captions, in seconds.
const MIN_BLANK: f64 = 1.0;
const EPS: f64 = 1e-6;
/// No caption can be trimmed shorter than this.
const MIN_SHOWN: f64 = 0.04;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Word {
    pub id: u32,
    pub text: String,
    pub start: f64,
    pub end: f64,
    #[serde(default = "certain")]
    pub confidence: f32,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub deleted: bool,
}

fn certain() -> f32 {
    1.0
}

impl Word {
    pub fn new(text: &str, start: f64, end: f64) -> Self {
        Self { id: 0, text: text.into(), start, end, confidence: 1.0, language: "en".into(), deleted: false }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Word,
    Three,
    Sentence,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub mode: Mode,
    /// A pause up to this long keeps the caption on screen.
    pub pause_threshold: f64,
    /// Longest line, in characters.
    pub line_chars: usize,
    /// Length of the video.
    pub duration: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Caption {
    pub id: u32,
    pub words: Vec<u32>,
    pub manual_start: Option<f64>,
    pub manual_end: Option<f64>,
    /// How far the words moved with a hand-moved caption.
    pub shift: f64,
    /// This caption's own changes to the look.
    #[serde(default)]
    pub style: Option<Patch>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShownWord {
    pub id: u32,
    pub text: String,
    pub start: f64,
    pub end: f64,
    pub confidence: f32,
    pub language: String,
}

/// A caption as it appears on screen.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Shown {
    pub id: u32,
    pub start: f64,
    pub end: f64,
    /// When its last word finishes; anything after this is the caption being held.
    pub speech_end: f64,
    pub words: Vec<ShownWord>,
    pub text: String,
    pub lines: Vec<String>,
    /// Which words each line holds, as indexes into `words`.
    pub line_words: Vec<Vec<usize>>,
    pub manual: bool,
    pub style: Option<Patch>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub words: Vec<Word>,
    pub captions: Vec<Caption>,
    pub settings: Settings,
    next_id: u32,
}

impl Document {
    pub fn new(mut words: Vec<Word>, settings: Settings) -> Self {
        words.sort_by(|a, b| a.start.total_cmp(&b.start));
        let mut next_id = 0;
        for w in &mut words {
            next_id += 1;
            w.id = next_id;
        }
        let mut doc = Document { words, captions: Vec::new(), settings, next_id };
        let all: Vec<u32> = doc.words.iter().map(|w| w.id).collect();
        doc.captions = doc.group(&all);
        doc
    }

    fn word(&self, id: u32) -> &Word {
        // Ids are handed out in order and words are never removed, only marked deleted.
        &self.words[self.words.iter().position(|w| w.id == id).expect("caption refers to a known word")]
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    fn group(&mut self, ids: &[u32]) -> Vec<Caption> {
        let words: Vec<Word> = ids.iter().map(|id| self.word(*id).clone()).collect();
        let max = self.settings.line_chars;
        let groups = match self.settings.mode {
            Mode::Word => words.iter().map(|w| vec![w.id]).collect(),
            Mode::Three => group_three(&words, max),
            Mode::Sentence => group_sentences(&words, max),
        };
        groups
            .into_iter()
            .map(|words| Caption { id: self.id(), words, manual_start: None, manual_end: None, shift: 0.0, style: None })
            .collect()
    }

    fn start_of(&self, c: &Caption) -> f64 {
        c.manual_start.unwrap_or_else(|| c.words.first().map_or(0.0, |id| self.word(*id).start + c.shift))
    }

    fn speech_end_of(&self, c: &Caption) -> f64 {
        c.words.last().map_or(0.0, |id| self.word(*id).end + c.shift)
    }

    /// The caption track: the pause rule applied, hand-set times kept, never overlapping.
    pub fn timeline(&self) -> Vec<Shown> {
        let mut order: Vec<&Caption> = self.captions.iter().filter(|c| !c.words.is_empty()).collect();
        order.sort_by(|a, b| self.start_of(a).total_cmp(&self.start_of(b)));
        let threshold = self.settings.pause_threshold;
        (0..order.len())
            .map(|i| {
                let c = order[i];
                let start = self.start_of(c);
                let speech_end = self.speech_end_of(c);
                let next = order.get(i + 1).map(|n| self.start_of(n));
                let auto = match next {
                    None => (speech_end + threshold).min(self.settings.duration),
                    Some(next) if next - speech_end <= threshold + EPS => next,
                    Some(next) if next - (speech_end + threshold) < MIN_BLANK - EPS => next,
                    Some(_) => speech_end + threshold,
                };
                let end = c.manual_end.unwrap_or(auto).min(next.unwrap_or(f64::MAX)).max(start);
                let words: Vec<ShownWord> = c
                    .words
                    .iter()
                    .map(|id| {
                        let w = self.word(*id);
                        let clamp = |t: f64| (t + c.shift).clamp(start, end);
                        ShownWord { id: w.id, text: w.text.clone(), start: clamp(w.start), end: clamp(w.end), confidence: w.confidence, language: w.language.clone() }
                    })
                    .collect();
                let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
                let line_words = wrap(&texts, self.settings.line_chars);
                let lines = line_words.iter().map(|l| l.iter().map(|i| texts[*i]).collect::<Vec<_>>().join(" ")).collect();
                Shown {
                    id: c.id,
                    start,
                    end,
                    speech_end: speech_end.clamp(start, end),
                    text: texts.join(" "),
                    lines,
                    line_words,
                    words,
                    style: c.style.clone(),
                    manual: c.manual_start.is_some() || c.manual_end.is_some(),
                }
            })
            .collect()
    }
}

/// One change the owner makes to the track.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Edit {
    SetText { id: u32, text: String },
    /// Drag one or both edges.
    Trim { id: u32, start: Option<f64>, end: Option<f64> },
    /// Drag the whole caption to a new start.
    Move { id: u32, start: f64 },
}

fn missing() -> AppError {
    AppError::new(ErrorKind::Internal, "That caption no longer exists.", "Select another caption.")
}

impl Document {
    pub fn apply(&mut self, edit: &Edit) -> Result<()> {
        match edit {
            Edit::SetText { id, text } => self.set_text(*id, text),
            Edit::Trim { id, start, end } => self.trim(*id, *start, *end),
            Edit::Move { id, start } => self.move_to(*id, *start),
        }
    }

    fn index(&self, id: u32) -> Result<usize> {
        self.captions.iter().position(|c| c.id == id).ok_or_else(missing)
    }

    fn word_mut(&mut self, id: u32) -> &mut Word {
        self.words.iter_mut().find(|w| w.id == id).expect("caption refers to a known word")
    }

    fn delete_caption(&mut self, at: usize) {
        for id in self.captions.remove(at).words {
            self.word_mut(id).deleted = true;
        }
    }

    /// The caption as shown, with the room its edges may use: from the previous caption's
    /// hand-set or minimal end to the next caption's start.
    fn room(&self, id: u32) -> Result<(Shown, f64, f64)> {
        let track = self.timeline();
        let at = track.iter().position(|c| c.id == id).ok_or_else(missing)?;
        let floor = match at.checked_sub(1).map(|i| &track[i]) {
            Some(previous) => {
                let caption = &self.captions[self.index(previous.id)?];
                caption.manual_end.map_or(previous.start + MIN_SHOWN, |end| end.min(previous.end))
            }
            None => 0.0,
        };
        let ceiling = track.get(at + 1).map_or(self.settings.duration, |next| next.start);
        Ok((track[at].clone(), floor, ceiling))
    }

    fn trim(&mut self, id: u32, start: Option<f64>, end: Option<f64>) -> Result<()> {
        let (shown, floor, ceiling) = self.room(id)?;
        let at = self.index(id)?;
        let start = start.map(|t| t.clamp(floor, (shown.end - MIN_SHOWN).max(floor)));
        if let Some(t) = start {
            self.captions[at].manual_start = Some(t);
        }
        if let Some(t) = end {
            let from = start.unwrap_or(shown.start);
            self.captions[at].manual_end = Some(t.clamp((from + MIN_SHOWN).min(ceiling), ceiling));
        }
        Ok(())
    }

    fn move_to(&mut self, id: u32, to: f64) -> Result<()> {
        let (shown, floor, ceiling) = self.room(id)?;
        let at = self.index(id)?;
        let length = (shown.end - shown.start).min(ceiling - floor);
        let start = to.clamp(floor, (ceiling - length).max(floor));
        let caption = &mut self.captions[at];
        caption.shift += start - shown.start;
        caption.manual_start = Some(start);
        caption.manual_end = Some(start + length);
        Ok(())
    }

    /// Replaces a caption's text. With the same number of words each keeps its own time;
    /// otherwise the new words share the old ones' time, by length.
    fn set_text(&mut self, id: u32, text: &str) -> Result<()> {
        let at = self.index(id)?;
        let new: Vec<&str> = text.split_whitespace().collect();
        let old = self.captions[at].words.clone();
        if new.is_empty() {
            self.delete_caption(at);
            return Ok(());
        }
        if new.len() == old.len() {
            for (word, text) in old.iter().zip(new) {
                let w = self.word_mut(*word);
                if w.text != text {
                    w.text = text.into();
                    w.confidence = 1.0;
                }
            }
            return Ok(());
        }
        // Words that didn't change at either end stay exactly as they were.
        let same_start = old.iter().zip(&new).take_while(|(id, t)| self.word(**id).text == **t).count();
        let same_end = old.iter().rev().zip(new.iter().rev()).take(old.len().min(new.len()) - same_start.min(old.len().min(new.len()))).take_while(|(id, t)| self.word(**id).text == **t).count();
        let (mut from, mut to, mut new_from, mut new_to) = (same_start, old.len() - same_end, same_start, new.len() - same_end);
        // Pure insertion or removal borrows a neighbour so there is time to share.
        if from == to || new_from == new_to {
            if from > 0 {
                from -= 1;
                new_from -= 1;
            } else {
                to += 1;
                new_to += 1;
            }
        }
        let first = self.word(old[from]).clone();
        let last = self.word(old[to - 1]).clone();
        let total: usize = new[new_from..new_to].iter().map(|t| t.chars().count()).sum();
        let mut start = first.start;
        let mut added = Vec::new();
        for text in &new[new_from..new_to] {
            let end = start + (last.end - first.start) * text.chars().count() as f64 / total as f64;
            let word = Word { id: self.id(), text: (*text).into(), start, end, confidence: 1.0, language: first.language.clone(), deleted: false };
            added.push(word.id);
            self.words.push(word);
            start = end;
        }
        for id in &old[from..to] {
            self.word_mut(*id).deleted = true;
        }
        self.words.sort_by(|a, b| a.start.total_cmp(&b.start));
        self.captions[at].words.splice(from..to, added);
        Ok(())
    }
}

/// The track with its undo and redo steps.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct History {
    pub present: Document,
    undo: Vec<Document>,
    redo: Vec<Document>,
}

/// How many steps back are kept.
const HISTORY: usize = 100;

impl History {
    pub fn new(present: Document) -> Self {
        Self { present, undo: Vec::new(), redo: Vec::new() }
    }

    /// Applies one edit as one undo step. A failed or empty edit changes nothing.
    pub fn change(&mut self, edit: impl FnOnce(&mut Document) -> Result<()>) -> Result<()> {
        let mut next = self.present.clone();
        edit(&mut next)?;
        if next != self.present {
            self.undo.push(std::mem::replace(&mut self.present, next));
            if self.undo.len() > HISTORY {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        Ok(())
    }

    pub fn apply(&mut self, edit: Edit) -> Result<()> {
        self.change(|document| document.apply(&edit))
    }

    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(previous) => {
                self.redo.push(std::mem::replace(&mut self.present, previous));
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(next) => {
                self.undo.push(std::mem::replace(&mut self.present, next));
                true
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

fn ends_sentence(w: &str) -> bool {
    w.trim_end_matches(['"', '\'', ')', '”', '’']).ends_with(['.', '?', '!', '…'])
}

fn ends_phrase(w: &str) -> bool {
    ends_sentence(w) || w.ends_with([',', ';', ':', '—'])
}

fn length(words: &[&str]) -> usize {
    words.iter().map(|w| w.chars().count()).sum::<usize>() + words.len().saturating_sub(1)
}

/// Splits words into lines no longer than `max`, keeping two lines about equally long.
pub fn wrap(words: &[&str], max: usize) -> Vec<Vec<usize>> {
    let all: Vec<usize> = (0..words.len()).collect();
    if words.is_empty() || length(words) <= max {
        return if words.is_empty() { Vec::new() } else { vec![all] };
    }
    let balanced = (1..words.len())
        .map(|k| (k, length(&words[..k]), length(&words[k..])))
        .filter(|(_, a, b)| *a <= max && *b <= max)
        .min_by_key(|(_, a, b)| *a.max(b));
    if let Some((k, _, _)) = balanced {
        return vec![all[..k].to_vec(), all[k..].to_vec()];
    }
    let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
    for i in all {
        let line = lines.last_mut().expect("at least one line");
        let used: Vec<&str> = line.iter().chain([&i]).map(|j| words[*j]).collect();
        if line.is_empty() || length(&used) <= max {
            line.push(i);
        } else {
            lines.push(vec![i]);
        }
    }
    lines
}

fn group_three(words: &[Word], line_chars: usize) -> Vec<Vec<u32>> {
    let mut groups: Vec<Vec<u32>> = Vec::new();
    let mut current: Vec<&Word> = Vec::new();
    for (i, w) in words.iter().enumerate() {
        current.push(w);
        let next = words.get(i + 1);
        let stop = current.len() == 3
            || ends_phrase(&w.text)
            || next.is_none_or(|n| {
                let longer: Vec<&str> = current.iter().map(|w| w.text.as_str()).chain([n.text.as_str()]).collect();
                n.start - w.end > 0.5 || length(&longer) > line_chars * 2
            });
        if stop {
            groups.push(current.drain(..).map(|w| w.id).collect());
        }
    }
    groups
}

fn group_sentences(words: &[Word], line_chars: usize) -> Vec<Vec<u32>> {
    let mut groups = Vec::new();
    let mut from = 0;
    for (i, w) in words.iter().enumerate() {
        if ends_sentence(&w.text) || words.get(i + 1).is_none_or(|n| n.start - w.end > 1.0) {
            chunk(&words[from..=i], line_chars, &mut groups);
            from = i + 1;
        }
    }
    groups
}

/// Cuts one sentence into pieces of at most two lines, preferring a comma or a breath.
fn chunk(mut rest: &[Word], line_chars: usize, out: &mut Vec<Vec<u32>>) {
    let fits = |words: &[Word]| {
        let texts: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
        wrap(&texts, line_chars).len() <= 2
    };
    while !rest.is_empty() {
        let mut most = 1;
        while most < rest.len() && fits(&rest[..=most]) {
            most += 1;
        }
        let cut = if most == rest.len() {
            most
        } else {
            (most / 2 + 1..=most)
                .rev()
                .find(|&k| ends_phrase(&rest[k - 1].text) || rest[k].start - rest[k - 1].end > 0.3)
                .unwrap_or(most)
        };
        out.push(rest[..cut].iter().map(|w| w.id).collect());
        rest = &rest[cut..];
    }
}
