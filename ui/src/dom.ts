type Child = Node | string | null | false | undefined;
type Props = Record<string, unknown>;

/** Builds an element. `on*` props become listeners, other props are set on the element. */
export function h<K extends keyof HTMLElementTagNameMap>(tag: K, props: Props = {}, ...children: (Child | Child[])[]): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (value === undefined || value === null) continue;
    if (key.startsWith("on")) el.addEventListener(key.slice(2), value as EventListener);
    else if (key === "class") el.className = value as string;
    else if (key === "style") el.setAttribute("style", value as string);
    else if (key.startsWith("aria-") || key.startsWith("data-")) el.setAttribute(key, String(value));
    else (el as unknown as Props)[key] = value;
  }
  for (const child of children.flat()) if (child !== null && child !== false && child !== undefined) el.append(child);
  return el;
}

export const clock = (s: number) => {
  const m = Math.floor(s / 60);
  return `${String(m).padStart(2, "0")}:${(s - m * 60).toFixed(2).padStart(5, "0")}`;
};

/** A segmented control: one choice of a few, with arrow keys like a radio group.
 * `choose` may refuse a change by resolving to false. */
export function segmented<T extends string>(label: string, options: [T, string, Node?][], value: T, choose: (value: T) => boolean | Promise<boolean>, wide = false) {
  let current = value;
  // An option with its own content (an icon) is named for screen readers and tooltips by its label.
  const buttons = options.map(([v, name, content]) => h("button", { type: "button", role: "radio", "data-value": v, title: content ? name : undefined, "aria-label": content ? name : undefined, onclick: () => void pick(v) }, content ?? name));
  const element = h("div", { class: `segmented${wide ? " wide" : ""}`, role: "radiogroup", "aria-label": label }, ...buttons);
  const set = (v: T) => {
    current = v;
    buttons.forEach((b) => { const on = b.dataset.value === v; b.setAttribute("aria-checked", String(on)); b.tabIndex = on ? 0 : -1; });
  };
  async function pick(v: T) {
    if (v === current) return;
    if (await choose(v)) set(v);
  }
  element.addEventListener("keydown", (e) => {
    const step = e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    e.stopPropagation();
    const i = (options.findIndex(([v]) => v === current) + step + options.length) % options.length;
    buttons[i].focus();
    void pick(options[i][0]);
  });
  set(value);
  return { element, set };
}

/** The caption modes, named as the segmented control shows them. */
export const MODE_NAMES: [string, string][] = [["word", "Word"], ["three", "3 words"], ["sentence", "Sentence"]];
