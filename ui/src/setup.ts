import { invoke } from "@tauri-apps/api/core";
import { h } from "./dom";
import { progressCard } from "./job";
import type { Mode, Opened, View } from "./types";

interface Callbacks { onDone: (view: View) => void; onBack: () => void; onError: (e: unknown) => void }

const MODES: [Mode, string, string][] = [
  ["word", "One word", "Each word appears as it is spoken"],
  ["three", "Up to three words", "Short groups that break at natural pauses"],
  ["sentence", "Sentences", "Whole phrases on at most two lines"],
];

/** Choose how captions should look like, then transcribe. */
export function showSetup(video: Opened, done: Callbacks): HTMLElement {
  let mode: Mode = video.view?.mode ?? "three";
  const centre = h("div", { class: "center" });
  const screen = h("div", { class: "screen" },
    h("div", { class: "topbar" }, h("button", { class: "ghost", onclick: done.onBack }, "Back"), h("h1", {}, video.name)),
    centre);

  async function start() {
    const job = progressCard("Preparing audio");
    centre.replaceChildren(job.element);
    try {
      done.onDone(await invoke<View>("transcribe", { request: { language: "en", model: "accurate", names: [] }, mode }));
    } catch (e) {
      centre.replaceChildren(form);
      done.onError(e);
    } finally {
      job.done();
    }
  }

  const form = h("div", { class: "card" },
    h("h2", {}, "How should captions appear?"),
    ...MODES.map(([value, name, hint]) => h("label", { class: "row" },
      h("span", {}, h("b", { style: "font-weight:500;color:var(--text)" }, name), h("br"), hint),
      h("input", { type: "radio", name: "mode", checked: value === mode, onchange: () => { mode = value; } }))),
    video.view && h("p", { class: "muted" }, "Transcribing again replaces every caption and edit for this video."),
    h("p", { class: "muted" }, `The accurate model takes about ${Math.max(1, Math.round(video.media.duration * 1.5 / 60))} min for this video.`),
    h("button", { class: "primary", onclick: start }, "Transcribe"));
  centre.append(form);
  return screen;
}
