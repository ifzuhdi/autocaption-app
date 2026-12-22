# 13 fix: check free space before transcribing

- **Group:** Features
- **Branch:** `fix/transcribe-disk-space`
- **Spec:** C3; engineering review

## What to build

When the disk is full, reading the sound fails with advice to check the audio track, which is wrong. Check the free space first, as the export already does, and say how much is needed.

## Done when

- [ ] With too little space, transcription doesn't start and the message says how much is needed.
- [ ] A video with no audio track still gets the audio message.
- [ ] A test covers both cases.

## Depends on

None. Can start right away.

## Note

From the engineering review, not in the spec.
