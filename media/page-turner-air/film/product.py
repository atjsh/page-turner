"""The keyboard, the camera and the page that sweeps past them."""

import csv
from math import cos, sin
from pathlib import Path

import bpy
import kit
from kit import UPRIGHT, add, keys, mm, world
from mathutils import Matrix, Vector
from motion import HEIGHT, ease, mix, moment
from timing import frames, mark

MODEL = Path(__file__).resolve().parents[3] / "hardware/page-turner-air/enclosure"


def track(start, stop):
    """Every frame between two marks, and one more at each end for the motion blur."""
    inside = frames(start, stop)
    for n in range(inside[0] - 1, inside[-1] + 2):
        yield n, moment(mark(min(max(n, inside[0]), inside[-1])))


def keyboard():
    """The enclosure model at its true size, standing on the origin."""
    with (MODEL / "dimensions.csv").open() as f:
        rows = list(csv.DictReader(f))
    bottom = min(float(row["Min Z"]) for row in rows)
    top = max(float(row["Max Z"]) for row in rows)
    assert abs(top - bottom - HEIGHT) < 0.01, "HEIGHT in motion.py is out of date"
    with bpy.data.libraries.load(str(MODEL / "page-turner-air.blend")) as (src, dst):
        dst.objects = src.objects
    body = add("Keyboard")
    body.rotation_mode = "QUATERNION"
    model = add("Model", parent=body, at=(0, 0, -bottom))
    model.scale = (0.001,) * 3
    for o in dst.objects:
        assert o["CAD name"] == o.name
        bpy.context.scene.collection.objects.link(o)
        o.parent = model
    # On white ground a true white would lose its edges, so the case is a shade darker.
    nylon = bpy.data.materials["White nylon"].node_tree.nodes["Principled BSDF"]
    nylon.inputs["Base Color"].default_value = kit.colour("d6d6d4")
    nylon.inputs["Roughness"].default_value = 0.48
    return body


def camera():
    data = bpy.data.cameras.new("Camera")
    data.sensor_width, data.sensor_fit = 36, "HORIZONTAL"
    data.clip_start, data.clip_end = 0.001, 9
    data.dof.use_dof, data.dof.aperture_blades = True, 9
    o = add("Camera", data)
    o.rotation_mode = "QUATERNION"
    bpy.context.scene.camera = o
    return o


def focus(m):
    """Distance in millimetres and f-number."""
    f, depth = m.f, -((m.body - m.eye) @ m.view)[2]
    if m.scene == "lift":
        return depth - 13, 41
    if m.scene == "canyon":
        ahead = 230 * m.depth / moment(235).depth
        return mix(ahead, depth, ease(266, 279, f)), 17
    if m.scene == "laptop":
        u = ease(382, 428, f)
        return mix(672, depth - 13, u), 98 - 57 * u
    u = ease(136, 151, f)
    page = max(100, min(960, depth + mix(50, 117, ease(47, 107, f))))
    return mix(page, depth - 4, u), 86 - 66 * u


def place(body, n, m):
    """Set the camera and the keyboard for one frame."""
    shot = bpy.context.scene.camera
    shot.location = world(m.eye)
    shot.rotation_quaternion = (UPRIGHT @ Matrix(m.view)).to_quaternion()
    body.location = world(m.body)
    turn = UPRIGHT @ Matrix(m.turn) @ UPRIGHT.transposed()
    body.rotation_quaternion = turn.to_quaternion()
    for o in (shot, body):
        keys(o, n, "location", "rotation_quaternion")
    lens = shot.data
    lens.lens = m.lens
    distance, lens.dof.aperture_fstop = focus(m)
    lens.dof.focus_distance = distance * 0.001
    keys(lens, n, "lens", "dof.focus_distance", "dof.aperture_fstop")
    for side, down in zip(("Left", "Right"), m.travel):
        for part in ("keycap", "switch stem"):
            o = bpy.data.objects[f"{side} {part}"]
            o.location.z = -down
            keys(o, n, "location")


def leaf(kind, start, stop, distance=lambda m: m.cover[2]):
    """A curved sheet in front of the camera. It covers the picture during a cut."""
    white = kind == "white"
    m = kit.material(kind + " leaf")
    stops = (
        [(0, "ffffff"), (0.84, "ffffff"), (1, "eaeaea")]
        if white
        else [
            (0, "902318"),
            (0.22, "ad3a19"),
            (0.55, "e78530"),
            (0.84, "ffb345"),
            (1, "ffe8af"),
        ]
    )
    tint = kit.ramp(m, kit.wash(m), stops)
    kit.surfaced(m, kit.emit(m, tint, 1.045 if white else 1))

    def shape(u, v):
        light = u if white else mix(0.42 + 0.42 * sin(u * 7 + v * 1.8), 1, u**7)
        x = (u - 0.5) * 1.58 + 0.14 * sin(4 * v + u)
        return x, (v - 0.5) * 1.24, 0.054 * cos(6 * u + v * 2), light

    o = kit.surface("Leaf", 86, 32, shape, m, bpy.context.scene.camera)
    o.visible_shadow = o.visible_diffuse = False
    o.visible_glossy = o.visible_transmission = False
    o.rotation_euler.z = -0.22
    inside = frames(start, stop)
    kit.show(o, inside[0], inside[-1])
    for n, at in track(start, stop):
        away = distance(at)
        width = away * 36 / at.lens
        o.location = mm((at.cover[1] * width * 1.7, 0, -away))
        o.scale = (width,) * 3
        keys(o, n, "location", "scale")


def moving_lamps():
    """A key lamp and a rim lamp that keep their place around the keyboard."""
    middle = (0, 0, 0)
    key = kit.lamp("Moving key", middle, (0, 0, 1), (232, 224), 0, "fffcf9", False)
    rim = kit.lamp("Moving rim", middle, (0, 0, 1), (140, 220), 0, "fffcf5")
    return [
        (key, Vector((-0.610, -0.279, 0.120)), 3.95),
        (rim, Vector((0.168, 0.125, 0.170)), 0.262),
    ]


def follow(lamps, body, n, level):
    centre = body.location
    for o, offset, watts in lamps:
        o.location = centre + body.rotation_quaternion @ offset
        kit.point_at(o, centre + Vector((0, 0, 0.010)))
        o.data.energy = watts * level
        keys(o, n, "location", "rotation_euler")
        keys(o.data, n, "energy")
