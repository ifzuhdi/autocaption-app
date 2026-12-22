# 04 refactor: rename the app to SubtitleIN

- **Group:** Features
- **Branch:** `refactor/rename-subtitlein`
- **Spec:** N4

## What to build

Everything a user or a reader of the code sees says SubtitleIN: window title, brand in the top bar, messages, installer title and file name, Start Menu entry, and the npm, Cargo and Tauri names. This is one mechanical change across many files, so do it while no other pull request is open.

Not in this ticket: the app identifier (ticket 05). The project file ending `.autocaption.json` never changes.

## Done when

- [ ] The app, its error messages and the installer show SubtitleIN and never Autocaption.
- [ ] A search for the old name finds only the project file ending, the old app identifier, and the private docs.
- [ ] A project saved before the rename still opens.
- [ ] `npm test` passes and the installer builds.

## Depends on

None. Can start right away.
