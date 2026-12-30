#!/usr/bin/env python3
"""Exercise the example app's first frame, a tap and STOP on a trusted host build."""
import argparse
from pathlib import Path
import struct
import subprocess
import tempfile
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('program', type=Path, help='Trusted executable built for this computer')
args = parser.parse_args()
program = args.program.resolve(strict=True)
with tempfile.TemporaryDirectory() as work:
    path = Path(work)
    child = subprocess.Popen([program, '--session', '73'], cwd=path)
    def frame(seq):
        deadline = time.monotonic() + 8.0
        while time.monotonic() < deadline:
            if child.poll() is not None:
                raise RuntimeError(f"early exit {child.returncode}")
            info = path / 'info'
            if info.is_file():
                fields = info.read_text().split()
                if len(fields) == 4 and fields[:3] == ['FRAME', '73', str(seq)]:
                    data = (path / 'frame.bmp').read_bytes()
                    if data[:2] != b'BM' or struct.unpack_from('<ii', data, 18) != (480, 598):
                        raise ValueError('expected 480 x 598 BMP')
                    return data
            time.sleep(0.025)
        raise TimeoutError(f"no frame {seq}")
    try:
        first = frame(0)
        (path / 'command').write_text('TAP 73 1 185 255\n')
        if frame(1) == first:
            raise ValueError('tap at (185, 255) did not change the example image')
        (path / 'command').write_text('STOP 73\n')
        if child.wait(timeout=2) != 0:
            raise RuntimeError('unexpected exit status')
        print(f"PASS {program.name}: 480 x 598, TAP changed image, STOP exited 0")
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
