import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { h } from "./dom";
import { progressCard } from "./job";
import type { Library, Mode, Opened, View } from "./types";

interface Callbacks { onDone: (view: View) => void; onBack: () => void; onError: (e: unknown) => void }

const MODES: [Mode, string, string][] = [
  ["word", "One word", "Each word appears as it is spoken"],
  ["three", "Up to three words", "Short groups that break at natural pauses"],
  ["sentence", "Sentences", "Whole phrases on at most two lines"],
];

/** Choose how captions should look like, then transcribe. */
export function showSetup(video: Opened, done: Callbacks): HTMLElement {
  let mode: Mode = video.view?.mode ?? "three";
  let language = "en";
  let model = "accurate";
  const centre = h("div", { class: "center" });
  const screen = h("div", { class: "screen" },
    h("div", { class: "topbar" }, h("button", { class: "ghost", onclick: done.onBack }, "Back"), h("h1", {}, video.name)),
    centre);

  const select = (label: string, options: [string, string][], change: (value: string) => void) =>
    h("label", { class: "row" }, h("span", {}, label),
      h("select", { "aria-label": label, onchange: (e: Event) => change((e.target as HTMLSelectElement).value) }, ...options.map(([value, name]) => h("option", { value }, name))));
  const estimate = h("p", { class: "muted" });
  const say = () => {
    const rate = model === "accurate" ? 1.5 : 0.8;
    estimate.textContent = `The ${model === "accurate" ? "accurate" : "draft"} model takes about ${Math.max(1, Math.round(video.media.duration * rate / 60))} min for this video.`;
  };
  say();

  const lines = (box: HTMLTextAreaElement) => box.value.split("\n").map((l) => l.trim()).filter(Boolean);
  const videoNames = h("textarea", { rows: 3, "aria-label": "Names and terms in this video", placeholder: "One per line" });
  const alwaysNames = h("textarea", { rows: 3, "aria-label": "Always include", placeholder: "One per line" });
  const tooLong = h("p", { style: "color:var(--unsure)" });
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
    centre.replaceChildren(job.element);
    try {
      done.onDone(await invoke<View>("transcribe", { request: { language, model, names: lines(videoNames) }, mode, always: lines(alwaysNames) }));
    } catch (e) {
      centre.replaceChildren(form);
      done.onError(e);
    } finally {
      job.done();
    }
  }

  const form = h("div", { class: "card" },
    h("h2", {}, "How should captions appear?"),
    ...MODES.map(([value, name, hint]) => h("label", { class: "row" },
      h("span", {}, h("b", { style: "font-weight:500;color:var(--text)" }, name), h("br"), hint),
      h("input", { type: "radio", name: "mode", value, checked: value === mode, onchange: () => { mode = value; } }))),
    video.view && h("p", { class: "muted" }, "Transcribing again replaces every caption and edit for this video."),
    select("Language", [["en", "English"], ["de", "German"], ["id", "Indonesian"], ["mixed", "Mixed"]], (v) => { language = v; }),
    select("Model", [["accurate", "Accurate"], ["fast", "Faster draft"]], (v) => { model = v; say(); }),
    estimate,
    h("h3", {}, "Names and terms (optional)"),
    h("label", {}, h("span", { class: "muted" }, "In this video"), videoNames),
    h("label", {}, h("span", { class: "muted" }, "Always include, on every video"), alwaysNames),
    tooLong,
    h("button", { class: "primary", onclick: start }, "Transcribe"));
  centre.append(form);
  // The default template for this shape of video already says which mode you like.
  if (!video.view) {
    void invoke<Library>("template_library", { change: { do: "list" } }).then((library) => {
      const name = video.media.vertical ? library.vertical : library.horizontal;
      const preferred = library.all.find((t) => t.name === name)?.mode;
      const radio = preferred && form.querySelector<HTMLInputElement>(`input[value="${preferred}"]`);
      if (preferred && radio) { mode = preferred; radio.checked = true; }
    }, done.onError);
  }
  return screen;
}
