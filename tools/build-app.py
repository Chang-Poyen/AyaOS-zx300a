#!/usr/bin/env python3
"""Build a single AyaOS SD package. Never contacts the player."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess as sp
import tempfile

root = Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("kind", choices=("cpp", "sdl2", "rust", "qml", "native"))
parser.add_argument("source", type=Path, help="app source folder, also used as its id")
parser.add_argument("output", type=Path, help="output NextmanApps directory")
args = parser.parse_args()
src = args.source.resolve()
app_id = src.name
dest = args.output.resolve() / app_id
if not re.fullmatch(r"[a-z][a-z0-9_-]{0,47}", app_id) or app_id.startswith("slot-"):
    parser.error("Use a short lowercase folder id. slot- is reserved.")
if dest.exists() or dest.is_symlink():
    parser.error("Destination already exists. Choose a fresh output directory.")
manifest = (src / "app.json").read_bytes()
m = json.loads(manifest)
native = args.kind != "qml"
if len(manifest) > 4096 or m.get("runtime") != ("native" if native else "qml"):
    parser.error("Check the manifest size and runtime")
def check_text(key, value, limit):
    if (not isinstance(value, str) or not value.strip() or len(value.encode("utf-16le")) > limit*2
            or re.search(r"[<>\x00-\x1f\x7f-\x9f\u202a-\u202e\u2066-\u2069]", value)):
        parser.error("Invalid " + key)

for key, limit in [("name", 24), ("version", 16), ("engine", 18)]:
    check_text(key, m.get(key, "ARMv7" if key == "engine" else ""), limit)
names = m.get("names", {})
if (not isinstance(names, dict) or names and "en" not in names
        or set(names) - {"en", "zh-CN", "zh-TW", "ja"}):
    parser.error("names requires an en fallback and supports zh-CN, zh-TW and ja")
for tag, value in names.items():
    check_text("names." + tag, value, 24)

def validate_elf(raw):
    if not 52 <= len(raw) <= 32 * 1024 * 1024 or raw[:7] != b"\x7fELF\x01\x01\x01":
        parser.error("Expected a 32-bit little-endian ELF up to 32 MiB")
    kind, machine = struct.unpack_from("<HH", raw, 16)
    offset, = struct.unpack_from("<I", raw, 28)
    stride, count = struct.unpack_from("<HH", raw, 42)
    if (kind not in (2, 3) or machine != 40 or raw[39] != 5 or stride != 32
            or not 1 <= count <= 64 or offset+count*stride > len(raw)):
        parser.error("Expected ARM EABI5")
    if any(struct.unpack_from("<I", raw, offset+i*stride)[0] == 3 for i in range(count)):
        parser.error("A statically linked app is required")

dest.parent.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=dest.parent, prefix=".aya-build-") as tmp:
    folder = Path(tmp) / app_id
    folder.mkdir(mode=0o755)
    (folder / "app.json").write_bytes(manifest)
    for icon in ("icon.png", "icon_pressed.png"):
        if not (src / icon).is_file():
            continue
        raw = (src / icon).read_bytes()
        if len(raw) > 8192 or raw[:24] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"+struct.pack(">II", 220, 88):
            parser.error(icon + " must be a 220 by 88 PNG up to 8192 bytes")
        (folder / icon).write_bytes(raw)
    binary = folder / ("app" if native else "main.qml")
    if args.kind in ("cpp", "sdl2"):
        sdl = Path(os.environ.get("SDL_ARM", root / "sdl-arm"))
        flags = []
        if args.kind == "sdl2":
            flags = ["-I"+str(sdl/"include-config-minsizerel/SDL2"), "-I"+str(sdl/"include/SDL2")]
        cmd = [os.environ.get("ZIG", "zig"), "c++", "-target", "arm-linux-musleabihf",
               "-mcpu=cortex_a7", "-fno-sanitize=all", "-ffunction-sections", "-fdata-sections",
               "-fno-exceptions", "-fno-rtti", "-std=c++17", "-Os", "-static", "-s",
               "-I"+str(root/"sdk"), *flags, src/"main.cpp"]
        if args.kind == "sdl2":
            cmd.append(sdl/"libSDL2.a")
        sp.run(cmd+["-lm","-o", binary],check=True)
    elif args.kind == "rust":
        sysroot = Path(sp.check_output(["rustc", "--print", "sysroot"], text=True).strip())
        host = next(s[6:] for s in sp.check_output(["rustc", "-vV"],text=True).splitlines() if s.startswith("host: "))
        linker = sysroot / "lib/rustlib" / host / "bin/rust-lld"
        sp.run(["rustc", "--edition", "2021", "--target", "armv7-unknown-linux-musleabihf",
                "-C", "linker="+str(linker), "-C", "linker-flavor=ld.lld", "-C", "link-self-contained=yes",
                "-C", "target-cpu=cortex-a7", "-C", "target-feature=+crt-static", "-C", "panic=abort",
                "-C", "strip=symbols", "-C", "opt-level=s", os.path.relpath(src/"main.rs",root), "-o", binary], check=True, cwd=root)
    else:
        shutil.copyfile(src/binary.name, binary)
    entry = binary.read_bytes()
    if native:
        validate_elf(entry)
        binary.chmod(0o755)
    elif not entry.strip() or len(entry.decode("utf-8").encode("utf-16le")) > 131072:
        parser.error("QML must contain 1 to 65536 UTF-16 code units")
    folder.rename(dest)
    print(sha256(entry).hexdigest(), dest)
