"""Join the independent studies. Build a portable local comparison and CSV."""

import base64
import csv
import json
from pathlib import Path

from cost import CARRIERS, RADIOS

HERE = Path(__file__).resolve().parent
SLOTS = {
    "compact": "Single CR2032",
    "tall": "Two CR1632 across",
    "high": "Two CR2025 stacked",
    "stacked": "Two CR2032 stacked",
    "wide-tall": "Two CR2032 across",
    "long-stack": "Two CR2032 · deeper stack",
}
TARGET = {
    "ISP1807-LR": "nRF52840",
    "ISP1907-HT": "nRF52833",
    "ISP2053-AX": "nRF5340",
    "STM32WB5MMG": "STM32WB",
    "DA14695MOD": "DA14695",
}


def read(name):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f))


def profile(cap):
    if cap == "long-stack-original":
        shapes = json.loads((HERE / "shape/long.json").read_text())
        (shape,) = [s for s in shapes if s["case"] == cap and s["shield"] == "extended"]
        views = {
            tuple(v["direction"]): (
                shape["fixed_mm"],
                *v["switch_pixels_rest_left_right"],
            )
            for v in shape["extra_corner_sweep"]
        }
    else:
        (shape,) = [s for s in read("shape/results.csv") if s["case"] == cap]
        views = {
            (v["x"], v["y"], v["z"]): tuple(
                float(v[k])
                for k in ("motion_min_mm", "rest_mm2", "left_mm2", "right_mm2")
            )
            for v in read("shape/angles.csv")
            if v["case"] == cap and v["shield"] == "extended"
        }
    if (
        shape["status"] != "clear"
        or len(views) != 12
        or any(gap <= 0 or any(exposed) for gap, *exposed in views.values())
    ):
        raise ValueError(f"Profile conflict {cap}")
    return shape


def min_v(scenarios, corner, profile="proxy"):
    matches = [
        x for x in scenarios if x["corner"] == corner and x["profile"] == profile
    ]
    if len({r["ESR_ohm"] for r in matches}) != 2:
        raise ValueError("Incomplete cell resistance sweep")
    return min(float(x["VDD_low_V"]) for x in matches)


def matrix():
    direct = read("power/direct.csv")
    runtime = read("power/runtime.csv")
    fits = json.loads((HERE / "setback.json").read_text())
    costs = read("costs.csv")
    for carrier, label in SLOTS.items():
        cell, n, *_ = CARRIERS[carrier]
        paths = str(n)
        requested = "required" if n == 2 else "single"
        cap = carrier + ("-half" if carrier == "wide-tall" else "-original")
        shape = profile(cap)
        for radio, chip in TARGET.items():
            clearance = None
            fit = "unverified"
            if radio.startswith("ISP"):
                setback = 1.0 if radio == "ISP2053-AX" else 0.55
                if n == 2:
                    (chosen,) = [
                        t
                        for t in fits
                        if t["shell"] == carrier
                        and t["setback_mm"] == setback
                        and not t["shift"]
                    ]
                    clearance = chosen["clearance"]
                    fit = chosen["limit"]
                else:
                    # Same centered bare-cell test as validation/fab_cam.py.
                    # Tapered's rear edge, half the module length, then cell radius.
                    clearance = round(14.9 - setback - 4 - 10, 3)
                    fit = "bare cell to antenna"
            bills = {
                f"{c['qty']}/{c['layers']}": round(float(c["each"]), 2)
                for c in costs
                if c["carrier"] == carrier
                and c["mode"] == requested
                and c["radio"] == radio
                and c["qty"] == c["populated"]
                and c["usb_tabs"] == "manual"
            }
            if len(bills) != 6 or radio not in RADIOS:
                raise ValueError("Missing cost rows")
            for r in ["910"] if cell == "CR1632" else ["390", "750"]:
                scenarios = [
                    v
                    for v in direct
                    if v["radio"] == radio
                    and v["cell"] == cell
                    and v["R_ohm"] == r
                    and v["paths"] == paths
                    and v["interval_ms"] == "7.5"
                ]
                normal = min_v(scenarios, "nom")
                loss = min_v(scenarios, "lossy")
                cpu = min_v(scenarios, "lossy", "overlap")
                warn = float(scenarios[0]["warning_V"])
                budgets = sorted(
                    float(v["budget_days"])
                    for v in runtime
                    if v["radio"] == radio
                    and v["cell"] == cell
                    and v["R_ohm"] == r
                    and v["mode"] == requested
                    and v["interval_ms"] == "30"
                    and v["idle"] == "slider"
                )
                lo, hi = budgets
                yield {
                    "shell": carrier,
                    "arrangement": label,
                    "pad_trial": cap,
                    "size": " × ".join(
                        f"{float(shape[k + '_mm']):.1f}"
                        for k in ("width", "depth", "height")
                    ),
                    "carrier_clearance_mm": clearance,
                    "tray_limit": fit,
                    "radio": radio,
                    "chip": chip,
                    "R_ohm": int(r),
                    "warning_V": warn,
                    "nominal_V": normal,
                    "lossy_V": loss,
                    "cpu_V": cpu,
                    "lossy_margin_mV": round(1000 * (loss - warn)),
                    "budget_low_days": lo,
                    "budget_high_days": hi,
                    **bills,
                    "release": "HOLD",
                }


def report(data):
    template = (HERE / "report.template.html").read_text()
    html = template.replace(
        "@@DATA@@", json.dumps(data, ensure_ascii=False, allow_nan=False)
    )
    waves = json.loads((HERE / "supply/waves.json").read_text())
    bursts = read("supply/burst.csv")
    assert len(waves) == len(bursts) == 24
    for row in bursts:
        pts = waves[row["id"]]
        assert abs(min(p[1] for p in pts) - float(row["overall_V"])) < 0.0001
        row["points"] = pts
    html = html.replace("@@BURSTS@@", json.dumps(bursts, allow_nan=False))
    for key in [
        "tray/service.svg",
        "cutaway.svg",
        "shape/ratios.png",
        "shape/bases.png",
        "shape/pads.png",
        "shape/extended.png",
        "shape/long.png",
        "long.svg",
    ]:
        media = "image/svg+xml" if key.endswith("svg") else "image/png"
        content = base64.b64encode((HERE / key).read_bytes()).decode()
        html = html.replace("@@" + key + "@@", f"data:{media};base64,{content}")
    return html


if __name__ == "__main__":
    data = list(matrix())
    with (HERE / "comparison.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(data[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(data)
    html = report(data)
    out = HERE.parents[1] / "var/architecture/comparison.html"
    out.parent.mkdir(exist_ok=True, parents=True)
    out.write_text(html)
    print(len(data), "comparisons in", out)
