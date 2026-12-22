import { getCurrentWindow } from "@tauri-apps/api/window";
import { h, segmented } from "./dom";
import { icon } from "./icons";

export type Theme = "system" | "light" | "dark";
const KEY = "theme";

export function savedTheme(): Theme {
  const value = localStorage.getItem(KEY);
  return value === "light" || value === "dark" ? value : "system";
}

/** Sets the theme at once: the colours fade for a moment and nothing reloads. System follows Windows. */
export function applyTheme(theme: Theme, remember = true) {
  const root = document.documentElement;
  root.classList.add("theming");
  if (theme === "system") root.removeAttribute("data-theme");
  else root.dataset.theme = theme;
  if (remember) localStorage.setItem(KEY, theme);
  window.setTimeout(() => root.classList.remove("theming"), 200);
  // The window's own frame and the system dialogs follow too.
  void getCurrentWindow().setTheme(theme === "system" ? null : theme).catch(() => undefined);
}

/** The small System / Light / Dark switch for the top bar. */
export function themeSwitch(): HTMLElement {
  const options: [Theme, string, Node][] = [["system", "System", icon("system")], ["light", "Light", icon("light")], ["dark", "Dark", icon("dark")]];
  const control = segmented<Theme>("Theme", options, savedTheme(), (value) => { applyTheme(value); return true; });
  control.element.classList.add("icons");
  return h("span", { class: "theme" }, control.element);
}
