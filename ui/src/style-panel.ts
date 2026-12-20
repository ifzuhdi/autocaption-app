import { colourField, note, row, section, selectField, sliderField, switchButton } from "./controls";
import { h } from "./dom";
import { icon } from "./icons";
import type { Style } from "./types";

export interface StyleOptions {
  style: Style;
  fonts: string[];
  change: (patch: Partial<Style>) => void;
  lineChars: number;
  changeLineChars: (chars: number) => void;
  pause: number;
  changePause: (seconds: number) => void;
  /** Editing selected captions only: settings of the whole video are hidden. */
  single: boolean;
  /** The video's size, for positions in its own pixels. */
  width: number;
  height: number;
  /** Moves the picture of the caption while a value is still being dragged. */
  preview: (patch: Partial<Style>) => void;
}

/** The look a new video starts with; mirrors `Style::default` in crates/core/src/style.rs. */
export const DEFAULT_STYLE: Style = {
  font: "Arial", bold: true, size: 64, color: "#FFFFFF", outline_color: "#101010", outline: 4,
  shadow_color: "#000000", shadow_distance: 3, shadow_blur: 4, box_on: false, box_color: "#000000", box_opacity: 60,
  uppercase: false, x: 0.5, y: 0.82, animation: "none", highlight_on: false, highlight_color: "#F2D04B", highlight_scale: 110,
};
const DEFAULT_PAUSE = 3;

/** Whether the advanced settings are shown; kept while the panel is rebuilt after each change. */
let more = false;

/** The Settings tab: text, position, spoken word and box, with outline, shadow, motion, lines and pauses behind More. */
export function styleTab({ style, fonts, change, lineChars, changeLineChars, pause, changePause, single, width, height, preview }: StyleOptions): Node[] {
  const reset = (...keys: (keyof Style)[]) => () => change(Object.fromEntries(keys.map((k) => [k, DEFAULT_STYLE[k]])) as Partial<Style>);
  const slider = (label: string, key: keyof Style, min: number, max: number) =>
    row(label, sliderField(label, String(key), Number(style[key]), min, max, (value) => change({ [key]: value })), reset(key));
  const colour = (label: string, key: keyof Style) =>
    row(label, colourField(label, String(key), String(style[key]), (value) => change({ [key]: value })), reset(key));
  const toggle = (label: string, key: keyof Style) =>
    row(label, switchButton(label, Boolean(style[key]), (value) => change({ [key]: value }), `switch-${key}`), reset(key));
  const onOff = (key: keyof Style) => ({ value: Boolean(style[key]), change: (value: boolean) => change({ [key]: value }) });
  const fontNames = (fonts.includes(style.font) ? fonts : [style.font, ...fonts]).map((f): [string, string] => [f, f]);
  const defaultChars = height > width ? 20 : 42;

  return [
    section("Text", [
      row("Font", selectField("Font", "font", fontNames, style.font, (value) => change({ font: value })), reset("font")),
      slider("Size (px)", "size", 16, 300),
      toggle("Bold", "bold"),
      toggle("Uppercase", "uppercase"),
      colour("Colour", "color"),
    ]),
    positionSection({ style, change, width, height, preview }),
    section("Spoken word", [
      colour("Colour", "highlight_color"),
      slider("Size (%)", "highlight_scale", 100, 150),
      note("Shows with three words or sentences."),
    ], { on: onOff("highlight_on"), key: "Spoken word" }),
    section("Box", [colour("Colour", "box_color"), slider("Opacity (%)", "box_opacity", 0, 100)], { on: onOff("box_on"), key: "Box", collapsed: !style.box_on }),
    moreSection([
      section("Outline", [colour("Colour", "outline_color"), slider("Thickness (px)", "outline", 0, 30)]),
      section("Shadow", [colour("Colour", "shadow_color"), slider("Distance (px)", "shadow_distance", 0, 40), slider("Softness (px)", "shadow_blur", 0, 30)]),
      section("Motion", [row("Entrance", selectField("Entrance", "animation",
        [["none", "None"], ["fade", "Fade"], ["pop", "Pop"], ["slide_up", "Slide up"]], style.animation, (value) => change({ animation: value as Style["animation"] })), reset("animation"))]),
      !single && section("Lines", [row("Line width (chars)", sliderField("Line width, characters", "line-chars", lineChars, 8, 80, (value) => changeLineChars(Math.round(value))), () => changeLineChars(defaultChars))]),
      !single && section("Pauses", [row("Clear after (s)", sliderField("Clear after, seconds", "pause", pause, 0, 30, changePause, 0.5), () => changePause(DEFAULT_PAUSE))]),
    ]),
  ];
}

/** The More disclosure: closed until asked, and left as it was when the panel is rebuilt. */
function moreSection(parts: (Node | false)[]): Node {
  return h("details", { class: "more", open: more, ontoggle: (e: Event) => { more = (e.target as HTMLDetailsElement).open; } },
    h("summary", { "data-key": "more" }, "More", h("span", { class: "sub" }, "Outline, shadow, motion, lines, pauses"), icon("chevron")),
    ...parts);
}

/** The Position section: X and Y in the video's own pixels, and Top, Middle, Bottom. */
function positionSection({ style, change, width, height, preview }: Pick<StyleOptions, "style" | "change" | "width" | "height" | "preview">): Node {
  /** Position as DaVinci shows it: pixels from the centre, up is positive. Type it, or drag
   * sideways on the number (hold Shift to go slowly). */
  const axis = (label: string, letter: string, size: number, value: number, patch: (pixels: number) => Partial<Style>) => {
    const input = h("input", { type: "number", "aria-label": label, "data-key": `axis-${letter}`, value: String(Math.round(value)) });
    const clamp = (v: number) => Math.round(Math.max(-size / 2, Math.min(size / 2, v)));
    const commit = () => { if (Number.isFinite(input.valueAsNumber)) change(patch(clamp(input.valueAsNumber))); };
    input.addEventListener("change", commit);
    const box = h("span", { class: "axis" }, input);
    box.addEventListener("pointerdown", (down) => {
      if (down.target === input && document.activeElement === input) return;
      const from = input.valueAsNumber || 0;
      let at = down.clientX;
      let now = from;
      let dragging = false;
      const move = (e: PointerEvent) => {
        if (!dragging && Math.abs(e.clientX - down.clientX) < 3) return;
        dragging = true;
        now = clamp(now + (e.clientX - at) * (e.shiftKey ? 0.5 : 4));
        at = e.clientX;
        input.value = String(now);
        preview(patch(now));
      };
      const up = () => {
        window.removeEventListener("pointermove", move);
        window.removeEventListener("pointerup", up);
        if (dragging) change(patch(now));
      };
      window.addEventListener("pointermove", move);
      window.addEventListener("pointerup", up);
    });
    return box;
  };
  const places = [["Top", 0.16], ["Middle", 0.55], ["Bottom", 0.82]] as const;
  const place = h("div", { class: "segmented wide", role: "group", "aria-label": "Place" }, ...places.map(([name, y]) =>
    h("button", { type: "button", "aria-checked": String(Math.abs(style.y - y) < 0.001), role: "radio", onclick: () => change({ x: 0.5, y }) }, name)));
  return section("Position", [
    row("X", axis("Position X", "X", width, (style.x - 0.5) * width, (px) => ({ x: px / width + 0.5 })), () => change({ x: DEFAULT_STYLE.x })),
    row("Y", axis("Position Y", "Y", height, (0.5 - style.y) * height, (px) => ({ y: 0.5 - px / height })), () => change({ y: DEFAULT_STYLE.y })),
    row("Place", place),
    note("Drag a number, or the caption on the video. Shift is slower."),
  ]);
}
