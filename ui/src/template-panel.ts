import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";
import { section, selectField } from "./controls";
import { h } from "./dom";
import { icon } from "./icons";
import type { Library, Template } from "./types";

interface Options { vertical: boolean; apply: (template: Template) => void; onError: (e: unknown) => void }

interface Item { label: string; run: () => void; disabled?: boolean; danger?: boolean; rule?: boolean }

/** A short floating list for the less common actions. Opens under its button; Escape, a click
 * outside or Tab closes it, and the arrow keys move between items. */
function menu(label: string, items: () => Item[]) {
  const trigger = h("button", { class: "ghost icon sm", type: "button", "aria-label": label, title: label, "aria-haspopup": "menu", "aria-expanded": "false" }, icon("more"));
  const list = h("div", { class: "menu", role: "menu", "aria-label": label });
  const wrap = h("span", { class: "menu-wrap" }, trigger, list);
  list.hidden = true;

  const buttons = () => [...list.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
  function close(refocus = false) {
    if (list.hidden) return;
    list.hidden = true;
    trigger.setAttribute("aria-expanded", "false");
    document.removeEventListener("pointerdown", outside, true);
    list.removeEventListener("keydown", keys);
    if (refocus) trigger.focus();
  }
  const outside = (e: Event) => { if (!wrap.contains(e.target as Node)) close(); };
  function keys(e: KeyboardEvent) {
    const all = buttons();
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(true); }
    else if (e.key === "Tab") close();
    else if (e.key === "ArrowDown") { e.preventDefault(); all[(at + 1) % all.length]?.focus(); }
    else if (e.key === "ArrowUp") { e.preventDefault(); all[(at - 1 + all.length) % all.length]?.focus(); }
  }
  function open() {
    list.replaceChildren(...items().map((item) => item.rule
      ? h("hr", { role: "separator" })
      : h("button", { class: item.danger ? "danger" : "", type: "button", role: "menuitem", disabled: item.disabled, onclick: () => { close(true); item.run(); } }, item.label)));
    list.hidden = false;
    trigger.setAttribute("aria-expanded", "true");
    document.addEventListener("pointerdown", outside, true);
    list.addEventListener("keydown", keys);
    buttons()[0]?.focus();
  }
  trigger.addEventListener("click", () => (list.hidden ? open() : close(true)));
  return wrap;
}

/** Saved looks: pick one and apply it, save the current look under a name. Rename, duplicate,
 * set as default and delete wait in the menu. */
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
    const name = h("input", { type: "text", value: "", "aria-label": "Name for a new template", placeholder: "Name for a new template", "data-key": "template-name" });
    const chosen = library.all.find((t) => t.name === current);
    const typed = () => name.value.trim();
    const names = library.all.map((t): [string, string] => [t.name, `${t.name}${library[shape] === t.name ? " (default)" : ""}`]);
    const save = h("button", { class: "sm", onclick: async () => { if (!typed()) return; current = typed(); await change({ do: "save", name: current }); } }, "Save");
    const more = chosen && menu("More template actions", () => {
      const to = typed();
      return [
        { label: to && to !== chosen.name ? `Rename to “${to}”` : "Rename (type a new name)", disabled: !to || to === chosen.name, run: () => { current = to; void change({ do: "rename", name: chosen.name, to }); } },
        { label: "Duplicate", run: () => void change({ do: "duplicate", name: chosen.name }) },
        { label: "Make default", disabled: library[shape] === chosen.name, run: () => void change({ do: "default", name: chosen.name, vertical }) },
        { label: "", rule: true, run: () => undefined },
        { label: "Delete…", danger: true, run: () => void (async () => {
          if (await ask(`Delete the template "${chosen.name}"?`, { title: "Delete template", kind: "warning" })) await change({ do: "delete", name: chosen.name });
        })() },
      ];
    });
    element.replaceChildren(section("Template", [
      chosen
        ? h("div", { class: "ctrl" }, selectField("Saved templates", "template", names, current, (value) => { current = value; render(); }),
          h("button", { class: "sm", onclick: () => apply(chosen) }, "Apply"))
        : h("p", { class: "hint" }, "Save this look to reuse it on every video."),
      h("div", { class: "ctrl" }, name, save),
    ], { key: "Template", stack: true, actions: more ? [more] : [] }));
  }

  void change({ do: "list" });
  return { element };
}
