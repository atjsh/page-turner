"""Produce per-phase operating windows, never a production or safety pass."""

import csv
from collections import defaultdict

from trials import HERE, write


def read(name):
    with (HERE / name).open() as f:
        return list(csv.DictReader(f))


def group(rows):
    families = defaultdict(list)
    for r in rows:
        if r["fine"] == "False" and r["phase"] != "control":
            families[r["option"], r["state"], r["corner"], r["phase"]].append(r)
    for (option, state, corner, phase), family in families.items():
        wired = phase.startswith("wired")
        field = "wired_ok" if wired else "battery_ok"
        minimum = "wired_min_V" if wired else "floor_V"

        def detail(r):
            return ",".join(
                k[:-3]
                for k in ("boot_ok", "rail_ok", "sense_ok", "input_ok")
                if r[k] == "False"
            )

        yield {
            "option": option,
            "state": state,
            "corner": corner,
            "phase": phase,
            "criteria": field,
            "passed": sum(r[field] == "True" for r in family),
            "total": len(family),
            "pass_ms": " ".join(r["interval_ms"] for r in family if r[field] == "True"),
            "min_V": min(float(r[minimum]) for r in family),
            "faults": " ".join(
                r["interval_ms"] + "=" + ("wired" if wired else detail(r))
                for r in family
                if r[field] == "False"
            ),
            "after_unplug_ok": family[0]["battery_ok"] if wired else "",
            "ids": " ".join(r["id"] for r in family),
        }


if __name__ == "__main__":
    write("screen.csv", list(group(read("rails.csv"))))
