# 01 docs: design the model download screen

- **Group:** Design
- **Branch:** `docs/download-screen-mockup`
- **Spec:** N2, N6; engineering review

## What to build

A mockup page for the one-time speech model download, in the same shell and tokens as the other pages. The download never blocks the app: the start screen stays reachable, and only "Generate captions" waits for the models.

States to draw: needs download (total size about 3.5 GB, free disk space), downloading (progress, time left, Cancel), paused after a cancel, offline, not enough disk space, a damaged file being fetched again, ready.

## Done when

- [ ] Every state above exists on the page in light and dark.
- [ ] The contrast check reports 0 failures on the new page.
- [ ] The page is linked from the mockup index and has a PNG beside the others.
- [ ] Each state has one clear next action and plain wording.

## Depends on

None. Can start right away.
