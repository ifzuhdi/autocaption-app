# Unslop audit

Direction: calm, exact, warm. A tool for someone who cuts video in DaVinci Resolve. Terracotta marks selection and the one action; everything else is neutral. Rows marked **fixed** were changed in this pass; **ok** rows were checked and left alone.

Tokens used for the checks: radii 12 cards / 8 controls / 6 chips, control height 24, 4px grid inside dense rows, Inter and JetBrains Mono.

## Start

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 1 | Brand | label | mark + "Autocaption" | none | ok |
| 2 | Theme switch | segmented control | System / Light / Dark icons, tooltips | none | ok |
| 3 | Drop heading | label | "Drop your finished video here" | none | ok |
| 4 | Drop text | helper text | "An export from DaVinci Resolve. Nothing leaves this laptop." | none, says something true | ok |
| 5 | Drop zone | empty state | dashed border on a filled surface | border on top of a fill | fixed: border only, no fill |
| 6 | Choose a video | button | "Choose a video", accent fill | none | ok |
| 7 | Recent heading | label | "Recent videos" | none | ok |
| 8 | Recent row | button | film icon + name | icon repeats what the row is | fixed: icon removed |
| 9 | Moved tag | badge | "Moved or deleted" | none | ok |

## New video (setup)

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 10 | Back | icon button | chevron, tooltip "Back" | none | ok |
| 11 | File name and size | label | name, mono size | none | ok |
| 12 | Panel title | section header | "Captions" | same word as the editor tab, says nothing new | fixed: "New captions" |
| 13 | Caption mode | segmented control | Word / 3 words / Sentence | none | ok |
| 14 | Mode hint | helper text | one sentence per mode | tells something the label does not | ok |
| 15 | Language | dropdown | English, German, Indonesian, Mixed | none | ok |
| 16 | Model | dropdown | Accurate / Faster draft | two names for one idea | fixed: Accurate / Draft |
| 17 | Time estimate | helper text | "The accurate model takes about 3 min for this video." | sentence where a phrase would do | fixed: "About 3 min with the accurate model" |
| 18 | Names heading | section header | "Names and terms" | none | ok |
| 19 | In this video | text field | label + textarea, placeholder "One per line" | placeholder is a format hint, not a label | ok |
| 20 | Always include | text field | "Always include, on every video" | long label | fixed: "On every video" |
| 21 | Too-long warning | helper text | 24-word explanation | wordy | fixed: shorter |
| 22 | Transcribe | button | "Transcribe", accent fill, full width | vague next to the "Captions" title | fixed: "Generate captions" |
| 23 | Confirm replace | dialog | long paragraph, title "Transcribe again?" | wordy | fixed: two short sentences |
| 24 | Progress line | progress | "Preparing audio, estimating time left" | none | ok |
| 25 | Cancel | button | "Cancel" | none | ok |

## Editor, top bar and stage

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 26 | Undo, Redo | icon button | tooltips with shortcuts | none | ok |
| 27 | Divider | rule | 1px line | none | ok |
| 28 | Export | button | accent fill, hidden on the Export tab | none, one accent button per screen | ok |
| 29 | Timecode | label | mono, tabular | none | ok |
| 30 | Play | icon button | tooltip "Play (Space)" | none | ok |
| 31 | Seek bar | slider | accessible name "Position" | same name as the Position tab | fixed: "Seek" |
| 32 | Time | label | mono "0:27" | none | ok |
| 33 | Video | preview | rounded 4px | hard-coded radius | fixed: chip token |

## Editor, timeline

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 34 | Captions | label | "Captions" | none | ok |
| 35 | Add caption | button | plus icon + text | icon adds nothing | fixed: text only |
| 36 | Unsure prev / next | button | "‹ Unsure  2  Unsure ›" | the word twice, count between | fixed: "Unsure" label, count, two icon buttons with tooltips |
| 37 | Zoom out, in | icon button | minus, plus, tooltips | none | ok |
| 38 | Ruler | label | mono, hairline ticks | none | ok |
| 39 | Caption clip | button | selected: accent border and soft fill | none | ok |
| 40 | Unsure clip | badge | warning underline | none | ok |
| 41 | Held through a pause | badge | hatched tail | none | ok |
| 42 | Styled on its own | badge | accent dot | none | ok |
| 43 | Trim edges | handle | 8px, accent bar when selected | none | ok |
| 44 | Playhead | marker | accent line + square head | none | ok |
| 45 | Legend | label | three keys | none, explains the marks | ok |

## Editor, inspector tabs

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 46 | Tabs | tab | icon + text, four tabs | icons repeat the text | fixed: text only |
| 47 | Tab underline | marker | 2px accent | none | ok |

### Captions tab

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 48 | Caption mode | segmented control | as in setup | none | ok |
| 49 | Empty state | empty state | "Select a caption on the timeline to edit it." | none | ok |
| 50 | Text | section header | "Text" | same name as the Style section "Text" | fixed: "Caption text" |
| 51 | Caption text | text field | textarea | none | ok |
| 52 | Words | section header | "Words" | none | ok |
| 53 | Word chip | chip | word; unsure underline; picked ring | none | ok |
| 54 | Split at playhead, Merge with next | button | secondary, small | none | ok |
| 55 | Delete | button | small, tooltip "Delete" | tooltip repeats the label | fixed: tooltip removed |
| 56 | Fix word | section header | "Fix “word”" | none | ok |
| 57 | Correct spelling | text field | input | none | ok |
| 58 | Replace everywhere, Add to names list | button | small | none | ok |
| 59 | Added note | helper text | "X added to the names list" | none, confirms an action | ok |
| 60 | Caption language | section header | collapsed | none | ok |
| 61 | Language | dropdown | English, German, Indonesian | none | ok |
| 62 | Transcribe this caption again | button | small | none | ok |
| 63 | Multiple selected | section header | "3 captions selected" | none | ok |
| 64 | Reset to the video's look | button | small, only when styled | none | ok |
| 65 | Transcribe again | button | ghost, in the footer | none | ok |

### Style tab

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 66 | Only selected | toggle | label + switch | none | ok |
| 67 | Template | section header | menu in header | none, redone earlier | ok |
| 68 | Saved template | dropdown + Apply | select, small button | none | ok |
| 69 | New template name | text field | placeholder "Name for a new template" | long | fixed: "New template name" |
| 70 | Save | button | small | none | ok |
| 71 | More actions | icon button | ⋯ menu: Rename, Duplicate, Make default, Delete… | none | ok |
| 72 | Font | dropdown | system fonts | none | ok |
| 73 | Size | slider + number | "Size", no unit | unit missing | fixed: "Size (px)" |
| 74 | Bold, Uppercase | toggle | switch | none | ok |
| 75 | Colour | colour field | swatch + mono hex | none | ok |
| 76 | Spoken word | section header + switch | switch in header | none | ok |
| 77 | Size % | slider + number | "Size %" | unit written two ways across the panel | fixed: "Size (%)" |
| 78 | Spoken word note | helper text | "Shows with three words or sentences." | none | ok |
| 79 | Box | section header + switch | collapsed, off | used by many, off by default; left outside More | ok |
| 80 | Opacity % | slider + number | "Opacity %" | unit written two ways | fixed: "Opacity (%)" |
| 81 | More | disclosure | "More" + one-line summary | none | ok |
| 82 | Outline | section | Colour, "Thickness" | no unit | fixed: "Thickness (px)" |
| 83 | Shadow | section | Colour, "Distance", "Softness" | no unit | fixed: "Distance (px)", "Softness (px)" |
| 84 | Motion | section | "Entrance" dropdown | none | ok |
| 85 | Lines | section | "Line width" + helper "Letters on a line before it breaks." | helper repeats the label, no unit | fixed: "Line width (chars)", helper removed |
| 86 | Pauses | section | "Clear after (s)" | none | ok |
| 87 | Reset | icon button | shows on hover and focus | none | ok |

### Position tab

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 88 | Position section | section header | "Position" | row inside has the same name | fixed: row is "Offset" |
| 89 | X, Y | number field | drag or type | none | ok |
| 90 | Place | segmented control | Top / Middle / Bottom | none | ok |
| 91 | Note | helper text | "Drag a number, or the caption on the video. Shift is slower." | none | ok |

### Export tab

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 92 | Preset | section header | "Preset" | none | ok |
| 93 | Preset choice | radio list | name + one line each | boxed rows inside a section | ok, now plain rows |
| 94 | Save to | section header | path in mono | none | ok |
| 95 | Change name or folder | button | secondary | long | fixed: "Change location" |
| 96 | Warnings | helper text | from the core | none | ok |
| 97 | Saved note | helper text | "Saved as a new file. The original is never changed." | none | ok |
| 98 | Export video | button | accent, full width | none | ok |
| 99 | Exporting | progress | thin bar, one line, Cancel | none | ok |
| 100 | Export finished | helper text | "Export finished" | none | ok |
| 101 | Show in folder | button | accent | none | ok |
| 102 | Export another version | button | ghost | none | ok |
| 103 | Replace dialog | dialog | "A file with that name exists" / "Replace …?" | none | ok |

## Errors and states

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 104 | Error panel | toast/error | icon, bold message, action | none, says what happened and what to do | ok |
| 105 | Dismiss | button | secondary | none | ok |
| 106 | Moved file | toast/error | "X isn't where it was. Find it again with Choose a video." | none | ok |
| 107 | Preview progress | progress | "Preparing a lighter preview" | none | ok |
| 108 | Disabled controls | state | 40% opacity | none | ok |
| 109 | Focus ring | state | 2px accent, offset 2 | none | ok |
| 110 | Busy panel | state | 50% opacity, no pointer | none | ok |

## Tokens and code

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 111 | Control radius | token | 6 | spec is 8 controls, 6 chips | fixed: 8 and 6 |
| 112 | Reset button radius | css | 4px | hard-coded | fixed: chip token |
| 113 | Inline sizes | code | height:64px, min-width:16px, flex:1, display:contents | sizes outside the stylesheet | fixed: classes |
| 114 | Unused icons | code | captions, style, position, export, film, prev, next on tabs and rows | not used any more | fixed: removed where unused |
| 115 | Foot gap | css | 8px | none | ok |

## Second pass: Settings tab, text size

Request: the Position fields were cropped, Style and Position should be one tab called Settings, and all text was still too big.

| # | Element | Type | Current | Problem | Fix |
|---|---------|------|---------|---------|-----|
| 116 | Inspector tabs | tab | Captions, Style, Position, Export | Style and Position are both "how the caption looks" | fixed: Captions, Settings, Export |
| 117 | Position X and Y | number field | two boxes on one row, letter inside each | "650" and "−691" cut off in a 280px panel | fixed: one row each, X and Y as row labels, box takes the full width |
| 118 | Position reset | icon button | one reset for both axes | resets X when you meant Y | fixed: one reset per row |
| 119 | Position section | section header | own tab | far from Text | fixed: sits under Text in Settings |
| 120 | Offset | row label | "Offset" over X and Y | not needed with one row each | fixed: removed |
| 121 | Body text | type | 12px | still large for a dense tool | fixed: 11px |
| 122 | Section titles | type | 13px | | fixed: 12px |
| 123 | Captions on timeline, hints | type | 11px | | fixed: 10px for hints and ruler |
| 124 | Page title | type | 18px | | fixed: 16px |
| 125 | Top bar | layout | 40px | | fixed: 36px |
| 126 | Inspector | layout | 280px | | fixed: 264px, labels 80px |
| 127 | Tabs, panel head | layout | 36px | | fixed: 32px |
| 128 | Section header, More | layout | 32px | | fixed: 28px |
| 129 | Every other interactive control | all | as in rows 1–115 | re-checked at the new size: focus ring, hover, disabled, keyboard | ok |
