# 18 test: prove the app is offline after the download

- **Group:** Features
- **Branch:** `test/offline-check`
- **Spec:** N3

## What to build

Back the promise the README will make. Watch the network during a full session with the models in place, and during a first download. Record which programs were watched (the app, the transcriber, FFmpeg, and the WebView2 processes) and which hosts were contacted.

## Done when

- [ ] With the network off and the models present, open, transcribe, edit and export all work.
- [ ] With the network on and the models present, the app, transcriber and FFmpeg open no connections.
- [ ] Any connection made by Windows' WebView2 is listed, and either switched off or named in the README.
- [ ] During the download, only Hugging Face and the hosts it redirects to are contacted. They are listed by name.
- [ ] The result is written down with the date and version.

## Depends on

- [15 feat: resume and recover the model download](15-resume-download.md)
