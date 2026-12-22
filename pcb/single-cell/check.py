"""Check saved evidence together. Optional spot simulations and offline review archive."""

import argparse
import hashlib
import json
import math
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
from zipfile import ZIP_DEFLATED, ZipFile

import batch
import report
import runtime
import wakes
from links import initial
from runtime import HERE, read


def check_rows(filename, rows, count):
    saved = read(filename)
    assert len(saved) == count, filename
    for index, (stored, result) in enumerate(zip(saved, rows, strict=True)):
        expected = {
            k: "" if v is None else str(round(v, 6) if isinstance(v, float) else v)
            for k, v in result.items()
        }
        assert stored == expected, (filename, index, stored, expected)


def check_wakes(spot):
    coarse = {}
    deltas = []
    checks = [
        (o, "reference", mv, "reading", 90)
        for o in wakes.trials.OPTIONS
        for mv in (2900, 3000)
    ]
    for fine, keys, saved in (
        (False, list(wakes.cases()), read("wakes.csv")),
        (True, checks, read("refined.csv")),
    ):
        assert len(saved) == (14 if fine else 1820)
        for j, (key, r) in enumerate(zip(keys, saved, strict=True)):
            i = -1 - j if fine else j
            deck, signals = wakes.generate(*key, fine=fine)
            assert (
                int(r["id"]) == i
                and r["sha256"] == hashlib.sha256(deck.encode()).hexdigest()
            ), i
            assert (
                r["option"],
                r["condition"],
                int(r["mV"]),
                r["link"],
                float(r["interval_ms"]),
            ) == key
            assert int(r["ohm"]) == wakes.INPUTS[key[1]][1]
            values = {k: float(r[k]) for k in signals}
            assert all(map(math.isfinite, values.values())) and values["dark_A"] > 0
            assert r["stop"] == wakes.stop({**r, **values})
            if fine:
                assert coarse[key]["stop"] == r["stop"]
                deltas.extend(
                    abs(v - float(coarse[key][k]))
                    for k, v in values.items()
                    if k.endswith("_V")
                )
            else:
                assert key not in coarse
                coarse[key] = r
    assert max(deltas) < 0.0005
    print(
        f"1,834 wake decks and thresholds verified. Maximum refinement change {1000 * max(deltas):.3f} mV."
    )
    examples = [
        ("revC", "reference", 2900, link, ms)
        for link, ms in (
            ("reading", 90),
            ("short", 90),
            ("busy", 90),
            ("refused", 7.5),
            ("granted", 120),
        )
    ] + [
        ("revC", "reference", 2950, "refused", 7.5),
        ("active", "stress", 3000, "reading", 150),
        ("revC", "reference", 2900, "retry", 90),
        ("boost2450", "reference", 2900, "reading", 90),
    ]
    assert [coarse[k]["stop"] for k in examples[:5]] == [
        "ok",
        "connect",
        "connect",
        "connect",
        "ok",
    ]
    tap = coarse["revC", "reference", 2950, "refused", 7.5]
    assert tap["stop"] == "turn" and float(tap["turn_V"]) < 2.3 < float(
        tap["connect_V"]
    )
    if spot:
        with TemporaryDirectory() as tmp, patch.object(wakes, "WORK", Path(tmp)):
            for key in examples:
                ref = coarse[key]
                new = wakes.run((int(ref["id"]), key))
                for k, v in new.items():
                    if k.endswith(("_A", "_V")):
                        assert math.isclose(
                            v, float(ref[k]), rel_tol=0.001, abs_tol=1e-8
                        ), (key, k, v, ref[k])
                assert new["stop"] == ref["stop"]
        print("Nine selected wake simulations repeated successfully.")


def check_runtime():
    # Linear decline from 3 V to 2 V over 2 h at 1 kOhm. A later recovery
    # cannot add capacity beyond the first failed wake.
    curve = {"points_h_mV": "0:3000 2:2000 5:3000", "load_kohm": 1, "rated_mAh": 10}
    assert runtime.capacity(curve, 2500) == 2.75
    assert runtime.capacity(curve, 3100) == runtime.capacity(curve, 0) == 0
    assert runtime.capacity({**curve, "rated_mAh": 2}, 2500) == 2
    try:
        runtime.capacity({**curve, "points_h_mV": "0:3000 0:2000"}, 2500)
    except ValueError:
        pass
    else:
        raise AssertionError("Duplicate curve times accepted")
    charges, comparisons = runtime.calculate()
    check_rows("daily.csv", charges, 336)
    check_rows("runtime.csv", comparisons, 3696)
    rated = {r["id"]: float(r["rated_mAh"]) for r in read("cells.csv")}
    assert len(rated) == 11
    for r in charges:
        sleep = r["profile"] != "baseline"
        n = r["sessions"] if sleep else 0
        assert r["reconnects"] == n
        assert r["attempts"] == n * (2 if r["scenario"] == "retry" else 1)
        if r["scenario"] == "retry":
            assert math.isclose(r["connect_s"], n * 8.065)
            assert math.isclose(
                r["wake_uAh"],
                n
                * r["transfer"]
                * (3 * 8.003 + 7 * (20 * 3.003 + (134 + 167) * 0.753))
                / 3600,
            )
        assert math.isclose(r["awake_h"] + r["sleep_h"], 24)
        assert math.isclose(
            r["awake_h"], 2 + n / 4 + r["connect_s"] / 3600 if sleep else 24
        )
        total = sum(
            r[k + "_uAh"]
            for k in (
                "background",
                "wake",
                "keys",
                "reading",
                "waiting",
                "scans",
                "logic",
            )
        )
        assert math.isclose(total, r["daily_uAh"]) and math.isclose(
            total * 183 / 1000, r["need_mAh"]
        )
    for r in comparisons:
        assert 0 <= r["available_mAh"] <= rated[r["cell"]]
        assert 0 <= r["cautious_days"] <= r["days"]
        assert (r["result"] == "budget") == (r["cautious_days"] >= 183)
        assert (r["result"] == "no window") == (r["available_mAh"] == 0)
    ref = {
        (r["scenario"], r["sessions"]): r
        for r in comparisons
        if (r["option"], r["profile"], r["cell"]) == ("revC", "relaxed", "P2032")
    }
    for n in (1, 4):
        assert ref["noSkip", n]["result"] == "budget"
        assert ref["short", n]["days"] < 183 and ref["lossy", n]["days"] < 183
    costs, holders = batch.calculate()
    check_rows("batch.csv", costs, 1008)
    check_rows("holders.csv", holders, 16)
    assert all((c["cash"] is None) == (c["batteries"] is None) for c in costs)
    print("336 daily budgets, 3,696 cell comparisons and 1,024 cost rows reproduced.")


def check_firmware():
    data = json.loads((HERE / "firmware/results.json").read_text())
    assert set(data["arm"]) == set(runtime.PROFILES)
    for name, (lo, hi, skip, sleep) in runtime.PROFILES.items():
        arm = data["arm"][name]
        assert arm["request_ms"] == [lo, hi] and arm["latency"] == skip
        assert arm["sleep_s"] == (900 if sleep else None)
        assert arm["supervision_ms"] == (4000 if lo == 45 else 6000)
    assert len(data["ble"]) == 12 and len(data["host"]["rejected_mutations"]) == 5
    for name, b in data["ble"].items():
        profile, _, mode = name.partition("-")
        assert b["hid_taps"] == 102 and b["bas_percent"] == [50, 0, 100]
        assert 0 < b["down_max_ms"] < b["release_max_ms"] < 200
        if mode == "refused":
            assert b["final_interval_ms"] == 7.5 and b["final_latency"] == 0
        else:
            t, _, count = initial("short" if mode == "short" else "granted")
            assert (
                b["initial_interval_ms"] == t
                and b["grant_after_reconnect_ms"] <= count * t
            )
            assert b["final_interval_ms"] == runtime.PROFILES[profile][1]
            assert b["final_latency"] == runtime.PROFILES[profile][2]
    print("Five archived ARM configurations and 12 link trials match the timing study.")


def package():
    target = report.WORK / "Page-Turner-single-cell-review.zip"
    with ZipFile(target, "w", compression=ZIP_DEFLATED) as z:
        z.write(report.HTML, "review.html")
        z.writestr(
            "START-HERE.txt",
            "Open review.html in a browser offline. See pcb/single-cell/README.md for the decision and limits.\nEngineering review only. No fabrication or flashing.\nReruns and references outside this study require the full project checkout.\n",
        )
        for f in [HERE.parent / "single-cell-plan.md", *sorted(HERE.rglob("*"))]:
            if f.is_file() and f.suffix in {
                ".md",
                ".csv",
                ".json",
                ".png",
                ".svg",
                ".pdf",
                ".c",
                ".inc",
                ".sh",
                ".py",
                ".cjs",
                ".html",
            }:
                z.write(f, f.relative_to(HERE.parents[1]))
    with ZipFile(target) as z:
        assert z.testzip() is None and z.read("review.html") == report.HTML.read_bytes()
    print(target)


def main():
    if not __debug__:
        raise SystemExit("Run without -O")
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument(
        "--spot", action="store_true", help="Repeat eight wake decks with ngspice"
    )
    ap.add_argument(
        "--package",
        action="store_true",
        help="Bundle review and evidence after verification",
    )
    args = ap.parse_args()
    for script in ("power/check.py", "fit/verify.py"):
        subprocess.run([sys.executable, "-B", HERE / script], check=True)
    check_wakes(args.spot)
    check_runtime()
    check_firmware()
    for f in [HERE.parent / "single-cell-plan.md", *HERE.rglob("*.md")]:
        for link in re.findall(r"\]\(([^)]+)\)", f.read_text()):
            dst = link.split("#")[0]
            if dst and "://" not in dst:
                assert (f.parent / dst).exists(), (f, link)
    assert report.HTML.read_text() == report.html(), (
        "Run report.py to refresh the offline review"
    )
    if args.package:
        package()


if __name__ == "__main__":
    main()
