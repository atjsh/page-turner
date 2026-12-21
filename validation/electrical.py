"""Independent Page Turner pin, supply, symbol, population and fault checks."""

import csv
import re
import xml.etree.ElementTree as ET
from copy import deepcopy
from itertools import product
from pathlib import Path

import radio
import sexpdata as sex
from fab_geometry import Defect, children, one, require


def expected():
    pins = {}
    for line in Path(__file__).with_name("intent.txt").read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        net, *refs = line.split()
        for ref in refs:
            require(ref not in pins, ref + " listed twice")
            pins[ref] = net
    return pins


def clean(net):
    return "NC" if net.startswith("unconnected-") else net.lstrip("/")


def nets(pcb, xml):
    want = expected()
    layout = {}
    for fp in children(pcb, "footprint"):
        ref = children(fp, "property")[0][2]
        for p in children(fp, "pad"):
            if not p[1]:
                continue
            key = ref + "." + p[1]
            net = clean(one(p, "net", ""))
            require(
                key not in layout or (key == "J1.SH" and net == "GND"),
                f"{key} repeated",
            )
            layout[key] = net
    actual = {}
    for n in xml.findall("./nets/net"):
        for p in n.findall("node"):
            key = p.get("ref") + "." + p.get("pin")
            require(key not in actual, key + " duplicate netlist pin")
            actual[key] = clean(n.get("name"))
    for source, pins in (("KiCad PCB", layout), ("schematic", actual)):
        bad = sorted(k for k in want.keys() | pins.keys() if want.get(k) != pins.get(k))
        require(not bad, f"{source} net mismatch at {', '.join(bad[:12])}")
    return f"{len(want)} unique pins including shield, no-connects, TP1–7, BAT, VBUS, RF and both keys."


def courts(pcb):
    count = 0
    for fp in children(pcb, "footprint"):
        ref = children(fp, "property")[0][2]
        layer = "B.CrtYd" if ref in ("SW1", "SW2") else "F.CrtYd"
        for item in (
            fp,
            sex.loads(
                (
                    Path("pcb/PageTurner.pretty")
                    / (fp[1].split(":")[-1] + ".kicad_mod")
                ).read_text()
            ),
        ):
            require(
                any(
                    one(o, "layer") == layer
                    for kind in ("fp_rect", "fp_poly")
                    for o in children(item, kind)
                ),
                ref + " missing " + layer,
            )
        count += 1
    return f"{count} board and matching library clearances, including reverse-side key housings."


def models(xml):
    deck = Path("pcb/power.cir").read_text()
    lines = {a[0]: a[1:] for a in (s.split() for s in deck.splitlines()) if a}
    alias = {"0": "GND", "src": "SOURCE", "terminal": "CELL"}
    pins = expected()
    values = {
        a.get("ref"): a.findtext("value") for a in xml.findall("./components/comp")
    }
    count = 0
    for ref, value in values.items():
        if not re.fullmatch("[RC][0-9]+", ref):
            continue
        a, b, rating = lines[ref]
        pair = sorted(alias.get(n, n.upper()) for n in (a, b))
        require(
            pair == sorted(pins[ref + "." + k] for k in ("1", "2")),
            ref + " SPICE terminal mismatch",
        )
        expected_value = (
            "{bulk}" if value == "220u" else value.replace("R", "").replace("M", "meg")
        )
        require(rating == expected_value, ref + " SPICE value mismatch")
        count += 1
    require(count == 30, "Missing passive(s)")
    for ref, value in {
        "R3": "390R",
        "R4": "680k",
        "R6": "47R",
        "R7": "2M",
        "R10": "2.7M",
        "R11": "3.3M",
        "R12": "2M",
        "R13": "300k",
        "R14": "2M",
        "R15": "300k",
        "C2": "4.7u",
        "C15": "10n",
        "D1": "BAS70,215",
        "D2": "BAT54H,115",
        "U3": "TPS3899PL16DSERQ1",
        "U4": "TPS22917DBVR",
        "U1": "ISP1807-LR",
        "Q2": "DMP2035U",
        "U2": "TPS70933DBVR",
    }.items():
        require(values[ref] == value, ref + " needs model review")
    for net in (
        "D1 limit src",
        "D2 soft src",
        "M2 vbus gate usb5 usb5",
        "Bpass src vdd",
        "Sok ref det uv 0",
        "Sreset en 0",
        "Sdrive src en",
        "Boff uv 0",
        "Brun run 0",
        "Sqod vdd 0",
    ):
        require("\n" + net + " " in deck, "missing path " + net)
    dts = Path("firmware/boards/page_turner/page_turner.dts").read_text()
    for token in (
        "&gpio0 26",
        "&gpio0 8",
        "NRF_SAADC_AIN3",
        "zephyr,input-positive = <9>",
    ):
        require(token in dts, token + " missing in board definition")
    return f"{count} passive values and endpoints, device identities, source paths and input assignments."


def safety():
    # For a correctly installed single primary cell only. 3% is the handbook example.
    max_usb = 3.3 * 1.01 + 0.010 + 0.050
    i = max_usb / (390 * 0.99)
    watts = max_usb**2 / (47 * 0.99)
    budget = 225 * 0.03 / (5 * 365 * 24) * 1e6
    require(i < 0.010 and watts < 0.330, "R3 fault limit or R6 peak power")
    require(100 < budget, "D1 25 °C rating fails hypothetical five-year charge budget")
    vmax = max(
        3.5 * lo / (hi + lo)
        for hi, lo in [
            (4e6 * 0.99, 150e3 * 1.01),
            (2e6 * 0.99, 150e3 * 1.01),
            (4e6 * 0.99, 300e3 * 1.01),
        ]
    )
    require(vmax < 0.3, "ADC input overdrive at zero VDD")
    # Worst DC trip estimates with a grounded output when disabled and unity gain on.
    rises = []
    stops = []
    for a, b, c, t, h, leak in product(
        (0.99, 1.01),
        (0.99, 1.01),
        (0.99, 1.01),
        (0.975, 1.025),
        (0.03, 0.07),
        (0, 100e-9),
    ):
        top, bot, fb = 680e3 * a, 2.7e6 * b, 3.3e6 * c
        g = 1 / top + 1 / bot + 1 / fb
        rises.append((1.6 * t * (1 + h) * g + leak) * top)
        stops.append((1.6 * t * g + leak) / (1 / top + 1 / fb))
    require(
        min(stops) > 1.75 and max(stops) < 2.3 and max(stops) < min(rises),
        "UVLO limits overlap",
    )
    return (
        f"Shorted D1 ≤{1000 * i:.3f} mA at 3.393 V into 0 V. R6 ≤{1000 * watts:.1f} mW. ADC ≤{vmax:.3f} V at 3.5 V including one divider fault. "
        f"Estimated start {min(rises):.3f}–{max(rises):.3f} V, cutoff {min(stops):.3f}–{max(stops):.3f} V. D1-only five-year allowance {budget:.1f} nA."
    )


def falsify(board, xml):
    for tool, args, match in [
        (nets, (board, xml), "J1.A6"),
        (courts, (board,), "missing"),
    ]:
        copy = deepcopy(board)
        if tool == nets:
            connector = next(
                x
                for x in children(copy, "footprint")
                if children(x, "property")[0][2] == "J1"
            )
            for pad in children(connector, "pad"):
                if pad[1] in ("A6", "A7"):
                    children(pad, "net")[0][1] = (
                        "/USB_N" if pad[1] == "A6" else "/USB_P"
                    )
        else:
            fp = next(x for x in children(copy, "footprint") if children(x, "fp_rect"))
            fp.remove(children(fp, "fp_rect")[0])
        try:
            tool(copy, *args[1:])
        except Defect as ex:
            if match not in str(ex):
                raise
        else:
            raise Defect("Faulty board accepted")
    return "Rejected a USB A-row swap and a deleted courtyard on separate in-memory copies."


def screen(review, report, legacy=False):
    board = sex.loads(Path("pcb/page-turner.kicad_pcb").read_text())
    xml = ET.parse(review / "nets.xml")
    tests = [
        ("Pin groups", nets, (board, xml)),
        ("Assembly clearances", courts, (board,)),
    ]
    if legacy:
        report(
            "Original sensing and startup",
            "fail",
            "No cell ADC, hardware UVLO or switched-rail delay. Compared against revision C intent.",
        )
    else:
        tests.extend(
            [
                ("Model linkage", models, (xml,)),
                ("Component limits", safety, ()),
                ("Source fault injection", falsify, (board, xml)),
            ]
        )
    for name, fn, args in tests:
        try:
            report(name, "pass", fn(*args))
        except Defect as exc:
            report(name, "fail", str(exc))
    if not legacy:
        standby = 3 * (1 / 680e3 + 1 / 4.15e6)
        cap_sensitivity = 6 * 3 * 220e-6 / 50
        injection = (3.393 - 1.8) / 3.96e6
        report(
            "Leakage sensitivity",
            "incomplete",
            f"At 3 V, OFF supervisor and ADC resistor estimate {standby * 1e6:.2f} µA plus devices and leakage. A 50 Ω·F constant-resistance sensitivity adds {cap_sensitivity * 1e6:.1f} µA across six caps. A failed high AIN3 at 3.393 V could source {injection * 1e9:.0f} nA to a 1.8 V cell. Bound actual leakage and verify pin states.",
        )
    report(
        "Battery safety evidence",
        "incomplete",
        "Require whole-circuit worst-case leakage over temperature and life, fault review including probe injection and reversed cells, capacitor bias/aging/leakage, regulator stability and actual current profiles.",
    )
    report(
        "Instrumented verification",
        "needs hardware",
        "Scope U1 VDD, VBUS, cell current, GPIO protection and inrush with a cell simulator. Confirm isolation before fitting a CR2032. Use a high-impedance SWD voltage reference.",
    )


def power_summary(out, report, legacy):
    failures = (out / "failures.txt").read_text().splitlines()
    if legacy:
        report(
            "Original supply regressions",
            "fail" if failures else "pass",
            f"{len(failures)} electrical failures. " + " / ".join(failures),
        )
        require(
            [
                sum(" " + k + " " in r for r in failures)
                for k in ("rise", "boot", "burst", "sustained")
            ]
            == [1, 1, 5, 4],
            "Unexpected baseline",
        )
        report(
            "Power baseline reproduced",
            "pass",
            "One slow insertion, one low boot, five burst and four sustained failures.",
        )
        return
    with (out / "power.csv").open() as f:
        rows = list(csv.DictReader(f))
    regular = [r for r in rows if not r["case"].endswith("-fine")]
    require(
        len(regular) == 148 and len({r["case"] for r in regular}) == 148,
        "Missing or duplicate power runs",
    )
    for key, n in {
        "radio": 18,
        "burst": 32,
        "cold": 12,
        "interaction": 24,
        "inrush": 4,
        "handover": 16,
    }.items():
        require(sum(r["kind"] == key for r in regular) == n, "Case count " + key)
    require(len(failures) == sum(r["status"] == "fail" for r in rows), "Failure count")
    inrush = [r for r in rows if r["kind"] == "inrush"]
    peak = max(float(r["peak_host_A"]) for r in inrush)
    excess = max(float(r["inrush_excess_uC"]) for r in inrush)
    report(
        "USB source envelope",
        "incomplete",
        f"Nominal 100 µs attach, 1.5/5.17 µF C2 and 200/600 µs startup. Peak {peak:.3f} A, integrated excess over 100 mA ≤{excess:.2f} µC. Need measured inrush, sub-1.8 V reverse leakage, C2 bias and ESR, line transients and host tests.",
    )

    for kind in sorted({r["kind"] for r in regular}):
        all_cases = [r for r in rows if r["kind"] == kind]
        cases = [r for r in regular if r["kind"] == kind]
        bad = [r for r in all_cases if r["status"] == "fail"]
        adverse = " / ".join(
            r["case"] + " " + r["reason"] + f" (min {float(r['minimum_V']):.3f} V)"
            for r in bad
        )
        outcomes = ", ".join(
            f"{sum(r['result'] == k for r in cases)} {k}"
            for k in sorted({r["result"] for r in cases})
        )
        ramps = [float(r["rise_ms"]) for r in cases if r["rise_ms"]]
        suffix = f" Longest driven rise {max(ramps):.3f} ms." if ramps else ""
        report(
            "Power / " + kind,
            "fail" if bad else "pass",
            f"{outcomes}.{suffix} " + adverse,
        )
    report(
        "Time step refinement",
        "fail" if any("step-dependent" in f for f in failures) else "pass",
        f"{len(rows) - len(regular)} repeats at quarter step. See power.csv for minima, start counts and shutdown timing.",
    )
    radio.compare(out, report)
