"""Build the 24 fps exterior film. Source CAD stays read-only."""

import argparse
import math
import sys
from pathlib import Path

import bpy
from mathutils import Matrix

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from film.timing import CUTS, END, TRAVEL, pose, selected
from render_gallery import FINISHES, ROOT, area, camera, light_scene, save, setup


def ease(t):
    x = min(1, max(0, t))
    return x * x * (3 - 2 * x)


def group(sc):
    # Use one light rig for three complete product assemblies.
    light_scene(sc, "clear")
    for i, variant in enumerate(("clear", "white", "beige")):
        if i == 0:
            items = [o for o in sc.objects if o.type == "MESH" and o.name != "Backdrop"]
        else:
            with bpy.data.libraries.load(str(ROOT / f"{variant}.blend")) as (
                src,
                dst,
            ):
                dst.objects = [name for name in src.objects if name != "Backdrop"]
            items = [ob for ob in dst.objects if ob and ob.type == "MESH"]
            for ob in items:
                sc.collection.objects.link(ob)
        assert len(items) == 65
        mat = Matrix.Translation(((i - 1) * 62, 0, 0)) @ Matrix.Rotation(
            math.radians(-21), 4, "Z"
        )
        for o in items:
            o.matrix_world = mat @ o.matrix_world
    # Broader lights keep highlights consistent across the lineup.
    floor = sc.objects["Backdrop"].active_material.node_tree
    factor = next(n for n in floor.nodes if n.type == "MATH")
    factor.inputs[1].default_value = 1.05
    for link in list(factor.inputs[1].links):
        floor.links.remove(link)
    area(sc, "Silk", (-60, 9, 175), 570000, 240, 85)
    area(sc, "Rim", (-201, -115, 80), 392000, 102, 40)
    area(sc, "Card", (140, 95, 42), 125000, 100, 94)
    area(sc, "Low edge", (108, -40, 15), 25000, 22, 23)
    area(sc, "Thumb fill", (-32, 135, 2), 21000, 175, 20)
    sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.24


def group_pose(sc, frame):
    if frame < 216:
        t = ease((frame - 96) / 119)
        camera(sc, 0, 51 - 25 * t, 204 + 4 * t, (0, 0, -0.4), 205)
    else:
        t = ease((frame - 384) / 71)
        camera(sc, 0, 26 + 10 * t, 198 + 20 * t, (0, 0, 0), 205)


def dark(sc, f):
    k = f // 32
    t = (f % 32) / 31
    a = ease((k + t) / 3)
    pos = 2 * ease(t) - 1
    sc.objects["Backdrop"].hide_render = True
    sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.002 + 0.045 * a
    sc.view_settings.exposure = -0.48 - 3.9 * (1 - ease(f / 20))
    area(sc, "Rim", (28 + 70 * pos, -70, 35), 79000, 61, 4)
    area(sc, "Silk", (-48, -20 + 26 * pos, 58), 33000, 7, 96)
    area(sc, "Low edge", (42, 3, -33), 17000, 4, 54)
    area(sc, "Card", (68, 58, 25), 6200 + 25000 * a, 50, 75)
    area(sc, "Thumb fill", (-35, 56, -27), 23000 * a, 76, 8)
    camera(
        sc,
        -48 + 20 * a,
        9 + 14 * a,
        24 + 75 * a,
        (-7 * (1 - a), 10 * (1 - a), 6.5 * (1 - a)),
        100,
    )


def closeup(sc, variant):
    # View from the unbroken rear edge, so -X is screen left.
    light_scene(sc, variant, rear=True)
    wide = variant == "white"
    camera(
        sc,
        -163 if not wide else -171,
        15 if not wide else 18,
        64 if not wide else 70,
        (0, 0, -1.1),
    )


def move_keys(sc, f):
    offsets = pose(f)
    moving = {}
    for i, name in enumerate(("Left plateau", "Right plateau")):
        for part in (name, f"Whale stem {i}"):
            moving[part] = offsets[i]
            sc.objects[part].location.z = offsets[i]
    bpy.context.view_layer.update()
    return moving


def verify(sc, start, end):
    rest = {o.name: o.matrix_world.copy() for o in sc.objects if o.type == "MESH"}
    for frame in range(start, end):
        moving = move_keys(sc, frame)
        for name, transform in rest.items():
            expected = Matrix.Translation((0, 0, moving.get(name, 0))) @ transform
            actual = sc.objects[name].matrix_world
            assert all(
                abs(a - b) < 1e-5
                for row, wanted in zip(actual, expected)
                for a, b in zip(row, wanted)
            ), (name, frame)
        assert min(moving.values()) >= -TRAVEL and max(moving.values()) == 0
    print("Verified transforms", start, end - 1, len(rest), "meshes", flush=True)


def produce(args):
    scene = None
    last = None
    for f in args.frames:
        dest = args.out / f"{f:04}.png"
        if dest.exists() and not args.overwrite:
            continue
        shot = "dark" if f < 96 else "group" if f < 216 or f >= 384 else "press"
        variant = (
            FINISHES[f // 32]
            if shot == "dark"
            else "clear"
            if shot == "group"
            else ("clear", "beige", "white")[(f - 216) // 56]
        )
        key = (shot, variant)
        if key != last:
            width, samples, threshold = args.width, args.samples, args.threshold
            if args.selected:
                width, samples, threshold = {
                    "dark": (1600, 10, 0.046),
                    "group": (1920, 12, 0.048),
                    "press": (1920, 24, 0.028),
                }[shot]
            scene = setup(variant, width, round(width * 9 / 16), samples, threshold)
            if shot == "group":
                group(scene)
            if shot == "press":
                closeup(scene, variant)
                i = (f - 216) // 56
                verify(scene, CUTS[i], CUTS[i + 1])
            last = key
        if shot == "dark":
            dark(scene, f)
        elif shot == "group":
            group_pose(scene, f)
        else:
            move_keys(scene, f)
        save(scene, dest)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("out", type=lambda s: Path(s).resolve())
    p.add_argument("--width", type=int, default=1920)
    p.add_argument("--samples", type=int, default=32)
    p.add_argument("--threshold", type=float, default=0.03)
    p.add_argument(
        "--selected",
        action="store_true",
        help="Use the published frame selection and sampling settings",
    )
    p.add_argument("--frames", type=int, nargs="+")
    p.add_argument("--overwrite", action="store_true")
    a = p.parse_args(sys.argv[sys.argv.index("--") + 1 :])
    a.frames = a.frames or (selected() if a.selected else range(END))
    produce(a)
