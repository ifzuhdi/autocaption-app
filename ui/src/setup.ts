import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { section } from "./controls";
import { h, MODE_NAMES, segmented } from "./dom";
import { progressCard } from "./job";
import { modelCard, modelReady, watchModel } from "./model";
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
  const foot = h("div", { class: "panel-foot" });
  const panel = h("div", { class: "panel" });

  // Transcribing takes about 1.5 times the video's length on an ordinary laptop.
  const estimate = h("p", { class: "hint" }, `Takes about ${Math.max(1, Math.round(video.media.duration * 1.5 / 60))} min`);

  const lines = (box: HTMLTextAreaElement) => box.value.split("\n").map((l) => l.trim()).filter(Boolean);
  const videoNames = h("textarea", { rows: 3, "aria-label": "Names and terms in this video", placeholder: "One per line" });
  const alwaysNames = h("textarea", { rows: 3, "aria-label": "Names on every video", placeholder: "One per line" });
  const tooLong = h("p", { class: "warning" });
  // The model reads only about the first 600 letters of the list.
  const measure = () => {
    tooLong.textContent = [...lines(alwaysNames), ...lines(videoNames)].join(", ").length > 600 ? "Too long for the model to hear all of it. Every name still corrects spelling afterwards." : "";
  };
  videoNames.addEventListener("input", measure);
  alwaysNames.addEventListener("input", measure);
  void invoke<{ always: string[]; video: string[] }>("names_list").then((names) => {
    alwaysNames.value = names.always.join("\n");
    videoNames.value = names.video.join("\n");
    measure();
  }, done.onError);

  async function start() {
    if (video.view && !(await ask("This replaces every caption, text fix, timing change and single-caption style. The video's look and your templates stay.", { title: "Transcribe again?", kind: "warning" }))) return;
    const job = progressCard("Preparing audio");
    foot.replaceChildren(job.element);
    panel.classList.add("busy");
    try {
      done.onDone(await invoke<View>("transcribe", { request: { names: lines(videoNames) }, mode, always: lines(alwaysNames) }));
    } catch (e) {
      showFoot();
      done.onError(e);
    } finally {
      panel.classList.remove("busy");
      job.done();
    }
  }
  const action = h("button", { class: "primary block", onclick: start }, "Generate captions");
  // Only Generate captions waits for the speech model; the card above it says why.
  const card = modelCard();
  const showFoot = () => {
    action.disabled = !modelReady();
    action.classList.toggle("primary", modelReady());
    action.title = modelReady() ? "" : "Waits for the speech model download";
    foot.replaceChildren(card, action, ...(modelReady() ? [estimate] : []));
  };
  const stop = watchModel(() => { if (!foot.isConnected) return stop(); if (foot.contains(action)) showFoot(); });
  showFoot();

  const modeHint = h("p", { class: "hint" }, HINTS[mode]);
  const modes = segmented("Caption mode", MODE_NAMES as [Mode, string][], mode, (value) => { mode = value; modeHint.textContent = HINTS[value]; return true; }, true);
  panel.append(
    h("div", { class: "lead" }, h("span", { class: "label" }, "Caption mode"), modes.element, modeHint),
    section("Names and terms", [
      h("span", { class: "label" }, "In this video"), videoNames,
      h("span", { class: "label" }, "On every video"), alwaysNames, tooLong,
    ], { stack: true }));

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
      h("div", { class: "main" }, h("div", { class: "stage grow" }, player.timecode, player.frame, h("div", { class: "transport-gap" }))),
      h("aside", { class: "inspector plain" },
        h("div", { class: "panel-head" }, h("h2", {}, "New captions")), panel, foot)));
}
