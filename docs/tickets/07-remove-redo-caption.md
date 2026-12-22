# 07 refactor: remove redo caption

- **Group:** Features
- **Branch:** `refactor/remove-redo-caption`
- **Spec:** N1

## What to build

Remove the "Transcribe this caption again" feature from top to bottom: the section in the Captions tab, the command, the partial-audio transcription behind it, the engine edit it used, and its tests. Undo and redo (Ctrl+Z, Ctrl+Y) are something else and stay.

## Done when

- [ ] No caption offers a language or its own transcription.
- [ ] The command, its engine edit and its tests are gone.
- [ ] Projects whose undo history contains a redone caption still open, undo and redo.
- [ ] `npm test` passes.

## Depends on

- [02 docs: update the mockups for English only](02-english-only-mockups.md)
