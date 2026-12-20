import csv
import re
import subprocess
import argparse
import xml.etree.ElementTree as ET
from pathlib import Path

base = Path(__file__).resolve().parent
out = base / "out/review"
template = (base / "power.cir").read_text()


def topology():
    out.mkdir(parents=True, exist_ok=True)
    target = out / "nets.xml"
    subprocess.run(
        [
            "kicad-cli",
            "sch",
            "export",
            "netlist",
            "--format",
            "kicadxml",
            "-o",
            target,
            base / "page-turner.kicad_sch",
        ],
        check=True,
    )
    root = ET.parse(target)
    pins = {}
    for net in root.findall("./nets/net"):
        name = net.get("name").lstrip("/")
        for node in net.findall("node"):
            pins[node.get("ref"), node.get("pin")] = name
    values = {
        p.get("ref"): p.findtext("value") for p in root.findall("./components/comp")
    }
    expected = {
        "J1": {
            "A1": "GND",
            "B1": "GND",
            "A4": "USB5",
            "B4": "USB5",
            "A5": "CC1",
            "B5": "CC2",
            "A6": "DP",
            "A7": "DM",
            "B6": "DP",
            "B7": "DM",
        },
        "U1": {
            6: "LEFT",
            8: "DP",
            10: "DM",
            12: "VBUS",
            13: "RESET",
            20: "RF",
            22: "RF",
            26: "VDD",
            28: "SWDIO",
            30: "SWCLK",
            32: "RIGHT",
        },
        "U2": {1: "VBUS", 2: "GND", 3: "VBUS", 5: "REG"},
        "D1": {1: "LIMIT", 3: "SOURCE"},
        "D2": {1: "SOURCE", 2: "SOFT"},
        "D3": {1: "DP", 2: "GND"},
        "D4": {1: "DM", 2: "GND"},
        "D5": {1: "BCTRL", 2: "GATE", 3: "SINK"},
        "Q1": {1: "BCTRL", 2: "SOURCE", 3: "VDD"},
        "Q2": {1: "GATE", 2: "USB5", 3: "VBUS"},
        "SW3": {1: "BLEED", 2: "GND", 3: "RUN"},
        "BT1": {1: "CELL"},
        "BT2": {1: "GND"},
        "SW1": {1: "LEFT", 2: "GND"},
        "SW2": {1: "RIGHT", 2: "GND"},
    }
    for i, net in enumerate(
        ["GND", "SWDIO", "SWCLK", "RESET", "VDD", "VBUS", "CELL"], 1
    ):
        expected[f"TP{i}"] = {1: net}
    for part, connections in expected.items():
        for p, n in connections.items():
            assert pins[part, str(p)] == n, (part, p, n)
    lines = {row[0]: row[1:] for row in map(str.split, template.splitlines()) if row}
    aliases = {"0": "GND", "src": "SOURCE", "terminal": "CELL"}
    bulk = []
    for ref, value in values.items():
        if not re.fullmatch("[RC][0-9]+", ref):
            continue
        left, right, rating = lines[ref]
        assert sorted([pins[ref, "1"], pins[ref, "2"]]) == sorted(
            aliases.get(n, n.upper()) for n in (left, right)
        ), ref
        if rating == "{bulk}":
            assert value == "220u"
            bulk.append(ref)
        else:
            assert value.replace("R", "").replace("M", "meg") == rating, ref
    assert len(bulk) == 6
    assert values["D1"] == "BAS116,215" and values["Q1"] == values["Q2"] == "DMP2035U"
    assert values["D5"] == "BAS70-05,215"
    fault = 3.3 * 1.02 / (float(lines["R3"][2]) * 0.99)
    assert fault < 0.010
    print(
        f"Cell path, shorted D1 at 3.366 V and minimum R3: {fault * 1000:.3f} mA bound"
    )


def run(name, circuit):
    result = subprocess.run(
        ["ngspice", "-b"], input=circuit, text=True, capture_output=True, timeout=30
    )
    (out / (name + ".log")).write_text(result.stdout + result.stderr)
    result.check_returncode()
    measures = dict(re.findall(r"^([a-z_]+)\s+=\s+([-+.0-9e]+)", result.stdout, re.M))
    return {
        key: float(measures[key])
        for key in re.findall(r"^\.meas tran (\w+)", circuit, re.M)
    }


def startup(failures):
    for name, cell, host in [
        ("usb-only", False, True),
        ("cell-only", True, False),
        ("both", True, True),
    ]:
        s = template.split("Iradio")[0]
        s = re.sub(
            "^Vusb .*",
            "Vusb host 0 " + ("PWL(0 0 1m 0 2m 4.75)" if host else "0"),
            s,
            flags=re.M,
        )
        s = re.sub("^Vslider .*", "Vslider on 0 3", s, flags=re.M)
        s = s.replace(
            "Vcell cell 0 {cell_v}",
            "Vcell cell 0 PWL(0 0 1m 0 2m 2.7)" if cell else "Vcell cell 0 0",
        )
        if not cell:
            s = s.replace("Rcell cell terminal {cell_r}", "Rcell cell terminal 1e12")
        s += """
.tran 50u 1.5
.meas tran rise WHEN v(vdd)=1.7 RISE=1
.meas tran rail FIND v(vdd) AT=1.499
.meas tran peak MAX v(vdd)
.meas tran usb FIND v(vbus) AT=1.499
.meas tran peak_r MAX par('v(reg,soft)*v(reg,soft)/36')
.meas tran joules INTEG par('v(reg,soft)*v(reg,soft)/36')
.end
"""
        m = run(name, s)
        print(name, m)
        if m["rise"] > 0.060:
            failures.append(f"{name} rise {m['rise'] * 1000:.1f} ms > 60 ms")
        if host:
            assert m["rise"] < 0.06
        assert 1.7 < m["rail"] <= 3.6 and m["peak"] <= 3.6
        assert 4.35 <= m["usb"] <= 5.5 if host else m["usb"] < 0.01


def cold(cell, cap, delay, failures):
    filename = f"insert-{cell}-{cap}-{delay}"
    s = template.split("Iradio")[0].replace("bulk=100u", f"bulk={cap}u")
    s = s.replace("Vcell cell 0 {cell_v}", f"Vcell cell 0 PWL(0 0 1m 0 2m {cell})")
    s = re.sub("^Vusb .*", "Vusb host 0 0", s, flags=re.M)
    s = re.sub(
        "^Vslider .*",
        f"Vslider on 0 PWL(0 0 {delay} 0 {delay + 0.00001} 3)",
        s,
        flags=re.M,
    )
    s += f"""
Iboot vdd 0 PULSE(0 7m {delay + 0.005} 3u 3u 5m 10m 3)
.tran 50u {delay + 0.07}
.meas tran rise WHEN v(vdd)=1.7 RISE=1
.meas tran off MAX v(vdd) FROM=0 TO={delay}
.meas tran boot_min MIN v(vdd) FROM={delay + 0.004} TO={delay + 0.06}
.meas tran precharge FIND v(src) AT={delay}
.end
"""
    m = run(filename, s)
    elapsed = m["rise"] - delay
    print(filename, round(1e6 * elapsed, 1), "us to 1.7 V", m)
    assert 0 < elapsed < 0.060 and m["off"] < 0.01 and m["precharge"] >= 1.75
    if m["boot_min"] < 1.7:
        failures.append(f"{filename} boot {m['boot_min']:.4f} V < 1.7 V")
    if cell >= 2.7 or cap >= 100:
        assert m["boot_min"] >= 1.7


def shutdown():
    for cell in (2.5, 3.2):
        for host in (0, 5.25):
            s = template.split("Iradio")[0]
            s = s.replace("Vcell cell 0 {cell_v}", f"Vcell cell 0 {cell}")
            s = re.sub("^Vusb .*", f"Vusb host 0 {host}", s, flags=re.M)
            s = re.sub("^Vslider .*", "Vslider on 0 0", s, flags=re.M)
            s += """
.tran 5u 2m
.meas tran battery FIND i(Vcell) AT=1m
.meas tran input FIND i(Vusb) AT=1m
.meas tran vdd_off FIND v(vdd) AT=1m
.meas tran vbus_off FIND v(vbus) AT=1m
.end
"""
            m = run(f"off-{cell}-{host}", s)
            print("Steady OFF", cell, host, m)
            assert max(abs(m["input"]), abs(m["battery"])) < 1e-6
            assert max(m["vdd_off"], m["vbus_off"]) < 0.01


def sustained(failures):
    board = base.parent / "firmware/boards/page_turner/page_turner_defconfig"
    settings = dict(
        re.findall(r"^CONFIG_BT_PERIPHERAL_PREF_(\w+)=(\d+)$", board.read_text(), re.M)
    )
    request = {1.25 * int(settings[k]) for k in ("MIN_INT", "MAX_INT")}
    s = template.split("Iradio")[0]
    s = re.sub("^Vusb .*", "Vusb host 0 0", s, flags=re.M)
    s = re.sub("^Vslider .*", "Vslider on 0 3", s, flags=re.M)
    s += """
Iload vdd 0 PULSE(0 7m 5m 3u 3u 1.5m {interval})
.tran 100u 2
.meas tran low MIN v(vdd) FROM=5m TO=2
.end
"""
    with (out / "sustained.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(
            ["cell_V", "cell_ohm", "interval_ms", "requested_endpoint", "minimum_V"]
        )
        for cell, r in ((3, 20), (2.7, 45), (2.5, 60)):
            for ms in sorted({7.5, 15, 30, 100}.union(request)):
                name = f"radio-{cell}V-{r}R-{ms}ms"
                params = f".param cell_v={cell} cell_r={r} bulk=100u interval={ms}m"
                low = run(name, re.sub(r"^\.param .*", params, s, flags=re.M))["low"]
                writer.writerow([cell, r, ms, ms in request, low])
                if low < 1.7:
                    failures.append(f"{name} sustained {low:.4f} V < 1.7 V")
                if ms in request and cell >= 2.7:
                    assert low >= 1.8, name


def simulate():
    failures = []
    topology()
    shutdown()
    for cell in (2.5, 2.7):
        for cap in (55, 100, 220):
            cold(cell, cap, 3.0, failures)
    rows = []
    for cell, r, peak, ms in [
        (3, 20, 7, 1.5),
        (3, 20, 16, 1.5),
        (2.7, 45, 7, 1.5),
        (2.7, 45, 16, 1.5),
        (2.5, 60, 7, 1.5),
        (2.7, 45, 7, 5),
        (2.7, 45, 16, 5),
        (2.5, 60, 16, 5),
    ]:
        for c in [55, 80, 100, 120]:
            params = f".param cell_v={cell} cell_r={r} bulk={c}u pulse={peak}m duration={ms}m"
            name = f"{cell}V-{r}R-{c}u-{peak}mA-{ms}ms"
            m = run(name, re.sub(r"^\.param .*", params, template, flags=re.M))
            worst = min(m[k] for k in ["battery_min", "wired_min", "unplug_min"])
            status = (
                "brownout" if worst < 1.7 else "low margin" if worst < 1.8 else "pass"
            )
            print(name, status, m["battery_min"], flush=True)
            if worst < 1.7:
                failures.append(f"{name} burst {worst:.4f} V < 1.7 V")
            if peak <= 7 or ms <= 1.5 or (cell >= 2.7 and c >= 100):
                assert worst >= 1.7, name
            assert m["vbus_min"] >= 4.35 and m["reverse_max"] < 1e-8
            assert max(m["off_hot"], m["off_vdd"], m["off_usb"]) < 0.01
            assert -m["off_host"] < 1e-6
            rows.append(
                dict(
                    cell_V=cell,
                    cell_ohm=r,
                    each_uF=c,
                    pulse_mA=peak,
                    pulse_ms=ms,
                    status=status,
                    **m,
                )
            )
    with (out / "power.csv").open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=rows[0])
        w.writeheader()
        w.writerows(rows)
    startup(failures)
    sustained(failures)
    report = "".join("FAIL " + case + "\n" for case in failures)
    (out / "failures.txt").write_text(report)
    print(report, end="")
    return failures


def options():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Fail after reporting any supply or ramp violation",
    )
    return parser.parse_args()


def gate(failures, strict):
    if failures:
        print(f"HOLD — {len(failures)} electrical failures")
        if strict:
            raise SystemExit(1)


if __name__ == "__main__":
    args = options()
    gate(simulate(), args.strict)
