mod words;
use autocaption_core::engine::Mode;
use autocaption_core::render::Renderer;
use autocaption_core::style::{Animation, Style};
use autocaption_core::ass;
use words::*;

fn built(style: &Style, mode: Mode) -> String {
    ass::build(&doc("make nice coffee.", mode).timeline(), style, 1080, 1920, mode)
}

#[test]
fn each_entrance_animation_is_written_into_the_document() {
    for (animation, tag) in [(Animation::Fade, "\\fad("), (Animation::Pop, "\\t(0,120"), (Animation::SlideUp, "\\move(")] {
        let out = built(&Style { animation, ..Style::default() }, Mode::Three);
        assert!(out.contains(tag), "{animation:?}: {out}");
    }
    assert!(!built(&Style::default(), Mode::Three).contains("\\fad("));
}

#[test]
fn the_spoken_word_is_highlighted_in_turn_but_not_in_word_mode() {
    let style = Style { highlight_on: true, ..Style::default() };
    let out = built(&style, Mode::Three);
    assert_eq!(out.matches("\\fscx110").count(), 3, "once per word: {out}");
    assert!(!built(&style, Mode::Word).contains("\\fscx110"));
}

#[test]
fn a_larger_spoken_word_does_not_move_the_line() {
    let style = Style { highlight_on: true, highlight_scale: 130.0, shadow_distance: 0.0, shadow_blur: 0.0, outline: 0.0, ..Style::default() };
    let out = built(&style, Mode::Three);
    let mut r = Renderer::new(1080, 1920).unwrap();
    r.load(&out).unwrap();
    // The last word doesn't move while the first is highlighted or the second.
    let right_edge = |r: &mut Renderer, t| {
        let f = r.render(t).frame.unwrap();
        f.x + f.w
    };
    let (a, b) = (right_edge(&mut r, 0.1), right_edge(&mut r, 0.5));
    assert!(a.abs_diff(b) <= 2, "{a} {b}");
}

#[test]
fn a_larger_spoken_word_leaves_a_gap_before_it() {
    let style = Style { highlight_on: true, uppercase: true, size: 90.0, shadow_distance: 0.0, shadow_blur: 0.0, outline: 0.0, ..Style::default() };
    let mut r = Renderer::new(1080, 1920).unwrap();
    r.load(&ass::build(&doc("the materials", Mode::Three).timeline(), &style, 1080, 1920, Mode::Three)).unwrap();
    // While "materials" is spoken, compare where "the" ends with where the yellow word starts.
    let f = r.render(0.5).frame.unwrap();
    let columns = |wanted: &dyn Fn(&[u8]) -> bool| -> Vec<u32> {
        f.rgba.chunks(4).enumerate().filter(|(_, p)| p[3] > 128 && wanted(p)).map(|(i, _)| i as u32 % f.w).collect()
    };
    let yellow_from = columns(&|p| p[2] < 140).into_iter().min().unwrap();
    let white_to = columns(&|p| p[2] > 200).into_iter().max().unwrap();
    assert!(yellow_from > white_to + 14, "gap from {white_to} to {yellow_from}");
}

#[test]
fn a_soft_shadow_stays_soft_with_an_outline() {
    let style = Style { size: 90.0, outline: 4.0, shadow_distance: 12.0, shadow_blur: 10.0, ..Style::default() };
    let out = ass::build(&doc("materials", Mode::Three).timeline(), &style, 1080, 1920, Mode::Three);
    // Draw the shadow layer alone: a soft edge never jumps from clear to solid.
    let shadow: String = out.lines().filter(|l| !l.starts_with("Dialogue: 2")).map(|l| format!("{l}\n")).collect();
    let mut r = Renderer::new(1080, 1920).unwrap();
    r.load(&shadow).unwrap();
    let f = r.render(0.2).frame.unwrap();
    let alpha: Vec<u8> = f.rgba.chunks(4).map(|p| p[3]).collect();
    let jump = alpha.chunks(f.w as usize).flat_map(|row| row.windows(2)).map(|p| p[0].abs_diff(p[1])).max().unwrap();
    assert!(jump < 60, "hard edge in the shadow: {jump}");
}
