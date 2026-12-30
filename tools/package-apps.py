#!/usr/bin/env python3
"""Build the public AyaOS SDK and the three microSD examples from a clean checkout."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = {"calc": "cpp", "palette": "rust", "tempo": "sdl2"}


def sdk_files():
    for name in ("CONTRIBUTORS.md", "START-HERE.md", "tests/tst_tally.qml",
                 "tools/build-app.py", "tools/check-frame.py", "tools/icons.py",
                 "sdk/aya.hpp", "sdk/aya.rs", "sdl-arm/LICENSE.txt", "sdl-arm/libSDL2.a",
                 "examples/draw.hpp", "examples/tally/app.json", "examples/tally/main.qml"):
        yield name, ROOT / name
    yield "README.md", ROOT / "GUIDE.md"
    for name, kind in EXAMPLES.items():
        for file in ("app.json", "icon.png", "icon_pressed.png",
                     "main.rs" if kind == "rust" else "main.cpp"):
            key = f"examples/{name}/{file}"
            yield key, ROOT / key
    for pattern in ("docs/*.md", "docs/images/*.png", "sdl-arm/include*/SDL2/*.h"):
        for file in ROOT.glob(pattern):
            if not file.name.startswith("."):
                yield file.relative_to(ROOT).as_posix(), file


def archive(dest, files, stamp):
    with ZipFile(dest, "x") as out:
        for name, path in sorted(files, key=lambda pair: pair[0].split('/')):
            if path.is_symlink() or name in out.namelist():
                raise ValueError(name)
            info = ZipInfo(name, stamp)
            info.create_system = 3
            info.external_attr = (0o100755 if name.endswith("/app") else 0o100644) << 16
            out.writestr(info, path.read_bytes(), compress_type=ZIP_DEFLATED, compresslevel=6)
    print(hashlib.sha256(dest.read_bytes()).hexdigest(), dest.name)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path, help="New directory for the two ZIPs")
    cli.add_argument("--sdk-only", action="store_true")
    args = cli.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    # Keep the timestamps of the published ZIPs for byte-for-byte comparison.
    archive(out / "AyaOS-SDK-Guide.zip", sdk_files(), (2026, 12, 30, 0, 0, 0))
    if args.sdk_only:
        return
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp)
        for name, kind in EXAMPLES.items():
            subprocess.run([sys.executable, "tools/build-app.py", kind,
                            "examples/" + name, path / "NextmanApps"], cwd=ROOT, check=True)
        members = [(p.relative_to(path).as_posix(), p)
                   for p in (path / "NextmanApps").glob("*/*") if p.is_file()]
        archive(out / "AyaOS-Examples.zip", members, (2026, 12, 30, 14, 29, 18))


if __name__ == "__main__":
    main()
