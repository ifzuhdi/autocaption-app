import { h } from "./dom";
import { icon } from "./icons";
import { themeSwitch } from "./theme";

interface TopbarOptions {
  /** Shows a back button. */
  back?: () => void;
  /** After the back button. */
  left?: (Node | false | null)[];
  /** Before the theme switch. */
  right?: (Node | false | null)[];
  /** After the theme switch, where the one action of the screen sits. */
  end?: (Node | false | null)[];
}

/** The top bar every screen shares: back, the screen's own parts, and the theme switch on the right. */
export function topbar({ back, left = [], right = [], end = [] }: TopbarOptions = {}) {
  return h("div", { class: "topbar" },
    back && h("button", { class: "ghost icon", "aria-label": "Back", title: "Back", onclick: back }, icon("back")),
    ...left,
    h("span", { class: "spacer" }),
    ...right,
    themeSwitch(),
    ...end);
}

export const brand = () => h("span", { class: "brand" }, icon("mark", 18), "Autocaption");
export const fileName = (name: string, size?: string): Node[] => [h("span", { class: "name" }, name), ...(size ? [h("span", { class: "meta mono" }, size)] : [])];
