import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { row, section, selectField } from "./controls";
import { h } from "./dom";
import type { Library, Template } from "./types";

interface Options { vertical: boolean; apply: (template: Template) => void; onError: (e: unknown) => void }

/** Saved looks: apply, save, rename, duplicate, delete and set the default for this shape. */
export function templatePanel({ vertical, apply, onError }: Options) {
  const shape = vertical ? "vertical" : "horizontal";
  const element = h("div", {});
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
    const chosen = library.all.find((t) => t.name === current);
    const typed = () => name.value.trim();
    const names = library.all.map((t): [string, string] => [t.name, `${t.name}${library[shape] === t.name ? " (default)" : ""}`]);
    element.replaceChildren(section("Template", [
      library.all.length
        ? row("Saved look", selectField("Saved templates", "template", names, current, (value) => { current = value; render(); }))
        : h("p", { class: "hint" }, "Save this look to reuse it on every video."),
      row("Name", name),
      h("div", { class: "buttons" },
        chosen && h("button", { onclick: () => apply(chosen) }, "Apply"),
        h("button", { onclick: async () => { current = typed(); await change({ do: "save", name: current }); } }, "Save current look")),
      chosen && h("div", { class: "buttons" },
        h("button", { class: "ghost sm", onclick: async () => { const to = typed(); if (to && to !== chosen.name) { current = to; await change({ do: "rename", name: chosen.name, to }); } } }, "Rename"),
        h("button", { class: "ghost sm", onclick: () => void change({ do: "duplicate", name: chosen.name }) }, "Duplicate"),
        h("button", { class: "ghost sm", onclick: () => void change({ do: "default", name: chosen.name, vertical }) }, "Set default"),
        h("button", { class: "ghost sm", onclick: async () => { if (await ask(`Delete the template "${chosen.name}"?`, { title: "Delete template", kind: "warning" })) await change({ do: "delete", name: chosen.name }); } }, "Delete")),
    ], { stack: true, key: "Template" }));
  }

  void change({ do: "list" });
  return { element };
}
