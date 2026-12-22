"""Blender orthographic rendering from local motion meshes."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "pcb/architecture/shape"))
import render

work = ROOT / "var/single-cell/fit"
for path in sorted(work.glob("*-original.npz")):
    render.plate(path)
