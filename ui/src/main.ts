import "@fontsource/geist-sans/400.css";
import "@fontsource/geist-sans/500.css";
import "@fontsource/geist-mono/400.css";
import "./styles.css";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { h } from "./dom";
import { createOverlay } from "./overlay";
import { showSetup } from "./setup";
import { showExport } from "./export";
import { createPlayer, type Player } from "./player";
import { createTimeline } from "./timeline";
import type { Opened, Recent, View } from "./types";

interface AppError { message: string; action: string }

const root = document.getElementById("app")!;
let player: Player | null = null;
let drop: HTMLElement | null = null;

const rate = (f: string) => { const [n, d] = f.split("/").map(Number); return n / (d || 1) || 25; };

function banner(error: unknown) {
  const e = (typeof error === "object" && error && "message" in error ? error : { message: String(error), action: "" }) as AppError;
  document.querySelector(".banner")?.remove();
  const el = h("div", { class: "banner", role: "alert" }, h("b", {}, e.message), h("span", {}, e.action), h("span", { class: "spacer" }),
    h("button", { class: "ghost", onclick: () => el.remove() }, "Dismiss"));
  (root.firstElementChild ?? root).prepend(el);
}

async function openPath(path: string) {
  try {
    const video = await invoke<Opened>("open_video", { path });
    if (video.view) showEditor(video, video.view);
    else showTranscribe(video);
  } catch (e) {
    banner(e);
  }
}

async function pickVideo() {
  const path = await open({ multiple: false, filters: [{ name: "Video", extensions: ["mp4", "mov", "mkv", "webm", "m4v", "mxf", "avi"] }] });
  if (typeof path === "string") await openPath(path);
}

function showStart() {
  player?.destroy();
  player = null;
  drop = h("div", { class: "drop" },
    h("h2", {}, "Drop your finished video here"),
    h("p", { class: "muted" }, "An export from DaVinci Resolve. Nothing leaves this laptop."),
    h("button", { class: "primary", onclick: pickVideo }, "Choose a video"));
  const recent = h("div", { class: "list" });
  root.replaceChildren(h("div", { class: "screen" }, h("div", { class: "center" }, drop, recent)));
  void invoke<Recent[]>("recent_videos").then((videos) => {
    if (!videos.length) return;
    recent.append(h("p", { class: "muted" }, "Recent videos"), ...videos.slice(0, 6).map((v) =>
      h("button", {
        title: v.path,
        onclick: () => v.exists ? void openPath(v.path) : banner({ message: `${v.name} isn't where it was.`, action: "Find it again with Choose a video." }),
      }, h("span", {}, v.name), h("span", { class: "muted" }, v.exists ? "" : "Moved or deleted"))));
  }, banner);
}

function showTranscribe(video: Opened) {
  player?.destroy();
  player = null;
  drop = null;
  root.replaceChildren(showSetup(video, { onDone: (view) => showEditor(video, view), onBack: showStart, onError: banner }));
}

function openExport(video: Opened) {
  player?.destroy();
  player = null;
  root.replaceChildren(showExport(video, {
    onBack: () => void openPath(video.path),
    onError: banner,
  }));
}

function showEditor(video: Opened, first: View) {
  player?.destroy();
  drop = null;
  const p = (player = createPlayer(convertFileSrc(video.path), rate(video.media.fps)));
  let view = first;
  const selected = new Set<number>();
  const timeline = createTimeline({
    duration: video.media.duration,
    onSeek: p.seekTo,
    onSelect: (id, additive) => {
      if (!additive) selected.clear();
      selected.has(id) && additive ? selected.delete(id) : selected.add(id);
      timeline.setCaptions(view.captions, selected);
    },
  });
  timeline.setCaptions(view.captions, selected);
  p.onTime(timeline.setTime);
  const overlay = createOverlay(p, video.media.width, video.media.height);
  overlay.refresh();
  root.replaceChildren(h("div", { class: "screen" },
    h("div", { class: "topbar" },
      h("button", { class: "ghost", onclick: showStart }, "Back"),
      h("h1", {}, video.name),
      h("span", { class: "muted mono" }, `${video.media.width}×${video.media.height}`),
      h("span", { class: "muted" }, video.media.vertical ? "Vertical" : "Horizontal"),
      h("span", { class: "spacer" }),
      h("button", { class: "ghost", onclick: () => showTranscribe(video) }, "Transcribe again"),
      h("button", { class: "primary", onclick: () => openExport(video) }, "Export")),
    h("div", { class: "editor" }, h("div", { class: "stage" }, p.frame, p.transport), timeline.element, h("aside", { class: "inspector" }))));
}

window.addEventListener("keydown", (e) => {
  const target = e.target as HTMLElement;
  if (!player || e.ctrlKey || e.metaKey || e.altKey || target.matches("textarea, select, input:not([type=range])")) return;
  if (e.key === " " && target.matches("button")) return;
  if (player.onKey(e.key.length === 1 ? e.key.toLowerCase() : e.key)) e.preventDefault();
});

void getCurrentWebview().onDragDropEvent(({ payload }) => {
  drop?.classList.toggle("over", payload.type === "over" || payload.type === "enter");
  if (payload.type === "drop" && payload.paths[0]) void openPath(payload.paths[0]);
});

showStart();
