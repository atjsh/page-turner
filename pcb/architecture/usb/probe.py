"""Local atlc cross-sections. All distance inputs in µm."""

import os
import re
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/architecture/usb"
TOOLS = Path(os.getenv("VALIDATION_TOOLS", ROOT / "var/validation"))


def probe(w, g, h, t, dk, m, s, grid=1):
    """Replicate validation/fab_usb.py half-box. Resolve widths to even pixels at fixed pitch."""
    pitch = w + g
    width = round(w / (2 * grid)) * 2 * grid
    left = (pitch - width) / 2
    right = left + width
    args = (width, pitch - width, h, t, dk, m, s, grid)
    file = WORK / ("_".join(f"{v:g}" for v in args) + ".bmp")
    WORK.mkdir(exist_ok=True, parents=True)
    x = np.arange(0, 4 * int(1000 / (4 * grid)) + 4)[None, :] * grid
    y = np.arange(round(h / grid), -int(1000 / grid), -1)[:, None] * grid
    rails = ((x >= left) & (x <= right)) | (x >= right + s)
    base = (y <= 0) & (y >= -t) & rails
    im = np.full((*base.shape, 3), 255, dtype=np.uint8)
    im[y[:, 0] > 0] = [18, 52, 86]
    im[y[:, 0] == 0] = [101, 67, 33]
    im[((y <= 0) & (y >= -m)) | ((y <= 0) & (y >= -t - m) & rails)] = [101, 67, 33]
    im[base] = [255, 0, 0]
    im[base & (x > right)] = [0, 255, 0]
    im[:, -1] = im[-1, :] = im[:, 0] = im[0, :] = [0, 255, 0]
    Image.fromarray(im).save(file)
    cmd = [
        TOOLS / "atlc/bin/atlc",
        "-r",
        "1.975",
        "-s",
        "-S",
        "-c",
        "0.00005",
        "-d",
        f"123456={dk}",
        "-d",
        "654321=3.7",
        file,
    ]
    result = subprocess.run(
        cmd, capture_output=True, text=True, check=True, timeout=240
    )
    match = re.search(r"Zo=\s*([0-9.]+) Ohms", result.stdout)
    if not match or result.stderr.strip():
        raise ValueError(result.stderr + result.stdout)
    z = 2 * float(match.group(1))
    file.with_suffix(".result").write_text(str(z))
    print(args, z, flush=True)
    return z
