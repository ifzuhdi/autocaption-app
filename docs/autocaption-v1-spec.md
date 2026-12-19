# Autocaption v1: offline caption studio for finished DaVinci exports

Labels: `ready-for-agent`

## Problem Statement

I edit my videos in DaVinci Resolve and publish often. Every video needs captions, and every time captioning costs me about an hour of small, boring fixes. Tools I've used produce captions that are never finished: timing is off, the style lives in a different tool, and I have to go back into DaVinci to fix position and cleanup.

The worst problem is flicker. The moment a speaker pauses, even briefly, the caption disappears, so text blinks on and off word by word and the video feels choppy and amateur. On top of that, names and terms are often wrong, so I have to re-watch the whole video to proofread. And while the tool works, I can't tell if it's progressing, stuck, or downloading something.

I want captioning to be the last, quick step after my DaVinci export, done in one calm app, fully offline on my laptop (ASUS Zenbook Space Edition, 12th-gen Intel Core i7, 16 GB RAM, no NVIDIA GPU), with no online APIs or subscriptions.

## Solution

A private Windows desktop app. I drop in the finished video exported from DaVinci, pick a caption mode, and the app transcribes it offline with the most accurate model my laptop can run, snapping every word to the moment it's spoken.

Captions flow continuously: a caption stays on screen until the next one starts, and only clears when there's a pause longer than 3 seconds (it then stays 3 seconds after the last word and disappears). If the screen would be blank for less than 1 second, the caption stays until the next one instead. I choose between word-by-word, up-to-three-words, and full-sentence modes.

Everything else happens on one editor screen modeled on DaVinci's Edit page: a video preview, a single caption track on a timeline, and an inspector. I can fix text, move, trim, split, merge, add and delete captions, style them (font, size, colors, outline, shadow, box, position, animation, spoken-word highlight), and override individual captions. Looks are saved as templates, with a default for vertical and one for horizontal video.

The preview and the export draw captions with the same rendering engine, so what I see is exactly what I get. Export produces an H.264 MP4 with burned-in captions, at the source frame rate, as a new file next to the original. The original is never changed.

## User Stories

### Importing and starting

1. As a creator, I want to drop a video exported from DaVinci onto the app, so that captioning starts without file dialogs or setup.
2. As a creator, I want to also open a video with a file picker, so that I have a fallback to drag and drop.
3. As a creator, I want the app to detect whether my video is vertical or horizontal, so that the right default template is applied automatically.
4. As a creator, I want to choose the caption mode (word by word, three words, full sentences) before transcription starts, so that captions are generated the way I want from the start.
5. As a creator, I want to choose the language per video (English by default, German, Indonesian, or Mixed), so that transcription is accurate for that video.
6. As a creator, I want "Mixed" to detect the language of each stretch of speech between pauses, and to correct the language of a single caption and transcribe it again, so that videos where I switch languages are still captioned correctly.
7. As a creator, I want the most accurate model that suits my laptop as the default, even if I have to wait, with a faster draft model available per video, so that accuracy comes first.
8. As a creator, I want an optional names-and-terms list per video that I can leave empty, pre-filled with words I marked as "always include", so that my name, brands and guests are spelled correctly without retyping them.
9. As a creator, I want to add words to the names list before transcription, so that the model respects them on the first pass.
10. As a creator, I want a start screen listing my recent videos, so that I can reopen past work in one click.

### Progress and reliability

11. As a creator, I want to see each stage (preparing audio, transcribing, aligning words, rendering, exporting) with a progress bar, so that I always know what the app is doing.
12. As a creator, I want an estimate of time remaining for each long stage, so that I know whether to wait or do something else.
13. As a creator, I want to cancel a running transcription or export, so that I'm never stuck waiting on a mistake.
14. As a creator, I want the interface to stay responsive while transcription or export runs, so that the app never feels frozen.
15. As a creator, I want every failure explained in plain words with what to do next, so that I never face a silent hang or a cryptic error.
16. As a creator, I want the app to work with no internet connection at all, so that my work stays private and never depends on a service.
17. As a creator, I want the speech models (about 4 GB) to come with the app in a folder beside the installer, so that there is never a download.
18. As a creator, I want transcription to never be redone unless I ask, so that reopening a video is instant.

### Caption timing rules

19. As a creator, I want a caption to stay on screen until the next caption starts when the pause between them is 3 seconds or less, so that captions never flicker during breaths or short pauses.
20. As a creator, I want a caption to stay 3 seconds after the last spoken word and then disappear when the pause is longer than 3 seconds, so that text doesn't linger over long silences. If the blank before the next caption would be shorter than 1 second, the caption is held until the next one instead.
21. As a creator, I want the 3-second threshold to be adjustable and saved in my template, so that I can tune it to my speaking style.
22. As a creator, I want word-by-word mode to show exactly one word at a time, appearing exactly when it is spoken, so that captions are in perfect sync with the audio.
23. As a creator, I want three-words mode to show up to 3 words, breaking early at a sentence end or natural phrase, so that a caption never spans two sentences or reads awkwardly.
24. As a creator, I want full-sentences mode to split long sentences into natural chunks of at most 2 lines, so that text always fits on screen and reads naturally.
25. As a creator, I want line width to adapt to vertical vs horizontal video, so that line breaks look right on both shapes.
26. As a creator, I want to switch the caption mode after transcription with a clear warning, so that I can change my mind without starting over.
27. As a creator, I want text corrections to survive a mode switch, so that I never fix the same word twice.
28. As a creator, I want captions I deleted or added to be kept on a mode switch, and to be warned first that manual timing changes, splits, merges and single-caption styling will be reset, so that nothing is lost by surprise.

### Editing on the timeline

29. As a creator, I want a single caption track on a timeline under the video, like DaVinci's Edit page, so that editing feels familiar.
30. As a creator, I want to play, pause and scrub the video with captions shown live, so that I can review in context.
31. As a creator, I want standard DaVinci-like keyboard shortcuts (space to play, J/K/L, arrow keys to step), so that I can work fast.
32. As a creator, I want to zoom the timeline in and out, so that I can make precise timing changes.
33. As a creator, I want to fix the text of any word by editing a caption, so that corrections are quick.
34. As a creator, I want to drag a caption's start or end edge, so that I can shorten or lengthen it.
35. As a creator, I want to drag a whole caption to move it in time, so that I can fix timing case by case. Timing I set by hand always takes priority over the automatic caption rules.
36. As a creator, I want to split a caption at the playhead or at a word, so that I can break up long captions.
37. As a creator, I want to merge two adjacent captions, so that I can join fragments.
38. As a creator, I want to delete a caption, so that I can remove unwanted text.
39. As a creator, I want to add a new caption at the playhead, so that I can caption something the model missed.
40. As a creator, I want captions to never overlap after an edit, so that the track stays clean.
41. As a creator, I want undo and redo for every edit, so that I can experiment safely.
42. As a creator, I want to select several captions at once and change them together, so that bulk fixes are fast.
43. As a creator, I want low-confidence words visibly flagged, so that proofreading is a quick skim, not a full re-watch.
44. As a creator, I want to jump between flagged words, so that I can check only the uncertain parts.
45. As a creator, I want to add a corrected word to the names list from the editor, so that it's right next time.
46. As a creator, I want to optionally replace every occurrence of a misheard word in the video, so that one fix covers all instances.

### Styling and templates

47. As a creator, I want to choose any font installed on Windows, so that captions match my brand.
48. As a creator, I want to set size, text color, outline color and thickness, so that captions are readable on any footage.
49. As a creator, I want to set shadow color, distance and softness, so that captions stand out without a box.
50. As a creator, I want an optional background box behind the text, so that captions are readable over busy footage.
51. As a creator, I want an uppercase on/off switch, so that I can use the all-caps short-form look.
52. As a creator, I want to set the maximum line width, so that I control how much text sits on one line.
53. As a creator, I want to drag captions to any position on the preview, with top/middle/bottom snaps, so that placement is fast and precise.
54. As a creator, I want positions stored relative to the frame, so that a look adapts sensibly across resolutions.
55. As a creator, I want an entrance animation of none, fade, pop or slide up, so that captions can feel lively when I want.
56. As a creator, I want the currently spoken word highlighted with a different color or slightly larger size in three-words and full-sentences modes, so that viewers can follow along.
57. As a creator, I want to change the style or position of a single caption, so that I can handle special moments case by case.
58. As a creator, I want overridden captions marked and resettable to the template, so that I always know what differs.
59. As a creator, I want template changes to update only untouched captions, so that my case-by-case overrides are kept.
60. As a creator, I want to save the current look as a named template, so that I can reuse it on every video.
61. As a creator, I want templates to store look, position, mode, pause threshold and animation, so that after the first time I make almost no choices.
62. As a creator, I want to set one default template for vertical and one for horizontal video, so that the right look is applied automatically.
63. As a creator, I want to rename, duplicate, update and delete templates, so that my library stays tidy.
64. As a creator, I want the preview to match the exported video exactly, so that I never have to check the export for surprises.
65. As a creator, I want heavy 4K files previewed from a lighter copy while captions are still drawn by the export engine, so that playback stays smooth without breaking what-you-see-is-what-you-get. The same applies to any video the app can't play directly, not only 4K.

### Saving

66. As a creator, I want my work autosaved to a small project file next to the video, so that I never lose edits.
67. As a creator, I want to reopen a video and find every edit intact, so that I can come back later.
68. As a creator, I want the app to recover gracefully if it closes unexpectedly, so that a crash doesn't cost me work.

### Export

69. As a creator, I want export on its own screen, like DaVinci's Deliver page, so that editing and delivering stay separate.
70. As a creator, I want a "Best quality" preset (source resolution, high bitrate) as default, so that the output looks as good as my DaVinci export.
71. As a creator, I want a "YouTube" preset using YouTube's recommended bitrate for the resolution, so that uploads look right without guessing.
72. As a creator, I want an "Instagram" preset at 1080 wide within Instagram's limits, so that reels upload without re-encoding problems.
73. As a creator, I want the frame rate and audio timing to always match the imported video in every preset, with audio copied unchanged where MP4 allows it, so that nothing drifts out of sync.
74. As a creator, I want H.264 MP4 output, so that it plays everywhere.
75. As a creator, I want the export saved as a new file, by default next to the original and named after it with "_captioned" added, with the option to choose my own name and folder, so that I always find it and the original is never changed.
76. As a creator, I want the app to remember my last preset, so that exporting is one click.
77. As a creator, I want export to use my laptop's Intel hardware encoder when available, so that it's as fast as possible.
78. As a creator, I want to open the exported file's folder from the app when export finishes, so that I can publish right away.

## Implementation Decisions

**Architecture**

- Windows desktop app built with Tauri: Rust backend, web-based interface.
- Rust is used for everything performance-critical: the caption engine, project state, rendering and export orchestration.
- Python is used only where its speech ecosystem is clearly better: transcription (Whisper large-v3 via faster-whisper, int8 on CPU) and word-level forced alignment (WhisperX-style wav2vec2 alignment). Python is bundled in the installer. The models come in a folder beside it and are copied once, so the user installs nothing else and no download is needed.
- No network access at runtime. No accounts, licensing or telemetry.

**Modules**

1. **Caption engine (Rust, pure and deterministic).** The deep module at the heart of the app. Input: a word-timed transcript plus caption settings (mode, pause threshold, line width, aspect ratio) and the user's edit history. Output: the caption timeline (captions with start, end, text, words with timings, style overrides). Responsibilities:
    - Grouping words into captions per mode (one word; up to three words breaking at sentence/phrase boundaries; natural sentence chunks of at most 2 lines).
    - Applying the pause rule (hold until the next caption when the gap is at most the threshold; otherwise hold the threshold after the last word, then clear). If the resulting blank would be shorter than 1 second, hold until the next caption. With the default 3-second threshold, captions therefore clear only for gaps of 4 seconds or more.
    - Giving manual timing priority: a start or end set by hand is never changed by the pause rule or the 1-second minimum.
    - Giving words added by a text correction a share of the time of the words they replace.
    - Applying edit commands: edit text, trim start/end, move, split, merge, delete, add, set style override, reset override. Enforcing no overlaps.
    - Undo/redo.
    - Mode switching: transcript text corrections persist (they are edits to the word layer); deleted and added captions also persist; timing edits, splits, merges and single-caption styling belong to the caption layer and are reset after confirmation.
2. **Style and template store (Rust).** Templates hold look, position (relative to frame), mode, pause threshold, animation and highlight settings. Captions inherit from the active template; per-caption overrides store only the fields that differ. Default template per orientation.
3. **ASS builder (Rust).** Converts the caption timeline plus resolved styles into a single ASS subtitle document, including animations (fade, pop, slide up) and spoken-word highlight via per-word timing. This is the single description of what appears on screen. Box, outline and shadow are drawn as separate layers so they can be combined, and space is reserved for a larger highlighted word so the line never shifts.
4. **Renderer (Rust + libass).** Renders the ASS document for a given frame time and resolution. Used by the preview (overlay composited on the video frame) and by export, so the preview matches the export exactly. The app and FFmpeg load the same libass library file. Only the caption area is sent to the interface, and only when it changes.
5. **Exporter (Rust driving FFmpeg).** Burns the ASS document into the video via FFmpeg's libass-based filter, H.264 MP4, source frame rate and audio preserved, Intel Quick Sync when available with software fallback. Presets: Best quality, YouTube, Instagram. Reports progress and supports cancellation. Checks free disk space, writes to a temporary file and renames it only on success. Never writes to the original video, and asks before replacing an existing file. AAC audio is copied unchanged and other audio is converted to high-quality AAC. HDR and 10-bit video is detected and explained before export.
6. **Transcriber sidecar (Python, bundled).** A separate process with a narrow contract: input is an audio file, language choice (English, German, Indonesian, Mixed), model choice (accurate, fast) and a names-and-terms list; output is a stream of progress events and a final word-timed transcript (word text, start, end, confidence, language). The names list is optional. When it is filled in, it is given to the model for every part of the video (faster-whisper's `hotwords`), used for post-correction, and the user is told if it is too long. "Mixed" splits speech at pauses and detects the language of each piece; one caption's range can be transcribed again in a chosen language. If word alignment fails for a section, the model's own word timing is used and those words are flagged. The process stops on cancel, close or crash, loads one heavy model at a time, and reports an error if progress stops.
7. **Project store (Rust).** Autosaves a project file next to the video containing the transcript, edit history, chosen template and overrides. Maintains the recent-videos list. Writes atomically so a crash never corrupts a project.
8. **Interface (web UI in Tauri).** Start screen, editor screen (preview, timeline with one caption track, inspector), export screen, progress and error presentation.

**Key contracts**

- Transcriber output word: text, start time, end time, confidence, language.
- Caption: id, start time, end time, list of words with timings, optional style override.
- Progress event: stage name, fraction complete, estimated seconds remaining.
- Errors are typed and each carries a plain-language message plus a suggested action.

**Other decisions**

- Preview uses a lighter proxy copy for 4K video and for any video the web view can't play (for example HEVC, ProRes or DNxHR); captions are always drawn by the libass renderer at the output resolution.
- Low-confidence words are flagged in the editor using the transcriber's confidence values.
- Source control: git with Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `test:`, `chore:`), branches named the same way (`feat/timeline-editor`), no direct commits to `main`, every branch merged through a pull request, releases tagged with versions.
- All features ship together in one release, not in stages. Before the main build, three small proofs come first: model accuracy and speed on this laptop, preview matching export, and mixed-language transcription.
- The app does not check whether a video was exported again from DaVinci after captioning. Captioning is the last step, so this is not expected.

## Testing Decisions

**What makes a good test:** tests exercise external behavior through the module's public interface, never internal helpers. A test states inputs a creator would recognise (a transcript with these words and these pauses, this mode, these edits) and checks the visible result (these captions, at these times, with this text). Tests must survive refactors of internals.

**Seams** (confirmed 2026-12-19):

1. **Caption engine (primary seam).** Almost all behavior is tested here, with no video, audio or UI involved. Feed word-timed transcripts and edit commands, assert the resulting caption timeline. Covers: grouping in all three modes, the pause rule at, below and above the threshold, the 1-second minimum blank, manual timing taking priority, phrase and sentence boundaries, 2-line limits for both aspect ratios, every edit command, no-overlap guarantees, undo/redo, override inheritance and reset, and the mode-switch reset rules.
2. **Transcriber contract.** Run the bundled sidecar on a few short fixture clips (English, German, Indonesian, one mixed) and assert it emits valid progress events and a transcript matching the contract, with key words and names-list terms present and word times within a tolerance of hand-labelled timings.
3. **Render and export (what-you-see-is-what-you-get).** For a short fixture video and a fixed caption timeline, render a frame with the preview renderer and extract the same frame from the exported MP4, and assert they match within a small pixel tolerance. The comparison uses a lossless test export so compression noise doesn't hide caption differences. Also assert export keeps the source frame rate, duration and audio, and that a cancelled or failed export leaves the original untouched and no broken file.
4. **Saving and reopening projects.** Save a project with corrections, timing changes, overrides and a template, reopen it and assert everything is intact. Interrupt a save and assert the last good version still opens.

The interface is tested manually against a checklist of the user stories rather than with automated UI tests.

**Prior art:** none; the repository is new.

## Out of Scope

- Selling, sharing or distributing the app to other people; accounts, licensing, payments.
- Any online API, cloud transcription or telemetry.
- Subtitle file export (.srt, .vtt) and transparent caption layers.
- Sending anything back to DaVinci Resolve.
- General video editing: cutting, multiple tracks, keyframes, effects beyond caption animations.
- Voice/music separation (videos don't contain music with lyrics).
- macOS and Linux.
- Multiple speakers styled differently.

## Further Notes

- Target hardware: ASUS Zenbook Space Edition, 12th-gen Intel Core i7, 16 GB RAM, Intel Iris Xe, no NVIDIA GPU. Measured on this laptop, the accurate model takes about 1.5 times the video's length (see [proofs/model-accuracy.md](proofs/model-accuracy.md)), which the user accepts in exchange for accuracy.
- Expected total size is about 4 GB: a small installer plus the models folder, because Windows installer formats are unreliable above about 2 GB.
- Engineering review: [`autocaption-v1-eng-review.md`](autocaption-v1-eng-review.md).
- Building on the laptop needs Rust, Node.js, Microsoft C++ build tools, Python and FFmpeg. Node.js and Python 3.10 are already installed; the rest has not been set up. Nothing is installed or built until the user says so.
- Repository: github.com/ifzuhdi/autocaption-app. Local working folder: `C:\Data\5. Personal\Autocaption-App`.
- Full shared understanding from the planning session: https://claude.ai/artifact/RAwmUwJRStXc9t6ufku9u5
