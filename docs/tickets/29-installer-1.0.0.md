# 29 chore: build the 1.0.0 installer

- **Group:** Release readiness
- **Branch:** `chore/installer-1.0.0`
- **Spec:** RR8

## What to build

Set the version to 1.0.0 everywhere and build the installer from a clean clone, using only the documented commands.

## Done when

- [ ] The documented commands work as written on a clean clone.
- [ ] The file is named `SubtitleIN_1.0.0_x64-setup.exe`, is about 0.5 GB, and contains no models.
- [ ] The installed app shows version 1.0.0 with the right name and icon.
- [ ] The notices and license are inside the installed folder.

## Depends on

- [05 feat: carry over settings from Autocaption](05-carry-over-settings.md)
- [06 feat: write a format number into projects](06-project-format.md)
- [11 feat: say when no speech was found](11-no-speech-message.md)
- [12 fix: stop the export when the app closes](12-export-on-close.md)
- [13 fix: check free space before transcribing](13-transcribe-disk-space.md)
- [17 feat: installer states the space needed and asks about models](17-installer-models.md)
- [24 docs: add third-party notices](24-third-party-notices.md)
- [28 chore: audit secrets, history and private details](28-release-audit.md)
