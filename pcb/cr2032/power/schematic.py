"""KiCad power sheets and candidate-only part envelopes. X1 is deliberately unsynthesized."""

import csv
import os
import runpy
import shutil
import subprocess
import uuid
import xml.etree.ElementTree as ET

from model import DESIGNS, HERE, WORK, save

PCB = HERE.parents[1]
COST = runpy.run_path(str(PCB / "architecture/cost.py"))
PRICE = COST["price"]
PRICES = COST["PRICES"]
with (PCB / "parts.csv").open() as source:
    ORIGINAL = {
        ref: r for r in csv.DictReader(source) for ref in r["References"].split()
    }
SIZES = {
    "0603": (1.6, 0.8),
    "0402": (1, 0.5),
    "1206": (3.2, 1.6),
    "0805": (2, 1.25),
    "SOT-23": (2.9, 2.8),
    "SOT-23-5": (2.9, 2.8),
    "SOT-23-6": (2.9, 2.8),
    "WSON-6_DSE": (1.5, 1.5),
    "SOT-5X3": (1.6, 1.6),
    "SC70-5": (2.1, 2.1),
    "WSON-10": (2.5, 2.5),
    "DFE2520": (2.5, 2),
    "SW_SPDT_PCM12": (6.7, 4.2),
    "D_SOD-123F": (3.5, 1.7),
}
MARKET = "https://www.digikey.com/en/products/detail/"
TI = MARKET + "texas-instruments/"
MURATA = MARKET + "murata-electronics/"
EXTRA = {
    "U6": (
        "MAX40203AUK+T",
        "SOT-23-5",
        1.45,
        {1: 1.2, 10: 0.869, 25: 0.7864},
        MARKET + "analog-devices-inc-maxim-integrated/MAX40203AUK-T/10447227",
    ),
    "U7": (
        "TPS2116DRLR",
        "SOT-5X3",
        0.8,
        {1: 1.20, 10: 0.826, 25: 0.746},
        TI + "TPS2116DRLR/15205200",
    ),
    "U8": (
        "TPS63900DSKR",
        "WSON-10",
        0.8,
        {1: 3, 10: 2.042},
        TI + "TPS63900DSKR/13535540",
    ),
    "U9": ("TMUX1101DCKR", "SC70-5", 1.1, {1: 1.5}, TI + "TMUX1101DCKR/10442439"),
    "L1": (
        "DFE252010F-2R2M=P2",
        "DFE2520",
        1,
        {1: 0.25, 10: 0.208},
        MURATA + "DFE252010F-2R2M-P2/5812578",
    ),
    "R6": (
        "ERJ-P08F62R0V",
        "1206",
        0.7,
        {1: 0.25},
        "https://www.newark.com/panasonic/erj-p08f62r0v/chip-res-smd-62r-1-660mw/dp/57AK1474",
    ),
    "C20": (
        "GRM21BR61A226ME44L",
        "0805",
        1.45,
        {1: 0.38},
        MURATA + "GRM21BR61A226ME44L/4905527",
    ),
}
RVALUES = {
    "750R": "750R",
    "12M": "12M",
    "1.62M": "1M62",
    "1M": "1M",
    "13.3k": "13K3",
    "6.49k": "6K49",
    "1.87k": "1K87",
}
BASE = [
    "C1",
    "C2",
    "C3",
    "C4",
    "C5",
    "C6",
    "C7",
    "C8",
    "C9",
    "C10",
    "C11",
    "C12",
    "C13",
    "C14",
    "C15",
    "D1",
    "D2",
    "Q2",
    "R3",
    "R4",
    "R5",
    "R6",
    "R7",
    "R8",
    "R9",
    "R10",
    "R11",
    "R12",
    "R13",
    "R14",
    "R15",
    "SW3",
    "U2",
    "U3",
    "U4",
]


def item(arch, ref, key):
    if key in EXTRA:
        mpn, pkg, h, tiers, source = EXTRA[key]
    elif key in RVALUES:
        mpn = "RC0603FR-07" + RVALUES[key] + "L"
        pkg, h, tiers = "0603", 0.55, {1: 0.035}
        source = "https://www.digikey.com/en/products/result?keywords=" + mpn
    else:
        old = ORIGINAL[key]
        mpn, pkg, h, source = (
            old["MPN"],
            old["Package"],
            float(old["Height_mm"]),
            "../../parts.csv",
        )
        if pkg.startswith(("C_", "R_")):
            pkg = pkg.split("_")[1]
        tiers = PRICES.get(
            key, {1: {"Q": 0.29, "D": 0.22, "C": 0.09, "R": 0.035}.get(key[0], 0)}
        )
    w, d = SIZES[pkg]
    # Compare like-for-like rectangular body/lead envelopes plus 0.6 mm each side.
    return dict(
        arch=arch,
        ref=ref,
        mpn=mpn,
        package=pkg,
        width_mm=w,
        depth_mm=d,
        height_mm=h,
        keep_w_mm=w + 1.2,
        keep_d_mm=d + 1.2,
        keep_mm2=(w + 1.2) * (d + 1.2),
        source=source,
        **{
            f"usd_{n}": PRICE(
                tiers, n * (6 if arch == "revC" else 4) if key == "C3" else n
            )
            for n in (3, 10, 50)
        },
    )


def parts(a):
    modules = []

    def add(group, ref, key, pins, nets, value=None):
        pin_names = pins.split()
        signals = nets.split()
        assert len(pin_names) == len(signals), (pins, nets)
        physical = item(a, ref, key) if key else None
        modules.append(
            (group, ref, value or physical["mpn"], pin_names, signals, physical)
        )

    def passive(group, ref, key, nets, value=None):
        add(
            group,
            ref,
            key,
            "A B",
            nets,
            value or (key if key in RVALUES else ORIGINAL[key]["Value"]),
        )

    shared = a == "shared"
    inlet = "SRC" if a != "common" else "INPUT"
    battery = "OUT" if a == "battery" else "PROTECTED"
    bank = "SRC" if shared else battery
    group = 0
    add(group, "J2", None, "CELL GND USB_IN", "CELL GND USB_IN", "Inputs")
    passive(group, "R3", "750R", "CELL PRE")
    passive(group, "C16", "C1", "PRE GND")
    add(
        group,
        "U6",
        "U6",
        "VDD GND EN NC OUT",
        f"PRE GND GUARD_EN - {bank if shared else 'PROTECTED'}",
    )
    passive(group, "C17", "C1", f"{bank if shared else 'PROTECTED'} GND")
    add(group, "SW3", "SW3", "OFF COM ON", "OFF GND ON")
    add(group, "Q2", "Q2", "G S D", "GATE USB_IN VBUS")
    passive(group, "R9", "R9", "GATE ON")
    group = 1
    for ref, nets in [
        ("R5", "USB_IN GATE"),
        ("C12", "USB_IN GATE"),
        ("R8", "VBUS GND"),
        ("C1", "VBUS GND"),
        ("C5", "VBUS GND"),
    ]:
        passive(group, ref, ref, nets)
    passive(group, "R6", "R6", "VBUS USB_LIM", "62R / 660mW")
    passive(group, "C18", "C1", "USB_LIM GND")
    if a != "common":
        add(group, "U2", "U2", "IN GND EN NC OUT", "USB_LIM GND - - WIRE")
        passive(2, "C2", "C2", "WIRE GND")
    group = 2
    if shared:
        add(group, "U7", "U4", "IN GND ON CT QOD OUT", "WIRE GND USB_OK RAMP - SRC")
        passive(group, "C19", "C12", "RAMP GND")
    else:
        usb = "USB_LIM" if a == "common" else "WIRE"
        add(
            group,
            "U7",
            "U7",
            "GND OUT1 VIN1 PR1 MODE VIN2 OUT2 ST",
            f"GND {inlet} {usb} USB_OK {usb} {battery} {inlet} STATUS",
        )
    if a in ("common", "battery"):
        vin = "INPUT" if a == "common" else "PROTECTED"
        out = "SRC" if a == "common" else "OUT"
        add(
            group,
            "U8",
            "U8",
            "EN SEL CFG1 CFG2 CFG3 VOUT LX2 GND LX1 VIN EP",
            f"CONV_EN {vin} CFG1 CFG2 GND {out} LX2 GND LX1 {vin} GND",
        )
        passive(group, "L1", "L1", "LX1 LX2", "2.2uH")
        passive(group, "R18", "13.3k", "CFG1 GND")
        passive(group, "R19", "1.87k" if a == "common" else "6.49k", "CFG2 GND")
        passive(group, "C20", "C20", f"{vin} GND", "22u")
        passive(group, "C21", "C20", f"{out} GND", "22u")
    group = 3
    for n in (3, 7, 8, 9):
        passive(group, f"C{n}", "C3", f"{bank} GND")
    add(
        group,
        "U5",
        "U3",
        "CTR CTS GND VDD SENSE RST",
        "USB_T - GND VBUS USB_DIV VBUS_OK",
    )
    passive(group, "R16", "1.62M", "VBUS USB_DIV")
    passive(group, "R17", "1M", "USB_DIV GND")
    passive(group, "C22", "C15", "USB_T GND")
    group = 4
    add(group, "U3", "U3", "CTR CTS GND VDD SENSE RST", "TIME - GND SRC UV RAIL_OK")
    for ref, key, nets in [
        ("R4", "R4", "SRC UV"),
        ("R10", "1.62M", "UV GND"),
        ("R11", "12M", "VDD UV"),
        ("C14", "C14", "SRC GND"),
        ("C15", "C15", "TIME GND"),
        ("R7", "R7", "RUN GND"),
    ]:
        passive(group, ref, key, nets)
    add(group, "U4", "U4", "IN GND ON CT QOD OUT", "SRC GND RUN - VDD VDD")
    group = 5
    passive(group, "R14", "R14", "CELL MID")
    add(group, "U9", "U9", "D S GND SEL VDD", "TAP MID GND SAMPLE PRE")
    for ref, nets in [
        ("R12", "TAP VSENSE"),
        ("R13", "VSENSE GND"),
        ("R15", "VSENSE GND"),
        ("C13", "VSENSE GND"),
        ("C4", "VDD GND"),
        ("C6", "VDD GND"),
    ]:
        passive(group, ref, ref, nets)
    group = 6
    inputs = "OFF ON VBUS VBUS_OK RAIL_OK SRC VDD VSENSE GND USB_OK WIRED_OK SAMPLE GUARD_EN RUN"
    if not shared:
        inputs += " STATUS"
    if a in ("common", "battery"):
        inputs += " CONV_EN"
    inputs += " USB_LIM" if a == "common" else " WIRE"
    add(group, "X1", None, inputs, inputs, "Controller / OPEN")
    add(
        group,
        "J3",
        None,
        "VDD GND VSENSE VBUS WIRED_OK",
        "VDD GND VSENSE VBUS WIRED_OK",
        "Module boundary",
    )
    assert len({m[1] for m in modules}) == len(modules)
    return modules


def render(a, modules):
    def guid(name):
        return (
            '"'
            + str(
                uuid.uuid5(uuid.NAMESPACE_URL, "page-turner/cr2032/" + a + "/" + name)
            )
            + '"'
        )

    def fx(n):
        return f"(effects(font(size {n} {n})))"

    def text(msg, x, y, size=2):
        return f'(text "{msg}" (exclude_from_sim no)(at {x} {y} 0){fx(size)})'

    def prop(name, s, x, y):
        return f'(property "{name}" "{s}" (at {x} {y} 0){fx(1.5)})'

    root = guid("sheet")
    head = f'(kicad_sch(version 20231120)(generator eeschema)(uuid {root})(paper "A2")(title_block(title "CR2032   /   {a}")(rev "Experimental   HOLD"))'
    libs = []
    body = [
        text(
            "PAGE TURNER    /    " + a.upper() + "    /    CR2032 + USB-C", 297, 16, 4
        ),
        text(
            "Power architecture only. X1 is an unresolved interlock. Do not populate or connect a primary cell.",
            297,
            24,
        ),
    ]
    for i, title in enumerate(
        (
            "Cell and slider",
            "USB input",
            "Supply selection and conversion",
            "Storage and USB monitor",
            "Cutoff and switched VDD",
            "Sense and bypass",
            "Controller and interface",
        )
    ):
        y = 34 + i * 51
        body.append(text(f"0{i + 1}    {title}", 300, y, 2.2))
    counts = [0] * 7
    for group, ref, value, pins, nets, _ in modules:
        x = (54 + 69 * counts[group]) if group != 6 else (100 + 122 * counts[group])
        y = 60 + group * 51
        if group == 6:
            y = 364
        counts[group] += 1
        rows = (len(pins) + 1) // 2
        hh = rows * 1.65 + 0.6
        hw = 17 if group == 6 else 11
        label = "OpenPower:" + ref
        pinlib = []
        pinmap = []
        for i, (name, net) in enumerate(zip(pins, nets, strict=True)):
            side = -1 if i < rows else 1
            py = (rows - 1 - 2 * (i % rows)) * 1.55
            px = side * (hw + 2.54)
            rot = 0 if side < 0 else 180
            pinlib.append(
                f'(pin passive line(at {px} {py} {rot})(length 2.54)(name "{name}" {fx(1.1)})(number "{i + 1}" {fx(1)}))'
            )
            pinmap.append(
                f'(pin "{i + 1}"(uuid {guid(ref + str(i + 1) + "-pin-" + ref)}))'
            )
            xx = x + px
            yy = y - py
            if net == "-":
                body.append(
                    f"(no_connect(at {xx} {yy})(uuid {guid(ref + ':' + str(i))}))"
                )
                continue
            end = xx + side * 2.54
            body.append(
                f"(wire(pts(xy {xx} {yy})(xy {end} {yy}))(stroke(width 0)(type default)))"
            )
            justify = "left" if side > 0 else "right"
            body.append(
                f'(label "{net}"(at {end} {yy} {180 - rot})(effects(font(size 1.21 1.21))(justify {justify} bottom)))'
            )
        props = prop("Reference", ref, 0, hh + 5) + prop("Value", value, 0, hh + 2.5)
        libs.append(
            f'(symbol "{label}"(pin_names(offset 1))(in_bom no)(on_board no){props}\n(symbol "{ref}_0_1"(rectangle(start {-hw} {hh})(end {hw} {-hh})(stroke(width .254)(type default))(fill(type background))))(symbol "{ref}_1_1"'
            + "\n".join(pinlib)
            + "))"
        )
        props = prop("Reference", ref, x, y - hh - 5) + prop(
            "Value", value, x, y - hh - 2.5
        )
        body.append(
            f'(symbol(lib_id "{label}")(at {x} {y} 0)(unit 1)(in_bom no)(on_board no)(uuid {guid(ref)}){props}'
            + "".join(pinmap)
            + f'(instances(project "{a}"(path "/{root.strip(chr(34))}"(reference "{ref}")(unit 1)))))'
        )
    assert max(counts) <= 8
    return (
        head
        + "\n(lib_symbols\n"
        + "\n".join(libs)
        + ")\n"
        + "\n".join(body)
        + '\n(sheet_instances(path "/"(page "1")))\n)\n'
    )


def verify(a, modules):
    exe = (
        os.getenv("KICAD_CLI")
        or shutil.which("kicad-cli")
        or "/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"
    )
    folder = WORK / "sheets"
    folder.mkdir(exist_ok=True, parents=True)
    path = folder / (a + ".xml")
    sch = HERE / (a + ".kicad_sch")
    assert sch.read_text() == render(a, modules)
    for kind, options, out in (
        ("netlist", ["--format", "kicadxml"], path),
        ("pdf", [], folder / (a + ".pdf")),
    ):
        subprocess.run(
            [exe, "sch", "export", kind, *options, "-o", str(out), str(sch)],
            check=True,
            cwd=folder,
        )
    subprocess.run(
        [
            exe,
            "sch",
            "erc",
            "--severity-error",
            "--exit-code-violations",
            "-o",
            str(folder / (a + ".rpt")),
            str(sch),
        ],
        cwd=folder,
        check=True,
    )
    expected = {
        (ref, str(i + 1)): s
        for _, ref, _, _, nets, _ in modules
        for i, s in enumerate(nets)
        if s != "-"
    }
    actual = {
        (pin.get("ref"), pin.get("pin")): net.get("name").lstrip("/")
        for net in ET.parse(path).findall("nets/net")
        for pin in net.findall("node")
        if not net.get("name").startswith("unconnected")
    }
    assert actual == expected, (
        actual.items() - expected.items(),
        expected.items() - actual.items(),
    )


def tables():
    records = []
    for ref in BASE:
        key = "C3" if ref in ("C7", "C8", "C9", "C10", "C11") else ref
        if ref == "R6":
            rec = item("revC", "R6", "R3")
            rec.update(mpn=ORIGINAL["R6"]["MPN"])
        else:
            rec = item("revC", ref, key)
        records.append(rec)
    for a in DESIGNS:
        records.extend(m[-1] for m in parts(a) if m[-1])
    costs = []
    for a in ("revC", *DESIGNS):
        components = [r for r in records if r["arch"] == a]
        for n in (3, 10, 50):
            total = sum(r[f"usd_{n}"] for r in components)
            area = sum(r["keep_mm2"] for r in components)
            costs.append(
                {
                    "arch": a,
                    "batch": n,
                    "placements": len(components),
                    "parts_usd": total * n,
                    "placement_usd": n * len(components) * 0.035,
                    "batch_usd": (total + 0.035 * len(components)) * n,
                    "envelope_mm2": area,
                    "delta_mm2": area - (costs[0]["envelope_mm2"] if costs else area),
                    "max_height_mm": max(r["height_mm"] for r in components),
                    "missing_logic": a != "revC",
                }
            )
    return records, costs


if __name__ == "__main__":
    bom, money = tables()
    save("parts.csv", bom)
    save("cost.csv", money)
    for design in DESIGNS:
        sheet = parts(design)
        (HERE / (design + ".kicad_sch")).write_text(render(design, sheet))
        verify(design, sheet)
