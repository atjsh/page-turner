from pathlib import Path
import math, subprocess
import manifold3d as md
import numpy as np

M, C = md.Manifold, md.CrossSection


def box(w, l, a, b, x=0, y=0, r=0):
    cs = C.square([w - 2 * r, l - 2 * r], True)
    if r:
        cs = cs.offset(r, quality=36)
    return cs.extrude(b - a).translate([x, y, a])


def cyl(d, a, b, x=0, y=0):
    return M.cylinder(b - a, d / 2, quality=48).translate([x, y, a])


def wrl(name, obj, col):
    assert obj.status() == md.Error.NoError and obj.volume() > 0, name
    mesh = obj.to_mesh()
    vs = "\n".join(
        "%.5f %.5f %.5f," % tuple(v[:3] / 2.54) for v in mesh.vert_properties
    )
    fs = "\n".join("%d,%d,%d,-1," % tuple(f) for f in mesh.tri_verts)
    Path("models").mkdir(exist_ok=True)
    Path("models/" + name + ".wrl").write_text(
        "#VRML V2.0 utf8\nShape { appearance Appearance { material Material { diffuseColor "
        + col
        + " specularColor 0.12 0.12 0.12 shininess 0.27 } } geometry IndexedFaceSet { creaseAngle 0.38 coord Coordinate { point [\n"
        + vs
        + "\n] } coordIndex [\n"
        + fs
        + "\n] } }\n"
    )


def board(file, items):
    dir = "${KIPRJMOD}"
    s = '(kicad_pcb (version 20241229) (generator "pcbnew") (general (thickness 0.10)) (paper "A4") (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (1 "F.Mask" user) (3 "B.Mask" user) (25 "Edge.Cuts" user))\n'
    s += '(footprint "Study:Clearance_only" (layer "F.Cu") (at 100 100) (attr exclude_from_pos_files exclude_from_bom)\n'
    for n, z in items:
        s += f'(model "{dir}/models/{n}.wrl" (offset (xyz 0 0 {z})) (scale (xyz 1 1 1)) (rotate (xyz 0 0 0)))\n'
    Path(file).write_text(
        s
        + ')(gr_rect (start 99.9 99.9) (end 100.1 100.1) (stroke (width 0.02) (type default)) (fill no) (layer "Edge.Cuts")))\n'
    )


def render(file, out, side="front", rot="0,0,0", zoom=1.05, w=1080, h=648):
    subprocess.run(
        [
            "kicad-cli",
            "pcb",
            "render",
            "--side",
            side,
            "--rotate=" + rot,
            "--zoom",
            str(zoom),
            "--width",
            str(w),
            "--height",
            str(h),
            "--light-top",
            "0.22",
            "--light-camera",
            "0.22",
            "--light-side",
            "0.36",
            "--background",
            "transparent",
            "-o",
            str(out),
            str(file),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
    )


def cross(a, b, slop=0):
    return box(4.05 + slop, 1.3 + slop, a, b) + box(1.3 + slop, 4.05 + slop, a, b)


def shift(o, x=0, y=0, z=0):
    return o.translate([x, y, z])


def drop(o, d):
    return shift(o, z=-d)


socket = cyl(5.28, 6, 9.7) - (box(6, 1.43, 5.9, 8.61) + box(1.43, 6, 5.9, 8.61))
