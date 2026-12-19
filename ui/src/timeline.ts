import { clock, h } from "./dom";
import type { Caption } from "./types";

interface Options {
  duration: number;
  onSeek: (t: number) => void;
  onSelect: (id: number, additive: boolean) => void;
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
  const element = h("div", { class: "timeline" }, tools, scroll);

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
        onpointerdown: (e: PointerEvent) => {
          e.stopPropagation();
          options.onSelect(c.id, e.ctrlKey || e.shiftKey);
          options.onSeek(c.start + 0.001);
        },
      },
      c.text,
      held > 2 && h("span", { class: "held", style: `width:${held}px` }),
      c.overridden && h("span", { class: "dot", title: "Styled on its own" }));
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
    h("span", { class: "muted" }, "Captions"),
    h("span", { class: "spacer" }),
    h("button", { class: "ghost", "aria-label": "Zoom out", onclick: () => zoom(0.7) }, "−"),
    h("button", { class: "ghost", "aria-label": "Zoom in", onclick: () => zoom(1.4) }, "+"));

  return {
    element, tools,
    setCaptions: (next: Caption[], sel: Set<number>) => { captions = next; selected = sel; render(); },
    setTime: (t: number) => { time = t; placeHead(); },
  };
}
