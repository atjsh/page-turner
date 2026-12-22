"""Check archive signatures, exported KiCad pins, numerical and functional controls."""

import hashlib
import math
from dataclasses import asdict, replace
from itertools import product

from alternate import review
from budget import briefs, daily, isolation, measurements, read
from handover import EVENTS, LINKS, signature
from model import DESIGNS, HERE, Trial, deck
from schematic import parts, tables, verify


def check_table(name, rows):
    for old, current in zip(read(name), rows, strict=True):
        for k, v in current.items():
            assert old[k] == (
                "" if v is None else str(round(v, 7) if isinstance(v, float) else v)
            ), (name, k, old[k], v)


def main():
    e = measurements()
    assert len(e) == 822
    for c, r in e.items():
        for k, v in asdict(c).items():
            assert str(v) == r[k]
        assert hashlib.sha256(deck(c)[0].encode()).hexdigest() == r["sha256"]
        # A terminal KCL residual identifies a missing branch or probe sign error.
        assert float(r["cell_balance_nA"]) < 0.01
        if c.case == "wired":
            assert float(r["loaded_V"]) > 2.4 and r["run_end"] == "False"
            host = float(r["wired_mA"]) * 4.75
            assert host > float(r["loaded_V"]) * c.load
        if c.case == "attach":
            assert 9 < float(r["excess_uC"]) < 12
        if c.case == "off" and c.fault == "none":
            assert float(r["vdd_max_V"]) < 0.01
        if c.case == "reverse":
            assert float(r["raw_min_V"]) < 0 and "negative" in r["screen"]
        if c.case in ("bounce", "collapse", "unplug"):
            assert int(r["unplug_cuts"]) <= 1
            assert (r["run_end"] == "True") == (c.mv == 2900)
        if (
            c.case == "fast"
            and c.mv == 2900
            and c.ohm == 45
            and c.guard == "active"
            and c.count == 4
            and c.each == 100
        ):
            assert float(r["burst_mA"]) == 7
            assert (r["screen"] == "within") == (c.arch == "battery")
    for row, target in zip(
        read("control.csv"), (2.259, 2.530, 2.378, 2.174, 2.277, 2.072), strict=True
    ):
        assert abs(float(row["min_V"]) - target) < 0.001
    for a in DESIGNS:
        assert (HERE / (a + ".cir")).read_text() == deck(Trial(a, "bounce"))[0]
        for c, k, tol in [
            (Trial(a, "cold"), "first_240_ms", 0.1),
            (Trial(a, "fast"), "vdd_min_V", 0.035),
            (Trial(a, "bounce"), "resume_ms", 0.15),
            (Trial(a, "attach", 0, 45, high=True), "excess_uC", 0.01),
        ]:
            other = e[replace(c, fine=True)]
            assert abs(float(e[c][k]) - float(other[k])) < tol
        verify(a, parts(a))
    assert (
        float(
            e[Trial("shared", "protect", 1800, 20, high=True, fault="block-short")][
                "return_power_uA"
            ]
        )
        > 1500
    )
    assert (
        float(
            e[
                Trial(
                    "shared",
                    "empty",
                    0,
                    20,
                    high=True,
                    each=220,
                    fault="usb-limit-short",
                )
            ]["excess_uC"]
        )
        > 50
    )
    assert float(e[Trial("common", "fast")]["vin_run_min_V"]) < 1.8
    for r, (a, event, link) in zip(
        read("handover.csv"), product(DESIGNS, EVENTS, LINKS), strict=True
    ):
        assert (r["arch"], r["case"], r["link"]) == (a, event, link)
        c = Trial(a, event)
        assert r["readiness_sha256"] == signature(c, None, None)
        assert r["sha256"] == signature(c, link, int(r["planned_wake_ms"]) + 900)
        assert int(r["cuts"]) <= 1
    check_table("comparison.csv", list(briefs(e)))
    check_table("limits.csv", list(isolation()))
    check_table("budget.csv", daily(e))
    check_table("alternate-budget.csv", review())
    for r in read("budget.csv"):
        if r["profile"] == "fast":
            assert r["target"] == "False"
        assert math.isclose(
            float(r["daily_uAh"]) * 0.183, float(r["need_mAh"]), abs_tol=1e-6
        )
        assert float(r["reserve_mAh"]) <= float(r["available_mAh"])
    parts_list, costs = tables()
    check_table("parts.csv", parts_list)
    check_table("cost.csv", costs)
    print(
        "Verified four KiCad netlists, 822 trials, 128 alternates, 72 recovery decks, six controls and budgets."
    )


if __name__ == "__main__":
    main()
