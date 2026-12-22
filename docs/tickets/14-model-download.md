# 14 feat: download the speech models on first launch

- **Group:** Features
- **Branch:** `feat/model-download`
- **Spec:** N2; engineering review

## What to build

A user with no models presses Download, sees progress, and can then transcribe. The start screen and saved projects work without the models. Only "Generate captions" waits, and says why.

How it works:
- The download is a step in the Python sidecar. It uses the web client that already ships, and the app's existing progress, cancel and stop-on-close handling.
- Files come from the pinned versions below, as plain downloads with no account: `https://huggingface.co/<repository>/resolve/<commit>/<file>`.
- Each file is saved as `<file>.part`, checked against its SHA-256, then renamed.
- At launch the app checks that every file is there with its exact size. It doesn't hash 3.5 GB on each start.
- The models sit in a `models` folder beside the app, where the transcriber already looks, in `large-v3/` and `wav2vec2-base-960h/`.

Pinned files, 3,468,731,617 bytes in total:

| Repository and commit | File | Bytes | SHA-256 |
|---|---|---|---|
| `Systran/faster-whisper-large-v3` @ `edaa852ec7e145841d8ffdb056a99866b5f0a478` | model.bin | 3087284237 | 69f74147e3334731bc3a76048724833325d2ec74642fb52620eda87352e3d4f1 |
| | config.json | 2394 | a9306624f5ec14270a014b647e5c316b6e03a662c369758d1b90697a7b0655b9 |
| | preprocessor_config.json | 340 | 7ccc62c6f2765af1f3b46c00c9b5894426835a05021c8b9c01eecb6dfb542711 |
| | tokenizer.json | 2480617 | 6d8cbd7cd0d8d5815e478dac67b85a26bbe77c1f5e0c6d76d1ce2abc0e5f21ca |
| | vocabulary.json | 1068114 | c69260f2ab26d659b7c398f9a2b2b48ed0df16c3b47d7326782fd9cba71690c1 |
| `facebook/wav2vec2-base-960h` @ `22aad52d435eb6dbaf354bdad9b0da84ce7d6156` | model.safetensors | 377607901 | 8aa76ab2243c81747a1f832954586bc566090c83a0ac167df6f31f0fa917d74a |
| | config.json | 1596 | d3ec255c063d9f95057b553b19c20135b259875834a4fe9deb218a6be25b4cf3 |
| | preprocessor_config.json | 159 | b225d617c025463b9e157e06afea8b90dc7078fc70b013c533328423e0486b4a |
| | special_tokens_map.json | 85 | bb7068de1150661a10b55f9e4b12a0e77af8bf91f5e45e1b58afaf1d0e17f675 |
| | tokenizer_config.json | 163 | dc790594f5bc351a4311c6624f40acd95850d4aaf2a5cb3c656c9b610720b608 |
| | vocab.json | 291 | 19727f8944fe6459fc3f240ae2c198395b740f6a029bd23e06656266b83bcf64 |

## Done when

- [ ] On a PC with no models, first launch leads to a finished download and then a transcribed English clip.
- [ ] With no models, a saved project opens, edits and exports.
- [ ] "Generate captions" is disabled with a clear reason until all 11 files are ready.
- [ ] A file with one changed byte fails the check and is fetched again. A test covers this with a local test server.
- [ ] Cancel stops the download within 2 seconds.
- [ ] After the download the transcriber runs in offline mode.

## Depends on

- [01 docs: design the model download screen](01-download-screen-mockup.md)
- [08 feat: transcribe in English with one model](08-english-only.md)

## Note

The Python route and the folder location come from the engineering review. The spec leaves both open.
