# 30 test: run the v1 checks on the 1.0.0 installer

- **Group:** Release readiness
- **Branch:** `test/release-candidate`
- **Spec:** C1 to C15, N6, N7

## What to build

Everything v1 could do still works in the build people will download. Go through C1 to C15 in the spec on the installed app, plus each state of the download screen. The owner then tries it and says whether anything needs fixing.

## Done when

- [ ] Each of C1 to C15 is marked passed, with the date.
- [ ] Each download screen state matches the mockup.
- [ ] The owner confirms nothing needs fixing, or each problem has its own fix merged and a new installer built.

## Depends on

- [29 chore: build the 1.0.0 installer](29-installer-1.0.0.md)

## Note

Needs the owner for the final confirmation.
