import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { h } from "./dom";
import type { Library, Template } from "./types";

interface Options { vertical: boolean; apply: (template: Template) => void; onError: (e: unknown) => void }

/** Saved looks: apply, save, rename, duplicate, delete and set the default for this shape. */
export function templatePanel({ vertical, apply, onError }: Options) {
  const shape = vertical ? "vertical" : "horizontal";
  const element = h("section", {});
  let library: Library = { all: [], vertical: null, horizontal: null };
  let current = "";

  async function change(request: Record<string, unknown>) {
    try {
      library = await invoke<Library>("template_library", { change: request });
      render();
    } catch (e) {
      onError(e);
    }
  }

  function render() {
    if (!library.all.some((t) => t.name === current)) current = library[shape] ?? library.all[0]?.name ?? "";
    const name = h("input", { type: "text", value: current, placeholder: "Template name", "aria-label": "Template name" });
    const list = h("select", { "aria-label": "Saved templates", onchange: (e: Event) => { current = (e.target as HTMLSelectElement).value; render(); } },
      ...library.all.map((t) => h("option", { value: t.name, selected: t.name === current }, `${t.name}${library[shape] === t.name ? " (default)" : ""}`)));
    const chosen = library.all.find((t) => t.name === current);
    const typed = () => name.value.trim();
    element.replaceChildren(
      h("h3", {}, "Templates"),
      library.all.length ? list : h("p", { class: "muted" }, "Save this look to reuse it on every video."),
      name,
      h("div", { class: "buttons" },
        h("button", { onclick: async () => { current = typed(); await change({ do: "save", name: current }); } }, "Save current look"),
        chosen && h("button", { onclick: () => apply(chosen) }, "Apply"),
        chosen && h("button", { onclick: async () => { const to = typed(); if (to && to !== chosen.name) { current = to; await change({ do: "rename", name: chosen.name, to }); } } }, "Rename"),
        chosen && h("button", { onclick: () => void change({ do: "duplicate", name: chosen.name }) }, "Duplicate"),
        chosen && h("button", { onclick: () => void change({ do: "default", name: chosen.name, vertical }) }, `Default for ${shape}`),
        chosen && h("button", { onclick: async () => { if (await ask(`Delete the template "${chosen.name}"?`, { title: "Delete template", kind: "warning" })) await change({ do: "delete", name: chosen.name }); } }, "Delete")));
  }

  void change({ do: "list" });
  return { element };
}
