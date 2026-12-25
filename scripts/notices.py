"""Writes THIRD_PARTY_NOTICES.md and gathers every license text the installer ships into release/stage/licenses.

Run after scripts/package.py has staged FFmpeg and Python:  python scripts/notices.py
"""
import json
import re
import shutil
import subprocess
from importlib.metadata import PathDistribution
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STAGE = ROOT / "release" / "stage"
OUT = STAGE / "licenses"
MSYS = Path("C:/msys64")
TEXTS = re.compile(r"^(licen[cs]e|copying|notice|copyright|authors|unlicense)", re.I)


def texts(folder):
    return sorted(p for p in folder.iterdir() if p.is_file() and TEXTS.match(p.name)) if folder.is_dir() else []


REGISTRY = Path.home() / ".cargo" / "registry" / "src"


def standard(license):
    """The standard text for a license, from a crate that ships it unchanged, for items with no file of their own."""
    pick = {("BSD-3-Clause", "BSD License"): ("alloc-no-stdlib-*", "LICENSE"), ("MPL-2.0",): ("cssparser-*", "LICENSE"), ("MIT",): ("serde-1*", "LICENSE-MIT"), ("Apache-2.0", "Apache"): ("serde-1*", "LICENSE-APACHE")}
    for names, (crate, file) in pick.items():
        if any(n in license for n in names):
            return sorted(REGISTRY.glob(f"*/{crate}/{file}"))[-1]
    raise SystemExit(f"No license text for {license}")


def keep(group, name, files, license=""):
    """Copies an item's license files to licenses/<group>/<name>/."""
    if not files and license:
        files = [standard(license)]
    if not files:
        return
    target = OUT / group / name
    target.mkdir(parents=True, exist_ok=True)
    for f in files:
        shutil.copyfile(f, target / f.name)


def short(text, size=60):
    text = " ".join((text or "").split())
    return text if len(text) <= size else text[: size - 1] + "…"


def rust():
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"], cwd=ROOT, capture_output=True, encoding="utf-8", check=True).stdout)
    tree = subprocess.run(["cargo", "tree", "-e", "normal", "--target", "x86_64-pc-windows-msvc", "-p", "subtitlein", "--prefix", "none", "-f", "{p}"], cwd=ROOT, capture_output=True, encoding="utf-8", check=True).stdout
    shipped = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    rows = []
    for p in meta["packages"]:
        if p["source"] is None or (p["name"], "v" + p["version"]) not in shipped:
            continue
        keep("rust", f"{p['name']}-{p['version']}", texts(Path(p["manifest_path"]).parent), p["license"] or "")
        rows.append((p["name"], p["version"], short(", ".join(a.split("<")[0].strip() for a in p["authors"])) or "see crates.io", p["license"] or "see crate"))
    return sorted(rows)


def interface():
    rows = []
    for name in ("@tauri-apps/api", "@tauri-apps/plugin-dialog", "@tauri-apps/plugin-opener", "@fontsource/inter", "@fontsource/jetbrains-mono"):
        folder = ROOT / "node_modules" / name
        info = json.loads((folder / "package.json").read_text(encoding="utf-8"))
        author = info.get("author") or ""
        author = author.get("name", "") if isinstance(author, dict) else author
        keep("interface", name.replace("/", "-").lstrip("@"), texts(folder))
        rows.append((name, info["version"], short(author.split("<")[0]) or "see package", info.get("license", "see package")))
    return rows


def python():
    site = STAGE / "sidecar" / "python" / "Lib" / "site-packages"
    rows = [("Python", "3.10", "Python Software Foundation", "PSF-2.0")]
    keep("python", "python", [STAGE / "sidecar" / "python" / "LICENSE.txt"])
    for info in sorted(site.glob("*.dist-info")):
        m = PathDistribution(info).metadata
        lic = m.get("License-Expression") or m.get("License") or ""
        if not lic or len(lic) > 80:
            lic = "; ".join(c.split("::")[-1].strip() for c in (m.get_all("Classifier") or []) if c.startswith("License")) or short(lic)
        author = m.get("Author") or (m.get("Author-email") or "").split("<")[0] or m.get("Maintainer") or ""
        files = texts(info) + texts(info / "licenses") + texts(site / m["Name"].lower())
        keep("python", f"{m['Name']}-{m['Version']}", files, lic)
        if (info / "licenses").is_dir():
            shutil.copytree(info / "licenses", OUT / "python" / f"{m['Name']}-{m['Version']}" / "licenses", dirs_exist_ok=True)
        rows.append((m["Name"], m["Version"], short(author.strip().strip('"')) or "see PyPI", short(lic)))
    return rows


def ffmpeg():
    pacman = MSYS / "usr" / "bin" / "pacman.exe"
    owners = set()
    for f in (STAGE / "ffmpeg").iterdir():
        if f.suffix in (".dll", ".exe"):
            found = subprocess.run([str(pacman), "-Qqo", f"/ucrt64/bin/{f.name}"], capture_output=True, encoding="utf-8").stdout.strip()
            owners.update(found.split())
    rows = []
    for pkg in sorted(owners):
        info = subprocess.run([str(pacman), "-Qi", pkg], capture_output=True, encoding="utf-8", check=True).stdout
        field = lambda k: re.search(rf"^{k}\s*:\s*(.*)$", info, re.M).group(1).strip()
        name = pkg.removeprefix("mingw-w64-ucrt-x86_64-")
        folder = MSYS / "ucrt64" / "share" / "licenses" / name
        if folder.is_dir():
            shutil.copytree(folder, OUT / "ffmpeg" / name, dirs_exist_ok=True)
        rows.append((name, field("Version"), short(field("URL"), 50), field("Licenses").replace("spdx:", "")))
    return rows


DEPS = ROOT / "release" / "deps"  # sources scripts/build-ctranslate2.ps1 compiles


def built():
    """CTranslate2 and what is compiled into it, from the sources the build script used."""
    script = (ROOT / "scripts" / "build-ctranslate2.ps1").read_text(encoding="utf-8")
    version = lambda name: re.search(rf'^\${name} = "([^"]+)"', script, re.M).group(1)
    ct2 = DEPS / f"CTranslate2-{version('ct2Version')}"
    onednn = DEPS / f"oneDNN-{version('onednnVersion')}"
    third = ct2 / "third_party"

    def header(path):
        """A header's leading comment, which holds its license."""
        lines = []
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            if line.startswith("#"):
                break
            lines.append(line)
        target = OUT / "built" / path.stem
        target.mkdir(parents=True, exist_ok=True)
        (target / "LICENSE.txt").write_text("\n".join(lines), encoding="utf-8")

    keep("built", "CTranslate2", texts(ct2))
    keep("built", "oneDNN", texts(onednn) + [onednn / "THIRD-PARTY-PROGRAMS"])
    keep("built", "spdlog", texts(third / "spdlog"))
    keep("built", "cpu_features", texts(third / "cpu_features"))
    for name in ("BS_thread_pool.hpp", "avx_mathfun.h", "avx512_mathfun.h"):
        header(third / name)
    return [
        ("CTranslate2", ct2.name.split("-")[1], "SYSTRAN, OpenNMT", "MIT"),
        ("oneDNN", onednn.name.split("-")[1], "Intel Corporation and contributors", "Apache-2.0 (Xbyak, ittnotify: BSD-3-Clause; Boost hashing: BSL-1.0)"),
        ("spdlog (with fmt)", "bundled", "Gabi Melman; Victor Zverovich", "MIT"),
        ("cpu_features", "bundled", "Google LLC", "Apache-2.0"),
        ("BS::thread_pool", "bundled", "Barak Shoshany", "MIT"),
        ("avx_mathfun, avx512_mathfun", "bundled", "Julien Pommier; Marcin Junczys-Dowmunt and others", "zlib, MIT, BSD-2-Clause"),
    ]


def table(head, rows):
    lines = [f"| {' | '.join(head)} |", f"|{'---|' * len(head)}"]
    lines += [f"| {' | '.join(str(c).replace('|', '/') for c in r)} |" for r in rows]
    return "\n".join(lines)


def main():
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    r, i, p, f, b = rust(), interface(), python(), ffmpeg(), built()
    doc = f"""# Third-party notices

SubtitleIN ships the open-source and third-party pieces below. Each keeps its own license. The installer carries the full license texts in the `licenses` folder of the install directory. `scripts/notices.py` regenerates this file and that folder.

## Speech models

Downloaded on first launch from Hugging Face, at pinned versions (`sidecar/models.json`). They are not in this repository.

| Model | Author | License |
|---|---|---|
| faster-whisper-large-v3 (CTranslate2 conversion of Whisper large-v3) | Systran; original model by OpenAI | MIT (conversion); Apache-2.0 (original weights) |
| wav2vec2-base-960h | Facebook AI (Meta) | Apache-2.0 |

## Fonts

| Font | Author | License |
|---|---|---|
| Inter | The Inter Project Authors (Rasmus Andersson) | SIL Open Font License 1.1 |
| JetBrains Mono | The JetBrains Mono Project Authors | SIL Open Font License 1.1 |

Captions use the fonts already installed on your PC; none are bundled for them.

## FFmpeg and its libraries

`ffmpeg.exe`, `ffprobe.exe` and libass with the libraries they load come from the MSYS2 UCRT64 packages listed here. FFmpeg is built with `--enable-gpl --enable-version3`, so FFmpeg as shipped is under the GNU GPL version 3 or later. It runs as a separate program. The source code for each package at the listed version is attached to the same GitHub Release as the installer (`SubtitleIN-ffmpeg-sources-*.zip`, made by `scripts/ffmpeg-sources.py`), and MSYS2 publishes it at https://repo.msys2.org/mingw/sources/.

{table(("Package", "Version", "Home page", "License"), f)}

## Python runtime and packages

The speech step runs in a private copy of Python inside the install folder.

{table(("Package", "Version", "Author", "License"), p)}

`numpy` includes OpenBLAS (BSD-3-Clause) and the Microsoft Visual C++ runtime. Word timing runs Meta's wav2vec2 model in NumPy (`sidecar/wav2vec2.py`), so no deep learning framework is shipped.

### CTranslate2, built from source

The speech engine, CTranslate2, is compiled from source by `scripts/build-ctranslate2.ps1`. The wheel on PyPI includes Intel's MKL and Intel's OpenMP runtime, which are under Intel licenses; this build uses oneDNN (Apache-2.0) for the math and Microsoft's OpenMP runtime (`vcomp140.dll`, from the Visual C++ redistributable) instead. No Intel-licensed binary is shipped.

{table(("Component", "Version", "Author", "License"), b)}

## Interface

{table(("Package", "Version", "Author", "License"), i)}

## Rust crates

{table(("Crate", "Version", "Author", "License"), r)}

## Windows components

The Microsoft Visual C++ runtime files shipped with Python are redistributable under the Visual Studio license. Microsoft Edge WebView2, which draws the interface, is part of Windows 11; the installer adds it on Windows 10 when it is missing.
"""
    (ROOT / "THIRD_PARTY_NOTICES.md").write_text(doc, encoding="utf-8")
    shutil.copyfile(ROOT / "THIRD_PARTY_NOTICES.md", OUT / "THIRD_PARTY_NOTICES.md")
    print(f"{len(r)} crates, {len(i)} interface packages, {len(p)} Python items, {len(f)} FFmpeg packages")


if __name__ == "__main__":
    main()
