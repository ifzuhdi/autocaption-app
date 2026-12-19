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
