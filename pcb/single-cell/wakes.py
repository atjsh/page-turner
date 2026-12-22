"""Charge and voltage checkpoints from a single uninterrupted sleep-to-reading trace."""

import argparse
import csv
import hashlib
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path

from links import failed_attempt, initial
from power import trials

HERE = Path(__file__).resolve().parent
WORK = HERE.parents[1] / "var/single-cell/wakes"
# Treat the voltage from a cell maker's continuous discharge plot as the source
# voltage, with a second explicit series loss. This biases the estimate low.
GRID = (3100, 3000, 2975, 2950, 2925, 2900, 2875, 2850, 2825, 2800, 2750, 2700, 2650)
INPUTS = {"reference": ("nom", 45), "stress": ("lossy", 100)}


class WakeCase(trials.Case):
    @property
    def cell(self):
        _, condition, mv = self.state.split("-")
        return int(mv) / 1000, INPUTS[condition][1]


def cases():
    for option, condition, mv in product(trials.OPTIONS, INPUTS, GRID):
        for link, interval in [
            ("reading", 45),
            ("reading", 90),
            ("reading", 150),
            ("short", 90),
            ("busy", 90),
        ]:
            yield option, condition, mv, link, interval

    for option, condition, mv in product(trials.OPTIONS, INPUTS, GRID):
        for link, interval in [
            ("granted", 60),
            ("granted", 120),
            ("granted", 180),
            ("refused", 7.5),
        ]:
            yield option, condition, mv, link, interval

    for option, condition, mv in product(trials.OPTIONS, INPUTS, GRID):
        yield option, condition, mv, "retry", 90


def generate(option, condition, mv, link, interval, *, fine=False):
    state = f"cell-{condition}-{mv}"
    corner = INPUTS[condition][0]
    base = trials.deck(WakeCase(option, state, corner, "run", interval))
    t, width, n = initial(link)
    restart = 1050
    retry = []
    for name, period, flat, count in failed_attempt(link):
        retry.append(trials.pulse(name, restart, period, flat, count))
        restart += period * count
    change = restart + n * t
    end = change + 3000
    # DC start represents extended sleep. No cold insertion or USB power.
    pulse = trials.pulse
    # On refusal, put one full HID press/release at the end of negotiation
    # under sustained load. Keep sending short events after that tap.
    turn = (
        [
            pulse("tap", change, interval, 1.5, 2),
            pulse("turn", change + 2 * interval, interval, 0.75),
        ]
        if link == "refused"
        else [pulse("turn", change, interval, 1.5)]
    )
    stimulus = "\n".join(
        [
            pulse("boot", 5, 20000, 8, 1, 3),
            pulse("advertise", 40, 100, 3, 10),
            *retry,
            pulse("initial", restart, t, width, n),
            *turn,
        ]
    )
    body = trials.replace(base, pulse("run", 5, interval, 1.5), stimulus)
    head = body.split(".tran ")[0]
    signals = {
        "dark_A": "avg i(vcell) from=1m to=4m",
        "sleep_V": "find v(vdd) at=4m",
        "boot_V": "min v(vdd) from=5m to=39m",
        "adc_V": "find v(vsense) at=20m",
        "ready_V": "find v(vdd) at=20m",
        "advert_V": "min v(vdd) from=39m to=1050m",
        "connect_V": f"min v(vdd) from=1050m to={change}m",
        "turn_V": f"min v(vdd) from={change}m to={end}m",
        "cell_V": "min v(terminal)",
        "supply_V": "min v(supply)",
        "peak_A": "min i(vcell)",
    }
    measures = "\n".join(f".meas tran {k} {v}" for k, v in signals.items())
    step = 50 if fine else 350
    return head + f".tran {step}u {end}m\n{measures}\n.end\n", signals


def run(pair):
    i, key = pair
    fine = i < 0
    deck, keys = generate(*key, fine=fine)
    folder = WORK / f"{i:04d}"
    folder.mkdir(exist_ok=True, parents=True)
    path = folder / "wake.cir"
    path.write_text(deck)
    p = subprocess.run(
        ["ngspice", "-b", path.name],
        cwd=folder,
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    log = p.stdout + p.stderr
    (folder / "run.log").write_text(log)
    if p.returncode or "aborted" in log or "failed!" in log.lower():
        raise ValueError(f"ngspice failed in {folder}")
    values = {}
    for name in keys:
        m = re.search(
            rf"^{name}\s*=\s*([-+0-9.eE]+)", log, re.IGNORECASE | re.MULTILINE
        )
        if not m:
            raise ValueError(f"Missing {name} in {folder}")
        values[name] = float(m[1])
    for k in ("peak_A", "dark_A"):
        values[k] = -values[k]
    option, condition, mv, link, interval = key
    row = dict(
        id=i,
        option=option,
        condition=condition,
        mV=mv,
        ohm=INPUTS[condition][1],
        link=link,
        interval_ms=interval,
        **values,
    )
    return dict(**row, stop=stop(row), sha256=hashlib.sha256(deck.encode()).hexdigest())


def stop(row):
    if row["sleep_V"] < 2.4:
        return "sleep"
    if row["boot_V"] <= 2.3:
        return "boot"
    if row["adc_V"] * 4150 / 150 < 2.65 or row["ready_V"] < 2.4:
        return "ADC"
    if row["cell_V"] <= 2.5:
        return "cell"
    for phase in ("advert", "connect", "turn"):
        if row[phase + "_V"] <= 2.3:
            return phase
    if row["option"].startswith("boost") and row["supply_V"] < 1.8:
        return "converter"
    return "ok"


def save(path, rows):
    with path.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=rows[0], lineterminator="\n")
        w.writeheader()
        w.writerows(rows)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument(
        "--reuse",
        action="store_true",
        help="Reuse saved results only for identical inputs",
    )
    args = ap.parse_args()
    prior = {}
    if args.reuse and (HERE / "wakes.csv").is_file():
        with (HERE / "wakes.csv").open() as f:
            prior = {r["sha256"]: r for r in csv.DictReader(f)}

    def simulate(item):
        i, key = item
        old = prior.get(hashlib.sha256(generate(*key)[0].encode()).hexdigest())
        if old and int(old["id"]) == i:
            return old
        return run(item)

    configs = list(cases())
    checks = [
        (k, "reference", mv, "reading", 90)
        for k in trials.OPTIONS
        for mv in (2900, 3000)
    ]
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        rows = list(pool.map(simulate, enumerate(configs)))
        refined = list(pool.map(run, [(-i, k) for i, k in enumerate(checks, 1)]))
    save(HERE / "wakes.csv", rows)
    save(HERE / "refined.csv", refined)
    print(len(rows), "wake trials,", len(refined), "refinements")


if __name__ == "__main__":
    main()
