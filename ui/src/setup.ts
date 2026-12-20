import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { note, row, section, selectField } from "./controls";
import { h, MODE_NAMES, segmented } from "./dom";
import { progressCard } from "./job";
import type { Player } from "./player";
import { fileName, topbar } from "./topbar";
import type { Library, Mode, Opened, View } from "./types";

interface Callbacks { onDone: (view: View) => void; onBack: () => void; onError: (e: unknown) => void }

const HINTS: Record<Mode, string> = {
  word: "Each word appears as it is spoken",
  three: "Short groups that break at natural pauses",
  sentence: "Whole phrases on at most two lines",
};

/** Choose how captions should look, then transcribe. The video waits, paused, on the left. */
export function showSetup(video: Opened, player: Player, done: Callbacks): HTMLElement {
  let mode: Mode = video.view?.mode ?? "three";
  let language = "en";
  let model = "accurate";
  const foot = h("div", { class: "panel-foot" });
  const panel = h("div", { class: "panel" });

  const estimate = h("span", {});
  const say = () => {
    const rate = model === "accurate" ? 1.5 : 0.8;
    estimate.textContent = `The ${model === "accurate" ? "accurate" : "draft"} model takes about ${Math.max(1, Math.round(video.media.duration * rate / 60))} min for this video.`;
  };
  say();

  const lines = (box: HTMLTextAreaElement) => box.value.split("\n").map((l) => l.trim()).filter(Boolean);
  const videoNames = h("textarea", { rows: 3, "aria-label": "Names and terms in this video", placeholder: "One per line" });
  const alwaysNames = h("textarea", { rows: 3, "aria-label": "Always include", placeholder: "One per line" });
  const tooLong = h("p", { class: "warning" });
  // The model reads only about the first 600 letters of the list.
  const measure = () => {
    tooLong.textContent = [...lines(alwaysNames), ...lines(videoNames)].join(", ").length > 600 ? "This list is too long for the model to use all of it while listening. Every name is still used to correct spelling afterwards." : "";
  };
  videoNames.addEventListener("input", measure);
  alwaysNames.addEventListener("input", measure);
  void invoke<{ always: string[]; video: string[] }>("names_list").then((names) => {
    alwaysNames.value = names.always.join("\n");
    videoNames.value = names.video.join("\n");
    measure();
  }, done.onError);

  async function start() {
    if (video.view && !(await ask("Every caption, text fix, timing change and single-caption style for this video is replaced. The video's look and your templates are kept.", { title: "Transcribe again?", kind: "warning" }))) return;
    const job = progressCard("Preparing audio");
    foot.replaceChildren(job.element);
    panel.classList.add("busy");
    try {
      done.onDone(await invoke<View>("transcribe", { request: { language, model, names: lines(videoNames) }, mode, always: lines(alwaysNames) }));
    } catch (e) {
      foot.replaceChildren(action);
      done.onError(e);
    } finally {
      panel.classList.remove("busy");
      job.done();
    }
  }
  const action = h("button", { class: "primary block", onclick: start }, "Transcribe");
  foot.append(action);

  const modeHint = h("p", { class: "hint" }, HINTS[mode]);
  const modes = segmented("Caption mode", MODE_NAMES as [Mode, string][], mode, (value) => { mode = value; modeHint.textContent = HINTS[value]; return true; }, true);
  panel.append(
    h("div", { class: "lead" }, h("span", { class: "label" }, "Caption mode"), modes.element, modeHint,
      video.view && h("p", { class: "hint" }, "Transcribing again replaces every caption and edit for this video.")),
    section("Speech", [
      row("Language", selectField("Language", "language", [["en", "English"], ["de", "German"], ["id", "Indonesian"], ["mixed", "Mixed"]], language, (v) => { language = v; })),
      row("Model", selectField("Model", "model", [["accurate", "Accurate"], ["fast", "Faster draft"]], model, (v) => { model = v; say(); })),
      h("div", { class: "row note" }, h("span", {}), h("p", { class: "hint" }, estimate)),
    ]),
    section("Names and terms", [
      h("span", { class: "label" }, "In this video"), videoNames,
      h("span", { class: "label" }, "Always include, on every video"), alwaysNames, tooLong,
    ], { stack: true }));
  void note;

  // The default template for this shape of video already says which mode you like.
  if (!video.view) {
    void invoke<Library>("template_library", { change: { do: "list" } }).then((library) => {
      const name = video.media.vertical ? library.vertical : library.horizontal;
      const preferred = library.all.find((t) => t.name === name)?.mode;
      if (preferred) { mode = preferred; modes.set(preferred); modeHint.textContent = HINTS[preferred]; }
    }, done.onError);
  }

  return h("div", { class: "screen" },
    topbar({ back: done.onBack, left: fileName(video.name, `${video.media.width}×${video.media.height}`) }),
    h("div", { class: "body" },
      h("div", { class: "main" }, h("div", { class: "stage", style: "flex:1" }, player.timecode, player.frame, h("div", { style: "height:56px;flex:none" }))),
      h("aside", { class: "inspector", style: "grid-row:auto;grid-column:auto" },
        h("div", { class: "panel-head" }, h("h2", {}, "Captions")), panel, foot)));
}
