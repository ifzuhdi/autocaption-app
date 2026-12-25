# SubtitleIN

SubtitleIN adds finished, burned-in captions to your videos on Windows. Drop in a video you have already edited, and it listens to the speech, writes the captions with each word timed, and lets you fix words and style the look before it exports a captioned copy. It is made for creators who post talking videos and want clean captions without uploading anything: everything runs on your own PC, and after a one-time model download it works without the internet.

![The SubtitleIN editor: the video with a caption on top, the caption track below and the caption settings on the right](assets/editor.png)

## What's inside

- **Continuous captions.** Each word is timed to the speech, and a caption stays on screen through short pauses instead of flickering off between words.
- **Three display modes.** One word at a time, three words, or whole sentences. Switch at any time; your edits are kept.
- **Saved looks.** Style the font, size, colours, box and position once, save it as a template and use it on the next video.
- **Names spelled right.** List the names and terms in a video, or ones you use on every video, and the captions use your spelling.
- **Offline.** Speech recognition runs on your PC. Your videos never leave it.

## Requirements

- Windows 10 or Windows 11, 64-bit. It has been tested on Windows 11.
- About 5 GB of free disk space: 1 GB for the app and 3.5 GB for the speech model.
- An internet connection once, for the speech model download.

## Install

1. Download `SubtitleIN_x64-setup.exe` from the [Releases](https://github.com/ifzuhdi/autocaption-app/releases) page.
2. Run it. It installs for your user account, adds SubtitleIN to the Start menu and can add a desktop shortcut.
3. Open SubtitleIN. The start screen downloads the speech model once (3.5 GB) and shows its progress. If the download stops, it continues where it left off.

Nothing else needs installing. To remove it, use **Settings > Apps > Installed apps > SubtitleIN > Uninstall**. Your videos, exports and project files stay where they are.

## How to use it

1. **Open a video.** Drag your finished video onto the window, or press **Choose a video**.
2. **Pick a mode.** Choose **Word**, **3 words** or **Sentence**, and add any names to spell correctly.
3. **Generate captions.** Press **Generate captions**. The speech is transcribed in English; the screen shows about how long it will take.
4. **Fix the words.** Click a caption on the timeline to change its text, drag its edges to change its timing, or split and merge captions. Words the model was unsure of are underlined; **[** and **]** jump between them.
5. **Style it.** In **Settings**, choose the font, size, colours, box and position. Type a name and press **Save** to keep the look as a template.
6. **Export.** Open **Export** and press **Export**. The captioned video is saved beside the original with `_captioned` added to its name.

| Key | Does |
|---|---|
| Space, J, K, L | play, reverse, pause, forward |
| Left and right arrow | step one frame |
| Ctrl+Z, Ctrl+Y | undo, redo |
| Ctrl+B, Ctrl+M | split at the playhead, merge with next |
| Delete | delete the selected captions |
| [ and ] | previous and next unsure word |

## Fonts and models

The interface uses the Inter and JetBrains Mono fonts (SIL Open Font License). Speech is recognised with Whisper large-v3 in Systran's faster-whisper conversion (MIT), and words are timed with Meta's wav2vec2-base-960h (Apache-2.0). Video is read and written with FFmpeg (GPL). [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) lists every bundled item with its author and license; the installer carries their full license texts.

## For developers

You need:

- [Rust](https://rustup.rs) (stable, MSVC toolchain) and the Visual Studio C++ build tools (with CMake)
- [Git](https://git-scm.com)
- [Node.js](https://nodejs.org) 20 or newer
- Python 3.10 (64-bit)
- [MSYS2](https://www.msys2.org), with FFmpeg and libass: `pacman -S mingw-w64-ucrt-x86_64-ffmpeg mingw-w64-ucrt-x86_64-libass`

Set up the project once:

```powershell
npm install
```

```powershell
py -3.10 -m venv sidecar\.venv
```

```powershell
sidecar\.venv\Scripts\python.exe -m pip install --no-deps -r sidecar\requirements.txt
```

CTranslate2, the speech engine, is built from source so that no Intel-licensed library is shipped (about 30 minutes, once):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-ctranslate2.ps1
```

```powershell
npm run models
```

Run the app:

```powershell
npm run app
```

Run all tests. The spoken test clips are made with Windows' own voice the first time:

```powershell
npm test
```

Build the installer. It makes the Python environment and builds CTranslate2 first if they are missing; the installer ends up in `release\`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1
```
