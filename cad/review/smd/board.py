import itertools
import subprocess
from pathlib import Path

out = Path(__file__).resolve().parents[2] / "out/review/smd"
pitch = 30.2 / 1.27
vias = [
    (109.6, -39),
    (89, 64),
    (20, 85),
    (58.5, 134),
    (-18, 130),
    (13, 164),
    (-140, -17),
]
passives = [
    ("C18", 119.2, 17.1, 0),
    ("R16", 162.4, 17.1, 0),
    ("R5", 205.6, 17.1, 0),
    ("R19", 111, 188, 1),
    ("C14", -11, 211, 1),
]
switches = [("Q2", 109, 120), ("Q1", 193, 120)]
labels = [
    ("C19R11C18", 14, -82, 0, 20, 20.5),
    ("U3", -13, 87, -90, 21, 20),
    ("Q2", 53, 97, -90, 20, 19),
    ("R19", 51, 186, -90, 20, 19),
    ("C14", 4, 175, -90, 20, 17),
]
lines = [
    [(-36, 56), (26, 56)],
    [(-118, -80), (-118, -5), (-156, 33)],
    [(-18, -67), (78, -67)],
    [(82, -37), (96, -37)],
    [(85, 69), (99, 69)],
]
tracks = [
    [(-72, -46), (-117, -46), (-141, -22), (-141, -17)],
    [(71, -45), (103, -45), (109, -39)],
    [(70, 45), (70, 58), (77, 65), (89, 65)],
    [(89, 65), (89, 95)],
    [(20, 85), (20, 63), (44, 39), (44, 14), (71, 14)],
    [(58, 134), (58, 123), (100, 123), (110, 133), (110, 150)],
    [(119, -5), (164, -5)],
    [(119, 40), (119, 57), (132, 70), (132, 92)],
    [(-18, 130), (-33, 145), (-33, 183)],
    [(13, 164), (28, 179), (28, 184)],
]


def vec(x, y):
    return f"{x / pitch:.6f} {y / pitch:.6f}"


def pos(x, y):
    return vec(x + 100 * pitch, y + 100 * pitch)


def print_board():
    out.mkdir(exist_ok=True, parents=True)
    s = [
        """(kicad_pcb (version 20260206) (generator "pcbnew")
    (general (thickness 1.6))
    (paper "A4")
    (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (13 "F.Paste" user)
    (5 "F.SilkS" user "F.Silkscreen") (7 "B.SilkS" user "B.Silkscreen")
    (1 "F.Mask" user) (3 "B.Mask" user) (25 "Edge.Cuts" user)
    (35 "F.Fab" user))
    (setup (pad_to_mask_clearance 0.04) (tenting (front no) (back no)))
    (gr_rect (start 90 91) (end 111 112) (stroke (width 0.05) (type default)) (fill no) (layer "Edge.Cuts"))"""
    ]

    def fp(n, typ, x, y, pads):
        s.append(
            f'(footprint "Optical:{typ}" (layer "F.Cu") (at {pos(x, y)}) (property "Reference" "{n}" (at 0 0) (layer "F.Fab") (hide yes) (effects (font (size 0.8 0.8) (thickness 0.1)))) (attr smd)'
        )
        for i, (a, b, w, h) in enumerate(pads):
            s.append(
                f'(pad "{i + 1}" smd roundrect (at {vec(a, b)}) (size {vec(w, h)}) (layers "F.Cu" "F.Paste" "F.Mask") (roundrect_rratio 0.07))'
            )
        s.append(")")

    def silk(points, width=3.2):
        for a, b in itertools.pairwise(points):
            s.append(
                f'(gr_line (start {pos(*a)}) (end {pos(*b)}) (stroke (width {width / pitch:.6f}) (type default)) (layer "F.SilkS"))'
            )

    def rect(x, y, w, h):
        a, b = x - w / 2, x + w / 2
        c, d = y - h / 2, y + h / 2
        silk([(a, c), (b, c), (b, d), (a, d), (a, c)], 3.63)

    fp(
        "U3",
        "SO8",
        0,
        0,
        [(i * 71, j * 30.2, 37, 14) for i in [-1, 1] for j in [-1.5, -0.5, 0.5, 1.5]],
    )
    for n, x, y, rot in passives:
        fp(
            n,
            "Chip",
            x,
            y,
            [(i * 23, 0, 20, 23) if rot else (0, i * 23, 23, 20) for i in [-1, 1]],
        )
        rect(x, y, 76 if rot else 37, 37 if rot else 76)
    for n, x, y in switches:
        fp(n, "SOT23", x, y, [(-22, -26, 15, 28), (22, -26, 15, 28), (0, 26, 15, 28)])
        rect(x, y, 79, 87)
    for el in lines:
        silk(el, 2.7)
    for txt, x, y, a, h, w in labels:
        s.append(
            f'(gr_text "{txt}" (at {pos(x, y)} {a}) (layer "F.SilkS") (effects (font (size {vec(h, w)}) (thickness 0.114))))'
        )
    for x, y in vias:
        s.append(
            f'(via (at {pos(x, y)}) (size 0.61) (drill 0.41) (layers "F.Cu" "B.Cu"))'
        )
    for path in tracks:
        for a, b in itertools.pairwise(path):
            s.append(
                f'(segment (start {pos(*a)}) (end {pos(*b)}) (width 0.23) (layer "F.Cu"))'
            )
    src = out / "study.kicad_pcb"
    src.write_text("\n".join(s + [")"]))
    subprocess.run(
        [
            "kicad-cli",
            "pcb",
            "export",
            "glb",
            "--force",
            "--user-origin",
            "100x100mm",
            "--include-pads",
            "--include-tracks",
            "--include-soldermask",
            "--include-silkscreen",
            "--cut-vias-in-body",
            "-o",
            out / "board.glb",
            src,
        ],
        check=True,
    )


if __name__ == "__main__":
    print_board()
