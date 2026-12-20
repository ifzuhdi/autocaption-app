import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/jetbrains-mono/400.css";
import "./styles.css";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { h } from "./dom";
import { showSetup } from "./setup";
import { showExport } from "./export";
import { createPlayer, type Player } from "./player";
import { createEditor, type Editor } from "./editor";
import { progressCard } from "./job";
import type { Opened, Recent, View } from "./types";

interface AppError { message: string; action: string }

const root = document.getElementById("app")!;
let player: Player | null = null;
let editor: Editor | null = null;
let drop: HTMLElement | null = null;

const rate = (f: string) => { const [n, d] = f.split("/").map(Number); return n / (d || 1) || 25; };

function banner(error: unknown) {
  const e = (typeof error === "object" && error && "message" in error ? error : { message: String(error), action: "" }) as AppError;
  document.querySelector(".banner")?.remove();
  const el = h("div", { class: "banner", role: "alert" }, h("b", {}, e.message), h("span", {}, e.action), h("span", { class: "spacer" }),
    h("button", { onclick: () => el.remove() }, "Dismiss"));
  (root.firstElementChild ?? root).prepend(el);
}

async function openPath(path: string) {
  try {
    const video = await invoke<Opened>("open_video", { path });
    if (video.needs_preview && !video.preview && !(await preparePreview(video))) return showStart();
    if (video.view) showEditor(video, video.view);
    else showTranscribe(video);
  } catch (e) {
    banner(e);
  }
}

/** Makes the lighter copy with progress and cancel; false when there is none to play. */
async function preparePreview(video: Opened): Promise<boolean> {
  player?.destroy();
  player = null;
  const job = progressCard("Preparing a lighter preview");
  root.replaceChildren(h("div", { class: "screen" }, h("div", { class: "center" }, job.element)));
  try {
    video.preview = await invoke<string>("make_preview");
    return true;
  } catch (e) {
    banner(e);
    return false;
  } finally {
    job.done();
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
  player = createPlayer(convertFileSrc(video.preview ?? video.path), rate(video.media.fps));
  editor = createEditor(video, first, player, { onBack: showStart, onTranscribe: () => showTranscribe(video), onExport: () => openExport(video), onError: banner });
  root.replaceChildren(editor.element);
}

window.addEventListener("keydown", (e) => {
  const target = e.target as HTMLElement;
  if (!player || target.matches("textarea, select, input:not([type=range])")) return;
  if (editor?.element.isConnected && editor.onKey(e)) return e.preventDefault();
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  if (e.key === " " && target.matches("button")) return;
  if (player.onKey(e.key.length === 1 ? e.key.toLowerCase() : e.key)) e.preventDefault();
});

void getCurrentWebview().onDragDropEvent(({ payload }) => {
  drop?.classList.toggle("over", payload.type === "over" || payload.type === "enter");
  if (payload.type === "drop" && payload.paths[0]) void openPath(payload.paths[0]);
});

showStart();
