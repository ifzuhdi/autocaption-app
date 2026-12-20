import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { row, section, selectField, switchButton } from "./controls";
import { h, MODE_NAMES, segmented } from "./dom";
import { createExportPanel } from "./export";
import { icon, type IconName } from "./icons";
import { progressCard } from "./job";
import { createOverlay } from "./overlay";
import { positionTab, styleTab } from "./style-panel";
import { templatePanel } from "./template-panel";
import type { Player } from "./player";
import { createTimeline } from "./timeline";
import { fileName, topbar } from "./topbar";
import type { Caption, Mode, Opened, Style, Template, View } from "./types";

interface Callbacks { onBack: () => void; onTranscribe: () => void; onError: (e: unknown) => void }

type Tab = "captions" | "style" | "position" | "export";
const TABS: [Tab, string, IconName][] = [["captions", "Captions", "captions"], ["style", "Style", "style"], ["position", "Position", "position"], ["export", "Export", "export"]];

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

  const undo = h("button", { class: "ghost icon", "aria-label": "Undo", title: "Undo (Ctrl+Z)", onclick: () => run("step", { redo: false }) }, icon("undo"));
  const redo = h("button", { class: "ghost icon", "aria-label": "Redo", title: "Redo (Ctrl+Y)", onclick: () => run("step", { redo: true }) }, icon("redo"));
  const exportButton = h("button", { class: "primary", onclick: () => choose("export") }, icon("export"), "Export");
  let tab: Tab = "captions";
  let onlySelected = false;
  const panel = h("div", { class: "panel" });
  const foot = h("div", { class: "panel-foot" });
  const exporter = createExportPanel(video, go.onError);
  const tabButtons = TABS.map(([name, label, glyph]) => h("button", { class: "tab", type: "button", role: "tab", "data-key": `tab-${name}`, onclick: () => choose(name) }, icon(glyph), label));
  const tabs = h("div", { class: "tabs", role: "tablist", "aria-label": "Inspector" }, ...tabButtons);
  tabs.addEventListener("keydown", (e) => {
    const step = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    e.stopPropagation();
    const i = (TABS.findIndex(([name]) => name === tab) + step + TABS.length) % TABS.length;
    choose(TABS[i][0]);
    tabButtons[i].focus();
  });
  const inspector = h("aside", { class: "inspector" }, tabs, panel, foot);
  let fonts: string[] = [];
  void invoke<string[]>("list_fonts").then((names) => { fonts = names; render(); }, go.onError);

  function choose(next: Tab) {
    tab = next;
    if (next === "export") exporter.refresh();
    render();
  }

  const templates = templatePanel({
    vertical: video.media.vertical,
    apply: (template: Template) => void (async () => {
      if (template.mode !== view.mode && !(await confirmReset())) return;
      await edit({ do: "template", template });
    })(),
    onError: go.onError,
  });

  const modes = segmented("Caption mode", MODE_NAMES as [Mode, string][], view.mode, async (mode) => {
    if (!(await confirmReset())) return false;
    await edit({ do: "mode", mode });
    return true;
  }, true);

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
    tab = "captions";
    render();
  }
  const count = h("span", { class: "muted mono", style: "min-width:16px;text-align:center" });
  timeline.slot.append(
    h("button", { class: "ghost", title: "Add a caption at the playhead", onclick: addCaption }, icon("plus"), "Add caption"),
    h("span", { class: "spacer" }),
    h("button", { class: "ghost", title: "Previous uncertain word ([)", onclick: () => jump(-1) }, icon("prev"), "Unsure"),
    count,
    h("button", { class: "ghost", title: "Next uncertain word (])", onclick: () => jump(1) }, "Unsure", icon("next")));

  /** The fix for the word picked in the caption panel: replace it everywhere or add it to the names list. */
  function wordTools(): Node | false {
    if (!picked_word) return false;
    const bare = picked_word.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, "");
    const better = h("input", { type: "text", value: bare, "aria-label": "Correct spelling" });
    return section(`Fix “${bare}”`, [
      better,
      h("div", { class: "buttons" },
        h("button", { class: "sm", onclick: () => { picked_word = better.value; void edit({ do: "replace_all", find: bare, with: better.value }); } }, "Replace everywhere"),
        h("button", { class: "sm", onclick: () => void invoke("add_name", { name: better.value }).then(() => { added.textContent = `${better.value} added to the names list`; }, go.onError) }, "Add to names list")),
      added,
    ], { stack: true, key: "Fix word" });
  }
  const added = h("p", { class: "hint" });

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

  function captionsTab(): Node[] {
    const lead = h("div", { class: "lead" }, h("span", { class: "label" }, "Caption mode"), modes.element);
    const picked = chosen();
    if (!picked.length) return [lead, h("p", { class: "empty" }, "Select a caption on the timeline to edit it.")];
    const remove = h("button", { class: "sm", title: "Delete", onclick: () => void edit({ do: "delete", ids: picked.map((c) => c.id) }) }, "Delete");
    if (picked.length > 1) return [lead, section(`${picked.length} captions selected`, [h("div", { class: "buttons" }, remove)], { stack: true, key: "Selected" })];
    const [c] = picked;
    const text = h("textarea", { rows: 3, value: c.text, "aria-label": "Caption text", style: "height:76px" });
    const commit = () => { if (text.value.trim() !== c.text) void edit({ do: "set_text", id: c.id, text: text.value }); };
    text.addEventListener("change", commit);
    text.addEventListener("keydown", (e) => { if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); text.blur(); } });
    return [
      lead,
      section("Text", [text], { stack: true }),
      section("Words", [
        h("div", { class: "words" }, ...c.words.map((w, i) => h("button", {
          class: `${w.confidence < 0.5 ? "unsure" : ""}${picked_word && w.text === picked_word ? " picked" : ""}`,
          title: i ? "Click to hear it; double-click to split before it" : "Click to hear it",
          onclick: () => { player.seekTo(w.start + 0.001); picked_word = w.text; added.textContent = ""; render(); },
          ondblclick: () => { if (i) void edit({ do: "split", id: c.id, at: w.start }); },
        }, w.text))),
        h("div", { class: "buttons" },
          h("button", { class: "sm", title: "Ctrl+B", onclick: () => void edit({ do: "split", id: c.id, at: now() }) }, "Split at playhead"),
          h("button", { class: "sm", title: "Ctrl+M", onclick: () => void edit({ do: "merge", id: c.id }) }, "Merge with next"),
          remove),
      ], { stack: true }),
      wordTools(),
      section("Wrong language?", [
        row("Language", selectField("Language of this caption", "redo-language", [["en", "English"], ["de", "German"], ["id", "Indonesian"]], redoLanguage, (value) => { redoLanguage = value; })),
        redoing ?? h("div", { class: "buttons" }, h("button", { class: "sm", onclick: () => void redoCaption(c.id) }, "Transcribe this caption again")),
      ], { stack: true, collapsed: true }),
    ].filter((n): n is HTMLElement => n !== false);
  }

  function render() {
    const ids = new Set(view.captions.map((c) => c.id));
    selected.forEach((id) => { if (!ids.has(id)) selected.delete(id); });
    undo.disabled = !view.can_undo;
    redo.disabled = !view.can_redo;
    modes.set(view.mode);
    timeline.setCaptions(view.captions, selected);
    count.textContent = String(flagged().length);
    exportButton.hidden = tab === "export";
    tabButtons.forEach((b, i) => { const on = TABS[i][0] === tab; b.setAttribute("aria-selected", String(on)); b.tabIndex = on ? 0 : -1; });

    // A rebuilt panel keeps the scroll place and the focus, so keys and sliders work step after step.
    const scroll = panel.scrollTop;
    const focused = inspector.contains(document.activeElement) ? (document.activeElement as HTMLElement).dataset.key : undefined;
    // With "selected captions only" on, the controls show and change just those captions.
    const picked = chosen();
    if (!picked.length) onlySelected = false;
    const scope = onlySelected ? picked : [];
    const options = {
      style: { ...view.style, ...(scope[0]?.style ?? {}) },
      fonts,
      change: (patch: Partial<Style>) => void edit({ do: "style", ids: scope.map((c) => c.id), patch }).then(() => { player.overlay.style.translate = ""; }),
      lineChars: view.line_chars,
      changeLineChars: (chars: number) => void edit({ do: "line_chars", chars }),
      pause: view.pause_threshold,
      changePause: (seconds: number) => void edit({ do: "pause", seconds }),
      single: onlySelected,
      width: video.media.width,
      height: video.media.height,
      preview: (patch: Partial<Style>) => shiftPreview({ ...view.style, ...(scope[0]?.style ?? {}) }, patch),
    };
    const only = h("div", { class: "lead" },
      row("Only selected", switchButton("Change only the selected captions", onlySelected, (value) => { onlySelected = value; render(); }, "switch-only")),
      picked.some((c) => c.style) && h("button", { class: "sm", onclick: () => void edit({ do: "reset_style", ids: picked.map((c) => c.id) }) }, "Reset to the video's look"));
    (only.querySelector(".switch") as HTMLButtonElement).disabled = !picked.length;

    if (tab === "export") { panel.replaceChildren(exporter.body); foot.replaceChildren(exporter.foot); }
    else {
      panel.replaceChildren(...(tab === "captions" ? captionsTab() : tab === "style" ? [only, ...(onlySelected ? [] : [templates.element]), ...styleTab(options)] : positionTab(options)));
      foot.replaceChildren(...(tab === "captions" ? [h("button", { class: "ghost", onclick: go.onTranscribe }, "Transcribe the whole video again")] : []));
    }
    panel.scrollTop = scroll;
    if (focused) inspector.querySelector<HTMLElement>(`[data-key="${CSS.escape(focused)}"]`)?.focus();
  }

  const element = h("div", { class: "screen" },
    topbar({ back: go.onBack, left: fileName(video.name, `${video.media.width}×${video.media.height}`), right: [undo, redo, h("span", { class: "rule" })], end: [exportButton] }),
    h("div", { class: "editor" }, h("div", { class: "stage" }, player.timecode, player.frame, player.transport), timeline.element, inspector));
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
