"""Downloads the source package of every MSYS2 package whose files the installer ships, so a release
can carry them (FFmpeg and several of its libraries are under the GPL or LGPL).

Run after scripts/package.py:  python scripts/ffmpeg-sources.py
The archives land in release/sources and are zipped into release/SubtitleIN-ffmpeg-sources-N.zip.
"""
import re
import subprocess
import sys
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MSYS = Path("C:/msys64")
OUT = ROOT / "release" / "sources"
BASE_URL = "https://repo.msys2.org/mingw/sources/"
LIMIT = 1_900_000_000  # a GitHub release asset must stay under 2 GiB


def owners():
    """(source package name, version) for every file in release/stage/ffmpeg."""
    pacman = MSYS / "usr" / "bin" / "pacman.exe"
    packages = set()
    for f in (ROOT / "release" / "stage" / "ffmpeg").iterdir():
        if f.suffix in (".dll", ".exe"):
            packages.update(subprocess.run([str(pacman), "-Qqo", f"/ucrt64/bin/{f.name}"], capture_output=True, text=True).stdout.split())
    found = set()
    for folder in (MSYS / "var" / "lib" / "pacman" / "local").iterdir():
        desc = folder / "desc"
        if not desc.is_file():
            continue
        text = desc.read_text(encoding="utf-8")
        field = lambda key: (m := re.search(rf"%{key}%\n(.*)\n", text)) and m.group(1)
        if field("NAME") in packages:
            found.add((field("BASE") or field("NAME"), field("VERSION")))
    return sorted(found)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    missing = []
    for base, version in owners():
        name = f"{base}-{version.replace(':', '~')}.src.tar.zst"
        target = OUT / name
        if target.exists():
            continue
        try:
            urllib.request.urlretrieve(BASE_URL + urllib.request.quote(name), target.with_suffix(".part"))
            target.with_suffix(".part").replace(target)
            print(name, flush=True)
        except OSError as error:
            missing.append(f"{name}: {error}")
    files = sorted(OUT.glob("*.src.tar.zst"))
    for old in (ROOT / "release").glob("SubtitleIN-ffmpeg-sources-*.zip"):
        old.unlink()
    part, size, archive = 0, LIMIT, None
    for f in files:
        if size + f.stat().st_size > LIMIT:
            if archive:
                archive.close()
            part, size = part + 1, 0
            archive = zipfile.ZipFile(ROOT / "release" / f"SubtitleIN-ffmpeg-sources-{part}.zip", "w", zipfile.ZIP_STORED)
        archive.write(f, f.name)
        size += f.stat().st_size
    if archive:
        archive.close()
    print(f"{len(files)} source packages in {part} zip file(s)")
    if missing:
        sys.exit("Not downloaded:\n" + "\n".join(missing))


if __name__ == "__main__":
    main()
