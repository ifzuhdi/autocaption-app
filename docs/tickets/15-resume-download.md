# 15 feat: resume and recover the model download

- **Group:** Features
- **Branch:** `feat/resume-download`
- **Spec:** N2; engineering review

## What to build

A 3.5 GB download has to survive a bad connection. It continues where it stopped after a cancel, a closed app or a lost connection. When something is wrong, the screen says so plainly and offers "Try again".

## Done when

- [ ] Closing the app at about half and reopening it continues from there.
- [ ] With the network off, the offline message appears within 30 seconds, and "Try again" finishes the download later.
- [ ] With too little disk space the download doesn't start, and the screen says how much is missing.
- [ ] Tests against a local server cover: resume, an expired link (the original link is asked again), "too many requests" with a growing wait, a dropped connection, and a half-written file.
- [ ] Two app windows open at once don't damage the download.

## Depends on

- [14 feat: download the speech models on first launch](14-model-download.md)
