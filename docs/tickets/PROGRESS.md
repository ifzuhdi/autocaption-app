# Progress

One line per ticket. Status: todo, in progress, merged or skipped.

| # | Title | Status | PR | Note |
|---|---|---|---|---|
| 01 | docs: design the model download screen | merged | [#61](https://github.com/ifzuhdi/autocaption-app/pull/61) | Seven states drawn; adds a mockup render and contrast script |
| 02 | docs: update the mockups for English only | merged | [#62](https://github.com/ifzuhdi/autocaption-app/pull/62) | Removed options and personal name; new no-speech page |
| 03 | docs: bring the hierarchy note up to date | merged | [#63](https://github.com/ifzuhdi/autocaption-app/pull/63) | Describes 1.0 screens |
| 04 | refactor: rename the app to SubtitleIN | merged | [#64](https://github.com/ifzuhdi/autocaption-app/pull/64) | Installer builds and app walked in both themes |
| 05 | feat: carry over settings from Autocaption | merged | [#65](https://github.com/ifzuhdi/autocaption-app/pull/65) | new identifier; recents, templates and names copied once from the old folder |
| 06 | feat: write a format number into projects | merged | [#66](https://github.com/ifzuhdi/autocaption-app/pull/66) | projects carry format 1; 0.1.5 fixtures pinned by tests |
| 07 | refactor: remove redo caption | merged | [#67](https://github.com/ifzuhdi/autocaption-app/pull/67) | per-caption transcription removed; whole-video transcribe and undo/redo stay |
| 08 | feat: transcribe in English with one model | merged | [#68](https://github.com/ifzuhdi/autocaption-app/pull/68) | large-v3 + English aligner only; near-miss names written as names are corrected |
| 09 | chore: stop shipping PyAV and cuDNN | merged | [#71](https://github.com/ifzuhdi/autocaption-app/pull/71) | PyAV, cuDNN and the Intel stub left out; same words and timings; 109 instead of 189 libraries loaded |
| 10 | fix: keep word timing across long silences | merged | [#73](https://github.com/ifzuhdi/autocaption-app/pull/73) | alignment model hears 30 s pieces, aligns as one; 4 min pause 3.36 GB (was 4.87) |
| 11 | feat: say when no speech was found | merged | [#72](https://github.com/ifzuhdi/autocaption-app/pull/72) | message + Add caption when nothing was heard; player length shown on open |
| 12 | fix: stop the export when the app closes | merged | [#70](https://github.com/ifzuhdi/autocaption-app/pull/70) | ffmpeg ends with the app; partial export cleaned on close or next start; cancel within 1 s |
| 13 | fix: check free space before transcribing | merged | [#69](https://github.com/ifzuhdi/autocaption-app/pull/69) | transcription checks free space first and says how much is needed |
| 14 | feat: download the speech models on first launch | merged | [#74](https://github.com/ifzuhdi/autocaption-app/pull/74) | 11 pinned files checked by SHA-256; card on start and setup; real 3.5 GB download in 332 s, cancel in 0.23 s |
| 15 | feat: resume and recover the model download | merged | [#75](https://github.com/ifzuhdi/autocaption-app/pull/75) | part files continue; expired links, 429, drops retried; offline shown in 21 s; second window turned away |
| 16 | chore: fetch the development models with one command | todo | | |
| 17 | feat: installer states the space needed and asks about models | todo | | |
| 18 | test: prove the app is offline after the download | todo | | |
| 19 | test: time transcription on a limited CPU | todo | | |
| 20 | chore: pin the sidecar's Python packages | todo | | |
| 21 | chore: set up the public repository structure | todo | | |
| 22 | docs: add the branch policy and contributing guide | todo | | |
| 23 | docs: add the PolyForm Perimeter license | todo | | |
| 24 | docs: add third-party notices | todo | | |
| 25 | test: use neutral names in the test clips | todo | | |
| 26 | docs: write the public README | todo | | |
| 27 | chore: move dev-only files to an ignored local folder | todo | | |
| 28 | chore: audit secrets, history and private details | todo | | |
| 29 | chore: build the 1.0.0 installer | todo | | |
| 30 | test: run the v1 checks on the 1.0.0 installer | todo | | |
| 31 | test: check 1.0.0 on a clean Windows PC | todo | | |
| 32 | chore: prepare the v1.0.0 release | todo | | |
| 33 | chore: go public | todo | | |
