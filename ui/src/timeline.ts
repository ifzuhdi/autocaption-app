import { clock, h } from "./dom";
import { icon } from "./icons";
import type { Caption } from "./types";

interface Options {
  duration: number;
  onSeek: (t: number) => void;
  onSelect: (id: number, additive: boolean) => void;
  onTrim: (id: number, start: number | null, end: number | null) => void;
  onMove: (id: number, start: number) => void;
}

/** One caption track under the video. Scroll to move, Ctrl + wheel to zoom. */
export function createTimeline(options: Options) {
  let pxPerSec = 100;
  let captions: Caption[] = [];
  let selected = new Set<number>();
  let time = 0;

  const ruler = h("div", { class: "ruler" });
  const clips = h("div", {});
  const playhead = h("div", { class: "playhead" });
  const track = h("div", { class: "track" }, ruler, clips, playhead);
  const scroll = h("div", { class: "scroll" }, track);
  const tools = h("div", { class: "tools" });
  /** Where the editor puts its own tools: after the label, before zoom. */
  const slot = h("span", { style: "display:contents" });
  const legend = h("div", { class: "legend" },
    h("span", {}, h("i", { class: "unsure" }), "Unsure word"), h("span", {}, h("i", { class: "held" }), "Held through a pause"), h("span", {}, h("i", { class: "own" }), "Styled on its own"));
  const element = h("div", { class: "timeline" }, tools, scroll, legend);

  const at = (e: MouseEvent) => (e.clientX - track.getBoundingClientRect().left) / pxPerSec;

  function zoom(factor: number) {
    const centre = time * pxPerSec - scroll.scrollLeft;
    pxPerSec = Math.max(10, Math.min(600, pxPerSec * factor));
    render();
    scroll.scrollLeft = time * pxPerSec - centre;
  }

  function placeHead() {
    const x = time * pxPerSec;
    playhead.style.left = `${x}px`;
    if (x < scroll.scrollLeft || x > scroll.scrollLeft + scroll.clientWidth - 40) scroll.scrollLeft = x - 40;
  }

  /** Follows the pointer on a caption's edge or body, then reports the new times once. */
  function drag(e: PointerEvent, c: Caption, part: "start" | "end" | "move") {
    const current = () => clips.querySelector<HTMLElement>(`[data-id="${c.id}"]`);
    const from = e.clientX;
    let delta = 0;
    const move = (m: PointerEvent) => {
      if (Math.abs(m.clientX - from) < 3 && delta === 0) return;
      delta = (m.clientX - from) / pxPerSec;
      const start = part === "end" ? c.start : Math.max(0, c.start + delta);
      const end = part === "start" ? c.end : c.end + delta;
      const clip = current();
      if (!clip) return;
      clip.style.left = `${start * pxPerSec}px`;
      clip.style.width = `${Math.max(2, (end - start) * pxPerSec - 1)}px`;
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      if (delta === 0) return;
      if (part === "move") options.onMove(c.id, c.start + delta);
      else options.onTrim(c.id, part === "start" ? c.start + delta : null, part === "end" ? c.end + delta : null);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  }

  function render() {
    track.style.width = `${options.duration * pxPerSec}px`;
    const every = [0.5, 1, 2, 5, 10, 30, 60].find((s) => s * pxPerSec >= 70) ?? 120;
    ruler.replaceChildren(...Array.from({ length: Math.ceil(options.duration / every) }, (_, i) =>
      h("span", { style: `left:${i * every * pxPerSec}px` }, clock(i * every))));
    clips.replaceChildren(...captions.map((c) => {
      const width = Math.max(2, (c.end - c.start) * pxPerSec - 1);
      const held = (c.end - c.speech_end) * pxPerSec;
      return h("div", {
        class: `clip${selected.has(c.id) ? " selected" : ""}${c.words.some((w) => w.confidence < 0.5) ? " unsure" : ""}`,
        style: `left:${c.start * pxPerSec}px;width:${width}px`,
        title: c.text,
        "data-id": c.id,
        tabindex: 0,
        role: "button",
        "aria-pressed": String(selected.has(c.id)),
        onkeydown: (e: KeyboardEvent) => {
          if (e.key !== "Enter" && e.key !== " ") return;
          e.preventDefault();
          e.stopPropagation();
          options.onSeek(c.start + 0.001);
          options.onSelect(c.id, e.ctrlKey || e.shiftKey);
        },
        onpointerdown: (e: PointerEvent) => {
          e.stopPropagation();
          options.onSeek(c.start + 0.001);
          const additive = e.ctrlKey || e.shiftKey;
          if (!additive) drag(e, c, "move");
          options.onSelect(c.id, additive);
        },
      },
      c.text,
      h("span", { class: "edge l", onpointerdown: (e: PointerEvent) => { e.stopPropagation(); options.onSelect(c.id, false); drag(e, c, "start"); } }),
      h("span", { class: "edge r", onpointerdown: (e: PointerEvent) => { e.stopPropagation(); options.onSelect(c.id, false); drag(e, c, "end"); } }),
      held > 2 && h("span", { class: "held", style: `width:${held}px` }),
      c.style && h("span", { class: "dot", title: "Styled on its own" }));
    }));
    placeHead();
  }

  track.addEventListener("pointerdown", (e) => options.onSeek(at(e)));
  scroll.addEventListener("wheel", (e) => {
    e.preventDefault();
    if (e.ctrlKey) zoom(e.deltaY < 0 ? 1.25 : 0.8);
    else scroll.scrollLeft += e.deltaY + e.deltaX;
  }, { passive: false });
  tools.append(
    h("span", { class: "label" }, "Captions"),
    slot,
    h("span", { class: "rule" }),
    h("button", { class: "ghost icon", "aria-label": "Zoom out", title: "Zoom out", onclick: () => zoom(0.7) }, icon("minus")),
    h("button", { class: "ghost icon", "aria-label": "Zoom in", title: "Zoom in", onclick: () => zoom(1.4) }, icon("plus")));

  return {
    element, tools, slot,
    setCaptions: (next: Caption[], sel: Set<number>) => { captions = next; selected = sel; render(); },
    setTime: (t: number) => { time = t; placeHead(); },
  };
}
