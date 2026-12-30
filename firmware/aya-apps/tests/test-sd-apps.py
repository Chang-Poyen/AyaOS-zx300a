"""macOS integration test using the real broker, Qt panel and host builds of the SD examples."""
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SERVICE = HERE.parent / "service"
UI = ROOT / "firmware/source/targets/nw-zx300/ui"


def run(*args):
    subprocess.run(args, check=True, cwd=ROOT)


def prepare(work):
    # Only use the host path branch of the broker. Do not access a player or a real card.
    for name in ("calc", "tempo", "palette", "tally"):
        src, dest = ROOT / "examples" / name, work / "card" / name
        dest.mkdir(parents=True)
        for file in ("app.json", "icon.png", "icon_pressed.png", "main.qml"):
            if (src / file).is_file():
                shutil.copy(src / file, dest)
        if name == "palette":
            run("rustc", "--edition", "2021", src / "main.rs", "-o", dest / "app")
        elif name != "tally":
            flags = []
            if name == "tempo":
                flags = shlex.split(subprocess.check_output(["sdl2-config", "--cflags", "--libs"], text=True))
            run("clang++", "-std=c++17", src / "main.cpp", *flags, "-o", dest / "app")
    for file in ("net/SdAppsPanel.qml", "net/AyaNative.qml", "net/AyaDesk.js", "i18n/Tr.js"):
        dest = work / file
        dest.parent.mkdir(exist_ok=True)
        src = (UI / file).read_text()
        if file.endswith(".qml"):
            assert "file:///tmp/aya-apps/" in src
        dest.write_text(src.replace("file:///tmp/aya-apps/", (work / "room").as_uri() + "/"))
    shutil.copy(HERE / "tst_apps.qml", work)


def main():
    if sys.platform != "darwin":
        sys.exit("This test requires the macOS host build of aya-apps.")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        target = Path(os.environ.get("CARGO_TARGET_DIR", SERVICE / "target")).resolve()
        run("cargo", "build", "--locked", "--manifest-path", SERVICE / "Cargo.toml", "--target-dir", target)
        prepare(work)
        env = dict(os.environ, AYA_HOST_TEST=str(work), QT_QPA_PLATFORM="offscreen",
                   QT_QUICK_BACKEND="software", QML_XHR_ALLOW_FILE_WRITE="1", QML_XHR_ALLOW_FILE_READ="1")
        with subprocess.Popen([target / "debug/aya-apps"], env=env) as broker:
            try:
                ready = work / "room/reply"
                for _ in range(250):
                    if ready.exists() or broker.poll() is not None:
                        break
                    time.sleep(.04)
                if not ready.exists() or not json.loads(ready.read_text()).get("ready"):
                    raise RuntimeError("SD broker did not start")
                subprocess.run([env.get("QMLTESTRUNNER", "qmltestrunner"), "-input",
                                work / "tst_apps.qml"], check=True, env=env, timeout=120)
            finally:
                broker.terminate()


if __name__ == "__main__":
    main()
