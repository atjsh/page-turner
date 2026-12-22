"""Cross-check the saved evidence, including known failures. This is never a release gate."""

import argparse
import csv
import hashlib
import json
import subprocess as sp
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def load(file):
    return json.loads((HERE / file).read_text())


def rows(file):
    with (HERE / file).open() as stream:
        return list(csv.DictReader(stream))


def run(path):
    sp.run([sys.executable, "-B", path], cwd=ROOT, check=True)


def circuits():
    board = load("boards/checks.json")
    usb = load("usb.json")
    snapshots = load("snapshots.json")
    for name in ("V2", "V4", "F2", "F4", "H2", "H4"):
        fingerprint = digest(HERE / "boards" / f"{name}.kicad_pcb")
        for item in (board[name], usb[name], snapshots[name], load(f"fit/{name}.json")):
            assert item["board_sha256"] == fingerprint, name
        assert len(load(f"fit/{name}-access.json")["gauges"]) == 8
        checks = snapshots[name]["status"]
        assert sum(v == "pass" for v in checks.values()) == 5
        assert checks["Battery safety evidence"] == "incomplete"
        assert checks["Instrumented verification"] == "needs hardware"
        assert usb[name]["off_reference_samples"] == 0
    assert sum(o["samples"] for o in usb.values()) == 3048
    assert (
        sum(
            len(rows(f"power/{suffix}.csv"))
            for suffix in ("traces", "alternate", "control")
        )
        == 956
    )
    assert len(rows("power/handover.csv")) == 48
    assert {r["release"] for r in rows("power/comparison.csv")} == {"hold"}
    assert len(rows("space/results.csv")) >= 36
    print(
        "Identity matched for six trials. All four alternate supplies remain on hold."
    )


def firmware():
    fw = load("firmware/build.json")
    host = load("firmware/host.json")
    radio = load("reconnect/results.json")
    assert fw["arm"]["sleep_s"] == 900 and fw["arm"]["request_ms"] == [90, 120]
    assert fw["native_sim_nvs"] == 15
    assert "Single ADC owner" in host["adc"] and host["keys"] == host["usb"] == "pass"
    for filename, signature in radio["arm_sha256"].items():
        if filename in fw["sources"]:
            assert signature == fw["sources"][filename], filename
    for path in ("firmware/supply.h", "firmware/transition.inc", "reconnect/guard.inc"):
        assert digest(HERE / path) == fw["sources"][Path(path).name]
    trials = radio["traces"]
    assert len(trials) == 32
    guarded = [record for record in trials if record["variant"] == "guard"]
    assert len(guarded) == 16 and {r["initial_ms"] for r in guarded} == {
        7.5,
        15,
        30,
        50,
    }
    assert all(r["taps"] == 102 and r["bas"] == [50, 0, 100] for r in guarded)
    dropped = [
        r
        for r in trials
        if r["restored"] and r["variant"] != "guard" and r["taps"] < 102
    ]
    assert len(dropped) == 8
    print(
        "Guarded virtual peers delivered 1,632 taps. Eight earlier losses reproduced."
    )


def media():
    manifest = load("model/media.json")
    assert manifest["source"] == load("model/assembly.json")
    assert manifest["source"]["board_digest"] == digest(HERE / "boards/H4.kicad_pcb")
    assert len(manifest["gallery"]) == 8
    for file, signature in manifest["gallery"].items():
        assert digest(ROOT / "cad/media" / file) == signature, file
    assert digest(ROOT / "cad/media/theme.wav") == manifest["score"]
    assert manifest["strokes"] == [240, 293, 341, 363] and manifest["lag_samples"] == 0
    assert manifest["master"]["nb_frames"] == "480" and manifest["hold_frames"] == 32
    assert manifest["ssim"]["frames"] == 480
    assert len(manifest["scenes"]["scenes"]) == 20
    assert all(s["parts"] == 91 for s in manifest["scenes"]["scenes"])
    assert len(list((HERE / "model/views").glob("*.png"))) == 10
    print("H4 media, timeline, score and 91-part scenes verified.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Checks require assertions.")
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--hardware-only",
        action="store_true",
        help="Skip finished film validation during rendering",
    )
    args = parser.parse_args()
    for command in (
        "boards/build.py",
        "boards/verify.py",
        "fit/verify.py",
        "space/verify.py",
        "power/check.py",
        "model/check.py",
    ):
        run(HERE / command)
    run(ROOT / "cad/check_web.py")
    circuits()
    firmware()
    if not args.hardware_only:
        media()
    print("Review evidence consistent. Manufacturing remains on hold.")
