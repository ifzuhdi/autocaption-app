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
}

/** Builds the Style tab from the current values; every change is sent as a small patch. */
export function stylePanel({ style, fonts, change, lineChars, changeLineChars, pause, changePause, single }: StyleOptions): Node[] {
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

  return ([
    section("Text", row("Font", font), number("Size", "size", 16, 300), toggle("Bold", "bold"), toggle("Uppercase", "uppercase"), colour("Colour", "color")),
    section("Outline", colour("Colour", "outline_color"), number("Thickness", "outline", 0, 30)),
    section("Shadow", colour("Colour", "shadow_color"), number("Distance", "shadow_distance", 0, 40), number("Softness", "shadow_blur", 0, 30)),
    section("Motion",
      row("Entrance", h("select", { onchange: (e: Event) => change({ animation: (e.target as HTMLSelectElement).value as Style["animation"] }) },
        ...([["none", "None"], ["fade", "Fade"], ["pop", "Pop"], ["slide_up", "Slide up"]] as const).map(([value, name]) => h("option", { value, selected: style.animation === value }, name))))),
    section("Spoken word", toggle("Highlight it", "highlight_on"), colour("Colour", "highlight_color"), number("Size %", "highlight_scale", 100, 150),
      h("p", { class: "muted" }, "Shows with three words or sentences.")),
    section("Position",
      h("div", { class: "buttons" }, ...([["Top", 0.16], ["Middle", 0.55], ["Bottom", 0.82]] as const).map(([name, y]) =>
        h("button", { class: Math.abs(style.y - y) < 0.001 ? "on" : "", onclick: () => change({ x: 0.5, y }) }, name))),
      !single && row("Line width (letters)", h("input", { type: "number", min: "8", max: "80", value: String(lineChars), onchange: (e: Event) => {
        const value = (e.target as HTMLInputElement).valueAsNumber;
        if (Number.isFinite(value)) changeLineChars(Math.round(value));
      } })),
      h("p", { class: "muted" }, "You can also drag the caption on the video.")),
    !single && section("Pauses",
      row("Clear after (seconds)", h("input", { type: "number", min: "0", max: "30", step: "0.5", value: String(pause), onchange: (e: Event) => {
        const value = (e.target as HTMLInputElement).valueAsNumber;
        if (Number.isFinite(value)) changePause(value);
      } }))),
    section("Box", toggle("Show a box", "box_on"), colour("Colour", "box_color"), number("Opacity %", "box_opacity", 0, 100)),
  ] as (Node | false)[]).filter((n): n is Node => n !== false);
}
