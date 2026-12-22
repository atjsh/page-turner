"""Validate each radio trace independently. No access to production devices."""

import hashlib
import json
import re
import subprocess
import sys

from prepare import arm, here, out, work


def require(condition, label):
    if not condition:
        raise ValueError(label)


def events(log, text):
    return [
        round(float(seconds) * 1e6)
        for seconds in re.findall(r"@00:00:(\d+\.\d+)[^\n]*" + re.escape(text), log)
    ]


def one(log, text):
    matches = events(log, text)
    require(len(matches) == 1, f"{text} occurred {len(matches)} times")
    return matches[0]


def read(ticks, policy, restore, variant):
    tag = f"{variant}_{ticks}_{policy}_{'restore' if restore else 'new'}"
    central, device = [
        (work / f"{tag}.{what}").read_text() for what in ("central", "peripheral")
    ]
    for bad in (
        "ASSERTION FAIL",
        "Kernel Panic",
        "FATAL ERROR",
        "HAND unexpected",
        "queue full",
        "GATT error",
        "discovery error",
        "Error notifying",
        "[Security Change Failed]",
    ):
        require(bad not in device + central, bad)
    errors = [
        line.split("<err> ")[-1]
        for line in (central + device).splitlines()
        if "<err>" in line
    ]
    # One-profile ZMK tries to advertise while an unpaired connection owns the only slot.
    if errors:
        require(
            not restore and errors == ["zmk: Advertising failed to start (err -12)"],
            str(errors),
        )
        require(
            one(device, "Advertising failed to start")
            < one(central, "Pairing complete"),
            "advertising during reconnect",
        )
    connections = events(central, "[Connected]")
    require(len(connections) == (1 if restore else 2), "connection count")
    require(
        len(events(central, "Pairing complete")) == (0 if restore else 1),
        "pairing count",
    )
    require(
        re.findall(r"TRIAL initial (\d+ \d+ \d+)", central)
        == [f"{ticks} 0 400"] * len(connections),
        "actual initial interval",
    )
    paired = connections[-1]
    if restore:
        require(
            not events(central, "[Disconnected]"),
            "unexpected disconnection after reboot",
        )
        one(device, "HAND simulated restart")
        start = 0
    else:
        disconnected = one(central, "[Disconnected]")
        require(
            connections[0] < one(central, "Pairing complete") < disconnected < paired,
            "pair sequence",
        )
        start = one(device, "HAND unplug 1")
        require(
            abs(start - disconnected) < 10000,
            "link drop not concurrent with test unplug",
        )
        require(
            one(device, "HAND ready 1") >= one(device, "HAND stable 1") + 50000,
            "first input gate",
        )
    sub = one(central, "[SUBSCRIBED]")
    request = one(central, "TRIAL request 72 96 9 600")
    require(request - paired >= 5_000_000, "unexpected renegotiation timing")
    granted = events(central, "TRIAL timing 96 9 600")
    require(len(granted) == int(policy == "accept"), "grant / refusal")
    require(
        len(events(central, "TRIAL timing ")) == len(granted),
        "unexpected negotiated parameters",
    )
    require(
        re.findall(r"PAGE_TEST (read \d+|notify \d+)", central)
        == ["read 50", "notify 0", "notify 100"],
        "battery service",
    )
    edges = re.findall(r"HAND edge (\d) allowed (\d)", device)
    expected = [1, 0, 1, 0] if restore else [0, 1, 0, 1, 0, 1, 0]
    require(edges == [(str(x), "0") for x in expected], "source gate during bounce")
    first_ready = one(device, "HAND ready 1")
    if variant == "guard":
        require(first_ready >= paired + 1200000 and sub < first_ready, "BLE guard")
    second_ready = one(device, "HAND ready 2")
    require(second_ready >= one(device, "HAND stable 2") + 50000, "second input gate")
    old = int(re.search(r"HAND queued (\d+)", device)[1])
    current = int(re.search(r"HAND ready 2 (\d+)", device)[1])
    require(old and current and old != current, "new epoch required")
    first_fresh, second_fresh = [one(device, f"HAND fresh {n}") for n in (1, 2)]
    require(
        first_ready < first_fresh < request < second_ready < second_fresh, "edge order"
    )
    rapid = [t for t in events(device, "pressed: true") if t >= 13_000_000]
    require(len(rapid) == 100, f"rapid inputs {len(rapid)}")
    for phase in ("pressed", "released"):
        reports = events(device, f"hid_listener_keycode_{phase}: usage_page 0x07")
        require(
            len(reports) == 102
            and reports[0] >= first_fresh
            and reports[1] >= second_fresh,
            f"unexpected local {phase} sequence",
        )
    sends = events(central, "PAGE_TEST key ")
    keys = list(map(int, re.findall(r"PAGE_TEST key (\d+)", central)))
    first = [k for k, t in zip(keys, sends, strict=True) if t < 7_000_000]
    require(
        keys[len(first) :] == [79, 0] + [80, 0, 79, 0] * 50,
        "stale, missing or extra HID event",
    )
    require(sends[len(first)] > second_fresh, "old captured press replayed")
    require(first in ([80, 0], []), "unexpected early input")
    if first:
        require(sends[0] > first_fresh, "held press replayed")
    result = {
        "variant": variant,
        "initial_advertising_errors": errors,
        "initial_ms": ticks * 1.25,
        "policy": policy,
        "restored": restore,
        "paired_this_run": not restore,
        "link_ms": (paired - start) / 1000,
        "keyboard_subscribe_ms": (sub - start) / 1000,
        "gate_ms": (first_ready - start) / 1000,
        "press_ms": (first_fresh - start) / 1000,
        "first_down_ms": (sends[0] - start) / 1000 if first else None,
        "first_up_ms": (sends[1] - start) / 1000 if first else None,
        "request_after_link_ms": (request - paired) / 1000,
        "grant_after_link_ms": (granted[0] - paired) / 1000 if granted else None,
        "live_down_after_unplug_ms": (sends[len(first)] - one(device, "HAND unplug 2"))
        / 1000,
        "live_up_after_unplug_ms": (
            sends[len(first) + 1] - one(device, "HAND unplug 2")
        )
        / 1000,
        "rapid_down_max_ms": max(
            t - p for t, p in zip(sends[len(first) + 2 :: 2], rapid, strict=True)
        )
        / 1000,
        "rapid_up_max_ms": max(
            t - p for t, p in zip(sends[len(first) + 3 :: 2], rapid, strict=True)
        )
        / 1000,
        "taps": len(keys) // 2,
        "bas": [50, 0, 100],
    }
    if not first:
        require(first_fresh < sub, "loss after the reader subscribed")
        result["failure"] = "No HID report for first fresh tap"
    return result


def main():
    manifest = json.loads((out / "inputs.json").read_text())
    build = json.loads((here.parent / "firmware/build.json").read_text())["sources"]
    require(
        manifest["guard.inc"]
        == hashlib.sha256((here / "guard.inc").read_bytes()).hexdigest(),
        "guard.inc differs from the build",
    )
    for name, checked in manifest.items():
        if name in build:
            require(build[name] == checked, f"ARM build differs for {name}")
        require(
            hashlib.sha256((arm / name).read_bytes()).hexdigest() == checked,
            f"rebuild for {name}",
        )
    for target in ("relaxed", "central"):
        cfg = (
            (work / "zmk/app/build/tests/ble" / target / "zephyr/.config")
            .read_text()
            .splitlines()
        )
        for item in (
            "BT_MAX_CONN=1",
            "BT_MAX_PAIRED=1",
            "BT_SETTINGS=y",
            "SETTINGS_NVS=y",
        ):
            require("CONFIG_" + item in cfg, target + " lacks " + item)
    page = (arm / "page.c").read_text()
    ticket = page[page.index('#include "guard.inc"') : page.rindex("#endif")]
    (out / "ticket.inc").write_text(ticket)
    subprocess.run(
        [
            "cc",
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-I",
            arm,
            "-I",
            out,
            here / "test.c",
            "-o",
            out / "test",
        ],
        check=True,
    )
    report = subprocess.check_output([out / "test"], text=True).strip()
    print(report)
    rows = []
    for variant in ("guard", "control"):
        for ticks in (6, 12, 24, 40):
            for policy in ("accept", "refuse"):
                for restore in (False, True):
                    try:
                        rows.append(read(ticks, policy, restore, variant))
                    except (OSError, ValueError, TypeError, IndexError) as exc:
                        rows.append(
                            {
                                "initial_ms": ticks * 1.25,
                                "policy": policy,
                                "restored": restore,
                                "variant": variant,
                                "failure": str(exc),
                            }
                        )
                    print(rows[-1])
    (here / "results.json").write_text(
        json.dumps({"arm_sha256": manifest, "host": report, "traces": rows}, indent=2)
        + "\n"
    )
    return int(
        any(
            row.get("failure")
            != (
                "No HID report for first fresh tap"
                if row["variant"] == "control" and row["restored"]
                else None
            )
            for row in rows
        )
    )


if __name__ == "__main__":
    sys.exit(main())
