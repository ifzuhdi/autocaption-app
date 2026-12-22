# 32 chore: prepare the v1.0.0 release

- **Group:** Release readiness
- **Branch:** `chore/release-1.0.0`
- **Spec:** RR9, RR10

## What to build

Get everything ready for the GitHub release page. Tag `v1.0.0` in the private repository. On the owner's laptop, compute the installer's SHA-256 and upload the installer to VirusTotal. Write the release notes, and save the steps in `local/` for the next version.

## Done when

- [ ] The tag points at the commit the installer was built from.
- [ ] The notes have: what the app is, the 3.5 GB first download, minimum requirements, SHA-256, VirusTotal link, SmartScreen steps, and how to remove Autocaption 0.1.5.
- [ ] The SHA-256 computed again from the file matches the notes.
- [ ] If a scanner flags the file, the notes say which one and why, or the release waits.
- [ ] The release steps are written down and were followed as written.

## Depends on

- [30 test: run the v1 checks on the 1.0.0 installer](30-release-candidate.md)
- [31 test: check 1.0.0 on a clean Windows PC](31-clean-pc.md)

## Note

Uploading to VirusTotal shares the installer with security companies. Ask the owner before the upload.
