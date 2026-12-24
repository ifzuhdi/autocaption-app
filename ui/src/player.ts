import { clock, h } from "./dom";
import { icon } from "./icons";

/** The video with its transport bar and DaVinci-like keys: space, J, K, L and arrows. */
export function createPlayer(src: string, fps: number) {
  const video = h("video", { src, preload: "auto", "aria-label": "Video preview" });
  const overlay = h("canvas", { "aria-hidden": "true" });
  const frame = h("div", { class: "frame" }, video, overlay);
  const seek = h("input", { class: "seek", type: "range", min: "0", max: "1", step: "0.001", value: "0", "aria-label": "Seek" });
  const play = h("button", { class: "icon", "aria-label": "Play", title: "Play (Space)", onclick: () => toggle() }, icon("play"));
  // The timecode sits above the picture; the transport keeps the play button, the bar and the length.
  const time = h("span", {}), of = h("span", { class: "of" });
  const timecode = h("div", { class: "timecode mono" }, time, of);
  const length = h("span", { class: "time mono" });
  const transport = h("div", { class: "transport" }, play, seek, length);
  const listeners: ((t: number) => void)[] = [];
  let reverse = 0;
  let last = -1;
  let length_shown = NaN;
  let shown = false;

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
    // Also when the length arrives: it isn't known yet when the video first shows.
    if (t !== last || !Object.is(video.duration, length_shown)) {
      last = t;
      length_shown = video.duration;
      const part = video.duration ? t / video.duration : 0;
      seek.value = String(part);
      seek.style.setProperty("--v", `${part * 100}%`);
      time.textContent = clock(t);
      of.textContent = `/ ${clock(video.duration || 0)}`;
      length.textContent = clock(video.duration || 0);
      listeners.forEach((f) => f(t));
    }
    const playing = !(video.paused && !reverse);
    if (playing !== shown) {
      shown = playing;
      play.replaceChildren(icon(playing ? "pause" : "play"));
      play.setAttribute("aria-label", playing ? "Pause" : "Play");
    }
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
    video, overlay, frame, transport, timecode, seekTo, onKey,
    onTime: (f: (t: number) => void) => { listeners.push(f); },
    refresh: () => { last = -1; },
    destroy: () => { alive = false; stopReverse(); video.pause(); video.removeAttribute("src"); video.load(); },
  };
}
export type Player = ReturnType<typeof createPlayer>;
