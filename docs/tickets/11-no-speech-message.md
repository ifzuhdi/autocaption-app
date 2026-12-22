# 11 feat: say when no speech was found

- **Group:** Features
- **Branch:** `feat/no-speech-message`
- **Spec:** C3; engineering review

## What to build

A silent, music-only or very short clip opens an empty editor today, with no explanation. Show "No speech was found" with what to do next: check the video's audio track, or add captions by hand.

## Done when

- [ ] The silence clip shows the message instead of an unexplained empty timeline.
- [ ] A 1-second clip with one word gives one caption, and a 1-second clip without speech shows the message.
- [ ] Captions can still be added by hand from there, and saved.
- [ ] The screen matches the mockup.

## Depends on

- [02 docs: update the mockups for English only](02-english-only-mockups.md)

## Note

From the engineering review, not in the spec.
