mod words;
use autocaption_core::engine::Mode;
use autocaption_core::render::Renderer;
use autocaption_core::{ass, style::Style};
use words::*;

fn draw(script: &str, mode: Mode, w: u32, h: u32, t: f64) -> Option<(u32, u32, u32, u32)> {
    let document = ass::build(&doc(script, mode).timeline(), &Style::default(), w, h, mode);
    let mut r = Renderer::new(w, h).unwrap();
    r.load(&document).unwrap();
    r.render(t).frame.map(|f| {
        assert_eq!(f.rgba.len() as u32, f.w * f.h * 4);
        (f.x, f.y, f.w, f.h)
    })
}

#[test]
fn a_caption_is_drawn_near_the_lower_part_of_both_shapes() {
    for (w, h) in [(1080, 1920), (1920, 1080)] {
        let (x, y, cw, ch) = draw("hello there", Mode::Three, w, h, 0.2).expect("something drawn");
        assert!(x + cw <= w && y + ch <= h);
        assert!(y > h / 2, "drawn in the lower half, got y={y}");
        let centre = x + cw / 2;
        assert!(centre.abs_diff(w / 2) < w / 50, "centred, got {centre}");
        assert!(ch > h / 60);
    }
}

#[test]
fn nothing_is_drawn_when_no_caption_is_on_screen() {
    assert_eq!(draw("hello", Mode::Word, 320, 180, 30.0), None);
    assert_eq!(draw("", Mode::Word, 320, 180, 0.0), None);
}

#[test]
fn long_text_stays_inside_a_vertical_frame() {
    let (x, _, w, h) = draw("unbelievably wonderful pourover technique.", Mode::Sentence, 1080, 1920, 0.2).unwrap();
    assert!(x > 0 && x + w < 1080);
    assert!(h > 60, "two lines");
}

#[test]
fn the_document_says_the_text_and_times() {
    let d = ass::build(&doc("hi {there}\\ friend.", Mode::Three).timeline(), &Style::default(), 1080, 1920, Mode::Three);
    assert!(d.contains("PlayResX: 1080") && d.contains("PlayResY: 1920"));
    assert!(d.contains("0:00:00.00,"));
    assert!(d.contains("hi (there) friend."), "{d}");
}

#[test]
fn an_unchanged_frame_is_reported_as_unchanged() {
    let document = ass::build(&doc("hello", Mode::Word).timeline(), &Style::default(), 640, 360, Mode::Word);
    let mut r = Renderer::new(640, 360).unwrap();
    r.load(&document).unwrap();
    assert!(r.render(0.1).changed);
    assert!(!r.render(0.2).changed);
    assert!(r.render(20.0).changed);
}
