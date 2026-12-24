# Interface hierarchy

Every element on every screen of SubtitleIN, sorted into a tier before any styling.

- **Tier 1**: always visible and strongest. The video, and the one next action, which is the only accent-filled button.
- **Tier 2**: visible but quiet. The inspector, the timeline, the top bar.
- **Tier 3**: hidden until asked, behind "More" or a collapsed section.
- **Remove**: repeats another element, explains the obvious, or decorates.

Every screen shares one shell: a 36 px top bar (back, file name, theme switch on the right), the video centred in the free space with its timecode above it, and a 264 px inspector on the right. The start screen has no video yet, so the drop area takes its place.

## Start

| Element | Tier | Where it goes |
|---|---|---|
| Drop area with "Choose a video" | 1 | Centre. The only accent button |
| "Drop your finished video here" | 1 | Inside the drop area |
| "An export from DaVinci Resolve. Nothing leaves this laptop." | 2 | Under the title, secondary text |
| Recent videos list | 2 | Below the drop area, quiet rows |
| "Moved or deleted" on a recent video | 2 | Warning text on that row |
| Theme switch | 2 | Top bar, right |

## Speech model download

Shown once, until the speech model is on the PC. One card, on the start screen under the drop area and in the inspector above "Generate captions". Nothing else waits for it.

| Element | Tier | Where it goes |
|---|---|---|
| "Download", "Resume" or "Try again" | 1 | In the card. The accent button in the inspector; a secondary button on the start screen, where "Choose a video" keeps the accent |
| What is happening, in a title and one line | 2 | Top of the card |
| Size, free disk space, and how much is missing | 2 | In that line, only when it applies |
| Progress bar and time left | 2 | Under the line, while downloading or when part is saved |
| "Cancel" | 2 | In place of the action while downloading |
| "Generate captions" | 2 | Under the card, disabled until the model is ready |
| "Speech model ready" | 3 | Replaces the card once, then the card is gone |

## New video

| Element | Tier | Where it goes |
|---|---|---|
| Video frame | 1 | Centre, paused on the first frame |
| "Generate captions" | 1 | Bottom of the inspector. The only accent button |
| Caption mode Word / 3 words / Sentence, with its one-line hint | 2 | Inspector, top |
| Time estimate | 2 | Under "Generate captions" |
| Names and terms, both lists | 2 | Inspector section, collapsible |
| "List too long" warning | 2 | Under the lists, only when it applies |
| Back, file name, video dimensions | 2 | Top bar |

## Transcribing and preparing a preview

| Element | Tier | Where it goes |
|---|---|---|
| Video frame | 1 | Centre |
| 3 px bar plus one line: stage and time left | 1 | Inspector, where "Generate captions" was |
| Cancel | 2 | Beside the line. Secondary, there is no accent button while waiting |

## Editor

| Element | Tier | Where it goes |
|---|---|---|
| Video with captions drawn on it | 1 | Centre, the hero |
| "Export" | 1 | Top bar, right. The only accent button. It opens the Export tab |
| Timecode | 2 | Above the video, monospace |
| Play button and seek bar | 2 | Under the video |
| Caption timeline, "Add caption" and the unsure-word count | 2 | Full width under the video |
| Undo, Redo | 2 | Top bar, icon buttons |
| File name and video dimensions | 2 | Top bar |
| Inspector tabs Captions, Settings, Export | 2 | Inspector top, accent underline on the open one |

### Captions tab

| Element | Tier | Where it goes |
|---|---|---|
| Caption mode | 2 | Top |
| Caption text | 2 | Section "Caption text" |
| Words with unsure ones marked, Split, Merge, Delete | 2 | Section "Words" |
| Fix a word: replace everywhere, add to names | 2 | Opens when a word is picked |
| "Transcribe again" | 3 | Bottom of the tab, text button |
| "Select a caption on the timeline to edit it." | 2 | Empty state when nothing is selected |
| "No speech was found", what to check, and "Add caption" | 2 | Empty state when the video had no speech |

### Settings tab

| Element | Tier | Where it goes |
|---|---|---|
| Only selected, Reset to the video's look | 2 | Top row |
| Template: apply, save, and a menu for rename, duplicate, set default and delete | 2 | Collapsible section |
| Text: font, size, bold, uppercase, colour | 2 | Section |
| Position: X, Y, Top / Middle / Bottom | 2 | Section. The numbers can be dragged, and so can the caption on the video |
| Spoken word: on/off, colour, size | 2 | Section with a switch in its header |
| Box: on/off, colour, opacity | 2 | Section with a switch in its header |
| Outline, shadow, motion, lines, pauses | 3 | "More" at the bottom |

## Export (the Export tab of the editor)

| Element | Tier | Where it goes |
|---|---|---|
| Video | 1 | Stays in the centre, so the last look is visible |
| "Export video" | 1 | Bottom of the tab. The top-bar Export button hides while this tab is open, so there is still one accent button |
| Preset: Best quality, YouTube, Instagram | 2 | Radio list with one line of detail each |
| Where the file goes, "Change location" | 2 | Monospace path with a secondary button |
| Preset warnings | 2 | Warning text, only when there are any |
| "Saved as a new file. The original is never changed." | 2 | Hint |

## Exporting and finished

| Element | Tier | Where it goes |
|---|---|---|
| 3 px bar plus one line | 1 | In the Export tab |
| Cancel | 2 | Beside the line |
| "Show in folder" | 1 | When finished, the only accent button |
| "Export another version" | 2 | Under it, text button |

## Errors

| Element | Tier | Where it goes |
|---|---|---|
| Plain message plus what to do | 1 | Inline panel at the top of the content, error colours |
| "Dismiss" | 2 | Inside the panel |

## Theme

| Element | Tier | Where it goes |
|---|---|---|
| System / Light / Dark | 2 | Top bar, right, three icon buttons with tooltips. Default System, remembered between launches |
