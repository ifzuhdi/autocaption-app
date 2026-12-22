# 24 docs: add third-party notices

- **Group:** Release readiness
- **Branch:** `docs/third-party-notices`
- **Spec:** RR6, N5

## What to build

`THIRD-PARTY-NOTICES.md` lists everything the installer ships or the app downloads, with version, license and link. It carries the texts the licenses require and ships inside the installer. It says that PolyForm Perimeter covers only the app's own code.

## Done when

- [ ] The Rust, npm and Python lists are generated from the lock files, and a repeat run gives the same list.
- [ ] FFmpeg: the GPLv3 text, plus source links for this exact build and each GPL and LGPL library.
- [ ] Models: the MIT text for Whisper and the Apache-2.0 text for wav2vec2, with credits.
- [ ] Fonts: copyright lines and the full OFL 1.1 text for Inter and JetBrains Mono.
- [ ] Python: the PyTorch bundle, Intel's license, CTranslate2, oneDNN, spdlog, ONNX Runtime, NumPy, torchaudio and Python itself.
- [ ] Tauri and the WebView2 runtime are listed.
- [ ] Every file in the packaged app traces back to an entry.

## Depends on

- [09 chore: stop shipping PyAV and cuDNN](09-trim-sidecar.md)
- [14 feat: download the speech models on first launch](14-model-download.md)
- [20 chore: pin the sidecar's Python packages](20-pin-python-packages.md)
- [23 docs: add the PolyForm Perimeter license](23-license.md)
