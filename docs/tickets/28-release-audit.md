# 28 chore: audit secrets, history and private details

- **Group:** Release readiness
- **Branch:** `chore/release-audit`
- **Spec:** RR4

## What to build

Check the exact files that will go public, and the old history, with plain text searches. Look for keys, tokens, passwords, email addresses, Windows user paths, personal names, and the owner's own videos or images. Fix what turns up, and keep the search commands with the result in `local/`, so the go-public ticket can repeat them.

## Done when

- [ ] The search for keys, tokens and passwords finds nothing in the files or the history.
- [ ] The files contain no Windows user path, no personal name, and no email address the owner didn't choose.
- [ ] No tracked file is over 1 MB, apart from app icons.
- [ ] The result is saved in `local/` with the date and commit.
- [ ] No scanner was installed.

## Depends on

- [25 test: use neutral names in the test clips](25-neutral-names.md)
- [27 chore: move dev-only files to an ignored local folder](27-git-hygiene.md)
