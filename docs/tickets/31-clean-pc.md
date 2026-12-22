# 31 test: check 1.0.0 on a clean Windows PC

- **Group:** Release readiness
- **Branch:** `test/clean-pc`
- **Spec:** RR8, RR11, N5, N8

## What to build

Prove the installer works for a stranger: a Windows 11 PC that never had the app or its tools. Download it through a browser so Windows shows the real SmartScreen warning, and add a screenshot of that to the README. Also install it on a PC that has Autocaption 0.1.5.

## Done when

- [ ] On the clean PC: install, download the models, transcribe an English clip, export, and uninstall all work.
- [ ] The README's SmartScreen steps match the real warning and show its screenshot, with no personal details visible.
- [ ] The app shows Inter and JetBrains Mono on a PC without them.
- [ ] On the PC with 0.1.5, recents, templates and names appear, the old app is untouched, and the release notes explain how to remove it.

## Depends on

- [29 chore: build the 1.0.0 installer](29-installer-1.0.0.md)

## Note

Needs a clean PC (issue 25 in the private repo).
