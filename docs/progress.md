# Build progress

One line per ticket, newest at the bottom. Started 2026-12-19.

## Installed for the build

| What | Why | Size on disk |
|---|---|---|
| Rust 1.100.1 (rustup, stable MSVC) | app and caption engine | about 1.5 GB |
| Python packages in `sidecar/.venv` (faster-whisper, torch CPU, torchaudio, transformers, psutil, pytest) | transcription | 851 MB |
| MSYS2 with FFmpeg and libass (UCRT64) | one libass library shared by preview and export | about 1.5 GB |
| `large-v3-turbo` and `wav2vec2-base-960h` models (Hugging Face cache) | fast draft model, English word timing | about 2 GB |
| German and Indonesian `wav2vec2` models (Hugging Face cache) | word timing in those languages | about 2.5 GB |
| NSIS (fetched by the Tauri build tool) | builds the installer | not measured |

Already present and reused: Node.js 22, Python 3.10, Microsoft C++ build tools and Windows SDK, the Whisper large-v3 model.

## Milestones

The tickets name no milestones, so these follow the build order in the engineering review.

| Milestone | Tickets |
|---|---|
| M1 Proofs | 1 to 3 |
| M2 App and captions | 4 to 7 |
| M3 Transcribe and export | 8, 9 |
| M4 Editing and styling | 10 to 18 |
| M5 Languages and finishing | 19 to 24 |
| M6 Installer and release | 25, 26 |

## Tickets
- **#1 Model accuracy** ([PR 28](https://github.com/ifzuhdi/autocaption-app/pull/28)). Test: read `docs/proofs/model-accuracy.md`. Unsure: one 61 s English video only; the reference is your own captioned version, not checked by ear. Review: self-review of the diff, no findings (no code to test).
- **#2 Mixed-language proof: skipped.** No mixed-language clip. Test: give me one, then run it through the app with language "Mixed". Unsure: whether per-piece language detection is good enough.
- **#3 Preview matches export** ([PR 30](https://github.com/ifzuhdi/autocaption-app/pull/30)). Test: read `docs/proofs/preview-matches-export.md`. Unsure: none; frames differ by at most 7/255.
- **#4** ([PR 31](https://github.com/ifzuhdi/autocaption-app/pull/31)). Open and play a video. Test: `npm run app`, drop an export, use space, J/K/L and arrows. Unsure: reverse play (J) steps the picture, as the web view cannot play backwards.
- **#5** ([PR 32](https://github.com/ifzuhdi/autocaption-app/pull/32)). Captions on a timeline. Test: open a video; a sample sentence appears on the track, follows the playhead, zooms with +/- or Ctrl+wheel. Unsure: line widths (20 characters vertical, 42 horizontal) and the 0.5 s breath that breaks three-word captions are my choices.
- **#6** ([PR 33](https://github.com/ifzuhdi/autocaption-app/pull/33)). Save, reopen and recover. Test: open a video, close the app, reopen it from Recent videos; a `.autocaption.json` file sits beside the video. Unsure: nothing.
- **#7** ([PR 34](https://github.com/ifzuhdi/autocaption-app/pull/34)). Captions on the preview. Test: open a video and play; the sample caption sits over the lower part. Unsure: smoothness checked on a 1080x1920 export (0 dropped frames over 3 s), not on a long or 4K one.

**QA after M2 (tickets 4 to 7), 2026-12-19:** short form of /qa, driving the real app. Damaged, missing and HEVC files each show a plain message; a horizontal video with an accented name opens; recent videos reopen. No defects found. Not tried by hand: mouse drag-and-drop from Explorer and the file picker dialog.

- **#8** ([PR 35](https://github.com/ifzuhdi/autocaption-app/pull/35)). Transcribe offline. Test: open a new video, choose a mode, Transcribe; try Cancel mid-way. Unsure: not tried with the network physically off (the transcriber is set to never go online); Cancel is covered by tests on the process runner, not clicked in the app.

**QA after M3 (tickets 8, 9), 2026-12-19:** in the real app, a 21.6 s export was transcribed with the accurate model and exported. Stages and progress showed; the exported frame matched the preview; 25 fps, AAC audio and length kept. Not checked: cancel clicked in the app, the save dialog, a long video.

- **#9** ([PR 36](https://github.com/ifzuhdi/autocaption-app/pull/36)). Export. Test: open a transcribed video, Export, then Show in folder. Unsure: whether Quick Sync or software encoding ran on a given export is not shown; cancel is tested in code, not clicked.
- **#10** ([PR 37](https://github.com/ifzuhdi/autocaption-app/pull/37)). Fix text. Test: select a caption, change its text, Enter; Ctrl+Z and Ctrl+Y. Unsure: nothing.
- **#11** ([PR 38](https://github.com/ifzuhdi/autocaption-app/pull/38)). Adjust timing. Test: drag a caption's edge or body on the timeline; Ctrl+Z restores. Unsure: dragging is exercised through the engine tests and a scripted drag, not by your hand.
- **#12** ([PR 39](https://github.com/ifzuhdi/autocaption-app/pull/39)). Edit structure. Test: Add caption, Split at playhead (Ctrl+B), Merge (Ctrl+M), Delete, Ctrl or Shift click to select several. Unsure: a new caption starts after any speech already under the playhead, which is my reading of no-overlap.
- **#13** ([PR 40](https://github.com/ifzuhdi/autocaption-app/pull/40)). Text style. Test: open the Style tab; change font, size, colours, outline, shadow, box, uppercase. Unsure: nothing.
- **#14** ([PR 41](https://github.com/ifzuhdi/autocaption-app/pull/41)). Position and width. Test: drag the caption on the video, use Top/Middle/Bottom, change line width. Unsure: nothing.
- **#15** ([PR 42](https://github.com/ifzuhdi/autocaption-app/pull/42)). Animations and highlight. Test: Style tab, Motion and Spoken word. Unsure: the larger word is drawn on a second layer so the line stays still; at large sizes it can touch its neighbours.
- **#16** ([PR 43](https://github.com/ifzuhdi/autocaption-app/pull/43)). Templates. Test: Style tab, save the look, set it as default, open another video of the same shape. Unsure: applying a template with a different mode switches mode once ticket 18 lands.
- **#17** ([PR 44](https://github.com/ifzuhdi/autocaption-app/pull/44)). Single caption style. Test: select a caption, Style tab, tick Selected captions only; a blue dot marks it; Reset. Unsure: nothing.
- **#18** ([PR 45](https://github.com/ifzuhdi/autocaption-app/pull/45)). Mode switch. Test: change the mode in the top bar; with hand edits you get a warning first. A template with another mode does the same.

**QA after M4 (tickets 10-18), 2026-12-19:** in the real app: fix text, drag an edge, merge, delete and undo; uppercase, size, box, highlight and a switch to Sentences. One defect found and fixed: the enlarged spoken word swallowed the space before it. Not checked by hand in the app: dragging the caption on the video, templates, single-caption style, split and add caption (all covered by engine tests only).

- **#19** ([PR 47](https://github.com/ifzuhdi/autocaption-app/pull/47)). Language and model. Test: on the setup screen pick German or Indonesian, or Faster draft. Unsure: NOT verified on German or Indonesian speech (no Windows voice or clip for either), so please try one real video of each.
- **#20** ([PR 48](https://github.com/ifzuhdi/autocaption-app/pull/48)). Names list. Test: on the setup screen add names, one per line; the Always include box carries to the next video. Unsure: the fuzzy correction only touches words the model was unsure of; the too-long warning is an estimate of 600 letters; the test clip is a Windows voice, not real speech.
- **#21** ([PR 49](https://github.com/ifzuhdi/autocaption-app/pull/49)). Mixed and redo. Test: choose Mixed on the setup screen; or select a caption and use Transcribe this caption again. Unsure: no mixed-language clip was available, so switching languages is NOT verified. Issues #19 and #21 are left open until you try real German and Indonesian speech.
- **#22** ([PR 50](https://github.com/ifzuhdi/autocaption-app/pull/50)). Proofreading. Test: use Unsure ‹ › (or [ and ]) to jump, click a word chip, Replace everywhere or Add to names list. Unsure: the 0.5 confidence line for flagging is my choice.
- **#23** ([PR 51](https://github.com/ifzuhdi/autocaption-app/pull/51)). Preview copy. Test: open an HEVC or 4K export; it prepares a preview once, and export still uses the original. Unsure: checked with a small HEVC file, not a real 4K export.
- **#24** ([PR 52](https://github.com/ifzuhdi/autocaption-app/pull/52)). Presets. Test: Export, choose YouTube or Instagram; the choice is remembered. Unsure: YouTube bitrates are from Google's help page; Instagram publishes no official bitrate or length, so 10 Mbps and the 15 minute warning are from third-party guides.

**QA after M5 (tickets 19-24), 2026-12-19:** in the real app: jump to an uncertain word, replace everywhere and undo, transcribe one caption again, export with the Instagram preset. An HEVC file opened through a preview copy. No new defects. Not checked: German, Indonesian or Mixed speech; a real 4K export; names typed into the setup screen by hand.

- **#25** ([PR 53](https://github.com/ifzuhdi/autocaption-app/pull/53)). Installer. Test: run release/Autocaption/Autocaption_0.1.0_x64-setup.exe (196 MB, models folder beside it). Unsure: models are 7.6 GB, not the spec's 4 GB; only tried on this laptop, installed to a temporary folder; NOT tried: network off, upgrade over an older version, uninstall, a damaged models folder in the installed app. Issue left open.

- **#26 v1 check and release: tagged `v1` on 2026-12-20** at your request, before the hand check. `docs/v1-checklist.md` lists all 78 stories for you to mark pass or fail in the installed app.

**QA after M6 (tickets 25, 26), 2026-12-19:** the installer was run into a temporary folder; the installed copy transcribed the 21.6 s English clip with the accurate model and exported it, with only Windows on its path. No defects found. Not checked: network off, another laptop, upgrade, uninstall.

- **Fix after first use, 0.1.1:** Position X and Y in the Style tab (type, or drag the number), and a soft shadow that no longer doubles the letters when an outline is on. Test: npm test (86 Rust, 5 Python passed); checked in the development build, accepted by you.

- **Clean-PC fix, 0.1.2:** the Microsoft C++ runtime and the WebView2 runtime now ship inside the installer (472 MB), so a PC without them installs and transcribes offline. `scripts/check_runtime.py` fails packaging if a runtime file is missing. Test: copy the installer and models folder to a clean Windows PC with the network off, install, transcribe and export one video. NOT tried on a clean PC (this laptop is Windows Home: no Sandbox, Linux-only Docker). #25 stays open until that passes.
- **Calmer look, 0.1.3:** a warm light and dark interface that follows the Windows setting, Inter and JetBrains Mono bundled, one terracotta accent, segmented controls for caption mode and position, a thin one-line progress bar, and the advanced style options behind "More". Only the look changed: features and flows are the same. The design canvas was restyled to match.

## How this was built, so you know what to trust

- /review and /qa were followed in short form (self-review of each diff, no second reviewer). A full review of the whole app has not been done.
- Test-first was followed for the engine at the start; many later tests were written together with their code.
- Issues left open: #2, #19, #21, #25, #26.
