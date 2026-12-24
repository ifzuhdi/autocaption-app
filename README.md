# SubtitleIN

A private, offline Windows app that adds finished, burned-in captions to videos exported from DaVinci Resolve.

**Status:** v1 is tagged; its hand check is still to do ([docs/v1-checklist.md](docs/v1-checklist.md)). What has and hasn't been verified is logged in [docs/progress.md](docs/progress.md).

**Next:** version 1.0, a free public release, with a small installer that downloads the speech models once. The work is listed in [docs/tickets](docs/tickets/README.md). Everything below describes what works now.

## Install

Keep these two together, for example on a USB drive:

```
SubtitleIN/
  SubtitleIN_0.1.5_x64-setup.exe
  models/
```

Run the installer. It copies the models once (about 3.5 GB, so have 5 GB free). Nothing else needs installing.

Without the `models` folder, the installer warns you; if you install anyway, the start screen offers to download the speech model once (3.5 GB from Hugging Face, pinned versions, each file checked before use). If it stops (Cancel, closing the app, a lost connection), it continues where it left off. Saved projects open, edit and export meanwhile; only **Generate captions** waits. After that, captions work without the internet.

Coming from Autocaption 0.1.x: your recent videos, templates and always-include names are copied over at the first start, and projects next to your videos open as before. The old app and its data are left as they are.

## Use

1. Drop your DaVinci export onto the window.
2. Choose how captions appear and any names to spell correctly. Press **Generate captions**. Speech is transcribed in English. If no speech is heard, the editor says so and you can add captions by hand.
3. Fix words on the timeline, style the captions, and save the look as a template.
4. **Export**. The new file sits beside the original with `_captioned` added.

| Key | Does |
|---|---|
| Space, J, K, L | play, reverse, pause, forward |
| Left and right arrow | step one frame |
| Ctrl+Z, Ctrl+Y | undo, redo |
| Ctrl+B, Ctrl+M | split at the playhead, merge with next |
| Delete | delete the selected captions |
| [ and ] | previous and next uncertain word |

## Running it from source

Needs Rust, Node.js, the Microsoft C++ build tools, MSYS2 with `mingw-w64-ucrt-x86_64-ffmpeg` and `mingw-w64-ucrt-x86_64-libass`, and the Python environment in `sidecar/.venv`.

```powershell
npm install
```

The speech models (3.5 GB, the same pinned files the app downloads) go into the ignored `models` folder:

```powershell
npm run models
```

```powershell
npm run app
```

All tests (the transcriber's tests stop with a reminder if `npm run models` hasn't been run):

```powershell
npm test
```

## Building the installer

```powershell
sidecar/.venv/Scripts/python.exe scripts/package.py
```

```powershell
npx tauri build --config src-tauri/tauri.release.conf.json
```

Then copy `target/release/bundle/nsis/SubtitleIN_0.1.5_x64-setup.exe` into `release/SubtitleIN/`, beside `models`.

## Working rules

- Commits follow [Conventional Commits](https://www.conventionalcommits.org): `feat:`, `fix:`, `refactor:`, `docs:`, `test:`, `chore:`.
- Branches are named the same way, for example `docs/spec` or `feat/timeline-editor`.
- Nothing is committed directly to `main`. Every change is merged through a pull request.
