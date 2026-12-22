# 08 feat: transcribe in English with one model

- **Group:** Features
- **Branch:** `feat/english-only`
- **Spec:** N1; engineering review

## What to build

The setup screen asks only for the caption mode and names. Every transcription uses `large-v3` and the English aligner. Remove the language and model choices from the interface, the request, the transcriber, the packaging list and the tests. Show the time estimate where the mockup puts it, and reword the error messages that suggest the draft model.

## Done when

- [ ] The setup screen matches the updated mockup and shows no language or model choice.
- [ ] A search of the source finds no draft, turbo, mixed, German or Indonesian option, apart from old-project fixtures.
- [ ] The English, names and silence clips pass with the `large-v3` model.
- [ ] Old projects with German or Indonesian words still open, play and export.

## Depends on

- [02 docs: update the mockups for English only](02-english-only-mockups.md)
- [07 refactor: remove redo caption](07-remove-redo-caption.md)
