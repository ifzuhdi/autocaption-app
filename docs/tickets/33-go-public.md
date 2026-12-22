# 33 chore: go public

- **Group:** Release readiness
- **Branch:** `chore/go-public`
- **Spec:** RR3, RR4, RR9, RR12, RR13; engineering review

## What to build

The final checklist, done with the owner. Create the public repository with one commit made from the tagged files, then publish the release. From then on all work happens in the public repository. The private one stays as an archive and never goes public.

## Done when

- [ ] Before: the audit searches are repeated on the exact files and find nothing.
- [ ] Before: the commit's author and committer both use the owner's chosen address and GitHub handle, not a personal name.
- [ ] Before: the owner says yes to making it public.
- [ ] The repository has one commit on `main`, and only the `v1.0.0` tag.
- [ ] A fresh clone holds only the planned files, installs, and passes `npm test`.
- [ ] A rule on `main` requires pull requests, and merged branches are deleted automatically.
- [ ] Issues are on, and the description and topics are set.
- [ ] The release is published with the installer as the only uploaded file, plus the checksum and VirusTotal link.
- [ ] The README's download link and all other links work when signed out.
- [ ] Installing from the public release page works on the clean PC.
- [ ] `local/` is copied to the new working folder and stays ignored there.

## Depends on

- [32 chore: prepare the v1.0.0 release](32-release-1.0.0.md)

## Note

Can't be undone once people have copies. Needs the owner's clear yes.
