import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { h } from "./dom";
import { progressCard } from "./job";
import { createOverlay } from "./overlay";
import { stylePanel } from "./style-panel";
import { templatePanel } from "./template-panel";
import type { Player } from "./player";
import { createTimeline } from "./timeline";
import type { Caption, Mode, Opened, Style, Template, View } from "./types";

interface Callbacks { onBack: () => void; onTranscribe: () => void; onExport: () => void; onError: (e: unknown) => void }

/** The editor page: preview, one caption track and the inspector. */
export function createEditor(video: Opened, first: View, player: Player, go: Callbacks) {
  let view = first;
  const selected = new Set<number>();
  /** The word picked in the caption panel, for replace-all and the names list. */
  let picked_word = "";
  const overlay = createOverlay(player, video.media.width, video.media.height);
  const timeline = createTimeline({
    duration: video.media.duration,
    onSeek: player.seekTo,
    onSelect: (id, additive) => {
      picked_word = "";
      if (!additive) selected.clear();
      if (selected.has(id) && additive) selected.delete(id);
      else selected.add(id);
      render();
    },
    onTrim: (id, start, end) => void edit({ do: "trim", id, start, end }),
    onMove: (id, start) => void edit({ do: "move", id, start }),
  });
  player.onTime(timeline.setTime);
  const now = () => player.video.currentTime;
  const addCaption = () => void edit({ do: "add", at: now(), text: "New caption" });
  timeline.tools.prepend(h("button", { class: "ghost", title: "Add a caption at the playhead", onclick: addCaption }, "Add caption"));

  const undo = h("button", { class: "ghost", title: "Ctrl+Z", onclick: () => run("step", { redo: false }) }, "Undo");
  const redo = h("button", { class: "ghost", title: "Ctrl+Y", onclick: () => run("step", { redo: true }) }, "Redo");
  let tab: "caption" | "style" = "caption";
  let onlySelected = false;
  const body = h("div", {});
  const tabs = h("div", { class: "tabs" });
  const inspector = h("aside", { class: "inspector" }, tabs, body);
  let fonts: string[] = [];
  void invoke<string[]>("list_fonts").then((names) => { fonts = names; render(); }, go.onError);

  const templates = templatePanel({
    vertical: video.media.vertical,
    apply: (template: Template) => void (async () => {
      if (template.mode !== view.mode && !(await confirmReset())) return;
      await edit({ do: "template", template });
    })(),
    onError: go.onError,
  });

  const modeSelect = h("select", { "aria-label": "Caption mode", onchange: async () => {
    const mode = modeSelect.value as Mode;
    if (await confirmReset()) await edit({ do: "mode", mode });
    else modeSelect.value = view.mode;
  } }, h("option", { value: "word" }, "One word"), h("option", { value: "three" }, "Up to three words"), h("option", { value: "sentence" }, "Sentences"));

  /** Says what a mode switch resets, when there is anything to lose. */
  async function confirmReset(): Promise<boolean> {
    if (!view.has_caption_edits) return true;
    return ask("Text fixes, deleted and added captions are kept. Hand-set timing, splits, merges and single-caption styling will be reset. Undo brings them back.", { title: "Switch caption mode", kind: "warning" });
  }

  let redoing: HTMLElement | null = null;
  let redoLanguage = "de";
  async function redoCaption(id: number) {
    if (redoing) return;
    const job = progressCard("Preparing audio");
    redoing = job.element;
    render();
    try {
      await run("redo_caption", { id, language: redoLanguage, model: "accurate" });
    } finally {
      job.done();
      redoing = null;
      render();
    }
  }

  const flagged = () => view.captions.flatMap((c) => c.words.filter((w) => w.confidence < 0.5).map((w) => ({ caption: c.id, word: w })));
  function jump(direction: 1 | -1) {
    const all = flagged();
    const here = now();
    const next = direction > 0 ? all.find((f) => f.word.start > here + 0.01) ?? all[0] : [...all].reverse().find((f) => f.word.start < here - 0.01) ?? all[all.length - 1];
    if (!next) return;
    player.seekTo(next.word.start + 0.001);
    selected.clear();
    selected.add(next.caption);
    picked_word = next.word.text;
    tab = "caption";
    render();
  }
  const count = h("span", { class: "muted mono" });
  timeline.tools.append(
    h("button", { class: "ghost", title: "Previous uncertain word ([)", onclick: () => jump(-1) }, "‹ Unsure"),
    count,
    h("button", { class: "ghost", title: "Next uncertain word (])", onclick: () => jump(1) }, "Unsure ›"));

  function wordTools(): Node | false {
    if (!picked_word) return false;
    const bare = picked_word.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, "");
    const better = h("input", { type: "text", value: bare, "aria-label": "Correct spelling" });
    return h("section", {},
      h("h3", {}, `“${bare}”`),
      better,
      h("div", { class: "buttons" },
        h("button", { onclick: () => { picked_word = better.value; void edit({ do: "replace_all", find: bare, with: better.value }); } }, "Replace everywhere"),
        h("button", { onclick: () => void invoke("add_name", { name: better.value }).then(() => { added.textContent = `${better.value} added to the names list`; }, go.onError) }, "Add to names list")),
      added);
  }
  const added = h("p", { class: "muted" });

  /** Slides the drawn caption to where it would be, without redrawing it. */
  function shiftPreview(from: Style, to: Partial<Style>) {
    const box = player.video.getBoundingClientRect();
    player.overlay.style.translate = `${((to.x ?? from.x) - from.x) * box.width}px ${((to.y ?? from.y) - from.y) * box.height}px`;
  }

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
    const remove = h("button", { title: "Delete", onclick: () => void edit({ do: "delete", ids: picked.map((c) => c.id) }) }, "Delete");
    if (picked.length > 1) return [h("section", {}, h("h3", {}, `${picked.length} captions selected`), h("div", { class: "buttons" }, remove))];
    const [c] = picked;
    const text = h("textarea", { rows: 3, value: c.text, "aria-label": "Caption text" });
    const commit = () => { if (text.value.trim() !== c.text) void edit({ do: "set_text", id: c.id, text: text.value }); };
    text.addEventListener("change", commit);
    text.addEventListener("keydown", (e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); text.blur(); } });
    return [
      h("section", {}, h("h3", {}, "Text"), text, h("p", { class: "muted" }, "Enter applies the change")),
      h("section", {},
        h("h3", {}, "Words"),
        h("div", { class: "words" }, ...c.words.map((w, i) => h("button", {
          class: w.confidence < 0.5 ? "unsure" : "",
          title: i ? "Click to hear it; double-click to split before it" : "Click to hear it",
          onclick: () => { player.seekTo(w.start + 0.001); picked_word = w.text; added.textContent = ""; render(); },
          ondblclick: () => { if (i) void edit({ do: "split", id: c.id, at: w.start }); },
        }, w.text))),
        h("div", { class: "buttons" },
          h("button", { title: "Ctrl+B", onclick: () => void edit({ do: "split", id: c.id, at: now() }) }, "Split at playhead"),
          h("button", { title: "Ctrl+M", onclick: () => void edit({ do: "merge", id: c.id }) }, "Merge with next"),
          remove)),
      ...[wordTools()].filter((n): n is Node => n !== false),
      h("section", {},
        h("h3", {}, "Wrong language?"),
        redoing ?? h("div", { class: "buttons" },
          h("select", { "aria-label": "Language of this caption", onchange: (e: Event) => { redoLanguage = (e.target as HTMLSelectElement).value; } },
            ...([["en", "English"], ["de", "German"], ["id", "Indonesian"]] as const).map(([value, name]) => h("option", { value, selected: value === redoLanguage }, name))),
          h("button", { onclick: () => void redoCaption(c.id) }, "Transcribe this caption again"))),
    ];
  }

  function render() {
    const ids = new Set(view.captions.map((c) => c.id));
    selected.forEach((id) => { if (!ids.has(id)) selected.delete(id); });
    undo.disabled = !view.can_undo;
    redo.disabled = !view.can_redo;
    modeSelect.value = view.mode;
    timeline.setCaptions(view.captions, selected);
    count.textContent = String(flagged().length);
    tabs.replaceChildren(...(["caption", "style"] as const).map((name) =>
      h("button", { class: tab === name ? "on" : "ghost", onclick: () => { tab = name; render(); } }, name === "caption" ? "Caption" : "Style")));
    const scroll = inspector.scrollTop;
    // With "selected captions only" on, the controls show and change just those captions.
    const picked = chosen();
    if (!picked.length) onlySelected = false;
    const scope = onlySelected ? picked : [];
    const only = h("section", {},
      h("label", { class: "row" }, h("span", {}, "Selected captions only"),
        h("input", { type: "checkbox", checked: onlySelected, disabled: !picked.length, onchange: (e: Event) => { onlySelected = (e.target as HTMLInputElement).checked; render(); } })),
      picked.some((c) => c.style) && h("button", { onclick: () => void edit({ do: "reset_style", ids: picked.map((c) => c.id) }) }, "Reset to the video's look"));
    body.replaceChildren(...(tab === "caption" ? captionPanel() : [only, ...(onlySelected ? [] : [templates.element]), ...stylePanel({
      style: { ...view.style, ...(scope[0]?.style ?? {}) },
      fonts,
      change: (patch) => void edit({ do: "style", ids: scope.map((c) => c.id), patch }).then(() => { player.overlay.style.translate = ""; }),
      lineChars: view.line_chars,
      changeLineChars: (chars) => void edit({ do: "line_chars", chars }),
      pause: view.pause_threshold,
      changePause: (seconds) => void edit({ do: "pause", seconds }),
      single: onlySelected,
      width: video.media.width,
      height: video.media.height,
      preview: (patch) => shiftPreview({ ...view.style, ...(scope[0]?.style ?? {}) }, patch),
    })]));
    inspector.scrollTop = scroll;
  }

  const element = h("div", { class: "screen" },
    h("div", { class: "topbar" },
      h("button", { class: "ghost", onclick: go.onBack }, "Back"),
      h("h1", {}, video.name),
      h("span", { class: "muted mono" }, `${video.media.width}×${video.media.height}`),
      h("span", { class: "spacer" }),
      modeSelect, undo, redo,
      h("button", { class: "ghost", onclick: go.onTranscribe }, "Transcribe again"),
      h("button", { class: "primary", onclick: go.onExport }, "Export")),
    h("div", { class: "editor" }, h("div", { class: "stage" }, player.frame, player.transport), timeline.element, inspector));
  render();
  overlay.refresh();

  // Dragging on the picture moves the captions; the position is kept as a part of the frame.
  player.video.style.cursor = "move";
  let dragged = false;
  player.video.addEventListener("pointerdown", (down) => {
    const box = player.video.getBoundingClientRect();
    const from = { x: view.style.x, y: view.style.y };
    let moved: { x: number; y: number } | null = null;
    const move = (e: PointerEvent) => {
      if (!moved && Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < 5) return;
      const x = from.x + (e.clientX - down.clientX) / box.width;
      moved = { x: Math.abs(x - 0.5) < 0.02 ? 0.5 : x, y: from.y + (e.clientY - down.clientY) / box.height };
      player.overlay.style.translate = `${(moved.x - from.x) * box.width}px ${(moved.y - from.y) * box.height}px`;
    };
    const up = async () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      if (!moved) return;
      dragged = true;
      await edit({ do: "style", ids: [], patch: moved });
      player.overlay.style.translate = "";
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  });
  // A drag must not also count as the click that plays or pauses.
  player.frame.addEventListener("click", (e) => { if (dragged) { dragged = false; e.stopPropagation(); } }, true);

  /** Editor shortcuts; true when the key was used. */
  function onKey(e: KeyboardEvent): boolean {
    const key = e.key.toLowerCase();
    if (e.ctrlKey && key === "z") void run("step", { redo: e.shiftKey });
    else if (e.ctrlKey && key === "y") void run("step", { redo: true });
    else if (e.ctrlKey && key === "b" && chosen().length === 1) void edit({ do: "split", id: chosen()[0].id, at: now() });
    else if (e.ctrlKey && key === "m" && chosen().length === 1) void edit({ do: "merge", id: chosen()[0].id });
    else if (e.ctrlKey && key === "a") { view.captions.forEach((c) => selected.add(c.id)); render(); }
    else if ((key === "delete" || key === "backspace") && selected.size) void edit({ do: "delete", ids: [...selected] });
    else if (!e.ctrlKey && key === "]") jump(1);
    else if (!e.ctrlKey && key === "[") jump(-1);
    else return false;
    return true;
  }

  return { element, onKey };
}
export type Editor = ReturnType<typeof createEditor>;
