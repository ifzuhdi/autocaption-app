# Hierarchy audit

Every element on every screen, sorted into a tier before any styling.

- **Tier 1**: always visible and strongest. The video, and the one next action, which is the only accent-filled button.
- **Tier 2**: visible but quiet. The inspector, the timeline, the top bar.
- **Tier 3**: hidden until asked, behind "More" or a collapsed section.
- **Remove**: repeats another element, explains the obvious, or decorates.

Every screen shares one shell: a 48 px top bar (back, file name, theme switch on the right), the video centred in the free space with its timecode above it, and a 320 px inspector on the right. The start screen has no video yet, so the drop area takes its place.

## Start

| Element | Tier | Where it goes |
|---|---|---|
| Drop area with "Choose a video" | 1 | Centre. The only accent button |
| "Drop your finished video here" | 1 | Inside the drop area, 20/600 |
| "An export from DaVinci Resolve. Nothing leaves this laptop." | 2 | Under the title, secondary text |
| Recent videos list | 2 | Below the drop area, quiet rows |
| "Moved or deleted" on a recent video | 2 | Warning text on that row |
| Theme switch | 2 | Top bar, right |

## New video

| Element | Tier | Where it goes |
|---|---|---|
| Video frame | 1 | Centre, paused on the first frame |
| "Generate captions" | 1 | Bottom of the inspector. The only accent button |
| Caption mode Word / 3 words / Sentence, with its one-line hint | 2 | Inspector, top |
| Language, Model and the time estimate | 2 | Inspector rows. The estimate becomes a hint under Model |
| Names and terms, both lists | 2 | Inspector section, collapsible |
| "List too long" warning | 2 | Under the lists, only when it applies |
| "Transcribing again replaces every caption" | 2 | Shown only when the video already has captions |
| "How should captions appear?" heading | Remove | The inspector tab title says it |
| Back, file name | 2 | Top bar |

## Transcribing and preparing a preview

| Element | Tier | Where it goes |
|---|---|---|
| Video frame | 1 | Centre |
| 3 px bar plus one line: stage and time left | 1 | Inspector, where the Transcribe button was |
| Cancel | 2 | Beside the line. Secondary, there is no accent button while waiting |

## Editor

| Element | Tier | Where it goes |
|---|---|---|
| Video with captions drawn on it | 1 | Centre, the hero |
| Timecode | 2 | Above the video, JetBrains Mono |
| Play button and seek bar | 2 | Under the video |
| "Export" | 1 | Top bar, right. The only accent button. It opens the Export tab |
| Caption timeline, its tools and the unsure-word count | 2 | Full width under the video |
| Undo, Redo | 2 | Top bar, icon buttons |
| File name | 2 | Top bar |
| Video dimensions | 2 | Top bar, mono 11, after the name |
| Caption mode switch | 2 | Moves from the top bar to the top of the Captions tab |
| "Transcribe again" | 3 | Moves from the top bar to the end of the Captions tab |
| Inspector tabs Captions, Style, Position, Export | 2 | Inspector top, icon plus label, accent underline |

### Captions tab

| Element | Tier | Where it goes |
|---|---|---|
| Caption mode | 2 | Top |
| Caption text | 2 | Section "Text" |
| Words with unsure ones marked, Split, Merge, Delete | 2 | Section "Words" |
| Fix a word: replace everywhere, add to names | 2 | Opens when a word is picked |
| "Wrong language?" redo | 3 | Collapsed section |
| "Transcribe again" | 3 | Last row, text button |
| "Enter applies the change" | Remove | Obvious from the text field |
| "Select a caption on the timeline" | 2 | Empty state when nothing is selected |

### Style tab

| Element | Tier | Where it goes |
|---|---|---|
| Selected captions only, Reset to the video's look | 2 | Top row |
| Templates | 2 | Collapsible section. Apply, save, rename, duplicate, set default and delete stay |
| Text: font, size, bold, uppercase, colour | 2 | Section |
| Spoken word: on/off, colour, size % | 2 | Section with an on/off toggle in its header |
| Box: on/off, colour, opacity | 2 | Section with an on/off toggle in its header |
| Outline, Shadow, Entrance, Line width, Clear after pause | 3 | "More" at the bottom |
| "Shows with three words or sentences" | 2 | Hint, only shown in Word mode where it matters |

### Position tab

| Element | Tier | Where it goes |
|---|---|---|
| X and Y in video pixels | 2 | One row, two mono fields that can be dragged |
| Top, Middle, Bottom | 2 | Segmented control |
| "Drag a number sideways, or drag the caption on the video" | 2 | One hint at the end |

## Export (the Export tab of the editor)

| Element | Tier | Where it goes |
|---|---|---|
| Video | 1 | Stays in the centre, so the last look is visible |
| "Export video" | 1 | Bottom of the tab. The top-bar Export button hides while this tab is open, so there is still one accent button |
| Preset: Best quality, YouTube, Instagram | 2 | Radio list with one line of detail each |
| Where the file goes, "Change" | 2 | Mono path with a secondary button |
| Preset warnings | 2 | Warning text, only when there are any |
| "Saved as a new file. The original is never changed." | 2 | Hint |
| Separate export page and its "Edit" back button | Remove | The tab replaces it; the editor is already there |

## Exporting and finished

| Element | Tier | Where it goes |
|---|---|---|
| 3 px bar plus one line | 1 | In the Export tab |
| Cancel export | 2 | Beside the line |
| "Show in folder" | 1 | When finished, the only accent button |
| "Back to editing" | Remove | The editor is still on screen |

## Errors

| Element | Tier | Where it goes |
|---|---|---|
| Plain message plus what to do | 1 | Inline panel at the top of the content, error colours |
| One action button | 2 | Inside the panel. "Dismiss" unless the error names a better action |

## Theme

| Element | Tier | Where it goes |
|---|---|---|
| System / Light / Dark | 2 | Top bar, right, three icon buttons with tooltips. Default System, remembered between launches |
