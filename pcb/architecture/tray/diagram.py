"""Section curves and plan projections taken directly from the service solids."""

from xml.sax.saxutils import escape

INK = "#173747"
DIM = "#446373"
RULE = "#BFCFD3"
RED = "#A34A22"
TEAL = "#086E6A"
PAPER = "#F6F8F7"
SHELL = "#E7DDC9"
PLATE = "#B6DED8"
PCB = "#187865"
CELL = "#FFD298"
FOIL = "#BC6321"
RIM = "#148882"
SCREW = "#6A8190"
CHIP = "#384F61"


def render(m, out):
    elements = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="1190" viewBox="0 0 1440 1190">',
        "<title>Long stack · Insulated carrier and underside access</title>",
        "<desc>Sections cut through the device center and fastener. The removable cover carries a two-cell cartridge with four provisional compression contacts.</desc>",
        f'<rect width="1440" height="1190" fill="{PAPER}"/>',
        '<g font-family="Arial, Helvetica, sans-serif">',
    ]
    put = elements.append

    def text(x, y, s, size=18, c=INK, bold=False, anchor="start"):
        put(
            f'<text x="{x}" y="{y}" fill="{c}" font-weight="{700 if bold else 400}" font-size="{size}" text-anchor="{anchor}">{escape(s)}</text>'
        )

    def line(x, y, X, Y, c=RULE, w=1.2):
        put(
            f'<path d="M{x} {y} L{X} {Y}" fill="none" stroke="{c}" stroke-width="{w}"/>'
        )

    def circ(x, y, r, c):
        put(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>')

    def plot(shape, x, y, scale, color, cut=None, stroke=INK, width=0.85):
        if cut is not None:
            # (X,Y,Z) -> (Y,Z,X)
            # Explicit permutation avoids ambiguities in Euler conventions.
            section = shape.transform(
                [[0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 0.0]]
            )
            loops = section.slice(cut).to_polygons()
        else:
            loops = shape.project().to_polygons()
        d = "".join(
            "M"
            + " ".join(f"{x + a * scale:.2f},{y - b * scale:.2f}" for a, b in ring)
            + "Z"
            for ring in loops
        )
        if d:
            put(
                f'<path d="{d}" fill="{color}" stroke="{stroke}" stroke-width="{width}" fill-rule="evenodd"/>'
            )

    def stack_color(k):
        return (
            CELL
            if k.startswith("cell")
            else RIM
            if k in ("separator", "carrier")
            else SCREW
            if k in ("preload", "tab support")
            else FOIL
        )

    def section(center, base, scale, cut):
        for k, c in (
            ("upper", SHELL),
            ("collar", SHELL),
            ("plate", PLATE),
            ("board", PCB),
        ):
            plot(m[k], center, base, scale, c, cut)
        for k, c in (
            ("caps", SHELL),
            ("controls", SCREW),
            ("parts", CHIP),
            ("nuts", SCREW),
            ("screws", "#9EB3BF"),
            ("feet", CHIP),
            ("shims", CHIP),
            ("stack", RIM),
            ("pins", FOIL),
        ):
            for n, v in m[k].items():
                plot(v, center, base, scale, stack_color(n) if k == "stack" else c, cut)

    text(40, 36, "PAGE TURNER     /     MECHANICAL STUDY", 16, TEAL, True)
    text(
        1400,
        36,
        "44 × 38.5 × 26.6 mm    ·    40.15 mm over slider",
        16,
        DIM,
        True,
        "end",
    )
    line(40, 51, 1400, 51)
    text(40, 96, "Two isolated cells on a removable base", 36, INK, True)
    text(
        40,
        127,
        "Long stack     /     Section curves from the CAD solids. The contacts and springs are space reservations.",
        19,
        DIM,
    )
    line(40, 147, 1400, 147)
    text(40, 183, "01   Center section", 23, TEAL, True)
    text(
        40,
        213,
        "Rear antenna at left. USB-C at right. The cut passes through the key seam.",
        17,
        DIM,
    )
    # The cutting plane runs along the seam at X = 0.001 mm.
    section(438, 263, 19, 0.001)
    text(438, 315, "PCB", 16, "#FFFFFF", True, "middle")
    text(438, 419, "Cell B", 19, INK, True, "middle")
    text(438, 491, "Cell A", 19, INK, True, "middle")
    text(438, 554, "Service plate", 15, INK, True, "middle")
    text(232, 346, "Radio", 14, "#FFFFFF", True, "middle")
    line(231, 351, 231, 584, RED, 1.6)
    line(238.5, 533, 238.5, 584, RED, 1.6)
    line(231, 577, 238.5, 577, RED, 1.6)
    line(235, 585, 192, 603, RED)
    text(183, 609, "0.40 mm", 18, RED, True, "end")
    text(
        40,
        637,
        "Nominal gap to the modeled antenna exclusion. A 0.25 mm radial allowance leaves 0.15 mm.",
        16,
        DIM,
    )
    for i, (name, color) in enumerate(
        [
            ("PCB", PCB),
            ("Insulating rim", RIM),
            ("Face laminates", FOIL),
            ("Base", PLATE),
        ]
    ):
        x = [302, 412, 582, 776][i]
        circ(x, 598, 6, color)
        text(x + 14, 604, name, 16, INK)
    line(887, 166, 887, 650)
    text(918, 183, "02   Fastener section", 23, TEAL, True)
    text(918, 213, "Two M2 × 12 mm envelopes", 17, DIM)
    put(
        '<defs><clipPath id="screw"><rect x="918" y="233" width="214" height="393"/></clipPath></defs><g clip-path="url(#screw)">'
    )
    section(1025 - 10.85 * 24, 224, 24, -13.30)
    put("</g>")
    for y, s in [
        (350, "Captive nut"),
        (411, "Pilot enters first"),
        (486, "Cover tower"),
        (576, "Recessed head"),
    ]:
        x0 = {350: 1063, 411: 1074, 486: 1080, 576: 1052}[y]
        line(x0, y, 1155, y, DIM)
        circ(x0, y, 3.3, INK)
        text(1165, y + 5, s, 17, INK, True)
    text(918, 641, "Threads and bearing preload need physical checks.", 16, DIM)
    line(40, 666, 1400, 666)
    text(40, 702, "03   Cover viewed from the PCB", 23, TEAL, True)
    text(
        40,
        729,
        "USB edge at top. The four circles on the tab are proposed terminal sites.",
        17,
        DIM,
    )
    x, y, s = 366, 939, 10.25
    plot(m["plate"], x, y, s, PLATE)
    for v in m["guides"].values():
        plot(v, x, y, s, TEAL)
    for xy in [(-13.3, 10.85), (13.3, -10.85)]:
        a, b = x + xy[0] * s, y - xy[1] * s
        for r, c in [(3.675, TEAL), (2.8, PLATE), (1.25, PAPER)]:
            circ(a, b, r * s, c)
    for v in m["shims"].values():
        plot(v, x, y, s, CHIP)
    plot(m["stack"]["carrier"], x, y, s, RIM)
    plot(m["stack"]["face B"], x, y, s, CELL)
    for v in m["pins"].values():
        plot(v, x, y, s, FOIL)
    text(x, y - 7, "Ø21 mm", 20, INK, True, "middle")
    text(x, y + 15, "cassette", 17, INK, False, "middle")
    for a, b, c, d, label in [
        (181, 891, 104, 844, "Shim"),
        (251, 1008, 104, 1026, "Tab"),
        (464, 879, 606, 848, "Guide"),
        (502, 1050, 606, 1083, "Pilot"),
    ]:
        line(a, b, c, d, INK)
        circ(a, b, 3.3, INK)
        text(c, d - 8, label, 16, INK, True, "middle")
    line(710, 687, 710, 1142)
    text(745, 702, "04   Service path", 23, TEAL, True)
    for i, (heading, first, second) in enumerate(
        [
            (
                "Open from below",
                "Keep the key side supported. Release the two screws.",
                "Keep the collar seated on the upper assembly.",
            ),
            (
                "Withdraw the cover",
                "The cover, guides and cassette travel together.",
                "The four spring tips separate from the board.",
            ),
            (
                "Lift the cassette clear",
                "The offset tab sets orientation. Each cell exits its",
                "own face after removing the insulating closure.",
            ),
            (
                "Reinstall as a pair",
                "Seat the indexed cassette. The two pilots guide the",
                "cover before the spring tips reach the board.",
            ),
        ]
    ):
        yy = 755 + 94 * i
        circ(762, yy - 6, 16, TEAL)
        text(762, yy, str(i + 1), 17, "white", True, "middle")
        text(794, yy, heading, 19, INK, True)
        text(794, yy + 26, first, 17, DIM)
        text(794, yy + 49, second, 17, DIM)
    line(40, 1150, 1400, 1150)
    text(
        40,
        1178,
        "Concept only    /    Cell retention, reverse insertion, contact force, electrical isolation and the four new board lands remain unverified.",
        17,
        RED,
        True,
    )
    put("</g></svg>")
    out.write_text("\n".join(elements) + "\n")
