"""Optional 8-second radio margin probes. Keep the full suite's acceptance cases intact."""

import csv
import math
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
sys.path.insert(0, str(root))
from pcb.power import circuit

out = root / "var/validation/radio-margin"


def run(case):
    period, amplitude, capacitance, fine = case
    name = f"{period}ms-{amplitude}mA-{capacitance}uF" + ("-fine" if fine else "")
    job = {
        "kind": "interaction",
        "v": 3,
        "r": 20,
        "c": capacitance,
        "i": amplitude,
        "interval": period,
    }
    base = circuit(job, fine).split(".control")[0]
    deck, changed = re.subn(r"(?m)^(\.tran \S+) 2$", r"\g<1> 8.001", base)
    if changed != 1:
        raise ValueError("Expected the 2 s radio stimulus")
    deck += """.control
run
meas tran early min v(vdd) from=0.005 to=2
meas tran late min v(vdd) from=6 to=8
meas tran low min v(vdd) from=0.005 to=8
meas tran enabled min v(en) from=0.005 to=8
meas tran reached find v(vdd) at=8
quit
.endc
.end
"""
    (out / (name + ".cir")).write_text(deck)
    result = subprocess.run(
        ["ngspice", "-b"],
        cwd=out,
        input=deck,
        capture_output=True,
        text=True,
        timeout=90,
        check=True,
    )
    log = result.stdout + result.stderr
    (out / (name + ".log")).write_text(log)
    if re.search("aborted|timestep too small|error:", log, re.IGNORECASE):
        raise RuntimeError(name)

    def number(key):
        value = float(re.search(r"(?m)^" + key + r"\s+=\s+(\S+)", log)[1])
        if not math.isfinite(value):
            raise ValueError(name)
        return value

    early, late, minimum, enabled, _ = [
        number(k) for k in ("early", "late", "low", "enabled", "reached")
    ]
    if enabled < 1 or abs(minimum - min(early, late)) > 0.0001:
        raise ValueError(f"{name} left the enabled regime or had an interior minimum")
    return (*case, early, late, minimum, round(1000 * (minimum - 2.3), 3))


def main():
    out.mkdir(parents=True, exist_ok=True)
    cases = [
        (7.5, 7, 55),
        (7.5, 7, 100),
        (7.5, 7, 120),
        (7.5, 4, 100),
        (7.5, 4.25, 100),
        (7.5, 4.5, 100),
        (7.5, 5, 100),
        (11.25, 7, 100),
        (12.5, 7, 100),
        (15, 7, 100),
        (45, 7, 100),
        (60, 7, 100),
    ]
    with ThreadPoolExecutor(max_workers=4) as pool:
        rows = list(pool.map(run, [(*c, False) for c in cases]))
        near = [row for row in rows if abs(row[-1]) < 30 or row[:3] == (7.5, 7, 100)]
        for before, after in zip(
            near, pool.map(run, [(*r[:3], True) for r in near]), strict=True
        ):
            if (before[-1] >= 0) != (after[-1] >= 0) or abs(before[-1] - after[-1]) > 1:
                raise ValueError("Unstable step refinement")
            rows.append(after)
    with (here / "margin.csv").open("w", newline="") as stream:
        w = csv.writer(stream, lineterminator="\n")
        w.writerow(
            [
                "interval_ms",
                "pulse_mA",
                "each_uF",
                "quarter_step",
                "first_2s_min_V",
                "last_2s_min_V",
                "eight_second_min_V",
                "margin_mV",
            ]
        )
        w.writerows(rows)


if __name__ == "__main__":
    main()
