# Launch tickets

The work for SubtitleIN 1.0, split from the launch spec. One ticket is one branch and at most one pull request. Each ticket depends only on lower numbers.

"Spec" in a ticket names the requirement it covers. "Engineering review" marks work added or settled by the review of the spec on 2026-12-21. Where a ticket and the spec differ, the ticket wins.

Before starting: merge [pull request 59](https://github.com/ifzuhdi/autocaption-app/pull/59), so every branch starts from the current design.

## Design

| # | Title | Branch | Depends on |
|---|---|---|---|
| [01](01-download-screen-mockup.md) | docs: design the model download screen | `docs/download-screen-mockup` | none |
| [02](02-english-only-mockups.md) | docs: update the mockups for English only | `docs/english-only-mockups` | none |
| [03](03-hierarchy-update.md) | docs: bring the hierarchy note up to date | `docs/hierarchy-update` | 01, 02 |

## Features

| # | Title | Branch | Depends on |
|---|---|---|---|
| [04](04-rename-subtitlein.md) | refactor: rename the app to SubtitleIN | `refactor/rename-subtitlein` | none |
| [05](05-carry-over-settings.md) | feat: carry over settings from Autocaption | `feat/carry-over-settings` | 04 |
| [06](06-project-format.md) | feat: write a format number into projects | `feat/project-format` | none |
| [07](07-remove-redo-caption.md) | refactor: remove redo caption | `refactor/remove-redo-caption` | 02 |
| [08](08-english-only.md) | feat: transcribe in English with one model | `feat/english-only` | 02, 07 |
| [09](09-trim-sidecar.md) | chore: stop shipping PyAV and cuDNN | `chore/trim-sidecar` | none |
| [10](10-long-silences.md) | fix: keep word timing across long silences | `fix/long-silences` | 08 |
| [11](11-no-speech-message.md) | feat: say when no speech was found | `feat/no-speech-message` | 02 |
| [12](12-export-on-close.md) | fix: stop the export when the app closes | `fix/export-on-close` | none |
| [13](13-transcribe-disk-space.md) | fix: check free space before transcribing | `fix/transcribe-disk-space` | none |
| [14](14-model-download.md) | feat: download the speech models on first launch | `feat/model-download` | 01, 08 |
| [15](15-resume-download.md) | feat: resume and recover the model download | `feat/resume-download` | 14 |
| [16](16-dev-models.md) | chore: fetch the development models with one command | `chore/dev-models` | 14 |
| [17](17-installer-models.md) | feat: installer states the space needed and asks about models | `feat/installer-models` | 04, 14 |
| [18](18-offline-check.md) | test: prove the app is offline after the download | `test/offline-check` | 15 |
| [19](19-slow-cpu-timing.md) | test: time transcription on a limited CPU | `test/slow-cpu-timing` | 10 |

## Release readiness

| # | Title | Branch | Depends on |
|---|---|---|---|
| [20](20-pin-python-packages.md) | chore: pin the sidecar's Python packages | `chore/pin-python-packages` | none |
| [21](21-repo-structure.md) | chore: set up the public repository structure | `chore/repo-structure` | 02, 16, 20 |
| [22](22-contributing.md) | docs: add the branch policy and contributing guide | `docs/contributing` | none |
| [23](23-license.md) | docs: add the PolyForm Perimeter license | `docs/license` | none |
| [24](24-third-party-notices.md) | docs: add third-party notices | `docs/third-party-notices` | 09, 14, 20, 23 |
| [25](25-neutral-names.md) | test: use neutral names in the test clips | `test/neutral-names` | none |
| [26](26-public-readme.md) | docs: write the public README | `docs/public-readme` | 17, 18, 19, 21, 22, 23, 24 |
| [27](27-git-hygiene.md) | chore: move dev-only files to an ignored local folder | `chore/git-hygiene` | 03, 21, 26 |
| [28](28-release-audit.md) | chore: audit secrets, history and private details | `chore/release-audit` | 25, 27 |
| [29](29-installer-1.0.0.md) | chore: build the 1.0.0 installer | `chore/installer-1.0.0` | 05, 06, 11, 12, 13, 17, 24, 28 |
| [30](30-release-candidate.md) | test: run the v1 checks on the 1.0.0 installer | `test/release-candidate` | 29 |
| [31](31-clean-pc.md) | test: check 1.0.0 on a clean Windows PC | `test/clean-pc` | 29 |
| [32](32-release-1.0.0.md) | chore: prepare the v1.0.0 release | `chore/release-1.0.0` | 30, 31 |
| [33](33-go-public.md) | chore: go public | `chore/go-public` | 32 |
