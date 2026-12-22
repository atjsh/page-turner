"""Check saved second-stage decks, negative controls and the periodic replay."""

import csv
from hashlib import sha256
from io import StringIO

import burst
import isolation
import replay
import simulate as sim


def read(name):
    with (sim.HERE / name).open() as stream:
        return list(csv.DictReader(stream))


def compare_input(rows, cases, writer):
    for index, (row, case) in enumerate(zip(rows, cases, strict=True)):
        assert int(row["id"]) == index
        assert row["option"] == case[0]
        assert sha256(writer(*case).encode()).hexdigest() == row["deck_sha256"], (
            index,
            case,
        )


def validate():
    rails, usb, bursts = read("rails.csv"), read("usb.csv"), read("burst.csv")
    compare_input(rails, sim.cases(), sim.battery)
    compare_input(usb, isolation.wired_cases(), isolation.usb_deck)
    compare_input(bursts, burst.cases(), burst.stress)
    assert (len(rails), len(usb), len(bursts)) == (209, 60, 24)
    for recorded, expected in zip(read("faults.csv"), isolation.limits(), strict=True):
        for k, v in expected.items():
            if isinstance(v, float):
                assert abs(float(recorded[k]) - v) < 1e-6
            else:
                assert recorded[k] == ("" if v is None else str(v))
    assert any(v["screen"] == "over" for v in read("faults.csv"))
    (ref,) = [
        r
        for r in read("../power/transient.csv")
        if r["test"] == "ISP2053-AX"
        and r["cells"] == "matched"
        and r["corner"] == "lossy"
        and r["R_ohm"] == "390"
    ]
    assert abs(float(rails[0]["min_V"]) - float(ref["min_V"])) < 1e-5
    with (sim.HERE / "example.csv").open() as f:
        points = replay.parse(f)
    residual = []
    for j, option in enumerate(sim.OPTIONS):
        original, fine = rails[19 * j + 6], rails[19 * j + 18]
        assert fine["fine"] == "True" and original["fine"] == "False"
        assert abs(float(original["min_V"]) - float(fine["min_V"])) < 0.001
        if sim.OPTIONS[option][1]:
            estimate = replay.replay(points, option)
            assert abs(estimate["cycle_uC"] - 11.5731) < 1e-6
            residual.append(abs(float(fine["min_V"]) - estimate["trough_V"]))
            assert estimate["release"] == "HOLD"
    assert len(residual) == 6 and max(residual) < 0.002
    for invalid in (
        "",
        "t,i\n0,0\n1,0",
        "time_us,current_mA\n0,1\n0,2",
        "time_us,current_mA\n0,1\n1,nan",
        "time_us,current_mA\n0,1\n2,-1",
    ):
        try:
            replay.parse(StringIO(invalid))
        except ValueError:
            continue
        raise AssertionError("Invalid trace accepted")
    # Test the periodic solution with constant input and a ramp whose
    # minimum occurs inside a sample interval. Subdivision cannot change it.
    const = replay.replay([(0, 1), (7500, 1)], "2032-split", esr=0, dark=0)
    assert (
        abs(
            const["trough_V"]
            - (3 - 0.035 - 390 * 1.01 * 0.65e-6 - 0.001 * ((720 * 1.01 + 10) / 2 + 0.5))
        )
        < 1e-7
    )
    ramp = [(0, 0), (1000, 10), (7500, 0)]
    dense = [
        (t, 10 * t / 1000 if t <= 1000 else 10 * (7500 - t) / 6500) for t in range(7501)
    ]
    r = replay.replay(ramp, "1632-split")
    assert 1000 < r["trough_time_us"] < 7500
    assert r["trough_V"] == replay.replay(dense, "1632-split")["trough_V"]
    # A nominally promising isolated burst is a false positive after BLE load.
    assert float(rails[179]["min_V"]) > 2.3 > float(bursts[8]["overall_V"])
    assert int(bursts[0]["cuts"]) > 0
    assert all(float(v["after_unplug_V"]) < 0.01 for v in usb if v["slots"] == "absent")
    assert any(
        float(v["A_reverse_path_uC"]) > 0 and float(v["A_net_into_uC"]) == 0
        for v in usb
    )
    print(
        f"293 deck hashes and 45 fault checks. Maximum replay discrepancy {1000 * max(residual):.3f} mV."
    )


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O")
    validate()
