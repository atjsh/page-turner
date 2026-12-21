import itertools
import json
from pathlib import Path

import manifold3d as md
import numpy as np

out = Path(__file__).resolve().parents[2] / "out/review/dvd"
out.mkdir(exist_ok=True, parents=True)
M = md.Manifold
CS = md.CrossSection
solids = {}
texts = []
kicad = [
    """(kicad_pcb (version 20260206)(generator "pcbnew")(generator_version "10.0")
(general (thickness 1.6))(paper "A4")
(layers (0 "F.Cu" signal)(2 "B.Cu" signal)(1 "F.Mask" user)(3 "B.Mask" user)(5 "F.SilkS" user "F.Silkscreen")(7 "B.SilkS" user "B.Silkscreen")(13 "F.Paste" user)(25 "Edge.Cuts" user)(35 "F.Fab" user))
(setup (pad_to_mask_clearance 0))
"""
]


def mm(v):
    return round(v / 26.6, 5)


def xy(x, y):
    return f"{100 + mm(x)} {90 + mm(y)}"


def solid(name, obj, material, edge=0.34):
    assert obj.status() == md.Error.NoError and obj.volume() > 0, name
    geo = obj.to_mesh()
    solids[f"{name}|{material}|{edge}|v"] = geo.vert_properties[:, :3]
    solids[f"{name}|{material}|{edge}|f"] = geo.tri_verts


def rect(x, y, w, h, r=0):
    shape = CS.square([w - 2 * r, h - 2 * r], center=True)
    if r:
        shape = shape.offset(r, quality=20)
    return shape.translate([x, y])


def box(x, y, w, h, b, t, r=0):
    return rect(x, y, w, h, r).extrude(t - b).translate([0, 0, b])


def disk(x, y, r):
    return CS.circle(r, 48).translate([x, y])


def lines(name, material, specs, bottom, top):
    shapes = []
    for width, points in specs:
        for (x0, y0), (x1, y1) in itertools.pairwise(points):
            shapes.append(
                CS.batch_hull([disk(x0, y0, width / 2), disk(x1, y1, width / 2)])
            )
            if name == "Silk":
                kicad.append(
                    f'(gr_line (start {xy(x0, y0)})(end {xy(x1, y1)})(stroke (width {mm(width)})(type solid))(layer "F.SilkS"))'
                )
            else:
                kicad.append(
                    f'(segment (start {xy(x0, y0)})(end {xy(x1, y1)})(width {mm(width)})(layer "F.Cu")(net 0))'
                )
    shape = CS.batch_boolean(shapes, md.OpType.Add) - holes
    solid(name, shape.extrude(top - bottom).translate([0, 0, bottom]), material, 0.23)


def text(word, x, y, w, h, angle=0, z=1.75, kind="ink"):
    texts.append((word, x, y, w, h, angle, z, kind))
    if kind == "ink":
        kicad.append(
            f'(gr_text "{word}"(at {xy(x, y)} {angle})(layer "F.SilkS")(effects (font (size {mm(h)} {mm(w / len(word))})(thickness 0.127))))'
        )


def footprint(name, x, y, pads):
    h = f'(footprint "Study:{name}" (layer "F.Cu")(at {xy(x, y)}) (property "Reference" "{name}" (at 0 0 0)(layer "F.Fab")(hide yes)(effects (font (size .5 .5)(thickness .1))))'
    for i, (u, v, w, d) in enumerate(pads):
        h += f'(pad "{i + 1}" smd rect(at {mm(u - x)} {mm(v - y)})(size {mm(w)} {mm(d)})(layers "F.Cu" "F.Paste" "F.Mask"))'
    kicad.append(h + ")")


def lathe(x, y, profile):
    return CS([np.array(profile)]).revolve(64).translate([x, y, 0])


def make_board():
    global holes
    vias = [
        (16, 193),
        (10, 227),
        (51.8, 321.8),
        (183.4, 211.2),
        (207.5, 123),
        (222.8, 96),
        (277.6, 129.9),
        (425, 33.4),
        (426, 65.4),
        (421, 120),
        (427, 202),
        (432, 303),
    ]
    posts = [(250.4, 211.2), (291.5, 211.6)]
    holes = CS.batch_boolean([disk(x, y, 5.8) for x, y in vias + posts], md.OpType.Add)
    for j, (x, y) in enumerate(vias + posts):
        r = 10.8 if j < len(vias) else 15.3
        solid(
            f"V{j + 1} annulus",
            (disk(x, y, r) - disk(x, y, 5.6)).extrude(1.85).translate([0, 0, -0.55]),
            "tin",
        )
        solid(
            f"V{j + 1} wall",
            lathe(x, y, [(5.0, -14), (5.9, -14), (5.9, 1), (5.0, 1)]),
            "wall",
        )
        if j < len(vias):
            solid(
                f"Via insert {j}",
                lathe(
                    x,
                    y,
                    [
                        (0, -13),
                        (6.8, -13),
                        (6.8, 0.3),
                        (6.5, 1.44),
                        (2, 1.33),
                        (0, 1.35),
                    ],
                ),
                "wall",
            )
        kicad.append(
            f'(footprint "Study:Via{j}" (layer "F.Cu")(at {xy(x, y)})(pad "1" thru_hole circle (at 0 0)(size {mm(2 * r)} {mm(2 * r)})(drill {mm(11.6)})(layers "*.Cu" "*.Mask")))'
        )
    for j, (x, y) in enumerate(posts):
        solid(
            f"Through hole {j + 1}",
            lathe(
                x,
                y,
                [
                    (0, -16),
                    (5.4, -16),
                    (5.4, 0.96),
                    (14.8, 1.15),
                    (15.8, 2.2),
                    (15.5, 4.3),
                    (14.5, 6.4),
                    (12.5, 8.9),
                    (9, 10.7),
                    (4, 11.6),
                    (0, 11.6),
                ],
            ),
            "dome",
            0.32,
        )
        solid(
            f"Trimmed pin {j + 1}",
            box(x + 1.4, y + 0.4, 8.8, 6.6, 9, 12.3, 1.25),
            "tin",
        )
    solid(
        "Substrate",
        (rect(224, 192, 520, 520) - holes).extrude(42.56).translate([0, 0, -42.56]),
        "mask",
    )
    kicad.append(
        f'(gr_rect (start {xy(-36, -68)})(end {xy(484, 452)})(stroke(width 0.1)(type solid))(fill no)(layer "Edge.Cuts"))'
    )
    routes = []

    def route(w, *p):
        routes.append((w, p))

    for i in range(5):
        x = 31 + 11.94 * i
        y = 371 - 12.35 * i
        route(
            7.22,
            (x, 163),
            (x, 296 - 5 * i),
            (x + y - 296 + 5 * i, y),
            (285 + 6.22 * i, y),
            (333 + 6.22 * i, y + 48),
            (470, y + 48),
        )
    route(
        7.3,
        (187, 166),
        (213, 192),
        (213, 298),
        (224, 309),
        (314, 309),
        (362, 357),
        (467, 357),
    )
    route(15, (283, 151), (312, 151), (327, 166), (461, 166))
    route(6, (118, 159), (120, 167), (463, 167))
    route(6.25, (171, 177), (453, 177))
    route(11, (205, 206), (220, 206), (225, 211), (250, 211))
    route(6.8, (188, 187), (265, 187), (292, 211))
    route(13, (184, 308), (184, 280), (143, 239))
    route(16.1, (195, 210), (199, 210), (267, 278), (457, 278))
    route(
        22,
        (250, 211),
        (259, 211),
        (259, 235),
        (272, 247),
        (333, 247),
        (344, 257),
        (463, 257),
    )
    route(12, (290, 211), (303, 211), (309, 217), (462, 217))
    route(13, (277, 249), (286, 240), (372, 240))
    route(14, (432, 301), (435, 301), (435, 335), (464, 335))
    for i in range(8):
        route(
            6.6,
            (256, 4.2 + 10.68 * i),
            (308 - 5 * i, 4.2 + 10.68 * i),
            (336 - 5 * i, 32.2 + 10.68 * i),
            (458, 32.2 + 10.68 * i),
        )
    route(11, (242, 134), (242, 101), (278, 101), (278, 130), (353, 130))
    route(13, (272, 146), (330, 146), (351, 126))
    route(10, (381, 180), (383, 216), (406, 236), (463, 236))
    route(10, (429, -12), (426, 33), (426, 65), (414, 77), (401, 77))
    route(9, (430, 200), (411, 200), (406, 195))
    route(8, (208, 124), (208, 65))
    route(7, (10, 227), (10, 289))
    route(7, (134, 300), (131, 305), (106, 305))
    route(7, (-8, 356), (76, 440))
    route(7, (32, 352), (87, 407))
    route(6, (105, 132), (105, 221))
    route(18, (128, 215), (152, 231))
    route(15, (44, 325), (72, 343))
    route(9, (429, 251), (455, 270))
    lines("Copper beneath mask", "trace", routes, -0.1, 0.61)
    solid("Exposed square", box(241.75, 133.7, 31.5, 31.9, 0.32, 1.94, 1.35), "tin")
    for j in [0, 1]:
        solid(
            f"Joint on open pad {j + 1}",
            lathe(
                234 + j * 12.7, 120 + j * 1.4, [(0, 1), (5.2, 1.9), (4, 3.3), (0, 4.3)]
            ),
            "solder",
        )
    footprint("T1", 241.75, 133.7, [(241.75, 133.7, 31.5, 31.9)])
    marks = []

    def ink(*p):
        marks.append((4.77, p))

    ink((-10, 177), (199, 177))
    ink((283, -14), (283, 119))
    for y in [43, 82, 121, 160, 198, 234.8, 306]:
        x = 376.25 if y == 306 else 374.6
        ink(
            (x - 7, y - 17.6),
            (x - 39.4, y - 17.6),
            (x - 39.4, y + 17.6),
            (x - 7, y + 17.6),
        )
        ink(
            (x + 7, y - 17.6),
            (x + 40.7, y - 17.6),
            (x + 40.7, y + 17.6),
            (x + 7, y + 17.6),
        )
    for x, y in [(14, 274), (110, 259), (149, 259), (191, 258)]:
        ink((x - 18, y - 7), (x - 18, y - 39), (x + 18, y - 39), (x + 18, y - 7))
        ink((x - 18, y + 7), (x - 18, y + 39), (x + 18, y + 39), (x + 18, y + 7))
    ink((16, 332), (94, 332), (95, 368), (16, 368), (16, 332))
    ink((445, 5), (445, 52), (462, 52))
    ink((437, 96), (437, 125), (450, 137))
    for x in (67, 175):
        marks.append((8, [(x - 3, 189), (x, 180), (x + 3, 189), (x - 3, 189)]))
    lines("Silk", "ink", marks, 0.54, 1.73)
    for word, x, y, w, h, rot in [
        ("C74", 311, 58, 53, 23, 180),
        ("C76", 307, 94, 52, 23, 180),
        ("C77", 310, 126, 51, 22, 180),
        ("C69", 307, 159, 55, 23, 180),
        ("C56", 378, 345, 57, 24, 180),
        ("TP42", 135, 193, 68, 24, 180),
        ("TP41", 65, 208, 57, 24, 180),
        ("216", 214, 184, 63, 24, 180),
        ("C65", 119, 331, 55, 23, 90),
        ("R43", 157, 331, 54, 23, 90),
        ("R42", 190, 331, 55, 24, 90),
        ("TP13", 69, 263, 80, 22, 90),
        ("R24", 50, 385, 56, 22, 180),
        ("R23", 396, -11, 56, 24, 90),
        ("M1", 438, 94, 39, 22, 180),
        ("C68", 442, 231, 53, 22, 180),
        ("C60", 442, 255, 53, 22, 180),
    ]:
        text(word, x, y, w, h, rot)


def package():
    profile = CS(
        [np.array([[-28, -28], [225, -28], [225, 85], [193, 118], [-28, 118]])]
    )
    lower = profile.extrude(12).translate([0, 0, 7])
    top = profile.offset(-5).extrude(0.5).translate([0, 0, 40.5])
    compound = M.batch_hull([lower, top])
    dimple = lathe(
        169.8,
        65,
        [(0, 36), (3, 36), (6, 36.4), (9.8, 38), (10.5, 40.7), (10.5, 43), (0, 43)],
    )
    solid("Quad flat package", compound - dimple, "epoxy", 2.86)
    pads = []
    for side in [0, 1]:
        for j in range(20 if not side else 10):
            p = (187.1 if not side else 82.1) - 10.735 * j
            x, y = (p, 117.8) if not side else (224.0, p)
            curve = [
                (-2, 20),
                (4.4, 18.7),
                (7.3, 16.7),
                (8.7, 15.1),
                (9.2, 11.6),
                (10.2, 7.6),
                (11, 5.9),
                (13, 5.4),
                (29.7, 5.4),
                (30.1, 5.0),
                (30.1, 2.76),
                (12.5, 2.76),
                (9.8, 3.6),
                (8.1, 5.6),
                (7.1, 8.1),
                (6.7, 13.8),
                (5.3, 15.4),
                (-2, 17.2),
            ]
            lead = (
                CS([np.array(curve[::-1])])
                .extrude(5.85)
                .rotate([90, 0, 90])
                .translate([-2.925, 0, 0])
            )

            def orient(obj, x=x, y=y, side=side):
                return obj.rotate([0, 0, -90 * side]).translate([x, y, 0])

            pad = orient(box(0, 30, 7.3, 45, 0.12, 1.37, 0.48))
            pads.append(
                (
                    x + 30 * side,
                    y + 30 * (1 - side),
                    45 if side else 7.3,
                    7.3 if side else 45,
                )
            )
            solid(f"Pin {1 + side * 20 + j}", orient(lead), "lead", 0.54)
            solid(f"Land {1 + side * 20 + j}", pad, "tin", 0.2)
            weld = [
                (-3.85, 1),
                (-3.76, 2.4),
                (-3.46, 3.7),
                (-2.64, 4.56),
                (-1.29, 4.93),
                (0, 5.02),
                (1.29, 4.93),
                (2.64, 4.56),
                (3.46, 3.7),
                (3.76, 2.4),
                (3.85, 1),
            ]
            joint = (
                CS([np.array(weld[::-1])])
                .extrude(44)
                .rotate([90, 0, 0])
                .translate([0, 52.2, 0])
            )
            solid(f"Joint {1 + side * 20 + j}", orient(joint), "solder", 1.08)
    footprint("U1", 0, 0, pads)


def passive(ref, x, y, vert, mat, letters=""):
    def orient(obj):
        return obj.rotate([0, 0, vert * 90]).translate([x, y, 0])

    pads = []
    for s in [-1, 1]:
        pads.append(
            (
                x if vert else x + s * 23,
                y + s * 23 if vert else y,
                24 if vert else 21,
                21 if vert else 24,
            )
        )
        solid(
            ref + " Pad " + str(s),
            orient(box(23 * s, 0, 21, 24, 0.1, 1.61, 0.68)),
            "tin",
        )
        roll = [
            (13, 1.47),
            (33.6, 1.47),
            (33.3, 4.7),
            (31.2, 5.1),
            (29.3, 5.45),
            (27.6, 6.8),
            (25.4, 9.4),
            (24.2, 12.2),
            (23.7, 15.3),
            (21.9, 13.1),
            (20, 5.0),
            (13, 3.1),
        ]
        if ref == "R43":
            fillet = lathe(
                23 * s,
                0,
                [(0, 1.3), (11.2, 1.3), (11.0, 2.4), (9, 4.9), (4, 6.7), (0, 7.1)],
            )
        else:
            fillet = (
                CS([np.array(roll)])
                .extrude(21)
                .rotate([90, 0, 0])
                .translate([0, 10.5, 0])
                .rotate([0, 0, 180 * (s < 0)])
            )
            solid(
                ref + " Termination " + str(s),
                orient(box(19.2 * s, 0, 9.4, 21.1, 2.8, 16.2 if letters else 22, 0.85)),
                "nickel",
                1.87,
            )
        if ref == "R43":
            fillet = fillet.translate([2.6, 0, 0]) + lathe(
                22 * s, 4, [(0, 1.3), (10, 1.3), (9, 5.5), (5.4, 7.2), (0, 7.46)]
            )
        solid(ref + " Meniscus " + str(s), orient(fillet), "solder", 1.7)
    footprint(ref, x, y, pads)
    if ref == "R43":
        return
    solid(
        ref + " Body",
        orient(box(0, 0, 33, 20.7, 3.35, 15.78 if letters else 21.61, 1.1)),
        mat,
        1.4,
    )
    if letters:
        solid(
            ref + " Print face",
            orient(box(0, 0, 28.77, 18, 15.77, 16.2, 0.29)),
            "carbon",
        )
        text(letters, x, y, 24, 13, 90 * vert, 16.32, "print")


make_board()
package()
for j, (ref, y) in enumerate(
    [
        ("C74", 43),
        ("C76", 82),
        ("C77", 121),
        ("C69", 159),
        ("C68", 198.5),
        ("C60", 234),
        ("C56", 306),
    ]
):
    passive(
        ref,
        375 + [-0.4, -0.3, 0, 0.4, -0.1, -2, 1.2][j],
        y,
        0,
        "dark" if j < 3 else "ceramic",
    )
passive("C66", 14, 273, 1, "ceramic")
passive("C65", 110, 256, 1, "ceramic")
passive("R43", 147, 256, 1, "ceramic")
passive("R42", 190, 258, 1, "alumina", "104")
passive("R24", 52, 348, 0, "alumina", "183")
np.savez_compressed(out / "solids.npz", **solids)
(out / "print.json").write_text(json.dumps(texts, indent=2))
(out / "study.kicad_pcb").write_text("\n".join(kicad + [")"]))
print(len(solids) // 2, "solids")
