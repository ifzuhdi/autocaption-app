# Engineering review: Autocaption v1

- **Target:** [`autocaption-v1-spec.md`](autocaption-v1-spec.md) at commit `9ec7025` (line numbers below refer to it)
- **Date:** 2026-12-19
- **Status:** DONE. Iqbal answered on 2026-12-19 and the spec is updated. One reading needs confirming (F4). Nothing has been built.

## Verdict

The overall design is sound: a pure caption engine, a separate transcription process, and one ASS document for both preview and export. Keep the scope and the modules. Five things had to be settled before building: short blinks after a pause, the installer size, transcription speed, the "Mixed" language promise, and changed videos that keep the same filename.

## Decisions

Asked together in the project thread and answered by Iqbal on 2026-12-19.

| ID | Question | Answer | State |
|---|---|---|---|
| D1 | A pause just over 3 seconds | Blank the screen for at least 1 second, otherwise hold the caption | approved |
| D2 | Mode switch | Keep deletions and additions; reset single-caption styling; warn first | approved |
| D3 | Delivering about 4 GB of models | Accepted: small installer plus a models folder, offline | approved |
| D4 | "Mixed" language | Split speech at pauses, detect each piece, allow redoing one caption in another language | approved |
| D5 | Default model | The best model for this use, even if it is slow. Waiting is fine. The exact model is confirmed by proof (a) | approved |
| D6 | Test areas | The three proposed, plus saving and reopening projects | approved |
| D7 | Engineering fixes | F1, F2 and F5 to F10 approved. F3 rejected. F4 changed. F7 extended | approved |

Changes to the recommended fixes:

- **F3 rejected.** Iqbal does not go back to DaVinci after captioning, so there is no check for a changed video. Accepted risk: replacing a video under the same name would show old captions without a warning.
- **F4 changed.** Iqbal wrote "Name list must not." Read as: the names list must not be required. It is optional and can stay empty; when filled in, it applies to the whole video. *To be confirmed.*
- **F5 confirmed with priority.** Timing set by hand always wins, including over the 1-second rule.
- **F7 extended.** Export always creates a new file. The default name comes from the video, and Iqbal can choose the name and folder. `_captioned` stays in the default name, because the exact same name in the same folder would overwrite the original.

## Scope check

Scope accepted as-is in this review; no feature cuts are proposed. The plan has eight modules, which trips the complexity check, but each one owns different knowledge. A smaller arrangement would merge the ASS builder into the renderer, so that "what the captions look like" has one owner. That is an internal choice and does not change any feature.

Shipping everything in one release (line 161) is fine. Building it in one step is not: three parts could fail in ways that change the design, so they should be proven first (see Build order).

## Findings

### Architecture

1. `[CRITICAL] (confidence: 8/10) spec:191` "Expected installer size is about 4 GB because models are bundled." NSIS, one of Tauri's two Windows installer types, is limited to about 2 GB. The other, MSI, has a 2 GB limit per file inside a cabinet, and large embedded MSI packages are reported to fail near 2 GB. Story 17 cannot be met with one installer file. → **D3**
2. `[CRITICAL] (confidence: 8/10) spec:190` "Expected transcription time with the accurate model is roughly the video's length." No evidence supports this. The only upstream CPU figures are for the *small* model: 1m42s for a 13-minute file on a desktop i7-12700K. One secondary source estimates large-v3 at about 2.5 times the audio length on an i9-12900K. At that rate a 10-minute video takes about 25 minutes, before word alignment. → **D5**
3. `[CRITICAL] (confidence: 9/10) spec:32` "Mixed … detect language sentence by sentence." faster-whisper detects language once per decoding window (up to 30 seconds), not per sentence. WhisperX detects from the first 30 seconds only. A language switch inside a window can be transcribed or translated wrongly. → **D4**
4. `[CRITICAL] (confidence: 8/10) spec:143-144` The preview and FFmpeg each use libass, but nothing says they use the *same* libass, FreeType and HarfBuzz builds. Different builds can place text differently and break story 64. → **F1**
5. `[CRITICAL] (confidence: 7/10) spec:103` Only "heavy 4K files" get a lighter preview copy. The app's web view cannot be relied on to play every DaVinci export: HEVC depends on a Windows extension, and ProRes and DNxHR are generally not playable in Chromium. Those videos would show a blank preview. → **F2**
6. `[INFORMATIONAL] (confidence: 7/10) spec:143` Sending full 4K caption images to the interface for every frame is about 33 MB per frame. Only the caption area should be sent, and only when it changes. While playing, the overlay may trail the video slightly; when paused it must be exact. → **F1**
7. `[INFORMATIONAL] (confidence: 7/10) spec:145` The transcription process has no stated lifecycle. If the app closes or crashes, a process using several GB could keep running. → **F9**

**Second design considered.** Draw all caption images with our own renderer and feed them to FFmpeg as an overlay. This guarantees one renderer, but moves far more data during export. The spec's design is kept, with F1 closing the gap by sharing one library. If the first proof shows visible differences, this is the fallback.

### Behaviour and code quality

8. `[CRITICAL] (confidence: 9/10) spec:51-52` The pause rule creates the flicker it is meant to remove. A 3.0 s pause holds the caption. A 3.1 s pause holds it for 3.0 s, blanks for 0.1 s, then shows the next one. → **D1**
9. `[CRITICAL] (confidence: 8/10) spec:107` The project file sits beside the video, but nothing notices when the video changes. Re-exporting from DaVinci under the same name after an edit would silently load old captions against new footage. → **F3**
10. `[CRITICAL] (confidence: 9/10) spec:60` The reset list covers timing, splits and merges. It does not say what happens to deleted captions, added captions or single-caption styling. → **D2**
11. `[INFORMATIONAL] (confidence: 9/10) spec:145` "The names list is passed as the initial prompt." In faster-whisper the initial prompt enters only at the start and drops out of context as the transcript grows. The separate `hotwords` option is added to every window, but is cut silently at about 223 tokens. → **F4**
12. `[INFORMATIONAL] (confidence: 8/10) spec:59` Correcting text can change the number of words ("gonna" to "going to"). The new words have no timing, which word-by-word mode and highlighting both need. → **F5**
13. `[INFORMATIONAL] (confidence: 8/10) spec:69` A caption trimmed by hand could be stretched again by the pause rule. → **F5**
14. `[INFORMATIONAL] (confidence: 7/10) spec:87-88` In ASS, the box style replaces the normal outline and shadow, so box, outline and soft shadow together need separate layers. → **F6**
15. `[INFORMATIONAL] (confidence: 8/10) spec:94` Making the spoken word larger changes its width, so the rest of the line would jump on every word. → **F6**
16. `[CRITICAL] (confidence: 7/10) spec:119` Nothing says what happens if export fails, is cancelled, or the `_captioned` file already exists. → **F7**
17. `[INFORMATIONAL] (confidence: 7/10) spec:117` "Audio to always match." DaVinci can export uncompressed audio, which many players and sites do not accept in MP4. → **F8**
18. `[INFORMATIONAL] (confidence: 6/10) spec:144` Medium confidence, verify this is an issue: a 10-bit or HDR export converted to standard H.264 without handling would change the video's colours. → **F8**
19. `[INFORMATIONAL] (confidence: 8/10) spec:130` WhisperX falls back to the original, coarser timing when it cannot align a segment. → **F10**

### Tests

No code or test framework exists yet, so every path is a gap by definition.

```
DROP VIDEO
  ├── playable file ............................ [GAP] normal open
  ├── HEVC / ProRes / DNxHR .................... [GAP] makes preview copy (F2)
  └── project exists
      └── reopen ............................... [GAP] every edit intact      (area 4)
TRANSCRIBE (Python process)
  ├── English / German / Indonesian ............ [GAP] fixture clips          (area 2)
  ├── Mixed .................................... [GAP] switch inside 30 s     (area 2)
  ├── silence only ............................. [GAP] no invented captions   (area 2)
  ├── alignment fails .......................... [GAP] estimated timing used  (area 2)
  └── cancelled / crashed ...................... [GAP] clean stop, clear error (area 2)
CAPTION ENGINE
  ├── three modes, sentence breaks, 2 lines .... [GAP]                        (area 1)
  ├── pause 2.9 / 3.0 / 3.1 / 3.9 / 4.1 s ...... [GAP] no short blink (D1)    (area 1)
  ├── every edit, undo, redo ................... [GAP] never overlaps         (area 1)
  ├── correction changes word count ............ [GAP] words get timing (F5)  (area 1)
  └── mode switch .............................. [GAP] keeps / resets (D2)    (area 1)
PREVIEW AND EXPORT
  ├── same frame in both ....................... [GAP] lossless test export   (area 3)
  ├── frame rate, length, audio ................ [GAP]                        (area 3)
  └── cancel / disk full / file exists ......... [GAP] original untouched (F7) (area 3)

COVERAGE: 0/17 paths tested (nothing is built)
```

20. `[CRITICAL] (confidence: 9/10) spec:165-171` No test area covers saving, reopening or recovering after a crash (stories 66 to 68), which is where work could be lost. → **D6**
21. `[INFORMATIONAL] (confidence: 8/10) spec:171` Comparing the preview with a compressed MP4 mixes caption differences with compression noise. Compare against a lossless test export, then check the real MP4 separately. → **F1**

### Performance

22. `[INFORMATIONAL] (confidence: 6/10) spec:190` Medium confidence, verify this is an issue: the speech model, alignment model, web view and a 4K preview share 15.7 GB of memory. Load one heavy model at a time. → **F9**

## Engineering fixes (D7)

| ID | Fix |
|---|---|
| F1 | Preview and FFmpeg load the same libass library file. Send only the caption area to the screen, and only when it changes. Test against a lossless export. |
| F2 | Make a preview copy for any video the app cannot play smoothly, not only 4K. Export always uses the original. |
| F3 | *Rejected.* Warn when the video changed after captioning. |
| F4 | The names list is optional. When filled in, give it to the model for every part of the video, and show a message if it is too long. |
| F5 | Words added in a correction share the time of the words they replace. Timing set by hand always beats the pause rule. |
| F6 | Draw the box, outline and shadow as layers. Reserve space for the larger highlighted word so the line never moves. |
| F7 | Always export a new file, with a name and folder the user can change. Write to a temporary file and rename it only on success. Never touch the original. Check free disk space first. Ask before replacing an existing file. |
| F8 | Copy AAC audio unchanged; convert other audio to high-quality AAC. Detect HDR or 10-bit video and explain it before export. |
| F9 | Stop the transcription process on cancel, close or crash. Load one heavy model at a time. Report an error if progress stops. |
| F10 | If precise word alignment fails for a section, use the model's own word timing and flag those words for checking. |

## Build order (one release, proven in steps)

Not started. Building waits for Iqbal's explicit go-ahead.

1. **Three small proofs:** (a) measure both models on this laptop with a real video; (b) show the same caption frame in the preview and the export; (c) transcribe a real mixed-language clip.
2. **Caption engine**, test-first. It needs no video or audio.
3. **In parallel:** transcription process; renderer and export; project saving.
4. **Editor interface**, once the engine's behaviour is fixed.
5. **Installer and models folder.**

| Step | Modules | Depends on |
|---|---|---|
| Proofs | none kept | — |
| Caption engine | engine | — |
| Transcriber | sidecar | proofs (a) and (c) |
| Render and export | ASS builder, renderer, exporter | proof (b) |
| Project saving | project and template store | engine data shapes |
| Interface | web UI | engine, renderer |
| Installer | packaging | all |

## Reality rows

- REALITY: premise-table finding unverified=2 (transcription speed, installer size) docs/autocaption-v1-spec.md:190
- REALITY: already-done pass repository was empty before today docs/autocaption-v1-spec.md:1
- REALITY: surface-check finding initial prompt and per-sentence detection do not behave as the spec assumes docs/autocaption-v1-spec.md:145
- REALITY: binding-decisions pass offline use, one release and no early building are kept docs/autocaption-v1-spec.md:161
- REALITY: numbers finding 4 GB and "video's length" are [estimated], not measured docs/autocaption-v1-spec.md:190
- REALITY: deferred-asks pass no linked issue docs/autocaption-v1-spec.md:1
- REALITY: pr-count pass one spec pull request; build pull requests not planned yet docs/autocaption-v1-spec.md:160

## Evidence

- Laptop, read directly: Intel Core i7-12700H, 14 cores, 15.7 GB memory, Intel Iris Xe.
- faster-whisper source: [`transcribe.py`](https://github.com/SYSTRAN/faster-whisper/blob/master/faster_whisper/transcribe.py) (language detection, initial prompt, hotwords) and [README benchmarks](https://github.com/SYSTRAN/faster-whisper).
- WhisperX source: [`alignment.py`](https://github.com/m-bain/whisperX/blob/main/whisperx/alignment.py). English, German and Indonesian all have default alignment models.
- Secondary speed estimate: [DEV Community guide](https://dev.to/jovan_chan_9500711396d4e6/self-host-whisper-large-v3-as-a-transcription-server-in-2026-faster-whisper-fastapi-3d9g).
- Installer limits: [NSIS wiki](https://nsis.sourceforge.io/Failure_when_compiling_a_big_installer), [Microsoft on CAB limits](https://learn.microsoft.com/en-us/archive/blogs/windows_installer_team/what-are-the-upper-limits-of-the-cab-file-format), [Tauri Windows installers](https://v2.tauri.app/distribute/windows-installer/), [WiX user report](https://go.mail-archive.com/wix-users@lists.sourceforge.net/msg43304.html).
- HEVC in Edge: [Microsoft troubleshooting guide](https://learn.microsoft.com/en-us/troubleshoot/microsoft-edge/development/video-playback-issues). ProRes and DNxHR support is from general knowledge, not a source.

## NOT in scope

- Checking whether a video changed after captioning: rejected by Iqbal (F3).
- Everything already listed as out of scope in the spec.

## What already exists

No app code exists. These existing tools are reused instead of rebuilt: faster-whisper (transcription, `hotwords`, speech detection), WhisperX-style alignment models for all three languages, libass (caption drawing) and FFmpeg (export).

## Failure modes

| Path | Realistic failure | Planned handling | User sees |
|---|---|---|---|
| Open | Video the app can't play | Preview copy (F2) | Progress, then the video |
| Transcribe | Process crashes or stalls | Stopped and reported (F9) | Clear error |
| Align | A section can't be aligned | Model's own timing (F10) | Flagged words |
| Save | Crash while saving | Last good version kept (area 4) | Nothing lost |
| Export | Disk full or cancelled | Temporary file removed (F7) | Clear error, original safe |
| Reopen | Video replaced under the same name | None (F3 rejected) | Old captions, no warning: accepted risk |

Critical gaps: 1 (the last row), accepted by Iqbal.

## Implementation Tasks

All wait for Iqbal's explicit go-ahead to install and build.

- [ ] **T1 (P1)** — proofs — Measure accuracy and speed of the candidate models on this laptop with a real video
  - Surfaced by: finding 2, D5. Verify: table of model, time and errors
- [ ] **T2 (P1)** — proofs — Show the same caption frame in the preview and a lossless export, using one libass library
  - Surfaced by: findings 4, 6 and 21. Verify: frames match within tolerance
- [ ] **T3 (P1)** — proofs — Transcribe a real mixed-language clip split at pauses
  - Surfaced by: finding 3, D4. Verify: each language is written correctly
- [ ] **T4 (P1)** — caption engine — Build test-first with the 1-second minimum, manual-timing priority and mode-switch rules
  - Surfaced by: findings 8, 10, 12 and 13. Verify: test area 1
- [ ] **T5 (P1)** — exporter — New file only, temporary file, rename on success, choose name and folder
  - Surfaced by: finding 16. Verify: test area 3
- [ ] **T6 (P1)** — project store — Save, reopen and recover
  - Surfaced by: finding 20. Verify: test area 4
- [ ] **T7 (P2)** — installer — Small installer plus models folder
  - Surfaced by: finding 1, D3. Verify: install on this laptop with the network off

Time estimates are left out until the proofs are done.

## Completion summary

- Scope: accepted as-is
- Reality rows: 7/7, 2 unverified premises (speed, installer size)
- Findings: 22 (architecture 7, behaviour 12, tests 2, performance 1)
- Test paths: 17, none built yet
- Failure modes: 1 critical gap, accepted
- Unresolved: 1 (confirm how the names list was read)
- Outside voice: not run. Codex is not installed, and no second Claude agent was started
- Parallel work: transcriber, render and export, and project saving can run side by side after the engine

## GSTACK REVIEW REPORT

| Review | Trigger | Why | Runs | Status | Findings |
|--------|---------|-----|------|--------|----------|
| CEO Review | `/plan-ceo-review` | Scope & strategy | 0 | — | — |
| Outside Review | Codex (not installed) | Independent 2nd opinion | 0 | unavailable | — |
| Eng Review | `/plan-eng-review` | Architecture & tests (required) | 1 | ISSUES OPEN | 22 issues, 1 critical gap (accepted) |
| Design Review | `/plan-design-review` | UI/UX gaps | 0 | — | — |
| DX Review | `/plan-devex-review` | Developer experience gaps | 0 | — | — |

- **OUTSIDE COVERAGE:** Codex, plan review, unavailable. No outside findings.
- **VERDICT:** ENG REVIEW COMPLETE. "Issues open" means the findings are mapped to planned work that is not built yet. eng review required again only if the plan changes.

**UNRESOLVED DECISIONS:**
- F4: confirm that "Name list must not" means the names list must not be required
