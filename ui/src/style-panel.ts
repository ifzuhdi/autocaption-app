import { h } from "./dom";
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

/** Whether the advanced settings are shown; kept while the panel is rebuilt after each change. */
let more = false;

/** Builds the Style tab from the current values; every change is sent as a small patch. */
export function stylePanel({ style, fonts, change, lineChars, changeLineChars, pause, changePause, single, width, height, preview }: StyleOptions): Node[] {
  const row = (label: string, input: HTMLElement) => h("label", { class: "row" }, h("span", {}, label), input);
  const number = (label: string, key: keyof Style, min: number, max: number) =>
    row(label, h("input", { type: "number", min: String(min), max: String(max), value: String(style[key]), onchange: (e: Event) => {
      const value = (e.target as HTMLInputElement).valueAsNumber;
      if (Number.isFinite(value)) change({ [key]: Math.max(min, Math.min(max, value)) });
    } }));
  const colour = (label: string, key: keyof Style) =>
    row(label, h("input", { type: "color", value: String(style[key]), onchange: (e: Event) => change({ [key]: (e.target as HTMLInputElement).value }) }));
  const toggle = (label: string, key: keyof Style) =>
    row(label, h("input", { type: "checkbox", checked: Boolean(style[key]), onchange: (e: Event) => change({ [key]: (e.target as HTMLInputElement).checked }) }));
  const section = (title: string, ...rows: (Node | false)[]) => h("section", {}, h("h3", {}, title), ...rows);

  const font = h("select", { "aria-label": "Font", onchange: (e: Event) => change({ font: (e.target as HTMLSelectElement).value }) },
    ...(fonts.includes(style.font) ? fonts : [style.font, ...fonts]).map((f) => h("option", { value: f, selected: f === style.font }, f)));

  /** Position as DaVinci shows it: pixels from the centre, up is positive. Type it, or drag
   * sideways on the number (hold Shift to go slowly). */
  const axis = (label: string, size: number, value: number, patch: (pixels: number) => Partial<Style>) => {
    const input = h("input", { type: "number", class: "scrub", "aria-label": label, value: String(Math.round(value)) });
    const clamp = (v: number) => Math.round(Math.max(-size / 2, Math.min(size / 2, v)));
    const commit = () => { if (Number.isFinite(input.valueAsNumber)) change(patch(clamp(input.valueAsNumber))); };
    input.addEventListener("change", commit);
    input.addEventListener("pointerdown", (down) => {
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
    return row(label, input);
  };

  return ([
    section("Position",
      axis("Position X", width, (style.x - 0.5) * width, (px) => ({ x: px / width + 0.5 })),
      axis("Position Y", height, (0.5 - style.y) * height, (px) => ({ y: 0.5 - px / height })),
      h("div", { class: "segmented wide", role: "group", "aria-label": "Place" }, ...([["Top", 0.16], ["Middle", 0.55], ["Bottom", 0.82]] as const).map(([name, y]) =>
        h("button", { class: Math.abs(style.y - y) < 0.001 ? "on" : "", onclick: () => change({ x: 0.5, y }) }, name))),
      h("p", { class: "hint" }, "Drag a number sideways, or drag the caption on the video."),
      !single && row("Line width (letters)", h("input", { type: "number", min: "8", max: "80", value: String(lineChars), onchange: (e: Event) => {
        const value = (e.target as HTMLInputElement).valueAsNumber;
        if (Number.isFinite(value)) changeLineChars(Math.round(value));
      } }))),
    section("Text", row("Font", font), number("Size", "size", 16, 300), toggle("Bold", "bold"), toggle("Uppercase", "uppercase"), colour("Colour", "color")),
    section("Spoken word", toggle("Highlight it", "highlight_on"), colour("Colour", "highlight_color"), number("Size %", "highlight_scale", 100, 150),
      h("p", { class: "hint" }, "Shows with three words or sentences.")),
    section("Box", toggle("Show a box", "box_on"), colour("Colour", "box_color"), number("Opacity %", "box_opacity", 0, 100)),
    h("details", { open: more, ontoggle: (e: Event) => { more = (e.target as HTMLDetailsElement).open; } },
      h("summary", {}, "More"),
      section("Outline", colour("Colour", "outline_color"), number("Thickness", "outline", 0, 30)),
      section("Shadow", colour("Colour", "shadow_color"), number("Distance", "shadow_distance", 0, 40), number("Softness", "shadow_blur", 0, 30)),
      section("Motion",
        row("Entrance", h("select", { onchange: (e: Event) => change({ animation: (e.target as HTMLSelectElement).value as Style["animation"] }) },
          ...([["none", "None"], ["fade", "Fade"], ["pop", "Pop"], ["slide_up", "Slide up"]] as const).map(([value, name]) => h("option", { value, selected: style.animation === value }, name))))),
      !single && section("Pauses",
        row("Clear after (seconds)", h("input", { type: "number", min: "0", max: "30", step: "0.5", value: String(pause), onchange: (e: Event) => {
          const value = (e.target as HTMLInputElement).valueAsNumber;
          if (Number.isFinite(value)) changePause(value);
        } })))),
  ] as (Node | false)[]).filter((n): n is Node => n !== false);
}
