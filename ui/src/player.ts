import { clock, h } from "./dom";

/** The video with its transport bar and DaVinci-like keys: space, J, K, L and arrows. */
export function createPlayer(src: string, fps: number) {
  const video = h("video", { src, preload: "auto", "aria-label": "Video preview" });
  const overlay = h("canvas", { "aria-hidden": "true" });
  const frame = h("div", { class: "frame" }, video, overlay);
  const seek = h("input", { type: "range", min: "0", max: "1", step: "0.001", value: "0", "aria-label": "Position" });
  const play = h("button", { onclick: () => toggle() }, "Play");
  const time = h("span", { class: "mono muted" });
  const transport = h("div", { class: "transport" }, play, seek, time);
  const listeners: ((t: number) => void)[] = [];
  let reverse = 0;
  let last = -1;

  const stopReverse = () => { clearInterval(reverse); reverse = 0; };
  const toggle = () => { stopReverse(); video.playbackRate = 1; video.paused ? void video.play() : video.pause(); };
  const seekTo = (t: number) => { video.currentTime = Math.max(0, Math.min(t, video.duration || t)); };
  const step = (frames: number) => { stopReverse(); video.pause(); seekTo((Math.floor(video.currentTime * fps + 0.001) + frames + 0.5) / fps); };

  seek.addEventListener("input", () => seekTo(Number(seek.value) * video.duration));
  video.addEventListener("click", toggle);

  let alive = true;
  const tick = () => {
    if (!alive) return;
    const t = video.currentTime;
    if (t !== last) {
      last = t;
      seek.value = String(video.duration ? t / video.duration : 0);
      time.textContent = `${clock(t)} / ${clock(video.duration || 0)}`;
      listeners.forEach((f) => f(t));
    }
    play.textContent = video.paused && !reverse ? "Play" : "Pause";
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);

  const onKey = (key: string): boolean => {
    switch (key) {
      case " ": toggle(); break;
      case "k": stopReverse(); video.pause(); break;
      case "l": {
        stopReverse();
        video.playbackRate = video.paused ? 1 : Math.min(video.playbackRate * 2, 4);
        void video.play();
        break;
      }
      case "j":
        // The web view can't play backwards, so reverse play steps the position.
        video.pause(); stopReverse();
        reverse = window.setInterval(() => { seekTo(video.currentTime - 0.08); if (video.currentTime <= 0) stopReverse(); }, 80);
        break;
      case "ArrowLeft": step(-1); break;
      case "ArrowRight": step(1); break;
      case "Home": seekTo(0); break;
      case "End": seekTo(video.duration); break;
      default: return false;
    }
    return true;
  };

  return {
    video, overlay, frame, transport, seekTo, onKey,
    onTime: (f: (t: number) => void) => { listeners.push(f); },
    refresh: () => { last = -1; },
    destroy: () => { alive = false; stopReverse(); video.pause(); video.removeAttribute("src"); video.load(); },
  };
}
export type Player = ReturnType<typeof createPlayer>;
