"""Check the actual KiCad library holder STEP solids at the center of each blank."""

import json
import os
from pathlib import Path

import cadquery as cq
import numpy as np
from motion import CASES, HERE, s, shift, t
from service import frame, hits, rounded

LIB = (
    Path(
        os.getenv(
            "KICAD10_3DMODEL_DIR",
            "/Applications/KiCad/KiCad.app/Contents/SharedSupport/3dmodels",
        )
    )
    / "Battery.3dshapes"
)
HOLDERS = {1060: "2032", 3034: "20mm", 3008: "2450", 3009: "2450"}


def mesh(code):
    f = LIB / f"BatteryHolder_Keystone_{code}_1x{HOLDERS[code]}.step"
    pieces = cq.importers.importStep(str(f)).solids().vals()
    body = max(pieces, key=lambda p: p.Volume())
    vertices, faces = body.tessellate(0.015, 0.12)
    # Rejoin coincident nodes at trimmed face edges exported by OpenCascade.
    pts, inds = np.unique(
        np.round([tuple(v) for v in vertices], 6), axis=0, return_inverse=True
    )
    idx = inds[np.asarray(faces, dtype=int)]
    model = t.M(t.md.Mesh64(pts, idx.astype(np.uint64)))
    assert model.status() == t.md.Error.NoError and not model.is_empty(), (
        code,
        model.status(),
    )
    assert abs(model.volume() - body.Volume()) < 0.01 * body.Volume()
    return model


def inspect(code):
    c = CASES[1 if code in (1060, 3034) else 3]
    f, b, _ = frame(c)
    # Remove both original contacts, alignment guides, pressure pad and film.
    # Keep all other hardware. The original negative pad is not claimed reusable.
    holder = mesh(code)
    bounds = holder.bounding_box()
    results = []
    for deg in range(0, 360, 15):
        obj = shift(holder.rotate([180, 0, deg]), z=s.L.BOTTOM)
        failures = {}
        for part in hits({"holder": obj, **f, **b}):
            key, other, volume = part
            if key == "holder":
                failures[other] = volume
        results.append({"angle_deg": deg, "intersections_mm3": failures})
    return {
        "file_id": code,
        "study": c.id,
        "step_limits": bounds,
        "fits": sum(not r["intersections_mm3"] for r in results),
        "angles": results,
    }


if __name__ == "__main__":
    trial = []
    for code in HOLDERS:
        data = inspect(code)
        print(code, data["fits"], data["angles"][0], flush=True)
        trial.append(data)
    (HERE / "holders.json").write_text(json.dumps(rounded(trial), indent=2) + "\n")
