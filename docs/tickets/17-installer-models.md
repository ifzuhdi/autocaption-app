# 17 feat: installer states the space needed and asks about models

- **Group:** Features
- **Branch:** `feat/installer-models`
- **Spec:** N2b, N3, RR8; engineering review

## What to build

The installer ships without models and is honest about space: about 0.9 GB for the app plus about 3.5 GB for the download. It no longer looks for a models folder. The uninstaller asks whether to delete the speech models, with "keep" as the default. Installing a newer version never asks and never deletes them.

## Done when

- [ ] The installer shows the space needed before it installs, and shows no models warning.
- [ ] Uninstall with "keep", then reinstall: no download is needed.
- [ ] Uninstall with "delete": the models are gone. Videos, projects, exports and templates are still there.
- [ ] Installing over the same or an older SubtitleIN keeps the models without asking. A silent uninstall keeps them too.
- [ ] Cancelling the uninstall changes nothing.
- [ ] The packaging script no longer copies models, and the installer is about 0.5 GB.

## Depends on

- [04 refactor: rename the app to SubtitleIN](04-rename-subtitlein.md)
- [14 feat: download the speech models on first launch](14-model-download.md)
