import { invoke } from "@tauri-apps/api/core";
import { ask, save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { section } from "./controls";
import { h } from "./dom";
import { icon } from "./icons";
import { progressCard } from "./job";
import type { Opened } from "./types";

interface Info { output: string; exists: boolean; warnings: string[] }

const PRESETS: [string, string, string][] = [
  ["best", "Best quality", "Source resolution, visually lossless H.264"],
  ["youtube", "YouTube", "Source resolution at YouTube's recommended bitrate"],
  ["instagram", "Instagram", "1080 wide, sized for reels"],
];

/** The Export tab: preset, where to save, progress and the finished file. Built once and kept,
 * so an export carries on while the other tabs are used. */
export function createExportPanel(video: Opened, onError: (e: unknown) => void) {
  let preset = localStorage.getItem("preset") ?? "best";
  if (!PRESETS.some(([value]) => value === preset)) preset = "best";
  let output = "";
  const target = h("p", { class: "path mono" });
  const notes = h("div", {});
  const body = h("div", {});
  const foot = h("div", { class: "foot-inner" });
  const start = h("button", { class: "primary block", onclick: () => void run() }, icon("export"), "Export video");

  const choices = h("div", { class: "choices", role: "radiogroup", "aria-label": "Preset" }, ...PRESETS.map(([value, name, hint]) =>
    h("label", { class: "choice" },
      h("input", { type: "radio", name: "preset", checked: value === preset, "data-key": `preset-${value}`, onchange: () => { preset = value; localStorage.setItem("preset", value); refresh(); } }),
      h("span", { class: "radio" }),
      h("span", {}, h("b", {}, name), h("span", { class: "d" }, hint)))));

  async function choose() {
    const picked = await save({ defaultPath: output, filters: [{ name: "MP4 video", extensions: ["mp4"] }] });
    if (picked) { output = picked; target.textContent = picked; }
  }

  body.append(
    section("Preset", [choices], { stack: true }),
    section("Save to", [target, h("div", { class: "buttons" }, h("button", { onclick: () => void choose() }, icon("folder"), "Change name or folder")),
      notes, h("p", { class: "hint" }, "Saved as a new file. The original is never changed.")], { stack: true }));
  foot.append(start);

  async function run() {
    try {
      const info = await invoke<Info>("export_info", { output, preset });
      if (info.exists && !(await ask(`Replace ${output}?`, { title: "A file with that name exists", kind: "warning" }))) return;
      const job = progressCard("Exporting");
      body.classList.add("busy");
      foot.replaceChildren(job.element);
      try {
        await invoke("export_video", { output, preset, overwrite: info.exists });
        foot.replaceChildren(
          h("p", { class: "hint", role: "status" }, "Export finished"),
          h("button", { class: "primary block", onclick: () => void revealItemInDir(output).catch(onError) }, icon("folder"), "Show in folder"),
          h("button", { class: "ghost", onclick: () => foot.replaceChildren(start) }, "Export another version"));
      } finally {
        job.done();
        body.classList.remove("busy");
      }
    } catch (e) {
      foot.replaceChildren(start);
      body.classList.remove("busy");
      onError(e);
    }
  }

  /** Shows where the file goes and anything to know about this preset. */
  function refresh() {
    void invoke<Info>("export_info", { output: output || null, preset }).then((info) => {
      output = info.output;
      target.textContent = output;
      notes.replaceChildren(...info.warnings.map((w) => h("p", { class: "warning" }, w)));
    }, onError);
  }
  refresh();
  void video;
  return { body, foot, refresh };
}
