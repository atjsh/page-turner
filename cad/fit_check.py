import csv
import os
from pathlib import Path
from single import ROOT, L, build, a, shift, np, dz, guide

outdir = Path(os.environ.get("FIT_OUT", ROOT / "pcb/out/fit"))
outdir.mkdir(parents=True, exist_ok=True)
objs = {n: s for n, (s, _) in build("squircle").items()}
upper, tray = objs["Sleeve"], objs["Collar"]
sx0, home, fork_width, P, offset = a.sx0, a.home, a.fork_width, a.P, a.offset


def paddle(x):
    return shift(a.paddle(x), z=dz)


def lever_at(x, width):
    return shift(a.lever_at(x, width), y=L.SLIDE[1] - a.origin, z=dz)


def wall(part, origin, axis):
    """Chord of the material containing origin. Avoid grazing rounded edges."""
    direction = np.eye(3)[axis]
    sides = [part.ray_cast(origin, origin + sign * 50 * direction) for sign in (-1, 1)]
    assert all(
        side and side[0].normal[axis] * sign > 0.84
        for sign, side in zip((-1, 1), sides)
    ), (origin, axis, sides)
    return sides[1][0].position[axis] - sides[0][0].position[axis]


rows = []


def section(part, feature, origin, axis):
    value = wall(objs[part], np.array(origin), axis)
    rows.append(
        [
            part,
            feature,
            *origin,
            "xyz"[axis],
            round(value, 4),
            "review" if value < 1 - 1e-6 else ">=1",
        ]
    )
    return value


for name, sign in [("Left plateau", -1), ("Right plateau", 1)]:
    section(name, "socket quadrant", (sign * P + 1.15, 1.2, 6), 1)
    section(name, "socket quadrant", (sign * P + 1.15, 1.2, 6), 0)
    section(name, "long skirt", (sign * 21.5, 0, 4), 0)
    section(name, "end skirt", (sign * 11, 17.7, 4), 1)
section("Switch plate", "web", (0, 0, 0.4), 2)
section("Switch plate", "end web", (17.5, 0, 0.4), 0)
section("Sleeve", "upper side", (19, 0, 0), 0)
section("Sleeve", "upper rear", (0, -14, 0), 1)
section("Collar", "rear plane", (0, -17, -7), 1)
section("Base", "cell floor", (0, 0, -9), 2)
slider = "Slider"
for dx in (-1.25, 1.25):
    for z in (-5.8, -5.3, -4.8):
        assert section(slider, "fork tine", (home + dx, 15.7, z + dz), 1) >= 1
for y in (16.30, 16.8, 17.5, 17.98):
    assert section(slider, "neck", (home + offset, y, guide), 2) >= 1
assert section(slider, "lower bridge", (home, 15.8, -7 + dz), 2) >= 1
for z in (-5.8, -5.3, -4.8):
    assert not objs[slider].ray_cast((home, 14.9, z + dz), (home, 16.7, z + dz))
with open(outdir / "sections.csv", "w") as out:
    writer = csv.writer(out)
    writer.writerow(
        ["part", "feature", "x", "y", "z", "axis", "chord mm", "nominal screen"]
    )
    writer.writerows(rows)
print("sections", len(rows), "under 1 mm", sum(row[-1] == "review" for row in rows))

part = paddle(sx0)
results = []
for width in (1.30, 1.32):
    play = (fork_width - width) / 2
    for sign in (-1, 1):
        contact = lever_at(sx0 + sign * play, width)
        assert (part ^ contact).volume() < 1e-6
        assert (part ^ shift(contact, x=sign * 0.01)).volume() > 1e-4
        for half in (0.75, 0.85):
            for error in (0.0, -0.17, 0.17):
                end = sign * half + error
                pad = end + sign * play
                gap = paddle(sx0 + pad).min_gap(upper + tray, 2)
                interference = (paddle(sx0 + pad) ^ (upper + tray)).volume()
                results.append(
                    [
                        width,
                        sign,
                        half,
                        error,
                        round(pad, 4),
                        round(gap, 4),
                        round(interference, 6),
                        abs(pad) <= a.slider_travel,
                    ]
                )
        for offset_x in np.linspace(-play, play, 13):
            assert (part ^ lever_at(sx0 + offset_x, width)).volume() < 1e-6
with open(outdir / "detents.csv", "w") as out:
    writer = csv.writer(out)
    writer.writerow(
        [
            "lever mm",
            "direction",
            "half stroke",
            "offset",
            "pad stop",
            "shell gap",
            "overlap mm3",
            "within study range",
        ]
    )
    writer.writerows(results)
print(
    "minimum gap",
    min(r[5] for r in results),
    "peak overlap",
    max(r[6] for r in results),
)
print(
    "detent scenarios",
    len(results),
    "outside study travel",
    sum(not row[-1] for row in results),
)

with open(outdir / "wall-rays.csv", "w") as out:
    recorder = csv.writer(out)
    recorder.writerow(["part", "x", "y", "z", "opposite surface mm", "below target"])
    for name in dict.fromkeys(row[0] for row in rows):
        part = objs[name]
        mesh = part.to_mesh64()
        faces = mesh.vert_properties[:, :3][mesh.tri_verts]
        normals = np.cross(faces[:, 1] - faces[:, 0], faces[:, 2] - faces[:, 0])
        normals /= np.linalg.norm(normals, axis=1)[:, None]
        spans = []
        for center, normal in zip(faces.mean(axis=1), normals):
            hits = part.ray_cast(center - normal * 1e-5, center - 4 * normal)
            if not hits or np.dot(hits[0].normal, normal) >= -0.96:
                continue
            distance = np.linalg.norm(center - hits[0].position)
            spans.append(distance)
            recorder.writerow(
                [name, *np.round(center, 4), round(distance, 4), distance < 0.9999]
            )
        print(name, len(spans), "normal probes, minimum", round(min(spans), 4))
        assert min(spans) >= 0.8, name
        if name == slider:
            assert min(spans) >= 1

for dx in (-a.slider_travel, 0, a.slider_travel):
    for sign in (-1, 1):
        displaced = shift(paddle(sx0 + dx), y=sign * 0.65)
        assert (displaced ^ (upper + tray)).volume() > 0.001

for row in results:
    if not row[-1] or row[5] <= 0.20 or row[6] > 0:
        raise ValueError(f"Slider detent outside fit limits: {row}")
