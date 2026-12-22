# 10 fix: keep word timing across long silences

- **Group:** Features
- **Branch:** `fix/long-silences`
- **Spec:** C4, C8; engineering review

## What to build

One sentence from the speech model can stretch over a long silence, and today it is aligned as a single block of audio. That can use a lot of memory or fail, and a failure marks every word in it as unsure. Align each run of speech on its own: split at gaps over 1 second, and keep blocks to about 30 seconds.

## Done when

- [ ] A new clip with speech, 60 seconds of silence, then speech gives every word within 0.15 s of where it is spoken.
- [ ] A new fast-speech clip gives all its words in order with no overlaps.
- [ ] Neither clip logs a failed alignment, and peak memory stays under 4 GB.
- [ ] The existing English clip's timings don't get worse.

## Depends on

- [08 feat: transcribe in English with one model](08-english-only.md)

## Note

From the engineering review, not in the spec.
