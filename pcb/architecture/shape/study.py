"""Envelope and motion study. Coordinates match cad/single.py in mm."""

import argparse
import csv
import json
import math
import sys
from dataclasses import dataclass
from functools import cache
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WORK = ROOT / "var/architecture/shape"
sys.path.insert(0, str(ROOT / "cad"))
import single as s
import widecap as key
from scene import M, box, cyl, md, shift

a = s.a
HOLD = 3.05
LABELS = ["Original", "Half", "Full"]
# Total height includes the feet. Depth excludes slider projection.
BODIES = [
    (row["id"], row["label"], row["width"], row["depth"], row["height"])
    for row in json.loads((HERE / "cases.json").read_text())
]


@dataclass(frozen=True)
class Case:
    body: str
    title: str
    w: float
    d: float
    h: float
    pad: int

    @property
    def id(self):
        return self.body + "-" + LABELS[self.pad].lower()

    @property
    def dx(self):
        return (self.w - 44) / 2

    @property
    def dy(self):
        return (self.d - 36.5) / 2

    @property
    def dh(self):
        return self.h - 20.8

    @property
    def pad_x(self):
        return self.dx * self.pad / 2

    @property
    def pad_y(self):
        return self.dy * self.pad / 2


def variants():
    for row in BODIES:
        for pad in [0] if row[2:4] == (44.0, 36.5) else [0, 1, 2]:
            yield Case(*row, pad)


@cache
def face(dx, dy):
    """Rebuild widecap.raised with a normalized lateral dish and outboard growth.
    The inside pad edge, shoulder transition and socket datum are unchanged.
    """
    points, faces = [], []
    levels = [
        (-0.06, 0),
        (0.10, 0.12),
        (0.28, 0.18),
        (3.03, 0.32),
        (3.175, 0.35),
        (3.298, 0.43),
        (3.375, 0.55),
        (3.40, 0.69),
    ]
    for i, (z, shrink) in enumerate(levels):
        r = 2.48 - shrink
        ro = 7.8 - 1.9 - shrink
        top = 18.25 + dy - 1.9 - shrink
        half = [
            (-4.66 + r * math.cos(t), top - r + r * math.sin(t))
            for t in np.linspace(0, math.pi / 2, 16)
        ]
        half.extend((x, top) for x in np.linspace(-4.66, -14.2 - dx, 21)[1:-1])
        half.extend(
            (-14.2 - dx + ro * math.cos(t), 10.45 + dy + ro * math.sin(t))
            for t in np.linspace(math.pi / 2, math.pi, 16)
        )
        ring = half + [(x, -y) for x, y in reversed(half)]
        m = len(ring)
        for x, y in ring:
            u = (x + 11.14 + dx / 2) * (8.96 - shrink) / (8.96 - shrink + dx / 2)
            h = (
                key.Z
                + z
                + key.lift * np.clip((2.89 - z) / 2.56, 0, 1)
                + (u * u / 232 - 0.275) * np.clip((z - 0.33) / 2.56, 0, 1)
            )
            points.append([x, y, h])
        if i:
            for j in range(m):
                p = (i - 1) * m + j
                q = (i - 1) * m + (j + 1) % m
                faces.extend([[p, q, q + m], [p, q + m, p + m]])
    for offset, sign in ((0, -1), ((len(levels) - 1) * m, 1)):
        for j in range(m // 2 - 1):
            p = offset + j
            q = offset + m - 1 - j
            faces.extend([[p, p + 1, q][::sign], [p + 1, q - 1, q][::sign]])
    return M(md.Mesh64(np.asarray(points), np.asarray(faces, dtype=np.uint64)))


@cache
def skirt(dx, dy):
    # Extend the straight portions of the shoulder and leave the corner radii alone.
    rings = []
    for z, d, r in [
        (4.45 - key.SKIRT_DROP, 0.14, 0.65),
        (4.49 - key.SKIRT_DROP, 0.04, 0.68),
        (4.59 - key.SKIRT_DROP, 0, 0.72),
        (10.4 + key.lift, 0, 0.72),
        (10.525 + key.lift, 0.034, 0.7),
        (10.618 + key.lift, 0.125, 0.64),
        (10.65 + key.lift, 0.25, 0.52),
    ]:
        ring = np.asarray(key.prof(z - key.DZ, d, r))
        ring[24:72, 0] -= dx
        ring[:48, 1] += dy
        ring[48:, 1] -= dy
        rings.append(ring)
    return M.hull_points(np.concatenate(rings))


@cache
def cap(dx, dy, px, py, extend=True):
    outside = skirt(dx, dy) + face(px, py)
    inner = box(41.84 + 2 * dx, 34.34 + 2 * dy, 1, key.Z + key.lift - 1.04, r=6.72)
    body = outside - (inner + key.pocket)
    body += shift(key.socket + cyl(6.8, 9.6, 10.4), -key.P)
    body = shift(body, z=-a.D)
    # Move the USB relief to track the sleeve. Stem and spring geometry remain fixed.
    body -= box(26.5 + (2 * dx if extend else 0), 1.5, -1, 4.8, 0, 16.65 + dy, r=0.48)
    for x in (-3.59, 3.59):
        body -= box(2.06, 16.4, 5.4, 7.15, x, r=0.95)
    return body


@cache
def shell(dx, dy, dh):
    """Closed exterior study solid. No battery pocket or fastener seats."""
    levels = []
    for t in np.linspace(0, 1, 35):
        inset = 3.55 * (1 - (1 - (1 - t) ** 3.3) ** (1 / 3.3))
        levels.append((s.base - dh + 6.65 * t, inset))
    points = []
    for z, inset in levels + [(-2.77, 0), (-2.60, 0.06), (-2.55, 0.22)]:
        for j, (sx, sy) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
            for theta in np.linspace(j * math.pi / 2, (j + 1) * math.pi / 2, 46):
                v = np.array([math.cos(theta), math.sin(theta)])
                v *= (7.8 - inset) / np.linalg.norm(v, ord=3.65)
                points.append([sx * (14.2 + dx) + v[0], sy * (10.45 + dy) + v[1], z])
    grip = M.hull_points(np.asarray(points))
    collar = box(40.1 + 2 * dx, 33.4 + 2 * dy, -3.6, 2.245, r=5.58)
    collar = M.batch_hull([collar, box(13.2, 1.35, -3.6, 2.245, 0, 16.33 + dy, r=0.50)])
    solid = grip + collar
    solid -= box(46 + 2 * dx, 5, s.L.TOP, 5, 0, 19.02 + dy)
    solid -= box(36.8 + 2 * dx, 25.4 + 2 * dy, -1.2, 6, r=4.02)
    solid -= box(38.2 + 2 * dx, 30.4 + 2 * dy, s.guide, -1.2, r=3.62)
    solid -= box(11.35, 4.0, s.guide, -1.2, 0, 14.17 + dy, r=0.55)
    solid -= box(38.2 + 2 * dx, 30.4 + 2 * dy, s.split - dh, -3.6, r=4.4)
    solid -= box(9.55, 7.5, -7.24, -3.3, 0, s.L.PORT - 3.53 + dy, r=0.15)
    solid -= a.capsule(9.10, 3.45, 4, 0, 17.65 + dy, s.z)
    solid -= box(13.05, 3.8, -7.48, -3.46, 11.65, 14.67 + dy, r=0.26)
    solid -= box(1.3, 1.66, -7.48, -3.46, 5.06, 15.84 + dy, r=0.17)
    solid -= a.capsule(8.71, 2.94, 3, 12, 19.1 + dy, s.z)
    solid -= a.capsule(a.guideW, a.guideH, 4, 12, 17.45 + dy, s.guide)
    return solid


@cache
def hardware(dy):
    parts = {
        "Plate": (a.objs["Switch plate"], "ivory"),
        "Slider": (shift(a.paddle(a.home), y=dy, z=s.dz), "satin"),
    }
    for name, mat in (
        ("USB", "metal"),
        ("USB tongue", "black"),
        ("USB contacts", "gold"),
    ):
        parts[name] = (shift(a.objs[name], y=dy + s.L.PORT - a.mouth, z=s.dz), mat)
    switches = s.hardware.switch()
    for i, x in enumerate((-key.P, key.P)):
        for name, mat in [
            ("Blue base", "blue"),
            ("Clear lid", "lid"),
            ("Brown plunger", "stem"),
        ]:
            parts[f"{name} {i}"] = (
                shift(switches[name].rotate([0, 0, i * 180]), x, z=s.L.TOP),
                mat,
            )
    return parts


def model(case):
    parts = hardware(case.dy).copy()
    parts["Body"] = (shell(case.dx, case.dy, case.dh), "ivory")
    c = cap(case.dx, case.dy, case.pad_x, case.pad_y)
    if case.body != "rev-c":
        # A moving inner lip blocks the oblique sightline into the raised
        # key. Both lips enter a through opening between the switch holes.
        c += box(0.90, 22.0, 3.16, 7.0, -1.05, 0, r=0.14)
        c += box(0.90, 27.6, 6.27, 7.05, -1.05, 0, r=0.12)
        plate = parts["Plate"][0] + box(5.7, 24.9, -0.2, 1, 0, r=0.21)
        plate -= box(3.9, 22.8, -1, 5, 0, 0, r=0.16)
        # Four short plate ribs screen the corners of the switch housings.
        for x in (-5, 5):
            for y in (-8.12, 8.12):
                plate += box(6, 0.85, 0.75, 2.98, x, y, r=0.10)
        parts["Plate"] = (plate, "ivory")
    parts["Cap 0"] = (c, "ivory")
    parts["Cap 1"] = (c.mirror([1, 0, 0]), "ivory")
    for i, sign in enumerate((-1, 1)):
        parts[f"Foot {i}"] = (
            box(
                1.78,
                12,
                -10.05 - case.dh,
                s.base - case.dh,
                sign * (16 + case.dx),
                0,
                r=0.84,
            ),
            "rubber",
        )
    for name, (obj, _) in parts.items():
        if obj.status() != md.Error.NoError or obj.is_empty():
            raise ValueError(f"{case.id} invalid {name}")
    return parts


def meshes(case, parts):
    data = {}
    for name, (obj, material) in parts.items():
        mesh = obj.to_mesh()
        data[f"{name}|{material}|v"] = mesh.vert_properties[:, :3]
        data[f"{name}|{material}|f"] = mesh.tri_verts
    np.savez(WORK / f"{case.id}.npz", **data)


def plug(dy, dz=0):
    """Same external 12 × 6.5 mm cable gauge as validation/mechanical.py."""
    port = s.L.PORT + dy
    return a.capsule(8.30, 2.48, 2.05, 0, port + 1.025, s.z + dz) + a.capsule(
        12, 6.5, 18, 0, port + 11.05, s.z + dz
    )


def united(items):
    return M.batch_boolean(list(items), md.OpType.Add)


@cache
def controls(dx, dy, dh):
    body = shell(dx, dy, dh)
    hw = hardware(dy)
    slide = hw["Slider"][0]
    shield = hw["USB"][0]
    track = body + plug(dy) + s.blank()
    travel = min(
        shift(slide, x=s.shaft + x - a.home).min_gap(track, 0.7)
        for x in np.linspace(-a.slider_travel, a.slider_travel, 55)
    )
    wall = body + slide
    gaps = []
    for dz in (-0.24, 0, 0.24):
        cable = plug(dy, dz)
        for y in np.linspace(0, 2, 41):
            gaps.append(shift(cable, y=y).min_gap(wall, 0.7))
        gaps.append(shift(shield, z=dz).min_gap(wall, 0.7))
    return travel, min(gaps)


def poses(case, parts):
    # This envelope check uses Rev C switch housings, the plate, a planar
    # PCB top at the key datums, shell, slider, connector and plug gauge.
    fixed = united(
        [s.blank(), plug(case.dy)]
        + [
            parts[k][0]
            for k in ("Plate", "Clear lid 0", "Clear lid 1", "Body", "Slider", "USB")
        ]
    )
    caps = [parts[f"Cap {i}"][0] for i in (0, 1)]
    pivot = 8.6 - a.D

    def place(i, depth, angle):
        if angle is None:
            return shift(caps[i], z=-depth)
        x = (2 * i - 1) * key.P
        tilted = (
            shift(caps[i], -x, z=-pivot)
            .rotate([0, 0, -angle])
            .rotate([3, 0, 0])
            .rotate([0, 0, angle])
        )
        return shift(tilted, x, z=pivot - depth)

    def sample(depth, angle):
        left = place(1, depth, None if angle is None else angle + 180)
        right = place(0, depth, angle)
        gap = min(left.min_gap(fixed, 0.35), right.min_gap(fixed, 0.35))
        seam = left.bounding_box()[0] - right.bounding_box()[3]
        single = min(
            caps[1].bounding_box()[0] - right.bounding_box()[3],
            left.bounding_box()[0] - caps[0].bounding_box()[3],
        )
        return (depth, angle, gap, seam, single)

    rows = [sample(d, None) for d in np.linspace(0, HOLD, 62)]
    for d in (0, 1.4, 2.8, HOLD):
        for theta in range(0, 360, 5):
            rows.append(sample(d, theta))
    worst = min(rows[62:], key=lambda row: min(row[2:]))
    for angle in np.linspace(worst[1] - 5, worst[1] + 5, 21):
        for d in np.linspace(max(worst[0] - 0.05, 0), min(worst[0] + 0.05, HOLD), 4):
            rows.append(sample(d, angle))
    return rows


def screen(case, parts):
    from visibility import visibility

    c = parts["Cap 0"][0]
    plate = parts["Plate"][0]
    body = parts["Body"][0]
    # Catch geometry regressions before sampling movement.
    assert all(len(obj.decompose()) == 1 for obj in (c, plate, body))
    for obstacle in (
        "Body",
        "Clear lid 0",
        "Clear lid 1",
        "Blue base 0",
        "Blue base 1",
    ):
        assert (plate ^ parts[obstacle][0]).volume() < 0.0001
    b = np.array(c.bounding_box())
    f = np.array(body.bounding_box())
    assert np.allclose(b[0:2], f[0:2], atol=1e-5)
    assert abs(b[3] + 0.6) < 1.0e-6
    assert abs(b[4] - case.d / 2) < 1.0e-6
    assert abs(b[5] + 10.05 + case.dh - case.h) < 0.001
    assert abs(parts["Slider"][0].bounding_box()[4] - (case.d / 2 + 1.65)) < 0.001

    if case.body == "rev-c":
        old = s.cap_relief(a.padC)
        assert max((c - old).volume(), (old - c).volume()) < 1e-5

    rows = poses(case, parts)
    with (WORK / (case.id + "-travel.csv")).open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            ["travel_mm", "tilt_axis_deg", "fixed_mm", "pair_gap_mm", "single_gap_mm"]
        )
        writer.writerows(rows)
    travel, axis, clearance, *_ = min(rows, key=lambda row: row[2])
    slider, usb = controls(case.dx, case.dy, case.dh)
    seen = visibility(parts)
    seam = min(r[3] for r in rows)
    single = min(r[4] for r in rows)
    status = (
        "clear"
        if min(clearance, slider, usb, seam, single) > 1.0e-6 and not max(seen)
        else "review"
    )
    # Measure lateral reach to the outside of the raised finger pad where
    # it meets the flat shoulder, with the same socket center for every width.
    result = {
        "case": case.id,
        "status": status,
        "width_mm": case.w,
        "depth_mm": case.d,
        "height_mm": case.h,
        "over_slider_mm": case.d + 1.65,
        "pad_fraction": case.pad / 2,
        "outer_shoulder_mm": 1.9 + case.dx - case.pad_x,
        "pad_root_reach_mm": 20.1 + case.pad_x - key.P,
        "skirt_reach_mm": case.w / 2 - key.P,
        "cap_volume_mm3": c.volume(),
        "plate_volume_mm3": plate.volume(),
        "poses": len(rows),
        "fixed_mm": clearance,
        "at_depth_mm": travel,
        "at_axis_deg": axis,
        "opposing_mm": seam,
        "single_mm": single,
        "slider_mm": slider,
        "usb_mm": usb,
        "rest_corner_mm2": seen[9] / 400,
        "left_corner_mm2": seen[10] / 400,
        "right_corner_mm2": seen[11] / 400,
        "worst_square_view_mm2": max(seen[:9]) / 400,
    }
    return {
        k: round(float(v), 6) if isinstance(v, (float, np.floating)) else v
        for k, v in result.items()
    }


def regression():
    # The old relief ends too early on the widest shell. Check a known
    # collision against the same pose with the extended recess.
    case = next(c for c in variants() if c.body == "golden" and c.pad == 2)
    body = shell(case.dx, case.dy, case.dh)
    results = []
    for extend in (False, True):
        right = cap(case.dx, case.dy, case.pad_x, case.pad_y, extend).mirror([1, 0, 0])
        tilted = shift(
            shift(right, -key.P, z=-7.4).rotate([-3, 0, 0]), key.P, z=7.4 - 2.8
        )
        results.append(tilted.min_gap(body, 0.35))
    print("Old and extended relief at 2.8 mm and 3 degrees", results)
    assert results[0] < 1e-6 and results[1] > 0.08


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mesh-only", action="store_true")
    args = parser.parse_args()
    WORK.mkdir(parents=True, exist_ok=True)
    if not args.mesh_only:
        regression()
    results = []
    for case in variants():
        parts = model(case)
        meshes(case, parts)
        if not args.mesh_only:
            row = screen(case, parts)
            print(
                case.id,
                row["status"],
                row["fixed_mm"],
                row["left_corner_mm2"],
                flush=True,
            )
            results.append(row)
    if results:
        with (HERE / "results.csv").open("w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(results[0]), lineterminator="\n")
            writer.writeheader()
            writer.writerows(results)
        assert (
            results[0]["left_corner_mm2"] > 0
            and abs(results[0]["fixed_mm"] - 0.093) < 0.0001
        )
        if any(r["status"] != "clear" for r in results[1:]):
            raise SystemExit("Review blocked variants in results.csv")


if __name__ == "__main__":
    main()
