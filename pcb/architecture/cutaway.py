"""Generate same-scale carrier cutaways from packing.py. Dimensions in mm."""

import json
from xml.sax.saxutils import escape

from packing import BULK, CASES, HERE, LAYOUT, PACKS, envelopes, stations

S = 9
INK = "#152f3c"
GREEN = "#157569"
GOLD = "#be5721"
BG = "#f6f5f0"


def render(trials):
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="1264" viewBox="0 0 1280 1264">',
        "<title>Page Turner cell carrier and keepout study</title>",
        '<rect width="1280" height="1264" fill="' + BG + '"/>',
        '<g font-family="Arial, sans-serif">',
    ]
    add = out.append

    def text(x, y, label, sz=18, c=INK, weight=400, anchor="start"):
        add(
            f'<text x="{x}" y="{y}" font-size="{sz}" fill="{c}" font-weight="{weight}" text-anchor="{anchor}">{escape(label)}</text>'
        )

    def box(x, y, w, d, r, fill, stroke="none"):
        add(
            f'<rect x="{x - w / 2}" y="{y - d / 2}" width="{w}" height="{d}" rx="{r}" fill="{fill}" stroke="{stroke}" stroke-width=".16"/>'
        )

    def disk(x, y, r, fill, stroke=INK):
        add(
            f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}" stroke="{stroke}" stroke-width=".14"/>'
        )

    text(40, 49, "Two cells under the keys   /   ISP1807 and ISP1907", 34, INK, 700)
    text(
        40,
        84,
        "Through the service plate   /   USB at bottom   /   Same scale   /   Dimensions in mm",
        20,
    )
    for i, (col, label) in enumerate(
        [
            ("#d5e7e4", "Board"),
            ("#a7d6c9", "Cell"),
            ("#fac9a9", "Antenna exclusion"),
            ("#687f8a", "Mounts"),
            ("#b89a55", "Tall capacitors"),
        ]
    ):
        x = [40, 190, 318, 564, 736][i]
        add(f'<rect x="{x}" y="108" width="20" height="17" rx="3" fill="{col}"/>')
        text(x + 31, 124, label)
    panels = [
        (
            "tall",
            "1632 row",
            "existing",
            "Staggered CR1632 pair",
            "Existing towers and four supports",
        ),
        (
            "wide-tall",
            "2032 row",
            "outboard",
            "Side-by-side CR2032 pair",
            "Wider board ears and moved fasteners",
        ),
        (
            "high",
            "2025 stack",
            "relieved",
            "Stacked CR2025 pair",
            "Split guides near USB and the antenna",
        ),
        (
            "stacked",
            "2032 stack",
            "relieved",
            "Stacked CR2032 pair",
            "Extra height for isolated contacts",
        ),
    ]
    for index, (key, pack, mount, label, note) in enumerate(panels):
        c = next(t for t in CASES if t["id"] == key)
        trial = next(
            t
            for t in trials
            if (t["shell"], t["pack"], t["mount"]) == (key, pack, mount)
        )
        towers, posts = next(
            ((t, p) for m, t, p in stations(c) if m == mount),
            next(iter(stations(c)))[1:],
        )
        w, d, h = [c[k] for k in ("width", "depth", "height")]
        x = 320 + 640 * (index % 2)
        y = 427 + 527 * (index // 2)
        left = x - 294
        add(
            f'<rect x="{left - 8}" y="{y - 278}" rx="16" width="604" height="510" fill="#ffffff"/>'
        )
        text(left + 14, y - 238, label, 26, INK, 700)
        text(
            left + 14,
            y - 209,
            f"{w:g} × {d:g} × {h:g}    /    {note}".replace("59.0582", "59.1"),
            18,
        )
        add(f'<g transform="translate({x},{y - 16}) scale({S})">')
        box(0, 0, w, d, 7.8, "#e8e4dc", INK)
        box(0, 0, w - 5.8, d - 6.1, 4.4, "#fff", "#9fa8a5")
        pts = " ".join(f"{a - 100},{b - 100}" for a, b in LAYOUT["profiles"]["cut"])
        if mount == "outboard":
            box(0, 0, 47.6, 10, 1, "#d5e7e4", GREEN)
        add(
            f'<polygon points="{pts}" fill="#d5e7e4" stroke="{GREEN}" stroke-width=".14"/>'
        )
        box(0, -12.625, 18, 4.55, 0, "#fac9a9", GOLD)
        box(0, 13.48, 8.94, 6.5, 0.4, "#607786")
        box(11.65, 14.55, 13.05, 7.54, 0.4, "#607786")
        box(12, 17.6, 9.4, 4.6, 1.3, "#7a8d97", INK)
        for a, b in towers:
            disk(a, b, 3.675, "#687f8a")
            disk(a, b, 1.22, "#fff")
        for a, b in posts:
            disk(a, b, 0.875, "#687f8a")
        for n, (a, b, u, v, _) in envelopes().items():
            if n in BULK:
                box(a, b, u, v, 0.18, "#b89a55")
        for a, b in trial["centers"]:
            rad, _, stack = PACKS[pack]
            add('<g fill-opacity="0.77">')
            disk(a, b, rad, "#a7d6c9", GREEN)
            add("</g>")
            if stack:
                disk(a, b, rad - 0.60, "none", GREEN)
        add("</g>")
        text(x - 2, y + 110, "USB", 15, "white", 700, "middle")
        text(x, y - 123, "ANTENNA", 14, "#883918", 700, "middle")
        for a, b in trial["centers"]:
            text(
                x + S * a,
                y - 10 + S * b,
                ("2 × " if stack else "") + pack[:4],
                20,
                "#125c53",
                700,
                "middle",
            )
        limit = {
            "shim": "a support",
            "antenna": "the antenna",
            "USB": "USB",
            "USB pins": "USB contacts",
        }[trial["limit"]]
        text(
            left + 14,
            y + 188,
            f"{trial['clearance']:.2f} mm to {limit}",
            20,
            GREEN,
            700,
        )
        text(
            left + 14,
            y + 214,
            f"Carrier height allowance   {trial['height']:.2f} mm",
            17,
        )
    text(
        40,
        1230,
        "Volume screen only. Insulation, contact travel, wiring, retention and assembly still need verification.",
        19,
    )
    add("</g></svg>")
    return "\n".join(out) + "\n"


def extended():
    """Draw the deeper shell with a continuous insulated carrier and setback."""
    (c,) = [
        v
        for v in json.loads((HERE / "shape/long.json").read_text())
        if v["case"] == "long-stack-original"
    ]
    (trial,) = [
        v
        for v in json.loads((HERE / "setback.json").read_text())
        if v["shell"] == "long-stack" and v["setback_mm"] == 1
    ]
    parts = json.loads((HERE / "space.json").read_text())["placements"]
    ring = c["profile_xy_mm"]
    assert min(y for _, y in ring) == trial["board_rear_mm"]
    assert (
        trial["centers"] == [[0, 0]] and c["depth_mm"] == 38.5 and c["width_mm"] == 44
    )
    line = " ".join(f"{a},{b}" for a, b in ring)
    g = trial["gaps"]
    out = [
        f'''<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="738" viewBox="0 0 1280 738">
    <title>Deeper stacked CR2032 tray and ISP2053 antenna clearance</title>
    <rect width="1280" height="738" fill="{BG}"/>
    <g font-family="Arial, sans-serif" fill="{INK}" font-size="18">
    <text x="38" y="50" font-size="34" font-weight="bold">A deeper base clears the antenna</text>
    <text x="38" y="85" font-size="20">44 × 38.5 × 26.6 mm with feet    /    40.15 mm over slider    /    ISP2053-AX    /    Preliminary envelope</text>
    <rect x="28" y="110" width="580" height="563" rx="16" fill="white"/>
    <rect x="625" y="110" width="627" height="563" rx="16" fill="white"/>
    <text x="51" y="147" font-size="22" font-weight="bold">Through the service plate</text>
    <text x="648" y="147" font-size="22" font-weight="bold">Side view through the center</text>
    <g transform="translate(316 382) scale(10.6)" stroke-width="0.14" stroke="{INK}">
    <rect x="-22" y="-19.25" width="44" height="38.5" rx="7.8" fill="#e8e4dc"/>
    <polygon points="{line}" fill="#d5e7e4" stroke="{GREEN}"/>
    <rect x="-4" y="-14.9" width="8" height="8" fill="#719aa0"/>
    <rect x="-9" y="-15.9" width="18" height="5" fill="#fac9a9" stroke="{GOLD}"/>
    <rect x="-4.47" y="11.23" width="8.94" height="6.5" fill="#607786"/>
    <rect x="-3.325" y="10.98" width="6.65" height="5.15" fill="#607786"/>
    <rect x="5.13" y="11.78" width="13.05" height="7.54" fill="#607786"/>
    <rect x="7.3" y="16.3" width="9.4" height="4.6" rx="1.3" fill="#7a8d97"/>
    '''
    ]
    screws, posts = next(stations(c))[1:]
    for x, y in screws:
        out.append(
            f'<circle cx="{x}" cy="{y}" r="3.675" fill="#687f8a"/><circle cx="{x}" cy="{y}" r="1.22" fill="white"/>'
        )
    for x, y in posts:
        out.append(f'<circle cx="{x}" cy="{y}" r=".875" fill="#687f8a"/>')
    for name, (x, y, w, d, _) in envelopes().items():
        if name in BULK:
            out.append(
                f'<rect x="{x - w / 2}" y="{y - d / 2}" width="{w}" height="{d}" rx=".18" fill="#b89a55"/>'
            )
    out.append(
        f'<circle r="10.5" fill="#bee7dd" fill-opacity=".7" stroke="{GREEN}"/><circle r="10" fill="none" stroke="{GREEN}"/>'
    )
    for s in parts.values():
        x, y, w, d = s["x_y_w_d"]
        out.append(
            f'<rect x="{x - w / 2}" y="{y - d / 2}" width="{w}" height="{d}" fill="#946299" fill-opacity=".8"/>'
        )
    out.append(f'''</g>
    <g text-anchor="middle" font-size="15" font-weight="bold">
    <text x="316" y="246" fill="#883918">ANTENNA</text>
    <text x="316" y="392" fill="{GREEN}">2 × CR2032</text>
    <text x="316" y="542" fill="white">USB</text>
    </g>
    <text x="51" y="627" fill="#75427c">Purple boxes reserve seven parts and a probe.</text>
    <text x="51" y="653">Both cells lift out toward the viewer in this concept.</text>
    <text x="648" y="185" fill="#485d64">Rear edge</text><text x="1226" y="185" text-anchor="end" fill="#485d64">USB edge</text>
    <g transform="translate(935 215) scale(14)" stroke-width=".10" stroke="{INK}">
    <rect x="-15.9" y="0" width="32.92" height="2.4" fill="#d5e7e4"/>
    <rect x="-14.9" y="2.4" width="8" height="1" fill="#719aa0"/>
    <rect x="-15.9" y="2.4" width="5" height="10.7" fill="#fac9a9" fill-opacity=".73" stroke="{GOLD}"/>
    <rect x="11.23" y="2.4" width="6.5" height="3.26" fill="#607786"/>
    <rect x="10.98" y="2.4" width="5.15" height="2.07" fill="#607786"/>
    <rect x="-10.5" y="5.35" width="21" height="7.75" fill="#e8e4dc"/>
    <rect x="-10" y="5.55" width="20" height="3.2" fill="#a7d6c9"/>
    <rect x="-10" y="9.35" width="20" height="3.2" fill="#a7d6c9"/>
    <path d="M-15 13.1 H15" stroke-width=".25"/>
    </g>
    <g text-anchor="middle" font-weight="bold" font-size="16">
    <text x="935" y="238">PCB · 2.40 mm</text>
    <text x="935" y="321">Cell A</text><text x="935" y="374">Cell B</text>
    <text x="1134" y="278" fill="white">USB</text></g>
    <text x="935" y="425" text-anchor="middle">Tray height {trial["height"]:.2f} mm including preload</text>
    <path d="M648 451 H1228" stroke="#ccd8d4"/>
    <g font-size="20" font-weight="bold" fill="{GREEN}">
    <text x="648" y="487">{g["antenna"]:.2f} mm</text><text x="648" y="525">{g["USB pins"]:.2f} mm</text>
    <text x="648" y="563">{g["USB"]:.2f} mm</text><text x="648" y="601">{trial["headroom"]:.2f} mm</text></g>
    <text x="755" y="487">to the antenna exclusion zone</text>
    <text x="755" y="525">to the USB contacts in plan view</text>
    <text x="755" y="563">to the USB shield in plan view</text>
    <text x="755" y="601">under the PCB after a 0.44 mm allowance</text>
    <text x="648" y="648">Both cells require separate contacts and isolation.</text>
    <text x="38" y="712">Space study only. Wiring, fastening, insulation, cell removal and electrical protection still need verification.</text>
    </g></svg>''')
    return "\n".join(out) + "\n"


if __name__ == "__main__":
    (HERE / "cutaway.svg").write_text(
        render(json.loads((HERE / "packing.json").read_text()))
    )
    (HERE / "long.svg").write_text(extended())
