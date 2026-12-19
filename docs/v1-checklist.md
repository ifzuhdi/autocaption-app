# v1 check

Mark each story **pass** or **fail** by hand in the installed app. "So far" says what was checked during the build, from the source tree; none of it replaces your check.

| # | Story | So far | Your result |
|---|---|---|---|
| 1 | to drop a video exported from DaVinci onto the app | Seen in the app | |
| 2 | to also open a video with a file picker | Not checked | |
| 3 | the app to detect whether my video is vertical or horizontal | Seen in the app | |
| 4 | to choose the caption mode (word by word, three words, full sentences) before transcription starts | Seen in the app | |
| 5 | to choose the language per video (English by default, German, Indonesian, or Mixed) | Partly: English only; German and Indonesian speech never tried | |
| 6 | "Mixed" to detect the language of each stretch of speech between pauses, and to correct the language of a single caption and transcribe it again | Partly: no mixed-language clip has been tried | |
| 7 | the most accurate model that suits my laptop as the default, even if I have to wait, with a faster draft model available per video | Partly: accurate and draft models run; choosing draft in the app not tried | |
| 8 | an optional names-and-terms list per video that I can leave empty, pre-filled with words I marked as "always include" | Not checked | |
| 9 | to add words to the names list before transcription | Not checked | |
| 10 | a start screen listing my recent videos | Seen in the app | |
| 11 | to see each stage (preparing audio, transcribing, aligning words, rendering, exporting) with a progress bar | Seen in the app | |
| 12 | an estimate of time remaining for each long stage | Not checked | |
| 13 | to cancel a running transcription or export | Not checked | |
| 14 | the interface to stay responsive while transcription or export runs | Not checked | |
| 15 | every failure explained in plain words with what to do next | Not checked | |
| 16 | the app to work with no internet connection at all | Partly: nothing downloads by design; not tried with the network physically off | |
| 17 | the speech models (about 4 GB) to come with the app in a folder beside the installer | Partly: models folder is about 7.6 GB, not 4 GB | |
| 18 | transcription to never be redone unless I ask | Seen in the app | |
| 19 | a caption to stay on screen until the next caption starts when the pause between them is 3 seconds or less | Automated test | |
| 20 | a caption to stay 3 seconds after the last spoken word and then disappear when the pause is longer than 3 seconds | Automated test | |
| 21 | the 3-second threshold to be adjustable and saved in my template | Automated test | |
| 22 | word-by-word mode to show exactly one word at a time, appearing exactly when it is spoken | Automated test | |
| 23 | three-words mode to show up to 3 words, breaking early at a sentence end or natural phrase | Automated test | |
| 24 | full-sentences mode to split long sentences into natural chunks of at most 2 lines | Seen in the app | |
| 25 | line width to adapt to vertical vs horizontal video | Automated test | |
| 26 | to switch the caption mode after transcription with a clear warning | Seen in the app | |
| 27 | text corrections to survive a mode switch | Automated test | |
| 28 | captions I deleted or added to be kept on a mode switch, and to be warned first that manual timing changes, splits, merges and single-caption styling will be reset | Automated test | |
| 29 | a single caption track on a timeline under the video, like DaVinci's Edit page | Not checked | |
| 30 | to play, pause and scrub the video with captions shown live | Seen in the app | |
| 31 | standard DaVinci-like keyboard shortcuts (space to play, J/K/L, arrow keys to step) | Not checked | |
| 32 | to zoom the timeline in and out | Not checked | |
| 33 | to fix the text of any word by editing a caption | Seen in the app | |
| 34 | to drag a caption's start or end edge | Seen in the app | |
| 35 | to drag a whole caption to move it in time | Automated test | |
| 36 | to split a caption at the playhead or at a word | Automated test | |
| 37 | to merge two adjacent captions | Seen in the app | |
| 38 | to delete a caption | Seen in the app | |
| 39 | to add a new caption at the playhead | Automated test | |
| 40 | captions to never overlap after an edit | Automated test | |
| 41 | undo and redo for every edit | Seen in the app | |
| 42 | to select several captions at once and change them together | Automated test | |
| 43 | low-confidence words visibly flagged | Seen in the app | |
| 44 | to jump between flagged words | Seen in the app | |
| 45 | to add a corrected word to the names list from the editor | Not checked | |
| 46 | to optionally replace every occurrence of a misheard word in the video | Seen in the app | |
| 47 | to choose any font installed on Windows | Seen in the app | |
| 48 | to set size, text color, outline color and thickness | Automated test | |
| 49 | to set shadow color, distance and softness | Automated test | |
| 50 | an optional background box behind the text | Automated test | |
| 51 | an uppercase on/off switch | Seen in the app | |
| 52 | to set the maximum line width | Automated test | |
| 53 | to drag captions to any position on the preview, with top/middle/bottom snaps | Not checked | |
| 54 | positions stored relative to the frame | Automated test | |
| 55 | an entrance animation of none, fade, pop or slide up | Automated test | |
| 56 | the currently spoken word highlighted with a different color or slightly larger size in three-words and full-sentences modes | Seen in the app | |
| 57 | to change the style or position of a single caption | Automated test | |
| 58 | overridden captions marked and resettable to the template | Not checked | |
| 59 | template changes to update only untouched captions | Automated test | |
| 60 | to save the current look as a named template | Automated test | |
| 61 | templates to store look, position, mode, pause threshold and animation | Automated test | |
| 62 | to set one default template for vertical and one for horizontal video | Automated test | |
| 63 | to rename, duplicate, update and delete templates | Automated test | |
| 64 | the preview to match the exported video exactly | Automated test | |
| 65 | heavy 4K files previewed from a lighter copy while captions are still drawn by the export engine | Automated test | |
| 66 | my work autosaved to a small project file next to the video | Automated test | |
| 67 | to reopen a video and find every edit intact | Automated test | |
| 68 | the app to recover gracefully if it closes unexpectedly | Not checked | |
| 69 | export on its own screen, like DaVinci's Deliver page | Seen in the app | |
| 70 | a "Best quality" preset (source resolution, high bitrate) as default | Automated test | |
| 71 | a "YouTube" preset using YouTube's recommended bitrate for the resolution | Automated test | |
| 72 | an "Instagram" preset at 1080 wide within Instagram's limits | Seen in the app | |
| 73 | the frame rate and audio timing to always match the imported video in every preset, with audio copied unchanged where MP4 allows it | Automated test | |
| 74 | H.264 MP4 output | Automated test | |
| 75 | the export saved as a new file, by default next to the original and named after it with "_captioned" added, with the option to choose my own name and folder | Seen in the app | |
| 76 | the app to remember my last preset | Not checked | |
| 77 | export to use my laptop's Intel hardware encoder when available | Not checked | |
| 78 | to open the exported file's folder from the app when export finishes | Not checked | |
