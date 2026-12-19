import { invoke } from "@tauri-apps/api/core";
import { h } from "./dom";
import { createOverlay } from "./overlay";
import type { Player } from "./player";
import { createTimeline } from "./timeline";
import type { Caption, Opened, View } from "./types";

interface Callbacks { onBack: () => void; onTranscribe: () => void; onExport: () => void; onError: (e: unknown) => void }

/** The editor page: preview, one caption track and the inspector. */
export function createEditor(video: Opened, first: View, player: Player, go: Callbacks) {
  let view = first;
  const selected = new Set<number>();
  const overlay = createOverlay(player, video.media.width, video.media.height);
  const timeline = createTimeline({
    duration: video.media.duration,
    onSeek: player.seekTo,
    onSelect: (id, additive) => {
      if (!additive) selected.clear();
      if (selected.has(id) && additive) selected.delete(id);
      else selected.add(id);
      render();
    },
    onTrim: (id, start, end) => void edit({ do: "trim", id, start, end }),
    onMove: (id, start) => void edit({ do: "move", id, start }),
  });
  player.onTime(timeline.setTime);

  const undo = h("button", { class: "ghost", title: "Ctrl+Z", onclick: () => run("step", { redo: false }) }, "Undo");
  const redo = h("button", { class: "ghost", title: "Ctrl+Y", onclick: () => run("step", { redo: true }) }, "Redo");
  const inspector = h("aside", { class: "inspector" });

  const chosen = (): Caption[] => view.captions.filter((c) => selected.has(c.id));

  /** Runs a command that changes the captions and shows the result. */
  async function run(command: string, args: Record<string, unknown>) {
    try {
      view = await invoke<View>(command, args);
      render();
      overlay.refresh();
    } catch (e) {
      go.onError(e);
    }
  }
  const edit = (change: Record<string, unknown>) => run("edit", { edit: change });

  function captionPanel(): Node[] {
    const picked = chosen();
    if (!picked.length) return [h("section", {}, h("p", { class: "muted" }, "Select a caption on the timeline to edit it."))];
    if (picked.length > 1) return [h("section", {}, h("h3", {}, `${picked.length} captions selected`))];
    const [c] = picked;
    const text = h("textarea", { rows: 3, value: c.text, "aria-label": "Caption text" });
    const commit = () => { if (text.value.trim() !== c.text) void edit({ do: "set_text", id: c.id, text: text.value }); };
    text.addEventListener("change", commit);
    text.addEventListener("keydown", (e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); text.blur(); } });
    return [h("section", {}, h("h3", {}, "Text"), text, h("p", { class: "muted" }, "Enter applies the change"))];
  }

  function render() {
    const ids = new Set(view.captions.map((c) => c.id));
    selected.forEach((id) => { if (!ids.has(id)) selected.delete(id); });
    undo.disabled = !view.can_undo;
    redo.disabled = !view.can_redo;
    timeline.setCaptions(view.captions, selected);
    inspector.replaceChildren(...captionPanel());
  }

  const element = h("div", { class: "screen" },
    h("div", { class: "topbar" },
      h("button", { class: "ghost", onclick: go.onBack }, "Back"),
      h("h1", {}, video.name),
      h("span", { class: "muted mono" }, `${video.media.width}×${video.media.height}`),
      h("span", { class: "spacer" }),
      undo, redo,
      h("button", { class: "ghost", onclick: go.onTranscribe }, "Transcribe again"),
      h("button", { class: "primary", onclick: go.onExport }, "Export")),
    h("div", { class: "editor" }, h("div", { class: "stage" }, player.frame, player.transport), timeline.element, inspector));
  render();
  overlay.refresh();

  /** Editor shortcuts; true when the key was used. */
  function onKey(e: KeyboardEvent): boolean {
    const key = e.key.toLowerCase();
    if (e.ctrlKey && key === "z") void run("step", { redo: e.shiftKey });
    else if (e.ctrlKey && key === "y") void run("step", { redo: true });
    else return false;
    return true;
  }

  return { element, onKey };
}
export type Editor = ReturnType<typeof createEditor>;
