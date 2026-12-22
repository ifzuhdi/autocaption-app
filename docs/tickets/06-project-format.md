# 06 feat: write a format number into projects

- **Group:** Features
- **Branch:** `feat/project-format`
- **Spec:** N8

## What to build

Every saved project carries `format: 1`, so later versions can open 1.0 projects safely. A file without the number is an old 0.1.x project. A higher number is still opened, and unknown fields are ignored.

## Done when

- [ ] Fixture projects written by 0.1.5 load with the expected words, captions, style and settings: English only, with German and Indonesian words, with hand edits, and with undo history.
- [ ] Tests cover all three cases: no number, `format: 1`, and a higher number with unknown fields.
- [ ] A 0.1.5 project saved again still has every field 0.1.5 needs.
- [ ] The fixtures contain no private text or paths.

## Depends on

None. Can start right away.
