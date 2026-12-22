# 26 docs: write the public README

- **Group:** Release readiness
- **Branch:** `docs/public-readme`
- **Spec:** RR7, RR8a, RR11

## What to build

The README for someone who has never used a terminal. In this order: what it is, "Download for Windows", getting past the SmartScreen warning, 2 to 3 mockup pictures labelled "interface preview", what it does, the first-launch download and disk space, English only, minimum requirements, privacy, license and credits, reporting problems. Building from source comes last.

## Done when

- [ ] Every claim about size, speed, language and offline use matches a measured result.
- [ ] It says near the top that 1.0 is English only.
- [ ] It says "source-available, free to use", and never "open source".
- [ ] The pictures come from `docs/images/`, are called "interface preview", and show no real names.
- [ ] It names no competitor and no price, and links to no private file.
- [ ] Someone who doesn't know the project can follow it from download to export.

## Depends on

- [17 feat: installer states the space needed and asks about models](17-installer-models.md)
- [18 test: prove the app is offline after the download](18-offline-check.md)
- [19 test: time transcription on a limited CPU](19-slow-cpu-timing.md)
- [21 chore: set up the public repository structure](21-repo-structure.md)
- [22 docs: add the branch policy and contributing guide](22-contributing.md)
- [23 docs: add the PolyForm Perimeter license](23-license.md)
- [24 docs: add third-party notices](24-third-party-notices.md)
