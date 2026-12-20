//! Turns the caption track and its look into one ASS document: the single description of
//! what appears on screen, used by both the preview and the export.
use crate::engine::{Mode, Shown, ShownWord};
use crate::style::{Animation, Style};
use std::fmt::Write;

/// Line height as a part of the font size.
const LINE: f64 = 1.2;

fn colour(hex: &str, alpha: u8) -> String {
    let h = hex.trim_start_matches('#');
    let part = |i: usize| h.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).unwrap_or(255);
    format!("&H{alpha:02X}{:02X}{:02X}{:02X}", part(4), part(2), part(0))
}

fn override_colour(hex: &str) -> String {
    format!("&H{}&", &colour(hex, 0)[4..])
}

fn stamp(cs: i64) -> String {
    format!("{}:{:02}:{:02}.{:02}", cs / 360_000, cs / 6_000 % 60, cs / 100 % 60, cs % 100)
}

fn centis(t: f64) -> i64 {
    (t * 100.0).round() as i64
}

/// Braces and backslashes would be read as ASS commands.
fn clean(text: &str, uppercase: bool) -> String {
    let t: String = text.chars().filter(|c| *c != '\\' && *c != '\n' && *c != '\r').map(|c| match c { '{' => '(', '}' => ')', c => c }).collect();
    if uppercase { t.to_uppercase() } else { t }
}

struct Sheet {
    styles: String,
    events: String,
}

impl Sheet {
    #[allow(clippy::too_many_arguments)]
    fn style(&mut self, name: &str, s: &Style, size: f64, primary: &str, outline: &str, border: u8, width: f64) {
        let bold = if s.bold { -1 } else { 0 };
        let font = s.font.replace([',', '\n', '\r'], " ");
        let _ = writeln!(self.styles, "Style: {name},{font},{size:.2},{primary},{primary},{outline},&HFF000000,{bold},0,0,0,100,100,0,0,{border},{width:.2},0,2,0,0,0,1");
    }

    fn event(&mut self, layer: u8, from: i64, to: i64, style: &str, tags: &str, text: &str) {
        let _ = writeln!(self.events, "Dialogue: {layer},{},{},{style},,0,0,0,,{{{tags}}}{text}", stamp(from), stamp(to));
    }
}

/// Where a line sits, with the entrance animation when the caption is only just appearing.
fn place(x: f64, y: f64, animation: Animation, entering: bool, unit: f64) -> String {
    match (animation, entering) {
        (Animation::SlideUp, true) => format!("\\an2\\move({x:.1},{:.1},{x:.1},{y:.1},0,150)", y + 30.0 * unit),
        (Animation::Fade, true) => format!("\\an2\\pos({x:.1},{y:.1})\\fad(150,0)"),
        (Animation::Pop, true) => format!("\\an2\\pos({x:.1},{y:.1})\\fscx80\\fscy80\\t(0,120,\\fscx100\\fscy100)"),
        _ => format!("\\an2\\pos({x:.1},{y:.1})"),
    }
}

pub fn build(captions: &[Shown], look: &Style, width: u32, height: u32, mode: Mode) -> String {
    let unit = f64::from(width.min(height)) / 1080.0;
    let mut sheet = Sheet { styles: String::new(), events: String::new() };
    for c in captions {
        let s = c.style.as_ref().map_or_else(|| look.clone(), |patch| look.with(patch));
        let (from, to) = (centis(c.start), centis(c.end));
        if to <= from {
            continue;
        }
        let size = s.size * unit;
        let edge = s.outline * unit;
        let id = c.id;
        let shadowed = s.shadow_distance > 0.0 || s.shadow_blur > 0.0;
        if s.box_on {
            let alpha = (255.0 * (1.0 - s.box_opacity / 100.0)).clamp(0.0, 255.0) as u8;
            let fill = colour(&s.box_color, alpha);
            sheet.style(&format!("B{id}"), &s, size, "&HFF000000", &fill, 3, (size * 0.18).max(edge));
        }
        if shadowed {
            let shade = colour(&s.shadow_color, 0x40);
            sheet.style(&format!("S{id}"), &s, size, &shade, &shade, 1, edge);
        }
        sheet.style(&format!("T{id}"), &s, size, &colour(&s.color, 0), &colour(&s.outline_color, 0), 1, edge);

        // With highlighting on, the caption is cut into one stretch per spoken word.
        let highlighting = s.highlight_on && mode != Mode::Word;
        let mut cuts = vec![from];
        if highlighting {
            cuts.extend(c.words.iter().skip(1).map(|w| centis(w.start)).filter(|t| *t > from && *t < to));
        }
        cuts.push(to);
        cuts.dedup();

        let lines = c.line_words.len();
        for (row, indexes) in c.line_words.iter().enumerate() {
            let words: Vec<&ShownWord> = indexes.iter().map(|i| &c.words[*i]).collect();
            let texts: Vec<String> = words.iter().map(|w| clean(&w.text, s.uppercase)).collect();
            // An enlarged word grows on both sides, so it gets extra hard spaces around it. They
            // are plain characters in every layer: a spacing command would split the box.
            let longest = texts.iter().map(|t| t.chars().count()).max().unwrap_or(0) as f64;
            let grows = if highlighting { (s.highlight_scale / 100.0 - 1.0).max(0.0) } else { 0.0 };
            let extra = if grows > 0.0 { (grows * longest * 0.33 / 0.28).round().max(1.0) as usize } else { 0 };
            let space = format!(" {}", "\\h".repeat(extra));
            let plain = texts.join(&space);
            let x = s.x * f64::from(width);
            let y = s.y * f64::from(height) - (lines - 1 - row) as f64 * size * LINE;
            if s.box_on {
                sheet.event(0, from, to, &format!("B{id}"), &place(x, y, s.animation, true, unit), &plain);
            }
            if shadowed {
                // The shadow is cast by the letters alone: libass softens only the rim of an
                // outlined shape, which leaves a hard dark copy inside. It is pushed out by
                // the outline's width so it still shows past it.
                let d = s.shadow_distance * unit + edge;
                let tags = format!("{}\\bord0\\blur{:.2}", place(x + d, y + d, s.animation, true, unit), s.shadow_blur * unit);
                sheet.event(1, from, to, &format!("S{id}"), &tags, &plain);
            }
            for (step, stretch) in cuts.windows(2).enumerate() {
                let (a, b) = (stretch[0], stretch[1]);
                let tags = place(x, y, s.animation, step == 0, unit);
                let spoken = highlighting.then(|| c.words.iter().rposition(|w| centis(w.start) <= a).unwrap_or(0));
                match spoken.and_then(|n| indexes.iter().position(|i| *i == n)) {
                    None => sheet.event(2, a, b, &format!("T{id}"), &tags, &plain),
                    Some(at) => {
                        // Two copies on the same centre: one without the word, one with only
                        // the word, larger. The line never moves.
                        let rest: Vec<String> = texts.iter().enumerate().map(|(i, t)| if i == at { format!("{{\\alpha&HFF&}}{t}{{\\alpha&H00&}}") } else { t.clone() }).collect();
                        sheet.event(2, a, b, &format!("T{id}"), &tags, &rest.join(&space));
                        let scale = s.highlight_scale;
                        let only: Vec<String> = texts
                            .iter()
                            .enumerate()
                            .map(|(i, t)| if i == at {
                                format!("{{\\alpha&H00&\\c{}\\fscx{scale:.0}\\fscy{scale:.0}}}{t}{{\\alpha&HFF&\\c{}\\fscx100\\fscy100}}", override_colour(&s.highlight_color), override_colour(&s.color))
                            } else {
                                t.clone()
                            })
                            .collect();
                        sheet.event(3, a, b, &format!("T{id}"), &format!("{tags}\\alpha&HFF&"), &only.join(&space));
                    }
                }
            }
        }
    }
    format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: {width}\nPlayResY: {height}\nWrapStyle: 2\nScaledBorderAndShadow: yes\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n{}\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n{}",
        sheet.styles, sheet.events
    )
}
