# 25 test: use neutral names in the test clips

- **Group:** Release readiness
- **Branch:** `test/neutral-names`
- **Spec:** RR4

## What to build

The names clip and several tests contain personal names, including the owner's. Record the clip again with made-up names, using the same Windows voice, and change the tests and code comments to match.

## Done when

- [ ] No tracked test, clip script or code comment contains the owner's or another real person's name.
- [ ] The new clip is made by the existing script and contains synthetic speech only.
- [ ] The names tests pass and still prove that a listed name is spelled correctly.

## Depends on

None. Can start right away.

## Note

Found while writing these tickets: the audit in RR4 would fail on it.
