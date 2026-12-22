# 05 feat: carry over settings from Autocaption

- **Group:** Features
- **Branch:** `feat/carry-over-settings`
- **Spec:** N4, N8; engineering review

## What to build

Give the app its new identifier and bring the owner's data along. On first start, copy the recent videos, the templates with their defaults, and the always-include names from the old app-data folder. Never overwrite anything already in the new folder, and never change the old one. Theme and last export preset start at their defaults.

Proposed identifier: `io.github.ifzuhdi.subtitlein`. Proposed publisher: `SubtitleIN`. The identifier names the app-data folder, so it can't change after 1.0.

## Done when

- [ ] A test copies all three files into an empty new folder and leaves the old folder untouched.
- [ ] A test shows an existing new file is kept, and a second start copies nothing.
- [ ] A test shows a missing or unreadable old file doesn't stop the app from starting.
- [ ] Windows lists the publisher as SubtitleIN.

## Depends on

- [04 refactor: rename the app to SubtitleIN](04-rename-subtitlein.md)

## Note

The identifier and publisher are proposals. The spec doesn't name them.
