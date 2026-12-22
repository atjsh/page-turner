"""Integrate wake-qualified charge windows rather than claiming rated cell capacity."""

import csv
import sys
from itertools import product

from model import DESIGNS, HERE, Trial, save
from run import GRID, LINKS, cases

sys.path.insert(0, str(HERE.parents[1] / "single-cell"))
import runtime

NAMES = {
    "normal": "noSkip",
    "long": "granted",
    "baseline": "noSkip",
    "fast": "short",
    "pair": "busy",
    "retry": "retry",
    "refuse": "refused",
}


def read(name):
    with (HERE / name).open() as file:
        return list(csv.DictReader(file))


def measurements():
    evidence = read("traces.csv")
    out = {}
    for key, row in zip(cases(), evidence, strict=True):
        out[key] = row
    return out


def daily(evidence, profiles=LINKS):
    curves = [c for c in runtime.read("cells.csv") if c["id"] in ("P2032", "E2032")]
    rows = []
    for a, link in product(DESIGNS, profiles):
        series = [evidence[Trial(a, link, mv)] for mv in GRID]
        good = []
        stop = "grid"
        for r in series:
            if r["screen"] != "within":
                stop = r["screen"]
                break
            good.append(r)
        low = int(good[-1]["mv"]) if good else 0
        cap = {
            "limit_mV": low,
            "stop": stop,
            "dark_uA": max(float(row["dark_uA"]) for row in good or series),
            "min_input_V": min(
                (float(row["vin_run_min_V"]) for row in good if row["vin_run_min_V"]),
                default=1.8,
            ),
        }
        period = {"long": 120, "baseline": 45, "refuse": 7.5}.get(link, 90)
        name = NAMES[link]
        # Reuse pulse counting, then refer the active charge only to the converter input.
        for n in (1, 4):
            key = (a, "reference", runtime.SCENARIOS[name][1], period)
            demand = runtime.charge(
                "baseline" if link == "baseline" else "relaxed", name, a, n, {key: cap}
            )
            factor = (
                2.8 / (0.80 * cap["min_input_V"]) if a in ("battery", "common") else 1
            )
            background = 24 * cap["dark_uA"]
            # 19ms switched divider window per ADC read, conservatively charged at 3.1 V.
            adc_uAh = demand["awake_h"] * 0.019 / 2 * 3.1 / 4.15
            charge = (demand["daily_uAh"] - background) * factor + background + adc_uAh
            sleep = cap["dark_uA"]
            wait_uA = (
                sleep
                + factor * (3.75 + 7 * 0.753 * 1000 / (period * (1 + demand["skip"])))
                + adc_uAh / demand["awake_h"]
            )
            read_uA = (
                sleep
                + factor * (3.75 + (demand["reading_uAh"] + demand["keys_uAh"]) / 2)
                + adc_uAh / demand["awake_h"]
            )
            for curve in curves:
                amount = runtime.capacity(curve, low)
                reserve = runtime.capacity(curve, low + 50) if low else 0
                rows.append(
                    {
                        "arch": a,
                        "profile": link,
                        "sessions": n,
                        "cell": curve["id"],
                        "period_ms": period,
                        "skip": demand["skip"],
                        "wake_count": demand["reconnects"],
                        "sleep_h": demand["sleep_h"],
                        "awake_h": demand["awake_h"],
                        "wake_limit_mV": low,
                        "blocked": stop,
                        "window_count": len(good),
                        "min_input_V": cap["min_input_V"]
                        if a in ("battery", "common") and good
                        else None,
                        "conversion": factor,
                        "sleep_uA": sleep,
                        "reading_uA": read_uA,
                        "idle_uA": wait_uA,
                        "daily_uAh": charge,
                        "need_mAh": charge * 183 / 1000,
                        "available_mAh": amount,
                        "reserve_mAh": reserve,
                        "days": amount * 1000 / charge,
                        "days_reserved": reserve * 1000 / charge,
                        "target": reserve * 1000 >= charge * 183,
                    }
                )
    return rows


def isolation():
    # Limiting resistor by itself with the blocking device shorted. Neither a
    # normal leakage allowance nor a claim that each voltage can occur in one fault.
    for guard in ("passive", "active", "hard", "dual"):
        ohm = Trial("shared", "fast", guard=guard).limit
        for condition, delta in (
            ("LDO", 3.393),
            ("retained", 3.5),
            ("bypass", 5.5),
            ("reversed", 7),
        ):
            ma = 1000 * delta / (0.99 * ohm)
            yield {
                "guard": guard,
                "condition": condition,
                "upper_delta_V": delta,
                "ohm": ohm,
                "shorted_barrier_mA": ma,
                "limiter_mW": ma * delta,
                "over_100mW": ma * delta > 100,
                "under_5mA_NA": ma < 5 if condition != "reversed" else None,
                "under_10mA_EU": ma < 10 if condition != "reversed" else None,
                "remaining_active_barrier": guard == "dual",
                "cell_approval": "unresolved",
            }


def briefs(e):
    for a in DESIGNS:

        def get(case, mv=2900, ohm=45, arch=a, **kwargs):
            return e[Trial(arch, case, mv, ohm, **kwargs)]

        yield {
            "arch": a,
            "fast_V": get("fast")["vdd_min_V"],
            "fast_VIN": get("fast")["vin_run_min_V"],
            "pair_V": get("pair")["vdd_min_V"],
            "normal_V": get("normal")["vdd_min_V"],
            "cold_ms": get("cold")["first_240_ms"],
            "wired16_low_V": get("wired", 0, 20, loss=True, each=55)["loaded_V"],
            "excess_uC": get("attach", 0, 20, high=True)["excess_uC"],
            "restart_bounce": get("bounce")["unplug_cuts"],
            "resume_bounce_ms": get("bounce")["resume_ms"],
            "resume_long_ms": get("long-wire")["resume_ms"],
            "off_residual_uA": get("slider")["net_cell_uA"],
            "off_isolated_uA": get("slider", isolate=True)["net_cell_uA"],
            "sleep_uA": get("normal")["dark_uA"],
            "continuous_sense_uA": get("normal", adc="continuous")["dark_uA"],
            "reverse_on_ADC_fault_uA": get(
                "sense", 1800, 20, fault="sense-high", high=True
            )["return_adc_uA"],
            "release": "hold",
        }


if __name__ == "__main__":
    data = measurements()
    save("budget.csv", daily(data))
    save("limits.csv", list(isolation()))
    save("comparison.csv", list(briefs(data)))
