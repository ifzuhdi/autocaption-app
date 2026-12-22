# 20 chore: pin the sidecar's Python packages

- **Group:** Release readiness
- **Branch:** `chore/pin-python-packages`
- **Spec:** RR1, RR6, RR8; engineering review

## What to build

The Python environment exists only on the owner's laptop. Add a requirements file with the exact versions in use, keep the test tools separate, and document how to set it up with Python 3.10.

## Done when

- [ ] A new environment made from the documented commands runs the transcriber tests.
- [ ] The packaged sidecar made from that environment gives the same words and timings for the English clip.
- [ ] The versions in the file match the packaged ones.

## Depends on

None. Can start right away.

## Note

From the engineering review, not in the spec.
