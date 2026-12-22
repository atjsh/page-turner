"""Conditional charge budgets for a bonded reader. Never release hardware from this table."""

import csv
from collections import defaultdict
from itertools import pairwise, product
from pathlib import Path

from links import failed_attempt, initial

HERE = Path(__file__).resolve().parent
PROFILES = {
    # no sleep and sleep-only form the control pair
    "baseline": (45, 60, 9, False),
    "sleep": (45, 60, 9, True),
    "relaxed": (90, 120, 9, True),
    "slow": (150, 180, 6, True),
    "quiet": (150, 180, 9, True),
}
# initial and steady event assumptions are explicit. None is a physical capture.
SCENARIOS = {
    "granted": ("reference", "granted", True),
    "reading": ("reference", "reading", True),
    "noSkip": ("reference", "reading", False),
    "lossy": ("stress", "reading", False),
    "retry": ("reference", "retry", False),
    "busy": ("reference", "busy", False),
    "short": ("reference", "short", False),
    "refused": ("reference", "refused", False),
}
TARGET = 183


def read(name):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f))


def save(name, rows):
    with (HERE / name).open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0], lineterminator="\n")
        writer.writeheader()
        for row in rows:
            writer.writerow(
                {k: round(v, 6) if isinstance(v, float) else v for k, v in row.items()}
            )


def capacity(cell, stop_mv):
    """Integrate V/R on piecewise linear source curves. Never bridge a brownout."""
    points = [tuple(map(int, p.split(":"))) for p in cell["points_h_mV"].split()]
    if points[0][0] != 0 or not stop_mv:
        return 0.0
    total = 0.0
    for (t0, v0), (t1, v1) in pairwise(points):
        if t1 <= t0:
            raise ValueError("Bad discharge timestamps")
        if v0 < stop_mv:
            break
        end = max(stop_mv, v1)
        frac = 1 if end == v1 else (v0 - end) / (v0 - v1)
        total += (v0 + end) * 0.5 * frac * (t1 - t0) / (float(cell["load_kohm"]) * 1000)
        if v1 < stop_mv:
            break
    return min(total, float(cell["rated_mAh"]))


def screens(rows):
    groups = defaultdict(list)
    for r in rows:
        groups[
            (r["option"], r["condition"], r["link"], float(r["interval_ms"]))
        ].append(r)
    result = {}
    for key, group in groups.items():
        good = []
        reason = "grid end"
        for r in sorted(group, key=lambda r: -int(r["mV"])):
            if r["stop"] != "ok":
                reason = r["stop"]
                break
            good.append(r)
        # Retain only a contiguous passing run from the highest voltage.
        result[key] = {
            "limit_mV": int(good[-1]["mV"]) if good else 0,
            "stop": reason,
            # Reserve the highest simulated quiescent current in the passing range.
            "dark_uA": max(float(r["dark_A"]) * 1e6 for r in (good or group)),
            "min_input_V": min((float(r["supply_V"]) for r in good), default=1.80),
        }
    return result


def charge(profile, scenario, option, visits, screen):
    lo, hi, latency, sleep = PROFILES[profile]
    condition, link, skip = SCENARIOS[scenario]
    period = {"granted": hi, "short": 90, "refused": 7.5}.get(link, lo)
    # Only the relaxed profile has separate fast initial link trials.
    if link in ("busy", "short", "refused", "retry") and profile != "relaxed":
        raise ValueError(profile)
    cap = screen[(option, condition, link, period)]
    n = visits if sleep else 0
    initial_ms, width, connect_events = initial(link)
    ms_per_event = width + 0.003
    retry = failed_attempt(link)
    extra_ms = sum(t * count for _, t, _, count in retry)
    extra_uC = sum(7 * (w + 0.003) * count for _, _, w, count in retry)
    start = n * (1.050 + (extra_ms + connect_events * initial_ms) / 1000)
    reading = 7200.0
    tail = visits * 900.0 if sleep else 86400 - reading
    asleep = 86400 - tail - reading - start
    if asleep < 0:
        raise ValueError("Schedule too long")
    # Charge in microcoulombs. Widths include the two triangular 3 us edges.
    wake = n * (
        3 * 8.003 + 10 * 7 * 3.003 + extra_uC + connect_events * 7 * ms_per_event
    )
    # Reserve two complete connection events per successful HID tap. The rest of
    # each session is modeled as idle opportunities or continuous full traffic.
    pages = 200 * 7 * 1.503
    quiet_ms = period * (latency + 1 if skip else 1)
    idle = tail * 1000 / quiet_ms * 7 * 0.753
    remainder = reading * 1000 - 200 * period
    if remainder < 0:
        raise ValueError("Page turns exceed available events")
    radio = remainder / quiet_ms * 7 * (0.753 if skip or link == "refused" else 1.503)
    # Auxiliary work above the DC network. Permit a per-scan allowance even
    # during connected idle. No scanning in System OFF.
    work = reading + tail + start
    aux = work * (3.0 if condition == "reference" else 12.0)
    adc = work / 2 * 1.5
    # Bound conversion using the lowest modeled input for the accepted range.
    factor = 3 / (0.80 * cap["min_input_V"]) if option.startswith("boost") else 1.0
    dark = cap["dark_uA"] * 24
    current = {
        k + "_uAh": v * factor / 3600
        for k, v in {
            "wake": wake,
            "keys": pages,
            "reading": radio,
            "waiting": idle,
            "scans": adc,
            "logic": aux,
        }.items()
    }
    total = sum(current.values()) + dark
    return dict(
        option=option,
        profile=profile,
        scenario=scenario,
        sessions=visits,
        interval_ms=period,
        skip=latency if skip else 0,
        sleep_h=asleep / 3600,
        awake_h=work / 3600,
        connect_s=start,
        reconnects=n,
        attempts=n * (1 + bool(retry)),
        **cap,
        transfer=factor,
        background_uAh=dark,
        **current,
        daily_uAh=total,
        avg_uA=total / 24,
        need_mAh=total * TARGET / 1000,
    )


def calculate():
    cells = read("cells.csv")
    screen = screens(read("wakes.csv"))
    charges = []
    results = []
    for option, profile, scenario, n in product(
        dict.fromkeys(k[0] for k in screen), PROFILES, SCENARIOS, (1, 4)
    ):
        if scenario in ("busy", "short", "refused", "retry") and profile != "relaxed":
            continue
        row = charge(profile, scenario, option, n, screen)
        charges.append(row)
        for cell in cells:
            limit = row["limit_mV"]
            avail = capacity(cell, limit)
            cautious = capacity(cell, limit + 50) if limit else 0.0
            days = avail * 1000 / row["daily_uAh"]
            low = cautious * 1000 / row["daily_uAh"]
            status = (
                "no window"
                if not avail
                else "short"
                if days < TARGET
                else "sensitive"
                if low < TARGET
                else "budget"
            )
            results.append(
                {
                    "cell": cell["id"],
                    "option": option,
                    "profile": profile,
                    "scenario": scenario,
                    "sessions": n,
                    "limit_mV": limit,
                    "available_mAh": avail,
                    "need_mAh": row["need_mAh"],
                    "days": days,
                    "cautious_days": low,
                    "dark_ceiling_uA": (
                        avail * 1000 / TARGET - row["daily_uAh"] + row["background_uAh"]
                    )
                    / 24,
                    "result": status,
                }
            )
    return charges, results


if __name__ == "__main__":
    charges, results = calculate()
    save("daily.csv", charges)
    save("runtime.csv", results)
    print(len(charges), "daily budgets,", len(results), "conditional cell comparisons")
