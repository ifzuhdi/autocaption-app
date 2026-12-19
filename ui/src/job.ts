import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { h } from "./dom";

interface Progress { stage: string; fraction: number; eta: number | null }

const STAGES: Record<string, string> = {
  preparing: "Preparing audio", loading: "Loading the speech model", transcribing: "Transcribing",
  aligning: "Aligning words", rendering: "Rendering", exporting: "Exporting", preview: "Preparing a lighter preview",
};

const left = (s: number) => (s < 90 ? `about ${Math.max(5, Math.round(s / 5) * 5)} seconds left` : `about ${Math.round(s / 60)} minutes left`);

/** A card with the current stage, its progress, the time left and a cancel button. */
export function progressCard(title: string) {
  const stage = h("h2", {}, title);
  const bar = h("i", { style: "width:0%" });
  const eta = h("span", { class: "muted" }, "");
  const cancel = h("button", { onclick: () => { cancel.disabled = true; eta.textContent = "Cancelling"; void invoke("cancel_job"); } }, "Cancel");
  const element = h("div", { class: "card", role: "status" }, stage, h("div", { class: "progress" }, bar), h("div", { class: "buttons" }, eta, h("span", { class: "spacer" }), cancel));
  const unlisten = listen<Progress>("job", ({ payload }) => {
    stage.textContent = STAGES[payload.stage] ?? payload.stage;
    bar.style.width = `${Math.round(payload.fraction * 100)}%`;
    if (!cancel.disabled) eta.textContent = payload.eta === null ? "Estimating time left" : left(payload.eta);
  });
  return { element, done: () => void unlisten.then((f) => f()) };
}
