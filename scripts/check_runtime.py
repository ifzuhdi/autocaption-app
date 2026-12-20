"""Fails if anything in the staged transcriber needs a Microsoft C++ runtime file that
is not shipped beside python.exe. A laptop without the runtime would not transcribe."""
import re
import struct
import sys
from pathlib import Path

RUNTIME = re.compile(r"^(vcruntime|msvcp|msvcr\d|concrt|vcomp|vccorlib|mfc)")


def imports(path):
    """The names of the DLLs a program file loads, from its import and delay-import tables."""
    data = path.read_bytes()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    sections, optional_size = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    optional = pe + 24
    directories = optional + (112 if struct.unpack_from("<H", data, optional)[0] == 0x20B else 96)
    table = [struct.unpack_from("<IIII", data, optional + optional_size + i * 40 + 8) for i in range(sections)]

    def offset(rva):
        return next(rva - start + raw for size, start, raw_size, raw in table if start <= rva < start + max(size, raw_size))

    names = []
    for index, step, field in ((1, 20, 12), (13, 32, 4)):
        rva = struct.unpack_from("<I", data, directories + index * 8)[0]
        entry = offset(rva) if rva else None
        while entry is not None and (name := struct.unpack_from("<I", data, entry + field)[0]):
            start = offset(name)
            names.append(data[start:data.index(b"\0", start)].decode().lower())
            entry += step
    return names


def missing(python):
    files = [f for f in python.rglob("*") if f.suffix.lower() in {".exe", ".dll", ".pyd"}]
    # A library that renames its own copy (numpy does) finds it in its own folder.
    anywhere = {f.name.lower() for f in files}
    beside = {f.name.lower() for f in python.glob("*.dll")}
    needed = {name for f in files for name in imports(f) if RUNTIME.match(name)}
    return sorted(name for name in needed if name not in beside and not (name in anywhere and "-" in name))


if __name__ == "__main__":
    lacking = missing(Path(sys.argv[1]))
    if lacking:
        sys.exit("Not shipped: " + ", ".join(lacking))
    print("Every C++ runtime file the transcriber needs is shipped.")
