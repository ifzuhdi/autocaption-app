import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { h } from "./dom";

/** The one-time speech model download: shared state, and the card that shows it. */
interface ModelState { ready: boolean; have: number; total: number; free: number | null; downloading: boolean }
interface Progress { stage: string; fraction: number; eta: number | null }
interface Failure { kind?: string; message: string; action: string }

type Shown =
  | { kind: "loading" }
  | { kind: "needed" }
  | { kind: "downloading"; fraction: number; eta: number | null; damaged: boolean }
  | { kind: "paused" }
  | { kind: "failed"; error: Failure }
  | { kind: "ready"; fresh: boolean };

let state: ModelState = { ready: false, have: 0, total: 0, free: null, downloading: false };
let shown: Shown = { kind: "loading" };
const watchers = new Set<() => void>();
const changed = () => watchers.forEach((f) => f());

const gb = (bytes: number) => `${(bytes / 1e9).toFixed(1)} GB`;
const free = (bytes: number) => bytes >= 10e9 ? `${Math.round(bytes / 1e9)} GB` : gb(bytes);
const left = (eta: number | null) => {
  if (eta == null) return "";
  const minutes = Math.max(1, Math.round(eta / 60));
  return `, about ${minutes} minute${minutes === 1 ? "" : "s"} left`;
};

/** Whatever is saved so far: whole files, plus what the running download has fetched. */
const saved = () => shown.kind === "downloading" ? shown.fraction * state.total : state.have;

async function refresh() {
  state = await invoke<ModelState>("model_status");
  if (state.downloading) {
    if (shown.kind !== "downloading") shown = { kind: "downloading", fraction: state.have / state.total, eta: null, damaged: false };
  } else if (state.ready) shown = { kind: "ready", fresh: shown.kind !== "loading" && shown.kind !== "ready" };
  else if (shown.kind === "loading" || shown.kind === "ready") shown = state.have > 0 ? { kind: "paused" } : { kind: "needed" };
  // Paused with no whole file kept yet is simply not started.
  else if (shown.kind === "paused" && state.have === 0) shown = { kind: "needed" };
  changed();
}

void listen<Progress>("model", ({ payload }) => {
  shown = { kind: "downloading", fraction: payload.fraction, eta: payload.eta, damaged: payload.stage === "damaged" };
  changed();
});

async function start() {
  shown = { kind: "downloading", fraction: state.total ? state.have / state.total : 0, eta: null, damaged: false };
  changed();
  try {
    await invoke("download_models");
  } catch (e) {
    const error = e as Failure;
    shown = error.kind === "Cancelled" ? { kind: "paused" } : { kind: "failed", error };
  }
  await refresh();
}

/** Captions can be made: every model file is here. */
export const modelReady = () => state.ready;

/** Calls `f` whenever the model's state changes, until the returned function is called. */
export function watchModel(f: () => void): () => void {
  watchers.add(f);
  return () => watchers.delete(f);
}

/** The card, kept current. `primary` gives its action the accent; off where another button has it.
 * Empty once the model is ready, except right after a download. */
export function modelCard({ primary = true, boxed = false } = {}): HTMLElement {
  const el = h("section", { class: `model${boxed ? " boxed" : ""}`, role: "status", "aria-label": "Speech model" });
  const draw = () => {
    if (!el.isConnected && el.childElementCount) return stop();
    const total = gb(state.total);
    const bar = (fraction: number) => h("div", { class: "progress", role: "progressbar", "aria-label": "Download progress", "aria-valuenow": String(Math.round(fraction * 100)) }, h("i", { style: `width:${fraction * 100}%` }));
    const button = (label: string, onclick: () => void, accent = primary) => h("div", { class: "buttons" }, h("button", { class: accent ? "primary" : "", onclick }, label));
    let parts: (Node | false)[] = [];
    switch (shown.kind) {
      case "loading":
        break;
      case "needed":
        parts = [h("h3", {}, "Speech model needed"),
          h("p", {}, `Captions need a one-time download of ${total}.${state.free != null ? ` This disk has ${free(state.free)} free.` : ""}`),
          button("Download", () => void start())];
        break;
      case "downloading":
        parts = [h("h3", {}, shown.damaged ? "Fetching a damaged file again" : "Downloading the speech model"),
          h("p", {}, `${shown.damaged ? "One file arrived damaged. " : ""}${gb(saved())} of ${total}${left(shown.eta)}`),
          bar(shown.fraction), button("Cancel", () => void invoke("cancel_download"), false)];
        break;
      case "paused":
        parts = [h("h3", {}, "Download paused"), h("p", {}, `${gb(state.have)} of ${total} is saved and will not be downloaded again.`),
          bar(state.have / state.total), button("Resume", () => void start())];
        break;
      case "failed": {
        const { message, action, kind } = shown.error;
        const keep = state.have > 0 && kind !== "DiskSpace";
        parts = [h("h3", {}, message.replace(/\.$/, "")), h("p", {}, `${keep ? `${gb(state.have)} of ${total} is saved. ` : ""}${action}`),
          keep && bar(state.have / state.total), button("Try again", () => void start())];
        break;
      }
      case "ready":
        parts = shown.fresh ? [h("h3", {}, "Speech model ready"), h("p", {}, "Captions now work without the internet.")] : [];
    }
    el.replaceChildren(...parts.filter((p): p is Node => p !== false));
    el.hidden = !el.childElementCount;
  };
  const stop = watchModel(draw);
  draw();
  return el;
}

void refresh();
