"""Gathers everything the installer needs into release/stage: FFmpeg, a private Python with the
speech packages, and Microsoft's C++ runtime. Run with the sidecar's Python: sidecar/.venv/Scripts/python.exe."""
import os
import shutil
import subprocess
import sys
from pathlib import Path

from check_runtime import missing

ROOT = Path(__file__).resolve().parent.parent
STAGE = ROOT / "release" / "stage"
MSYS = Path("C:/msys64")


def ffmpeg():
    """FFmpeg, libass and only the libraries they really load."""
    out = STAGE / "ffmpeg"
    out.mkdir(parents=True, exist_ok=True)
    wanted = [MSYS / "ucrt64/bin" / name for name in ("ffmpeg.exe", "ffprobe.exe", "libass-9.dll")]
    found = set(wanted)
    for binary in wanted:
        listing = subprocess.run([str(MSYS / "usr/bin/ldd.exe"), str(binary)], capture_output=True, text=True, check=True).stdout
        for line in listing.splitlines():
            parts = line.split()
            if len(parts) >= 3 and parts[2].startswith("/ucrt64/"):
                found.add(MSYS / parts[2].lstrip("/"))
    for file in found:
        shutil.copy2(file, out / file.name)
    return len(found)


# Never used by the transcriber: PyAV and its GPL video libraries (audio arrives decoded),
# NVIDIA's cuDNN (it runs on the CPU) and Intel's OpenMP stub library.
NOT_SHIPPED = ("av", "av.libs", "av-*.dist-info", "cudnn64_*.dll", "libiompstubs5md.dll")


def python():
    """A self-contained copy of this Python with the transcriber's packages."""
    base, out = Path(sys.base_prefix), STAGE / "sidecar" / "python"
    # From empty each time, so a file left out now isn't kept from an earlier run.
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    for pattern in ("python.exe", "python*.dll", "vcruntime*.dll", "LICENSE.txt"):
        for file in base.glob(pattern):
            shutil.copy2(file, out / file.name)
    unused = shutil.ignore_patterns("__pycache__", "site-packages", "test", "tests", "idlelib", "tkinter", "turtledemo", "ensurepip", "tcl*", "tk*", "_tkinter*", "*.lib", "*.h", "*.hpp", "include", "pip", "pip-*", "pytest*", "_pytest", "setuptools*")
    shutil.copytree(base / "DLLs", out / "DLLs", ignore=unused, dirs_exist_ok=True)
    shutil.copytree(base / "Lib", out / "Lib", ignore=unused, dirs_exist_ok=True)
    packages = Path(sys.prefix) / "Lib" / "site-packages"
    shutil.copytree(packages, out / "Lib" / "site-packages", ignore=shutil.ignore_patterns("__pycache__", "*.lib", "include", "pip", "pip-*", "pytest*", "_pytest", *NOT_SHIPPED), dirs_exist_ok=True)
    # Only these folders are searched: nothing from a Python installed on the laptop.
    version = f"python{sys.version_info.major}{sys.version_info.minor}"
    (out / f"{version}._pth").write_text("DLLs\nLib\nLib\\site-packages\n..\n", encoding="ascii")
    for script in ("transcribe.py", "wav2vec2.py", "download.py", "models.json"):
        shutil.copy2(ROOT / "sidecar" / script, STAGE / "sidecar" / script)


def runtime():
    """Microsoft's C++ runtime, beside python.exe, so a clean laptop needs nothing installed first.
    Taken from the folder Microsoft provides for shipping with an application."""
    studio = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio"
    folders = sorted(studio.glob("*/*/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT"), key=lambda f: [int(n) for n in f.parents[1].name.split(".")])
    if not folders:
        sys.exit("The Visual C++ redistributable files were not found. Install the Visual Studio build tools.")
    out = STAGE / "sidecar" / "python"
    # The C++ runtime, and the OpenMP runtime (vcomp140.dll) that CTranslate2 is built with.
    for file in [*folders[-1].glob("*.dll"), *folders[-1].parent.glob("Microsoft.VC*.OpenMP/vcomp140.dll")]:
        shutil.copy2(file, out / file.name)
    if not (out / "vcomp140.dll").exists():
        sys.exit("vcomp140.dll was not found in the Visual C++ redistributable files.")
    lacking = missing(out)
    if lacking:
        sys.exit("Not shipped: " + ", ".join(lacking))
    native = lambda f: f.suffix.lower() in (".dll", ".pyd")
    intel = [str(f.relative_to(STAGE)) for f in STAGE.rglob("*") if f.is_file() and (
        (native(f) and f.name.lower().startswith(("libiomp", "mkl_", "libmmd", "svml_dispmd", "torch")))
        or {"torch", "torchaudio"} & {part.lower() for part in f.parts})]
    if intel:
        sys.exit("Intel or PyTorch files would be shipped: " + ", ".join(intel[:5]))


def size(folder):
    return sum(f.stat().st_size for f in folder.rglob("*") if f.is_file())


if __name__ == "__main__":
    print(f"ffmpeg: {ffmpeg()} files, {size(STAGE / 'ffmpeg') / 1e6:.0f} MB", flush=True)
    python()
    runtime()
    print(f"sidecar: {size(STAGE / 'sidecar') / 1e6:.0f} MB", flush=True)
