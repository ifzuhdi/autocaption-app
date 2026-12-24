// Redraws the mockup PNGs and checks their contrast with headless Chrome or Edge. No packages needed.
//   node docs/design/mockups/render.mjs              every page
//   node docs/design/mockups/render.mjs 01-start     just these pages
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const browser = [
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
].find(existsSync);
if (!browser) throw new Error("Chrome or Edge is needed");

const pages = process.argv.slice(2).length
  ? process.argv.slice(2).map((p) => p.replace(/\.html$/, ""))
  : readdirSync(here).filter((f) => /^\d\d-.*\.html$/.test(f)).map((f) => f.slice(0, -5));

/** Runs in the page: every visible text against what is painted behind it. Disabled controls are exempt. */
const contrast = () => {
  const rgba = (s) => { const n = s.match(/[\d.]+/g).map(Number); return [n[0], n[1], n[2], n[3] ?? 1]; };
  const over = (top, under) => top.slice(0, 3).map((v, i) => v * top[3] + under[i] * (1 - top[3]));
  const lum = (c) => c.slice(0, 3).map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
  const behind = (el) => {
    const layers = [];
    for (let e = el; e; e = e.parentElement) {
      const c = rgba(getComputedStyle(e).backgroundColor);
      if (c[3] > 0) layers.push(c);
      if (c[3] >= 1) break;
    }
    return layers.reverse().reduce((under, layer) => over(layer, under), [255, 255, 255]);
  };
  const failures = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const el = node.parentElement;
    if (!node.textContent.trim() || el.closest("script, style, :disabled, .busy, [aria-hidden='true']") || !el.getClientRects().length) continue;
    const style = getComputedStyle(el);
    const back = behind(el);
    const [a, b] = [lum(over(rgba(style.color), back)), lum(back)];
    const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    const size = parseFloat(style.fontSize);
    const need = size >= 24 || (size >= 18.66 && +style.fontWeight >= 700) ? 3 : 4.5;
    if (ratio < need) failures.push(`${ratio.toFixed(2)} (needs ${need}): "${node.textContent.trim().slice(0, 40)}"`);
  }
  return failures;
};

const profile = mkdtempSync(join(tmpdir(), "mockups-"));
const chrome = spawn(browser, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--allow-file-access-from-files", "--hide-scrollbars", "about:blank"], { stdio: "ignore" });
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
try {
  const portFile = join(profile, "DevToolsActivePort");
  for (let i = 0; i < 100 && !existsSync(portFile); i++) await wait(100);
  await wait(200);
  const port = readFileSync(portFile, "utf8").split("\n")[0];
  const tab = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === "page");
  const socket = new WebSocket(tab.webSocketDebuggerUrl);
  await new Promise((r) => socket.addEventListener("open", r));
  let next = 0;
  const waiting = new Map();
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    waiting.get(message.id)?.(message);
    waiting.delete(message.id);
  });
  const send = (method, params = {}) => new Promise((resolve, reject) => {
    waiting.set(++next, (m) => (m.error ? reject(new Error(`${method}: ${m.error.message}`)) : resolve(m.result)));
    socket.send(JSON.stringify({ id: next, method, params }));
  });
  const run = async (expression) => (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result.value;

  let bad = 0;
  for (const page of pages) {
    await send("Emulation.setDeviceMetricsOverride", { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
    await send("Page.navigate", { url: pathToFileURL(join(here, `${page}.html`)).href });
    let drawn = false;
    for (let i = 0; i < 100 && !drawn; i++, await wait(100)) drawn = await run("document.readyState === 'complete' && document.body.classList.contains('board')");
    if (!drawn) throw new Error(`${page} did not draw; open it in a browser to see why`);
    await run("document.fonts.ready.then(() => Promise.all([...document.images].map((i) => i.decode().catch(() => {}))))");
    await wait(400);
    const failures = await run(`(${contrast})()`);
    const [width, height] = await run("[document.body.scrollWidth, document.body.scrollHeight]");
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    const { data } = await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width, height, scale: 1 } });
    writeFileSync(join(here, "png", `${page}.png`), Buffer.from(data, "base64"));
    console.log(`${page}: ${width}x${height}, ${failures.length} contrast failures`);
    for (const f of failures) console.log(`  ${f}`);
    bad += failures.length;
  }
  socket.close();
  process.exitCode = bad ? 1 : 0;
} finally {
  const gone = new Promise((r) => chrome.once("exit", r));
  if (chrome.kill()) await gone;
  rmSync(profile, { recursive: true, force: true, maxRetries: 10 });
}
