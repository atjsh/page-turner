"""Single-board fit study. Run from the repository root. All dimensions in mm."""

import sys, csv, subprocess
from pathlib import Path
from itertools import combinations
import os
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "pcb"))
import layout as L
import assembly as a
import hardware
from scene import box, cyl, shift, M, md, np, math, render, wrl

out = ROOT / "pcb" / "views"
base = -9.70
split = -8.50
dz = L.BOTTOM + 4.445
px, py = L.SLIDE
rx, ry = L.RADIO
z = L.AXIS
guide = a.guideZ + dz
shaft = a.sx0
rim = 16.7
support_gap = 0.55
supports = [(-17.75, -9.6), (-17.75, 4.7), (17.75, -6.95), (17.75, 4.8)]
colors = dict(
    steel=".52 .54 .56",
    satin=".86 .83 .74",
    ivory=".84 .78 .67",
    pcb=".08 .29 .23",
    amber=".86 .55 .16",
    deepblue=".12 .25 .37",
    clear=".74 .80 .82",
    gold=".88 .63 .21",
    metal=".53 .55 .56",
    ic=".10 .12 .15",
    nickel=".64 .66 .67",
    rubber=".18 .18 .18",
)
switch_names = [
    "Whale base",
    "Switch cover",
    "Whale stem",
    "Switch pins",
    "Damper",
    "Return spring",
]
switch_materials = ["deepblue", "clear", "brown", "gold", "rubber", "steel"]
colors.update(deepblue=".04 .15 .56", brown=".25 .095 .045")


def slab(lo, hi):
    return box(60, 55, lo, hi)


def blank():
    pcb = shift(L.outline(md).extrude(L.THICKNESS), z=L.BOTTOM)
    for x, y, w, h in L.drills():
        pcb -= box(w, h, -5, 0, x, y, r=w / 2 - 0.0001)
    return pcb


def profile(mode):
    levels = []
    for t in np.linspace(0, 1, 35):
        if mode == "bevel":
            inset = 3.55 * ((1 - t) ** 1.25)
        else:
            n = {"round": 2.0, "squircle": 3.3}[mode]
            inset = 3.55 * (1 - (1 - (1 - t) ** n) ** (1 / n))
        levels.append((base + 6.65 * t, inset))
    return a.grip_levels(levels + [(-2.77, 0), (-2.60, 0.06), (-2.55, 0.22)])


def placements():
    with TemporaryDirectory() as tmp:
        data = Path(tmp) / "positions.csv"
        subprocess.run(
            [
                "kicad-cli",
                "pcb",
                "export",
                "pos",
                "--format",
                "csv",
                "--units",
                "mm",
                "-o",
                str(data),
                str(ROOT / "pcb/page-turner.kicad_pcb"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
        )
        with data.open() as f:
            for row in csv.DictReader(f):
                assert row["Side"] == "top" and float(row["Rot"]) == (
                    -30 if row["Ref"] == "BT1" else 0
                )
                yield row["Ref"], float(row["PosX"]) - 100, -float(row["PosY"]) - 100


def cap_relief(cap):
    cap -= box(26.5, 1.5, -1, 4.8, 0, 16.65, r=0.48)
    for x in (-3.59, 3.59):
        cap -= box(2.06, 16.4, 5.4, 7.15, x, r=0.95)
    return cap


def build(mode):
    outer = profile(mode)
    pcb = blank()
    sleeve = box(40.10, rim * 2, -3.6, 2.245, r=5.58)
    sleeve = M.batch_hull([sleeve, box(13.2, 1.35, -3.6, 2.245, 0, 16.33, r=0.50)])
    full = outer + sleeve
    # Keep the ledge around the PCB extension. Above it the cap swings inward
    # during an off-centre press, especially close to the USB opening.
    full -= box(46, 5, L.TOP, 5, 0, 16.52 + 2.5)
    full -= box(36.8, 25.40, -1.2, 6, r=4.02)
    full -= box(38.2, 30.4, guide, -1.2, r=3.62)
    full -= box(11.35, 4.0, guide, -1.2, 0, 14.17, r=0.55)
    full -= box(38.2, 30.4, split, -3.6, r=4.4)
    full -= box(9.55, 7.5, -7.24, -3.30, 0, L.PORT - 3.53, r=0.15)
    # USB4215 mating view leaves 2.05 mm between the connector and overmould.
    full -= a.capsule(9.10, 3.45, 4, 0, 17.65, z)
    full -= box(13.05, 3.8, -7.48, -3.46, 11.65, 14.67, r=0.26)
    full -= box(1.3, 1.66, -7.48, -3.46, 5.06, 15.84, r=0.17)
    full -= a.capsule(8.71, 2.94, 3, 12, 19.1, z)
    full -= a.capsule(a.guideW, a.guideH, 4, 12, 17.45, guide)
    lid = full ^ slab(-11, split)
    upper = full ^ slab(guide, 6)
    tray = full ^ slab(split, guide)
    for x, y in L.SCREWS:
        tower = cyl(7.35, -7.2, -1.2, x, y)
        upper += tower
        upper -= a.hexagon(4.40, -6.08, 3, x, y) + cyl(2.5, -8, -5, x, y)
        tray -= cyl(7.96, -9, 0, x, y)
        lid += cyl(7.35, split, -7.2, x, y)
        lid -= a.seat_cut(x, y)
    for start, stop in [(25, 58), (122, 146), (224, 249), (291, 347)]:
        lid += a.sector(10.43, 11.55, start, stop, -8.54, 1.24)
    # Limit fore/aft travel toward the antenna keepout and USB shield.
    for sign in (-1, 1):
        lid += box(5.6, 1.1, split - 0.04, -7.30, 0, sign * 10.65, r=0.15)
    # Shims on these four supports are selected to fit the actual board.
    for x, y in supports:
        lid += cyl(1.75, split - 0.25, L.BOTTOM - support_gap, x, y)
    # Preserve a 0.90 mm floor below the pressure pad. The shallow circular
    # boss remains 0.20 mm above the desk with the feet fitted.
    lid += M.cylinder(0.20, 8.52, 9.30, quality=64).translate([0, 0, base - 0.15])
    lid -= cyl(15.8, a.pad_seat, split + 0.1)
    parts = {}

    def put(name, shape, material):
        assert shape.status() == md.Error.NoError and not shape.is_empty(), name
        parts[name] = (shape, material)

    for n, o in a.objs.items():
        if n.startswith(
            (
                "Switch plate",
                "Left plateau",
                "Right plateau",
                "M2",
                "Pressure pad",
                "CR2032",
                "Cell insulation",
            )
        ):
            if n.endswith("plateau"):
                o = cap_relief(o)
            if n == "Cell insulation":
                o = cyl(20.65, -5.025, -4.925) - box(10, 3, -6, -4, 0, 11.56)
                o -= box(2.5, 3.6, -6, -4, -2.55, -3.05, r=0.45)
                o -= box(4.0, 4.3, -6, -4, -11.2).rotate([0, 0, 30])
            put(n, o, a.data[n]["material"])
        if n.startswith("USB"):
            put(n, shift(o, y=L.PORT - a.mouth, z=dz), a.data[n]["material"])
    pieces = hardware.switch()
    pieces["Return spring"] = hardware.coil()
    for i, x in enumerate([-a.P, a.P]):
        for (n, shape), label, material in zip(
            pieces.items(), switch_names, switch_materials, strict=True
        ):
            put(
                f"{label} {i}",
                shift(shape.rotate([0, 0, 180 * i]), x, z=L.TOP),
                material,
            )
    for i, x in enumerate([-16.0, 16.0]):
        put("Foot " + str(i), box(1.78, 12, -10.05, base, x, 0, r=0.84), "rubber")
    for i, (x, y) in enumerate(supports):
        put(f"Shim {i}", cyl(1.6, L.BOTTOM - support_gap, L.BOTTOM, x, y), "rubber")
    for ref, x, y in placements():
        fixed = {
            "SW1": (L.PITCH / 2, 0),
            "SW2": (-L.PITCH / 2, 0),
            "SW3": L.SLIDE,
            "U1": L.RADIO,
            "J1": (0, L.PORT - 6.675),
        }
        if ref in fixed:
            assert math.dist(fixed[ref], (x, y)) < 0.001, ref
            continue
        if ref == "BT1":
            radius = math.hypot(x, y)
            foot = box(3.5, 3.5, -3.75, L.BOTTOM, -radius, r=0.08)
            wall = box(0.15, 3.5, -6.8, -3.65, -radius + 1.67)
            lip = M.batch_hull(
                [
                    box(0.15, 3.5, -6.8, -6.65, -radius + 1.67),
                    box(0.15, 3.5, -6.38, -6.15, -10.075),
                ]
            )
            put(ref, (foot + wall + lip).rotate([0, 0, 30]), "gold")
            continue
        if ref == "BT2":
            foot = box(1.5, 2.7, -3.75, L.BOTTOM, x, y)
            tip = box(1.4, 1.0, -5.025, -4.875, x, y + 0.35)
            spring = M.batch_hull(
                [
                    box(1.4, 0.15, -3.8, -3.7, x, y - 1.26),
                    box(1.4, 0.15, -5.025, -4.88, x, y - 0.1),
                ]
            )
            put(ref, foot + tip + spring, "gold")
            continue
        size = {
            "D1": (2.8, 3, 1.20),
            "D5": (2.8, 3, 1.20),
            "D2": (3.6, 1.85, 1.1),
            "U2": (2.8, 3, 1.55),
            "U3": (1.55, 1.55, 0.8),
            "U4": (3.0, 3.05, 1.45),
            **{f"R{i}": (1.10, 0.60, 0.45) for i in range(10, 16)},
            **{f"C{i}": (1.10, 0.60, 0.65) for i in (13, 14, 15)},
            **{f"C{i}": (3.4, 1.8, 2.1) for i in (3, 7, 8, 9, 10, 11)},
            "D3": (1.05, 0.55, 0.45),
            "D4": (1.05, 0.55, 0.45),
        }
        w, d, h = size.get(
            ref,
            {"C": (1.75, 0.95, 0.95), "R": (1.7, 0.9, 0.55), "Q": (2.8, 3, 1.2)}.get(
                ref[0], (0, 0, 0)
            ),
        )
        assert h, ref
        put(
            ref,
            box(w, d, L.BOTTOM - h, L.BOTTOM, x, y, r=0.08),
            "satin" if ref.startswith("C") else "ic",
        )
    put("Board", pcb, "pcb")
    put("Radio", box(8, 8, L.BOTTOM - 1, L.BOTTOM, rx, ry), "metal")
    put("Switch body", shift(a.switches, y=py - a.origin, z=dz), "ic")
    put("Slider", shift(a.paddle(a.home), z=dz), "satin")
    put("Sleeve", upper, "ivory")
    put("Collar", tray, "ivory")
    put("Base", lid, "ivory")
    return parts


def models(parts):
    os.chdir(ROOT / "pcb")
    groups = {
        "U1": ["Radio"],
        "J1": ["USB", "USB tongue", "USB contacts"],
        "D3": ["D3"],
        "D4": ["D4"],
        "BT1": ["BT1"],
        "BT2": ["BT2"],
    }
    for i, ref in enumerate(["SW2", "SW1"]):
        groups[ref] = [f"{name} {i}" for name in switch_names]
    for ref, x, y in placements():
        if ref not in groups:
            continue
        for index, n in enumerate(groups[ref]):
            shape, color = parts[n]
            local = shift(shape, -x, -y, -L.BOTTOM)
            if ref == "BT1":
                local = local.rotate([0, 0, -30])
            wrl(f"{ref}-{index}", local.rotate([180, 0, 0]), colors[color])
    os.chdir(ROOT)


def collisions(parts):
    issues = []
    for (n, (s, _)), (m, (t, _)) in combinations(parts.items(), 2):
        b, c = s.bounding_box(), t.bounding_box()
        if any(b[j + 3] <= c[j] + 1e-6 or c[j + 3] <= b[j] + 1e-6 for j in range(3)):
            continue
        overlap = (s ^ t).volume()
        if overlap > 0.0001:
            issues.append((n, m, round(overlap, 5)))
    return issues


def screenshot(parts, dest, cut=False, inside=False):
    with TemporaryDirectory() as tmp:
        os.chdir(tmp)
        entries = []
        for n, (solid, color) in parts.items():
            if inside and n in (
                "Base",
                "Sleeve",
                "Collar",
                "CR2032",
                "Cell insulation",
                "Pressure pad",
                "Foot 0",
                "Foot 1",
            ):
                continue
            if cut:
                solid = solid ^ box(30, 55, -20, 20, -15)
            if solid.is_empty():
                continue
            ident = "piece" + str(len(entries))
            wrl(ident, solid, colors[color])
            entries.append((ident, 0))
        a.board("fit.kicad_pcb", entries)
        f = Path("fit.kicad_pcb")
        render(
            f,
            dest,
            "bottom" if inside else "top",
            "15,0,20" if inside else ("270,0,270" if cut else "298,0,154"),
            0.0043,
            1100,
            740,
        )
        os.chdir(ROOT)


def check_motion(parts):
    static = (
        parts["Sleeve"][0]
        + parts["Base"][0]
        + parts["Collar"][0]
        + parts["Board"][0]
        + parts["Switch plate"][0]
    )
    for i in (0, 1):
        static += parts[f"Switch cover {i}"][0]
    tests = []
    for x in np.linspace(-a.slider_travel, a.slider_travel, 55):
        tests.append(("slider", x, shift(a.paddle(shaft + x), z=dz)))
    for sign, cap in [(-1, a.padC), (1, a.opp)]:
        cap = cap_relief(cap)
        for d in np.linspace(0, 3.05, 62):
            tests.append(("key", d, shift(cap, z=-d)))
        cx = sign * a.P
        pivot = 8.6 - a.D
        for angle in range(0, 360, 5):
            c = (
                shift(cap, -cx, z=-pivot)
                .rotate([0, 0, -angle])
                .rotate([3, 0, 0])
                .rotate([0, 0, angle])
            )
            tests.append(("tilt", angle, shift(c, cx, z=pivot - 3.05)))
    for key in ["slider", "key", "tilt"]:
        volumes = [((item ^ static).volume(), d) for k, d, item in tests if k == key]
        print(key, len(volumes), "peak intersection mm^3", max(volumes), flush=True)
        assert max(volumes)[0] < 0.0001, key


if __name__ == "__main__":
    for mode in ["bevel", "round", "squircle"]:
        parts = build(mode)
        print(
            mode,
            collisions(parts),
            [
                (k, len(parts[k][0].decompose()))
                for k in ["Board", "Sleeve", "Base", "Collar"]
            ],
            flush=True,
        )
        assert not collisions(parts), mode
        assert all(
            len(parts[k][0].decompose()) == 1
            for k in ["Board", "Sleeve", "Base", "Collar"]
        )
        if mode == "squircle":
            check_motion(parts)
        if "--render" in sys.argv:
            screenshot(parts, out / (mode + ".png"))
    if "--render" in sys.argv:
        models(parts)
        screenshot(parts, out / "section.png", cut=True)
        screenshot(parts, out / "components.png", inside=True)
