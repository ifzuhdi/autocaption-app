// Shared parts of the mockups. Each screen file calls mock() with a function that returns
// its markup; mock() draws it twice, light and dark, side by side at 1440 x 900.
// No colours here: the only colours are the sample caption settings in SAMPLE, which are
// the video's caption look (what ends up in the exported file), not the interface.

const PATHS = {
  back: '<path d="m15 18-6-6 6-6"/>',
  undo: '<path d="M9 14 4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>',
  redo: '<path d="m15 14 5-5-5-5"/><path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13"/>',
  system: '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/>',
  light: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M6.3 17.7l-1.4 1.4M19.1 4.9l-1.4 1.4"/>',
  dark: '<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>',
  captions: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M7 15h4M14 15h3M7 11h2M12 11h5"/>',
  style: '<path d="M4 7V4h16v3"/><path d="M9 20h6"/><path d="M12 4v16"/>',
  position: '<path d="M5 9l-3 3 3 3M9 5l3-3 3 3M15 19l-3 3-3-3M19 9l3 3-3 3M2 12h20M12 2v20"/>',
  export: '<path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M5 21h14"/>',
  chevron: '<path d="m6 9 6 6 6-6"/>',
  reset: '<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/>',
  play: '<path d="M7 4.5v15l12-7.5z"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  minus: '<path d="M5 12h14"/>',
  prev: '<path d="m15 18-6-6 6-6"/>',
  next: '<path d="m9 18 6-6-6-6"/>',
  film: '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M7 3v18M17 3v18M3 8h4M3 16h4M17 8h4M17 16h4"/>',
  upload: '<path d="M12 15V3"/><path d="m7 8 5-5 5 5"/><path d="M5 21h14"/>',
  folder: '<path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-8l-2-3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
  more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
  alert: '<circle cx="12" cy="12" r="10"/><path d="M12 8v4M12 16h.01"/>',
  mark: '<rect x="2" y="5" width="20" height="14" rx="3"/><path d="M6 15h5M13 15h5"/>',
};
const icon = (name, size = 16) => `<svg class="i" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${PATHS[name]}</svg>`;

/** The sample video's caption look, as the user set it: data shown in swatches, not interface colour. */
const SAMPLE = { color: "#FFFFFF", highlight: "#F2D04B", box: "#000000", outline: "#101010", shadow: "#000000" };

const THEMES = [["system", "System"], ["light", "Light"], ["dark", "Dark"]];
const themeSwitch = (theme) => `<div class="seg icons" role="radiogroup" aria-label="Theme">${THEMES.map(([value, name]) =>
  `<button role="radio" aria-checked="${value === theme}" aria-label="${name}" title="${name}" tabindex="${value === theme ? 0 : -1}">${icon(value)}</button>`).join("")}</div>`;

/** The top bar. `left` is what sits after the back button; `right` comes before the theme switch, `end` after it. */
function topbar(theme, { back = true, left = "", right = "", end = "" } = {}) {
  return `<header class="topbar">
    ${back ? `<button class="btn ghost icon" aria-label="Back" title="Back">${icon("back")}</button>` : ""}
    ${left}
    <span class="spacer"></span>
    ${right}
    ${themeSwitch(theme)}
    ${end}
  </header>`;
}
const brand = `<span class="brand">${icon("mark", 18)}Autocaption</span>`;
const fileName = (meta = true) => `<span class="name">Rinjani sunrise.mp4</span>${meta ? '<span class="meta mono">3840×2160</span>' : ""}`;

/** The video on its dark stage, with the timecode above and the transport below. */
function stage({ caption = true, transport = true, time = "00:00:17:01", seek = 63, grab = false } = {}) {
  return `<section class="stage" aria-label="Preview">
    <div class="timecode mono size"><span>${time}</span><span class="of">/ 00:00:27:00</span></div>
    <div class="video size${caption ? " move" : ""}"><img src="assets/${caption ? "frame-caption" : "frame"}.svg" alt="Video preview">${grab ? '<span class="grab" title="Drag to move the captions"></span>' : ""}</div>
    ${transport ? `<div class="transport size">
      <button class="btn icon" aria-label="Play" title="Play (Space)">${icon("play")}</button>
      <div class="seek" role="slider" aria-label="Position" aria-valuenow="${seek}" tabindex="0" style="--v:${seek}%"><i></i></div>
      <span class="time mono">0:27</span>
    </div>` : `<div class="transport size"></div>`}
  </section>`;
}

/** The caption track: tools, ruler, clips and the playhead. */
function timeline({ selected = 3 } = {}) {
  const pps = 38; // pixels per second
  const clips = [
    [0.6, 3.5, "We left Sembalun at two in the morning.", 0.4, { unsure: true }],
    [4.0, 6.6, "The trail was loose sand and ash,", 0],
    [6.9, 9.2, "three steps up, two steps back.", 2.4, { own: true }],
    [14.6, 19.7, "Just before sunrise we reached the crater rim of Rinjani.", 0.4, { unsure: true }],
    [20.4, 22.6, "Nobody said a word for a while.", 0],
  ];
  const ticks = Array.from({ length: 15 }, (_, i) => `<span style="left:${i * 2 * pps}px">00:${String(i * 2).padStart(2, "0")}</span>`).join("");
  return `<section class="timeline" aria-label="Caption timeline">
    <div class="tl-tools">
      <span class="label">Captions</span>
      <button class="btn ghost">${icon("plus")}Add caption</button>
      <span class="spacer"></span>
      <button class="btn ghost" title="Previous uncertain word ([)">${icon("prev")}Unsure</button>
      <span class="count mono">2</span>
      <button class="btn ghost" title="Next uncertain word (])">Unsure${icon("next")}</button>
      <span class="rule"></span>
      <button class="btn ghost icon" aria-label="Zoom out">${icon("minus")}</button>
      <button class="btn ghost icon" aria-label="Zoom in">${icon("plus")}</button>
    </div>
    <div class="tl-scroll">
      <div class="ruler mono">${ticks}</div>
      <div class="track">${clips.map(([s, e, text, held, flags = {}], i) => `<div class="clip${i === selected ? " selected" : ""}${flags.unsure ? " unsure" : ""}" style="left:${s * pps}px;width:${(e - s + held) * pps}px" tabindex="0" aria-pressed="${i === selected}">
          ${text}${held ? `<span class="held" style="width:${held * pps}px"></span>` : ""}${flags.own ? '<span class="dot" title="Styled on its own"></span>' : ""}${i === selected ? '<span class="edge l"></span><span class="edge r"></span>' : ""}
        </div>`).join("")}</div>
      <div class="playhead" style="left:${16 + 17.05 * pps}px"></div>
    </div>
    <div class="legend"><span><i class="unsure"></i>Unsure word</span><span><i class="held"></i>Held through a pause</span><span><i class="own"></i>Styled on its own</span></div>
  </section>`;
}

const TABS = [["captions", "Captions"], ["style", "Style"], ["position", "Position"], ["export", "Export"]];
const tabs = (active) => `<div class="tabs" role="tablist" aria-label="Inspector">${TABS.map(([value, name]) =>
  `<button class="tab" role="tab" aria-selected="${value === active}" tabindex="${value === active ? 0 : -1}">${icon(value, 14)}${name}</button>`).join("")}</div>`;

/** A section with a header row: title, an optional on/off switch, and a chevron to collapse. */
const section = (title, body, { on, closed = false, stack = false, actions = "" } = {}) => `<div class="sec${closed ? " closed" : ""}">
  <div class="sec-head"><h3>${title}</h3>${actions}${on === undefined ? "" : `<button class="switch" role="switch" aria-checked="${on}" aria-label="${title}"></button>`}
    <button class="chev" aria-expanded="${!closed}" aria-label="${closed ? "Show" : "Hide"} ${title}">${icon("chevron")}</button></div>
  <div class="sec-body${stack ? " stack" : ""}">${body}</div></div>`;

/** One inspector row: right-aligned label, control, and reset-to-default on hover or focus. */
const row = (label, control, { hover = false } = {}) => `<div class="row${hover ? " hover" : ""}"><span class="lab">${label}</span><div class="ctrl">${control}</div>
  <button class="reset" aria-label="Reset ${label}" title="Reset to default">${icon("reset", 12)}</button></div>`;
const slider = (value, min, max) => `<div class="slider" role="slider" tabindex="0" aria-valuemin="${min}" aria-valuemax="${max}" aria-valuenow="${value}" style="--v:${((value - min) / (max - min)) * 100}%"><i></i></div><span class="num">${value}</span>`;
const select = (value) => `<div class="select" role="combobox" tabindex="0">${value}${icon("chevron", 14)}</div>`;
const swatch = (key) => `<span class="swatch" style="background:${SAMPLE[key]}"></span><span class="hex mono">${SAMPLE[key]}</span>`;
const toggle = (on, label) => `<button class="switch" role="switch" aria-checked="${on}" aria-label="${label}"></button>`;
const seg = (label, options, chosen, wide = true) => `<div class="seg${wide ? " wide" : ""}" role="radiogroup" aria-label="${label}">${options.map((o) =>
  `<button role="radio" aria-checked="${o === chosen}" tabindex="${o === chosen ? 0 : -1}">${o}</button>`).join("")}</div>`;

/** Draws the screen in a light and a dark window side by side. */
function mock({ number, title, note, screen }) {
  document.title = `${number} ${title}`;
  document.body.className = "board";
  document.body.dataset.theme = "light";
  document.body.innerHTML = `<header><h1>${number} ${title}</h1>${note ? `<p>${note}</p>` : ""}</header>
    <div class="pair">${["light", "dark"].map((theme) => `<figure><figcaption>${theme === "light" ? "Light" : "Dark"}</figcaption>
      <div class="app" data-theme="${theme}">${screen(theme)}</div></figure>`).join("")}</div>`;
}
