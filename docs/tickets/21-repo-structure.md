# 21 chore: set up the public repository structure

- **Group:** Release readiness
- **Branch:** `chore/repo-structure`
- **Spec:** RR1, RR7; engineering review

## What to build

Lay the repository out as the public will see it: `crates/`, `src-tauri/`, `sidecar/`, `ui/`, `scripts/`, `docs/`, and the top-level files. Public docs are only the hierarchy note and `docs/images/`, which gets copies of the 2 to 3 mockup pictures the README uses.

## Done when

- [ ] `docs/images/` holds the chosen pictures, each under 1 MB.
- [ ] A fresh clone installs with the documented commands and passes `npm test`.
- [ ] The top-level list is written down, and each item has a reason to be there.

## Depends on

- [02 docs: update the mockups for English only](02-english-only-mockups.md)
- [16 chore: fetch the development models with one command](16-dev-models.md)
- [20 chore: pin the sidecar's Python packages](20-pin-python-packages.md)
