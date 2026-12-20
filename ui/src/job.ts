import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { h } from "./dom";

interface Progress { stage: string; fraction: number; eta: number | null }

const STAGES: Record<string, string> = {
  preparing: "Preparing audio", loading: "Loading the speech model", transcribing: "Transcribing",
  aligning: "Aligning words", rendering: "Rendering", exporting: "Exporting", preview: "Preparing a lighter preview",
};

const left = (s: number) => (s < 90 ? `about ${Math.max(5, Math.round(s / 5) * 5)} seconds left` : `about ${Math.round(s / 60)} minutes left`);

/** A thin bar and one plain line: what it is doing and the time left, with a cancel button. */
export function progressCard(title: string) {
  let stage = title;
  let eta = "estimating time left";
  const line = h("span", { class: "muted" });
  const say = () => { line.textContent = cancel.disabled ? "Cancelling" : `${stage}, ${eta}`; };
  const bar = h("i", { style: "width:0%" });
  const cancel = h("button", { onclick: () => { cancel.disabled = true; say(); void invoke("cancel_job"); } }, "Cancel");
  const element = h("div", { class: "job", role: "status" }, h("div", { class: "progress" }, bar), h("div", { class: "buttons" }, line, h("span", { class: "spacer" }), cancel));
  say();
  const unlisten = listen<Progress>("job", ({ payload }) => {
    stage = STAGES[payload.stage] ?? payload.stage;
    bar.style.width = `${Math.round(payload.fraction * 100)}%`;
    eta = payload.eta === null ? "estimating time left" : left(payload.eta);
    say();
  });
  return { element, done: () => void unlisten.then((f) => f()) };
}
