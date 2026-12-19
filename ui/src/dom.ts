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
