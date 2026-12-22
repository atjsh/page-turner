"""Verify generated inputs, archived voltage checks and deliberate failure controls."""

import hashlib
from math import isclose

import protection
import sensitivity
import trials
from summarize import group, read


def same(actual, expected):
    for row, ref in zip(actual, expected, strict=True):
        for key, target in ref.items():
            if isinstance(target, float):
                assert isclose(float(row[key]), target, abs_tol=1e-8), (
                    key,
                    row,
                    target,
                )
            else:
                assert row[key] == ("" if target is None else str(target)), (
                    key,
                    row,
                    target,
                )


def signature(row, i, d):
    assert (
        int(row["id"]) == i
        and row["deck_sha256"] == hashlib.sha256(d.encode()).hexdigest()
    ), i


def validate():
    rails = read("rails.csv")
    faults = read("faults.csv")
    variants = read("sensitivity.csv")
    assert (len(rails), len(faults), len(variants)) == (2400, 72, 153)
    coarse = {}
    deltas = []
    for i, (r, c) in enumerate(zip(rails, trials.cases(), strict=True)):
        signature(r, i, trials.deck(c))
        key = (c.option, c.state, c.corner, c.phase, c.interval)
        assert (
            *[r[s] for s in ("option", "state", "corner", "phase")],
            float(r["interval_ms"]),
        ) == key
        assert r["fine"] == str(c.fine)
        assert r["battery_ok"] == str(
            all(r[n + "_ok"] == "True" for n in ("rail", "input", "sense", "boot"))
        )
        assert r["rail_ok"] == str(float(r["floor_V"]) > 2.30 and int(r["cuts"]) == 0)
        assert r["sense_ok"] == str(float(r["sensed_min_V"]) > 2.50)
        assert r["boot_ok"] == str(
            float(r["boot_V"]) >= 2.4 and float(r["boot_sensed_V"]) >= 2.65
        )
        if c.option.startswith("boost") or c.option == "active":
            assert r["input_ok"] == str(
                float(r["path_min_V"]) >= (1.2 if c.option == "active" else 1.8)
            )
        if c.phase.startswith("wired"):
            assert r["wired_ok"] == str(float(r["wired_min_V"]) > 2.30)
        if c.fine:
            assert coarse[key]["battery_ok"] == r["battery_ok"], key
            deltas.append(abs(float(r["floor_V"]) - float(coarse[key]["floor_V"])))
        else:
            coarse[key] = r
    assert len(deltas) == 56 and max(deltas) < 0.001
    ref = read(trials.ROOT / "validation/evidence/radio-check.csv")
    for r, baseline in zip(rails[:6], ref[:6], strict=True):
        assert r["interval_ms"] and float(r["interval_ms"]) == float(
            baseline["interval_ms"]
        )
        assert abs(float(r["floor_V"]) - float(baseline["independent_min_V"])) < 0.001
        assert r["pulses"] == baseline["pulses"]
    for i, (r, c) in enumerate(zip(faults, protection.cases(), strict=True), 3000):
        signature(r, i, protection.stress(*c)[1])
        assert (r["option"], r["state"], r["fault"]) == c
    for i, (r, args) in enumerate(
        zip(variants, sensitivity.cases(), strict=True), 4000
    ):
        signature(r, i, sensitivity.generate(*args))
        assert r["variant"] == args[2] and int(r["each_uF"]) == args[1]
    same(read("limits.csv"), protection.limits())
    same(read("screen.csv"), group(rails))
    # A damaged diode, an unintended ADC drive, an undetected short idle link
    # and a battery-free USB overload must not be reported as successes.
    rev = [r for r in faults if r["state"] == "weak" and r["option"] == "revC"]
    by_fault = {r["fault"]: r for r in rev}
    assert float(by_fault["intact"]["wired_reverse_branch_nA"]) > 9
    assert float(by_fault["intact"]["wired_net_charge_nA"]) == 0
    assert float(by_fault["D1-short"]["peak_into_cell_mA"]) > 2
    assert float(by_fault["sense-high"]["wired_net_charge_nA"]) > 300
    assert coarse["revC", "fresh", "nom", "control", 7.5]["battery_ok"] == "False"
    assert coarse["revC", "fresh", "nom", "reading", 90]["battery_ok"] == "True"
    assert coarse["revC", "fresh", "lossy", "pair", 15]["battery_ok"] == "False"
    assert all(
        coarse[o, "absent", "lossy", "wired", 0]["wired_ok"] == "False"
        for o in trials.OPTIONS
    )
    assert all(
        coarse[o, "fresh", "lossy", "burst", 90]["battery_ok"] == "False"
        for o in trials.OPTIONS
    )
    print(
        f"{len(rails) + len(faults) + len(variants)} deck hashes, 224 fault bounds, 56 refined steps (max {max(deltas) * 1000:.3f} mV), 6 independent controls and adverse cases verified."
    )


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Use Python without -O")
    validate()
