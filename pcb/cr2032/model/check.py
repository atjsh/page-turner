"""Check the measured detailed model against the H4 PCB, captive geometry and parts list."""

import csv
import hashlib
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "boards"))
import interface


def main():
    manifest = json.loads((HERE / "assembly.json").read_text())
    name = (HERE / "variant.txt").read_text().strip()
    assert name == manifest["variant"] == "H4"
    path = interface.board(name)
    assert hashlib.sha256(path.read_bytes()).hexdigest() == manifest["board_digest"]
    poses = interface.positions(name)
    with (HERE / "dimensions.csv").open() as f:
        rows = list(csv.reader(f))[1:]
    data = {k: list(map(float, v)) for k, *v in rows}
    assert len(rows) == len(data) == 91
    with (HERE / "bom.csv").open() as f:
        bom = {r["Reference"]: r for r in csv.DictReader(f)}
    mounted = {k for k, r in bom.items() if r["Process"] in ("manual", "factory")}
    assert (
        mounted == {k for k in poses if not k.startswith("TP")} and len(mounted) == 45
    )
    assert [int(bom[k]["Qty"]) for k in ("Cell", "Split retainer", "Screw", "Nut")] == [
        1,
        2,
        2,
        2,
    ]
    # Nominal body center relative to the footprint origin, using assembled axes.
    models = {
        "SW1": ("Whale stem 1", 0, 0),
        "SW2": ("Whale stem 0", 0, 0),
        "U1": ("ISP1807 package", 0, 0),
        "J1": ("USB", 0, 3.425),
        "SW3": ("SW3", 0, 0.63),
        "BT1": ("BT1", 0.527, 0.3091),
    }
    for ref in sorted(mounted):
        x, y, theta = poses[ref]
        part, dx, dy = models.get(ref, (ref, 0, 0))
        assert theta == (30 if ref == "BT1" else 0)
        _, _, _, left, front, _, right, back, _ = data[part]
        assert (
            math.dist(((left + right) / 2, (front + back) / 2), (x + dx, y + dy))
            <= 0.02
        ), ref
    for i, (x, y) in enumerate(interface.SCREWS):
        for part in ("M2 x 6 PH0", "M2 nut", "Retainer"):
            _, _, _, left, front, _, right, back, _ = data[f"{part} {i}"]
            assert math.dist((x, y), ((left + right) / 2, (front + back) / 2)) < 0.004
    assert data["Positive case"][:2] == [20, 20]
    assert math.isclose(data["Negative terminal"][-1] - data["Positive case"][5], 3.2)
    assert data["Left plateau"][:2] == data["Right plateau"][:2] == [21.4, 37.5]
    assert data["Core"][:2] == [37.6, 31.92]
    assert data["Slider"][7] == 20.4 and data["USB"][7] == interface.PORT
    assert data["Pressure pad"][2] == 0.625
    print(
        f"{name} passed. 91 measured parts, 45 footprint centers and both captive stacks."
    )


if __name__ == "__main__":
    main()
