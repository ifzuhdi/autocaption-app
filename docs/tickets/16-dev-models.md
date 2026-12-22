# 16 chore: fetch the development models with one command

- **Group:** Features
- **Branch:** `chore/dev-models`
- **Spec:** RR1; engineering review

## What to build

Someone with a fresh clone runs one command to get the pinned models, then runs the tests. It uses the app's own download step, so there is one list of files and one check. The tests stop depending on the owner's personal download cache.

## Done when

- [ ] On a machine with an empty download cache, the command fetches the models into the ignored `models` folder.
- [ ] The transcriber tests use that folder and pass.
- [ ] Without the models, the tests stop with a message naming the command.
- [ ] The README names the command.

## Depends on

- [14 feat: download the speech models on first launch](14-model-download.md)

## Note

From the engineering review, not in the spec.
