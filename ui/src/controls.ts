import { h } from "./dom";
import { icon } from "./icons";

/** Which sections the person has collapsed; kept while panels are rebuilt after each change. */
const closed = new Set<string>();

interface SectionOptions {
  /** A switch in the header, for a section that can be turned off. */
  on?: { value: boolean; change: (value: boolean) => void };
  /** Padding for a body of stacked blocks instead of rows. */
  stack?: boolean;
  /** Collapsed the first time it is shown. */
  collapsed?: boolean;
  key?: string;
  /** Small buttons in the header, before the chevron. */
  actions?: Node[];
}

const seen = new Set<string>();

/** A section: a header row with its title, an optional on/off switch and a chevron, then the body. */
export function section(title: string, body: (Node | false | null | undefined)[], { on, stack = false, collapsed = false, key = title, actions = [] }: SectionOptions = {}) {
  if (collapsed && !seen.has(key)) closed.add(key);
  seen.add(key);
  const content = h("div", { class: `sec-body${stack ? " stack" : ""}`, id: `sec-${key.replace(/\W+/g, "-")}` }, ...body);
  const chevron = h("button", { class: "chev", type: "button", "aria-label": `${title}`, "data-key": `chev-${key}` }, icon("chevron"));
  const element = h("div", { class: `sec${closed.has(key) ? " closed" : ""}${on && !on.value ? " off" : ""}` },
    h("div", { class: "sec-head" }, h("h3", {}, title), ...actions, on && switchButton(title, on.value, on.change, `switch-${key}`), chevron), content);
  const show = () => { chevron.setAttribute("aria-expanded", String(!closed.has(key))); chevron.setAttribute("aria-controls", content.id); };
  chevron.addEventListener("click", () => {
    if (closed.has(key)) closed.delete(key); else closed.add(key);
    element.classList.toggle("closed", closed.has(key));
    show();
  });
  show();
  return element;
}

export function switchButton(label: string, value: boolean, change: (value: boolean) => void, key?: string) {
  return h("button", { class: "switch", type: "button", role: "switch", "aria-checked": String(value), "aria-label": label, "data-key": key,
    onclick: (e: Event) => change((e.currentTarget as HTMLElement).getAttribute("aria-checked") !== "true") });
}

/** One row: the label right-aligned in a fixed column, the control, and a reset that shows on hover or focus. */
export function row(label: string, control: Node | Node[], reset?: () => void, extra = "") {
  return h("div", { class: `row${extra}` },
    h("span", { class: "lab" }, label),
    h("div", { class: "ctrl" }, ...(Array.isArray(control) ? control : [control])),
    reset ? h("button", { class: "reset", type: "button", "aria-label": `Reset ${label}`, title: "Reset to default", onclick: reset }, icon("reset", 12)) : h("span", {}));
}

/** A line of small print under the controls, lined up with them. */
export const note = (text: string) => h("div", { class: "row note" }, h("span", {}), h("p", { class: "hint" }, text));

/** A slider and a compact number side by side. `commit` runs once the value settles. */
export function sliderField(label: string, key: string, value: number, min: number, max: number, commit: (value: number) => void, step = 1) {
  const percent = (v: number) => `${((Math.min(max, Math.max(min, v)) - min) / (max - min)) * 100}%`;
  const range = h("input", { class: "slider", type: "range", min: String(min), max: String(max), step: String(step), value: String(value), "aria-label": label, "data-key": key });
  const number = h("input", { class: "num", type: "number", min: String(min), max: String(max), step: String(step), value: String(value), "aria-label": `${label}, number`, "data-key": `${key}-number` });
  range.style.setProperty("--v", percent(value));
  range.addEventListener("input", () => { number.value = range.value; range.style.setProperty("--v", percent(Number(range.value))); });
  range.addEventListener("change", () => commit(Number(range.value)));
  number.addEventListener("change", () => {
    if (!Number.isFinite(number.valueAsNumber)) return;
    commit(Math.max(min, Math.min(max, number.valueAsNumber)));
  });
  return [range, number];
}

/** A drop-down, drawn quietly with a chevron. */
export function selectField(label: string, key: string, options: [string, string][], value: string, change: (value: string) => void) {
  const select = h("select", { "aria-label": label, "data-key": key, onchange: (e: Event) => change((e.target as HTMLSelectElement).value) },
    ...options.map(([v, name]) => h("option", { value: v, selected: v === value }, name)));
  return h("div", { class: "select" }, select, icon("chevron", 14));
}

/** A colour: the swatch opens the picker and the hex value sits beside it. */
export function colourField(label: string, key: string, value: string, change: (value: string) => void) {
  const hex = h("span", { class: "hex mono" }, value.toUpperCase());
  const input = h("input", { class: "swatch", type: "color", value, "aria-label": label, "data-key": key });
  input.addEventListener("input", () => { hex.textContent = input.value.toUpperCase(); });
  input.addEventListener("change", () => change(input.value));
  return [input, hex];
}
