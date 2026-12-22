# 27 chore: move dev-only files to an ignored local folder

- **Group:** Release readiness
- **Branch:** `chore/git-hygiene`
- **Spec:** RR2

## What to build

One rule for private files: they live in `local/`, and git ignores `local/`. Move the v1 spec, plans, specs, proofs, progress log, audits, these tickets and the mockup sources there. Untrack any build output, and make sure `.gitignore` covers `target/`, `dist/`, `release/`, `models/`, Python and test caches, logs and local settings.

No build output is tracked today, so that part is a check. The last tracked version of each moved file stays in the private repository's history.

## Done when

- [ ] Every moved file is still on disk, `git status` is clean, and `git ls-files` lists none of them.
- [ ] A new file in `local/` doesn't show up in `git status`.
- [ ] After a full build and test run, `git status` is still clean.
- [ ] Under `docs/`, only the hierarchy note and `docs/images/` are tracked.
- [ ] No tracked file links to a moved one, and `npm test` passes.

## Depends on

- [03 docs: bring the hierarchy note up to date](03-hierarchy-update.md)
- [21 chore: set up the public repository structure](21-repo-structure.md)
- [26 docs: write the public README](26-public-readme.md)

## Note

This follows your `local/` rule. The spec's RR2 keeps the files where they are and ignores each path.
