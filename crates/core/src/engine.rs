//! The caption engine: a word-timed transcript and settings go in, the caption track comes
//! out. Pure and deterministic: no files, video or clock.
use crate::error::{AppError, ErrorKind, Result};
use crate::style::{Patch, Style};
use crate::templates::Template;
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
    /// Written by the owner rather than heard; kept when the mode changes.
    #[serde(default)]
    pub added: bool,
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
    /// The look of every caption that has no changes of its own.
    #[serde(default)]
    pub style: Style,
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
        let mut doc = Document { words, captions: Vec::new(), settings, style: Style::default(), next_id };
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
            .map(|words| Caption { id: self.id(), words, manual_start: None, manual_end: None, shift: 0.0, style: None, added: false })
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
    /// Cut a caption before the first word spoken at or after `at`.
    Split { id: u32, at: f64 },
    /// Join a caption with the next one.
    Merge { id: u32 },
    Delete { ids: Vec<u32> },
    /// Caption something the model missed.
    Add { at: f64, text: String },
    /// Change the look: of the whole video when `ids` is empty, else of those captions only.
    Style { ids: Vec<u32>, patch: Patch },
    /// Regroup the words into another caption mode.
    Mode { mode: Mode },
    /// The words of one caption as heard again; times are as shown.
    Redo { id: u32, words: Vec<Word> },
    /// Correct every whole word that reads `find`.
    ReplaceAll { find: String, with: String },
    /// Back to the video's look.
    ResetStyle { ids: Vec<u32> },
    /// The longest line, in characters.
    LineChars { chars: usize },
    /// How long a pause may be before the caption clears.
    Pause { seconds: f64 },
    /// Use a saved look. Captions styled on their own keep their changes.
    Template { template: Template },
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
            Edit::Split { id, at } => self.split(*id, *at),
            Edit::Merge { id } => self.merge(*id),
            Edit::Delete { ids } => ids.iter().try_for_each(|id| {
                let at = self.index(*id)?;
                self.delete_caption(at);
                Ok(())
            }),
            Edit::Add { at, text } => self.add(*at, text),
            Edit::Style { ids, patch } => self.restyle(ids, patch),
            Edit::Redo { id, words } => self.redo_words(*id, words),
            Edit::ReplaceAll { find, with } => self.replace_all(find, with),
            Edit::Mode { mode } => {
                self.set_mode(*mode);
                Ok(())
            }
            Edit::ResetStyle { ids } => ids.iter().try_for_each(|id| {
                let at = self.index(*id)?;
                self.captions[at].style = None;
                Ok(())
            }),
            Edit::Pause { seconds } => {
                self.settings.pause_threshold = seconds.clamp(0.0, 30.0);
                Ok(())
            }
            Edit::Template { template } => {
                self.style = template.style.clone();
                self.settings.line_chars = template.line_chars;
                self.settings.pause_threshold = template.pause_threshold;
                // A different mode regroups the words; see `set_mode`.
                self.set_mode(template.mode);
                Ok(())
            }
            Edit::LineChars { chars } => {
                self.settings.line_chars = (*chars).clamp(8, 80);
                Ok(())
            }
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

    fn restyle(&mut self, ids: &[u32], patch: &Patch) -> Result<()> {
        if !Style::accepts(patch) {
            return Err(AppError::new(ErrorKind::Internal, "That style value can't be used.", "Choose another value."));
        }
        let mut patch = patch.clone();
        for key in ["x", "y"] {
            if let Some(value) = patch.get(key).and_then(|v| v.as_f64()) {
                patch.insert(key.into(), value.clamp(0.0, 1.0).into());
            }
        }
        let patch = &patch;
        if ids.is_empty() {
            self.style = self.style.with(patch);
            return Ok(());
        }
        for id in ids {
            let at = self.index(*id)?;
            self.captions[at].style.get_or_insert_with(Patch::new).extend(patch.clone());
        }
        Ok(())
    }

    /// Whether a mode switch would throw away work: hand timing, splits, merges or
    /// single-caption styling.
    pub fn has_caption_edits(&self) -> bool {
        let mut fresh = self.clone();
        let heard: Vec<u32> = self.heard_words(&self.added_words());
        let grouped = fresh.group(&heard);
        let mine: Vec<&Vec<u32>> = self.captions.iter().filter(|c| !c.added && !c.words.is_empty()).map(|c| &c.words).collect();
        self.captions.iter().any(|c| c.style.is_some() || (!c.added && (c.manual_start.is_some() || c.manual_end.is_some())))
            || mine != grouped.iter().map(|c| &c.words).collect::<Vec<_>>()
    }

    fn added_words(&self) -> std::collections::HashSet<u32> {
        self.captions.iter().filter(|c| c.added).flat_map(|c| c.words.iter().copied()).collect()
    }

    fn heard_words(&self, added: &std::collections::HashSet<u32>) -> Vec<u32> {
        self.words.iter().filter(|w| !w.deleted && !added.contains(&w.id)).map(|w| w.id).collect()
    }

    /// Regroups the heard words. Text fixes and deletions live in the words and survive;
    /// captions the owner added are kept as they are.
    pub fn set_mode(&mut self, mode: Mode) {
        if mode == self.settings.mode {
            return;
        }
        let heard = self.heard_words(&self.added_words());
        self.settings.mode = mode;
        let mut captions = self.group(&heard);
        captions.extend(self.captions.iter().filter(|c| c.added).cloned().map(|c| Caption { style: None, ..c }));
        self.captions = captions;
    }

    fn redo_words(&mut self, id: u32, heard: &[Word]) -> Result<()> {
        if heard.is_empty() {
            return Err(AppError::new(ErrorKind::Transcription, "No speech was heard in that caption.", "Its text is unchanged."));
        }
        let at = self.index(id)?;
        let shift = self.captions[at].shift;
        let old = self.captions[at].words.clone();
        for word in &old {
            self.word_mut(*word).deleted = true;
        }
        let mut ids = Vec::new();
        for word in heard {
            let id = self.id();
            ids.push(id);
            self.words.push(Word { id, start: word.start - shift, end: word.end - shift, deleted: false, ..word.clone() });
        }
        self.words.sort_by(|a, b| a.start.total_cmp(&b.start));
        self.captions[at].words = ids;
        Ok(())
    }

    fn replace_all(&mut self, find: &str, with: &str) -> Result<()> {
        let bare = |t: &str| t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        let (find, with) = (bare(find), with.trim());
        if find.is_empty() || with.is_empty() {
            return Err(AppError::new(ErrorKind::Internal, "Both words are needed.", "Type the word and its correction."));
        }
        for word in self.words.iter_mut().filter(|w| !w.deleted && bare(&w.text) == find) {
            let lead: String = word.text.chars().take_while(|c| !c.is_alphanumeric()).collect();
            let trail = &word.text[word.text.trim_end_matches(|c: char| !c.is_alphanumeric()).len()..];
            let own_end = with.chars().last().is_some_and(|c| !c.is_alphanumeric());
            word.text = format!("{lead}{with}{}", if own_end { "" } else { trail });
            word.confidence = 1.0;
        }
        Ok(())
    }

    fn split(&mut self, id: u32, time: f64) -> Result<()> {
        let at = self.index(id)?;
        let original = self.captions[at].clone();
        let k = original.words.iter().position(|w| self.word(*w).start + original.shift >= time - EPS).unwrap_or(original.words.len());
        let k = k.max(1);
        if k >= original.words.len() {
            return Err(AppError::new(ErrorKind::Internal, "There's no word to split off there.", "Move the playhead between two words of the caption."));
        }
        let second = Caption { id: self.id(), words: original.words[k..].to_vec(), manual_start: None, ..original.clone() };
        let first = &mut self.captions[at];
        first.words.truncate(k);
        first.manual_end = None;
        self.captions.insert(at + 1, second);
        Ok(())
    }

    fn merge(&mut self, id: u32) -> Result<()> {
        let track = self.timeline();
        let here = track.iter().position(|c| c.id == id).ok_or_else(missing)?;
        let next = track.get(here + 1).ok_or_else(|| AppError::new(ErrorKind::Internal, "There's no caption after this one.", "Select an earlier caption."))?;
        let second = self.captions.remove(self.index(next.id)?);
        let at = self.index(id)?;
        // The joined caption moves as one, so the second half's own move goes into its words.
        let offset = second.shift - self.captions[at].shift;
        for word in &second.words {
            let w = self.word_mut(*word);
            w.start += offset;
            w.end += offset;
        }
        let first = &mut self.captions[at];
        first.words.extend(second.words);
        first.manual_end = second.manual_end;
        first.added |= second.added;
        Ok(())
    }

    fn add(&mut self, at: f64, text: &str) -> Result<()> {
        let new: Vec<&str> = text.split_whitespace().collect();
        if new.is_empty() {
            return Ok(());
        }
        let track = self.timeline();
        // Start after any speech (or hand-set caption) already under the playhead.
        let start = track.iter().filter(|c| c.start <= at + EPS).fold(at.max(0.0), |start, c| {
            let manual_end = self.captions.iter().find(|x| x.id == c.id).and_then(|x| x.manual_end);
            start.max(manual_end.unwrap_or(c.speech_end))
        });
        let limit = track.iter().map(|c| c.start).filter(|s| *s > at).fold(self.settings.duration, f64::min);
        let end = (start + 2.0).min(limit);
        if end - start < 0.2 {
            return Err(AppError::new(ErrorKind::Internal, "There's no room for a caption here.", "Move the playhead into a pause, or shorten the next caption."));
        }
        let total: usize = new.iter().map(|t| t.chars().count()).sum();
        let mut from = start;
        let mut ids = Vec::new();
        for text in new {
            let to = from + (end - start) * text.chars().count() as f64 / total as f64;
            let word = Word { id: self.id(), ..Word::new(text, from, to) };
            ids.push(word.id);
            self.words.push(word);
            from = to;
        }
        self.words.sort_by(|a, b| a.start.total_cmp(&b.start));
        let caption = Caption { id: self.id(), words: ids, manual_start: Some(start), manual_end: None, shift: 0.0, style: None, added: true };
        self.captions.push(caption);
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
