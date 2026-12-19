# Autocaption

A private, offline Windows app that adds finished, burned-in captions to videos exported from DaVinci Resolve.

**Status:** planning. Nothing is built yet.

## Working rules

- Commits follow [Conventional Commits](https://www.conventionalcommits.org): `feat:`, `fix:`, `refactor:`, `docs:`, `test:`, `chore:`.
- Branches are named the same way, for example `docs/spec` or `feat/timeline-editor`.
- Nothing is committed directly to `main`. Every change is merged through a pull request.

## Running it from source

Needs Rust, Node.js, the Microsoft C++ build tools and MSYS2 with `mingw-w64-ucrt-x86_64-ffmpeg` and `mingw-w64-ucrt-x86_64-libass`.

```powershell
npm install
```

```powershell
npm run app
```

All tests:

```powershell
npm test
```
