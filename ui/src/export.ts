import { invoke } from "@tauri-apps/api/core";
import { ask, save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { h } from "./dom";
import { progressCard } from "./job";
import type { Opened } from "./types";

interface Info { output: string; exists: boolean; warnings: string[] }
interface Callbacks { onBack: () => void; onError: (e: unknown) => void }

const PRESETS: [string, string, string][] = [
  ["best", "Best quality", "Source resolution, visually lossless H.264"],
  ["youtube", "YouTube", "Source resolution at YouTube's recommended bitrate"],
  ["instagram", "Instagram", "1080 wide, sized for reels"],
];

/** The export page: preset, where to save, progress and the finished file. */
export function showExport(video: Opened, done: Callbacks): HTMLElement {
  let preset = localStorage.getItem("preset") ?? "best";
  if (!PRESETS.some(([value]) => value === preset)) preset = "best";
  let output = "";
  const centre = h("div", { class: "center" });
  const screen = h("div", { class: "screen" },
    h("div", { class: "topbar" }, h("button", { class: "ghost", onclick: done.onBack }, "Edit"), h("h1", {}, `Export ${video.name}`)),
    centre);
  const target = h("p", { class: "mono", style: "word-break:break-all;user-select:text" });
  const notes = h("div", {});

  async function start() {
    try {
      const info = await invoke<Info>("export_info", { output, preset });
      if (info.exists && !(await ask(`Replace ${output}?`, { title: "A file with that name exists", kind: "warning" }))) return;
      const job = progressCard("Exporting");
      centre.replaceChildren(job.element);
      try {
        await invoke("export_video", { output, preset, overwrite: info.exists });
        centre.replaceChildren(h("div", { class: "card" }, h("h2", {}, "Export finished"), target,
          h("div", { class: "buttons" },
            h("button", { class: "primary", onclick: () => void revealItemInDir(output).catch(done.onError) }, "Show in folder"),
            h("button", { onclick: done.onBack }, "Back to editing"))));
      } finally {
        job.done();
      }
    } catch (e) {
      centre.replaceChildren(form);
      done.onError(e);
    }
  }

  async function choose() {
    const picked = await save({ defaultPath: output, filters: [{ name: "MP4 video", extensions: ["mp4"] }] });
    if (picked) { output = picked; target.textContent = picked; }
  }

  const form = h("div", { class: "card" },
    h("h2", {}, "Export with captions"),
    ...PRESETS.map(([value, name, hint]) => h("label", { class: "row" },
      h("span", {}, h("b", { style: "font-weight:500;color:var(--text)" }, name), h("br"), hint),
      h("input", { type: "radio", name: "preset", checked: value === preset, onchange: () => { preset = value; localStorage.setItem("preset", value); explain(); } }))),
    h("p", { class: "muted" }, "Saved as a new file. The original is never changed."),
    target,
    h("div", { class: "buttons" }, h("button", { onclick: choose }, "Change name or folder"), h("span", { class: "spacer" }), h("button", { class: "primary", onclick: start }, "Export")),
    notes);
  centre.append(form);

  /** Shows where the file goes and anything to know about this preset. */
  function explain() {
    void invoke<Info>("export_info", { output: output || null, preset }).then((info) => {
      output = info.output;
      target.textContent = output;
      notes.replaceChildren(...info.warnings.map((w) => h("p", { style: "color:var(--unsure)" }, w)));
    }, done.onError);
  }
  explain();
  return screen;
}
