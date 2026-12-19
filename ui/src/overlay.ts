import { invoke } from "@tauri-apps/api/core";
import type { Player } from "./player";

/** Paints libass's caption image over the video, asking only when the time or captions change. */
export function createOverlay(player: Player, width: number, height: number) {
  const canvas = player.overlay;
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d")!;
  let busy = false;
  let wanted: number | null = null;
  let force = true;

  async function draw() {
    if (busy || wanted === null) return;
    busy = true;
    const time = wanted;
    const all = force;
    wanted = null;
    force = false;
    try {
      const bytes = await invoke<ArrayBuffer>("render_frame", { time, force: all });
      if (bytes.byteLength >= 16) {
        const [x, y, w, h] = new Uint32Array(bytes, 0, 4);
        context.clearRect(0, 0, width, height);
        if (w && h) context.putImageData(new ImageData(new Uint8ClampedArray(bytes, 16), w, h), x, y);
      }
    } finally {
      busy = false;
    }
    void draw();
  }

  const show = (time: number) => { wanted = time; void draw(); };
  player.onTime(show);
  return { refresh: () => { force = true; show(player.video.currentTime); } };
}
