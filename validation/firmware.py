"""Validate the firmware under cwd. Linux builders have no network or hardware access."""

import ctypes
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import traceback
from pathlib import Path

import sexpdata
from elftools.elf.elffile import ELFFile

root = Path.cwd()
fw = root / "firmware"
tests = Path(__file__).resolve().parents[1] / "firmware/tests"
cache = Path(
    os.getenv("FIRMWARE_CACHE", tests.parents[1] / "var/firmware-work")
).resolve()
out = Path(os.getenv("VALIDATION_OUT", root / "var/validation")).resolve()
logs = out / "firmware"
revised = (fw / "coin.h").exists()
results = []
cc = ["cc", "-std=c11", "-Wall", "-Wextra", "-Werror"]
zephyr = "10ba6d0cb38bc3d258775d27982f707599320085"
native = "zmkfirmware/zmk-dev-arm:4.1-branch"
sim = "zmkfirmware/zmk-build-arm:4.1"


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def record(name, status, detail):
    results.append({"name": name, "status": status, "detail": detail})
    print(f"{status} {name} {detail}", flush=True)


def check(name, fn):
    try:
        record(name, "pass", fn())
        return True
    except (OSError, subprocess.TimeoutExpired) as exc:
        record(name, "incomplete", str(exc)[:400])
    except (
        ValueError,
        IndexError,
        KeyError,
        TypeError,
        subprocess.CalledProcessError,
    ) as exc:
        traceback.print_exc()
        record(name, "fail", str(exc)[:400])
    return False


def run(args, log=None, timeout=120):
    output = logs / (log or "tools.log")
    with output.open("wb" if log else "ab") as f:
        p = subprocess.run(
            args,
            check=False,
            stdout=f,
            stderr=subprocess.STDOUT,
            timeout=timeout,
            env={
                **os.environ,
                "PYTHONOPTIMIZE": "0",
                "HYPOTHESIS_STORAGE_DIRECTORY": str(logs / "examples"),
            },
        )
    data = output.read_text(errors="replace")
    if p.returncode:
        hint = next(
            (line for line in data.splitlines() if "error:" in line.lower()),
            data[-240:],
        )
        raise ValueError(f"{output.name} exit {p.returncode}. {hint}")
    return data


def host():
    exe = logs / "keys"
    run([*cc, fw / "tests/keys.c", "-o", exe])
    run([exe])
    return "16 boot states, 48 key cases, held and disconnected keys" + (
        ", confirmation, 4096 ADC codes, weak, absent, replaced, rail and sensor failure"
        if revised
        else ""
    )


def mutation():
    # Introduce the factor-of-two error in a disposable copy and rerun the unchanged gate.
    with tempfile.TemporaryDirectory(dir=logs) as tmp:
        tmp = Path(tmp)
        original = (fw / "coin.h").read_text()
        require(original.count("raw * 8300") == 1, "Conversion mutation did not match")
        (tmp / "coin.h").write_text(original.replace("raw * 8300", "raw * 4150"))
        (tmp / "probe.c").write_text(
            '#include "coin.h"\nint sense(int n){return cell_mv(n);}\n'
        )
        run([*cc, "-fPIC", "-shared", tmp / "probe.c", "-o", tmp / "probe.so"])
        wrong = ctypes.CDLL(str(tmp / "probe.so")).sense(1480)
        require(wrong == 1500, f"Unexpected response to bad conversion: {wrong}")
        (tmp / "tests").mkdir()
        shutil.copy(fw / "keys.h", tmp)
        shutil.copy(fw / "tests/keys.c", tmp / "tests")
        # Report the failed expression without generating a core dump on the host.
        (tmp / "assert.h").write_text(
            "#include <stdio.h>\n#include <stdlib.h>\n"
            "#define assert(x) do { if (!(x)) { puts(#x); exit(1); } } while (0)\n"
        )
        run([*cc, "-I", tmp, tmp / "tests/keys.c", "-o", tmp / "gate"])
        p = subprocess.run([tmp / "gate"], check=False, capture_output=True, text=True)
        require(
            p.returncode == 1 and "cell_mv(1480)" in p.stdout,
            "Mutant missed the cell gate",
        )
    return "Rejected 1.50 V in place of 3.00 V using the original C test"


def generated():
    adapter = logs / "policy.so"
    run([*cc, "-shared", "-fPIC", fw / "tests/adapter.c", "-o", adapter])
    report = run(
        [sys.executable, fw / "tests/scenarios.py", adapter], "generated.log"
    ).strip()
    require(
        "500 traces" in report and "200 startup sequences" in report,
        "Missing generated coverage",
    )
    return report


def bounded():
    tool = os.getenv("CBMC") or shutil.which("cbmc") or cache / "cbmc/6.11.0/bin/cbmc"
    log = run(
        [tool, fw / "tests/bounds.c", "--unwind", "5", "--unwinding-assertions"],
        "cbmc.log",
        180,
    )
    require(
        "VERIFICATION SUCCESSFUL" in log and "main.assertion" in log,
        "CBMC coverage missing",
    )
    return f"{log.splitlines()[0]}, four arbitrary steps, unwind 5. {log.splitlines()[-2].lstrip('* ')}"


def digest():
    h = hashlib.sha256()
    for path in sorted(fw.rglob("*")):
        rel = path.relative_to(fw)
        if (
            not path.is_file()
            or "out" in rel.parts
            or "__pycache__" in rel.parts
            or path.suffix in {".md", ".pyc"}
            or path.name == ".DS_Store"
        ):
            continue
        h.update(str(rel).encode() + b"\0" + hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()


def prepare():
    for path in ("uf2", "zmk", "zmk/zephyr"):
        source = cache / "cache" / path
        if not (source / ".git").exists():
            raise FileNotFoundError(
                f"Prepare {source} as described in firmware/README.md"
            )
        run(["git", "-C", source, "diff", "--exit-code", "HEAD", "--"])
    head = subprocess.check_output(
        ["git", "-C", cache / "cache/zmk/zephyr", "rev-parse", "HEAD"], text=True
    ).strip()
    require(head == zephyr, f"Unexpected Zephyr revision {head}")
    for module in ("nrfx", "tinycrypt", "tinyusb", "uf2"):
        directory = cache / "cache/uf2/lib" / module
        if not (directory / ".git").exists():
            raise FileNotFoundError(f"Missing bootloader submodule {module}")
    if not work.exists():
        with tempfile.TemporaryDirectory(dir=cache) as tmp:
            copy = (
                ["cp", "-cR"]
                if sys.platform == "darwin"
                else ["cp", "-a", "--reflink=auto"]
            )
            clone = Path(tmp) / "work"
            run([*copy, cache / "cache", clone], timeout=300)
            run([sys.executable, fw / "prepare.py", clone])
            clone.rename(work)
    require(digest() == revision, "Sources changed during preparation")
    # prepare.py checks both commit IDs. Repeat them on cached workspaces.
    for path, expected in (
        ("zmk", "603bc3c75759ae59ead26d7e772f91157833a2e8"),
        ("uf2", "9f86eeda2210f1820b53d4fc42fac1435bec986a"),
        ("zmk/zephyr", zephyr),
    ):
        got = subprocess.check_output(
            ["git", "-C", work / path, "rev-parse", "HEAD"], text=True
        ).strip()
        require(got == expected, f"Unexpected revision of {path}")
    return f"ZMK 603bc3c7, UF2 9f86eeda, Zephyr {zephyr[:8]}, sources {revision[:16]}"


def usb():
    src = (work / "zmk/app/src/usb.c").read_text()
    cb = src[
        src.index("static enum usb_dc_status_code usb_status") : src.index(
            "static int zmk_usb_init"
        )
    ]
    (logs / "usb_cb.inc").write_text(cb)
    run(
        [
            *cc,
            "-Wno-unused-parameter",
            "-I",
            logs,
            fw / "tests/usb.c",
            "-o",
            logs / "usb",
        ]
    )
    run([logs / "usb"])
    return "ZMK callback, nine USB events including configuration, suspend, resume, reset and removal"


def linux(stage):
    image = native
    args = ["docker", "run", "--rm", "--network", "none", "-w", "/work"]
    if stage.startswith("sim"):
        cross = cache / "cross"
        if (
            stage == "sim-build"
            and platform.machine() in ("arm64", "aarch64")
            and list(cross.glob("gcc-i686-linux-gnu*.deb"))
        ):
            args.extend(["-v", f"{cross}:/cross:ro"])
        else:
            image = sim
            args.extend(["--platform", "linux/amd64"])
    for src, dest in (
        (work, "/work"),
        (fw, "/firmware:ro"),
        (tests, "/tests:ro"),
        (cache / "ccache", "/ccache"),
    ):
        args.extend(["-v", f"{src}:{dest}"])
    (cache / "ccache").mkdir(exist_ok=True)
    try:
        image_id = subprocess.check_output(
            ["docker", "image", "inspect", "-f", "{{.Id}}", image],
            text=True,
            timeout=30,
        ).strip()
    except subprocess.CalledProcessError as exc:
        raise FileNotFoundError(f"Docker or image unavailable: {image}") from exc
    args.extend([image, "bash", "/tests/build.sh", stage])
    log = run(args, stage + ".log", 2700)
    require(digest() == revision, "Firmware changed during Linux job")
    if stage == "native":
        require("PASS: arrows" in log, "Missing native arrow results")
        return "Native left and right reports matched the snapshot"
    if stage == "sim-run":
        for scenario in ["tests/ble/profiles/reconnect-then-output-to-selection"] + (
            ["tests/ble/page_turner"] if revised else []
        ):
            require(
                f"PASS: {scenario}" in log and "PENDING:" not in log,
                f"No matching pass for {scenario}",
            )
        return "BLE reconnect" + (
            ", delayed stale press, paired HID and BAS read/notify" if revised else ""
        )
    if stage == "analyze":
        return f"GCC -fanalyzer on {log.count('Analyzing ')} ARM translation units, Nordic SVC declarations"
    compiler = next(
        (
            line
            for line in log.splitlines()
            if line.startswith(("gcc ", "arm-zephyr-eabi-gcc "))
        ),
        "",
    )
    return f"{image} {image_id[:19]}, {compiler}"


def images():
    data = run([sys.executable, fw / "check_images.py", work], "images.log")
    require("UF2 matches HEX" in data, "Image checks missing")
    dest = logs / "images"
    dest.mkdir(exist_ok=True)
    manifest = {}
    for name in ("bootloader.hex", "zmk.hex", "zmk.uf2"):
        shutil.copyfile(work / name, dest / name)
        manifest[name] = hashlib.sha256((dest / name).read_bytes()).hexdigest()
    (dest / "sha256.json").write_text(json.dumps(manifest, indent=2) + "\n")
    return data.splitlines()[0] + ", HEX/UF2 and reserved regions verified"


def board():
    def fields(seq, name):
        return [v for v in seq if isinstance(v, list) and v and str(v[0]) == name]

    pcb = sexpdata.loads((root / "pcb/page-turner.kicad_pcb").read_text())
    nets, values = {}, {}
    for component in fields(pcb, "footprint"):
        properties = {p[1]: p[2] for p in fields(component, "property")}
        ref = properties["Reference"]
        values[ref] = properties["Value"]
        nets[ref] = {
            p[1]: net[-1] for p in fields(component, "pad") for net in fields(p, "net")
        }
    lib = sexpdata.loads((root / "pcb/PageTurner.kicad_sym").read_text())
    pins = {
        fields(pin, "number")[0][1]: fields(pin, "name")[0][1]
        for symbol in fields(lib, "symbol")
        if symbol[1] == "U1"
        for unit in fields(symbol, "symbol")
        for pin in fields(unit, "pin")
    }
    expected = {
        "6": ("P0.26", "/LEFT"),
        "32": ("P0.08", "/RIGHT"),
        "8": ("D+", "/USB_P" if revised else "/DP"),
        "10": ("D-", "/USB_N" if revised else "/DM"),
        "12": ("VBUS", "/VBUS"),
    }
    if revised:
        expected["36"] = ("P0.05/AIN3", "/VSENSE")
        for ref, value, a, b in (
            ("R14", "2M", "/CELL", "/MID"),
            ("R12", "2M", "/MID", "/VSENSE"),
            ("R13", "300k", "/VSENSE", "/GND"),
            ("R15", "300k", "/VSENSE", "/GND"),
            ("C13", "10n", "/VSENSE", "/GND"),
        ):
            require(
                values[ref] == value and set(nets[ref].values()) == {a, b},
                f"{ref} sense mismatch",
            )
    for pad, pair in expected.items():
        require(
            (pins.get(pad), nets["U1"].get(pad)) == pair,
            f"U1 pad {pad} must match {pair}",
        )
    for ref, name in (("SW1", "/LEFT"), ("SW2", "/RIGHT")):
        require(set(nets[ref].values()) == {name, "/GND"}, f"{ref} switch net mismatch")
    return "U1 and switches agree with board definition" + (
        ", VSENSE pad 36, 4 MΩ over 150 kΩ and 10 nF verified" if revised else ""
    )


def descriptors():
    build = work / "app-build/zephyr"
    cfg = (build / ".config").read_text().splitlines()
    dts = (build / "zephyr.dts").read_text()
    linker = (build / "zmk.map").read_text()
    for entry in [
        "ZMK_USB=y",
        "ZMK_BLE=y",
        "ZMK_STUDIO_TRANSPORT_UART=y",
        "USB_DEVICE_HID=y",
        "BT_PERIPHERAL_PREF_MIN_INT=36",
        "BT_PERIPHERAL_PREF_MAX_INT=48",
        "BT_PERIPHERAL_PREF_LATENCY=9",
        "BT_PERIPHERAL_PREF_TIMEOUT=400",
        "BT_MAX_PAIRED=1",
        "BT_MAX_CONN=1",
    ]:
        require("CONFIG_" + entry in cfg, f"Unexpected config {entry}")
    for token in [
        "input-gpios = < &gpio0 0x1a 0x11 >, < &gpio0 0x8 0x11 >;",
        "reg = < 0x26000 0xc6000 >",
        "reg = < 0xec000 0x8000 >",
        "zephyr,cdc-acm-uart",
    ]:
        require(token in dts, f"Missing generated DTS property {token}")
    require(
        "zmk_usb_is_hid_ready" in linker and "zmk_hid_report_desc" in linker,
        "HID or USB missing from linker map",
    )

    def symbol(elf, name):
        sym = elf.get_section_by_name(".symtab").get_symbol_by_name(name)[0]
        section = elf.get_section(sym["st_shndx"])
        start = sym["st_value"] - section["sh_addr"]
        return section.data()[start : start + sym["st_size"]]

    with (build / "zmk.elf").open("rb") as f:
        elf = ELFFile(f)
        require(
            symbol(elf, "common_desc")[8:12] == bytes.fromhex("501d5e61"), "USB VID/PID"
        )
        require(
            b"\x18\x03Page Turner" in symbol(elf, "string_descr"), "USB product name"
        )
        require(
            symbol(elf, "zmk_hid_report_desc").startswith(
                bytes.fromhex("05010906a101")
            ),
            "USB HID usage",
        )
    with (work / "boot/bootloader.elf").open("rb") as f:
        boot = ELFFile(f)
        require(
            symbol(boot, "desc_device")[8:12] == bytes.fromhex("ffff5450"),
            "Boot USB VID/PID",
        )
        require(
            symbol(boot, "desc_configuration_cdc_msc")[4] == 3, "Boot USB CDC + MSC"
        )
    return "P0.26/P0.08 low-active pull-ups, flash, keyboard 1D50:615E, boot FFFF:5054 and BLE interval"


def sensor():
    build = work / "app-build/zephyr"
    cfg = (build / ".config").read_text().splitlines()
    dts = (build / "zephyr.dts").read_text()
    linker = (build / "zmk.map").read_text()
    require(
        "zmk,battery = &coin;" in dts and '"atjsh,coin-cell"' in dts,
        "No cell-specific sensor",
    )
    require("CONFIG_ZMK_STUDIO_TRANSPORT_BLE=y" not in cfg, "Studio must be wired")
    for option in (
        "ADC_NRFX_SAADC",
        "BT_BAS",
        "POWEROFF",
        "NRFX_POWER",
        "ZMK_BATTERY_REPORTING_FETCH_MODE_STATE_OF_CHARGE",
    ):
        require("CONFIG_" + option + "=y" in cfg, option)
    for index, gain, pin in [(0, "2", "4"), (1, "1_6", "9")]:
        channel = re.search(rf"channel@{index} \{{([^}}]*)", dts)
        require(channel is not None, f"ADC channel {index}")
        for token in (
            f'zephyr,gain = "ADC_GAIN_{gain}"',
            f"zephyr,input-positive = < 0x{pin} >",
            "zephyr,acquisition-time = < 0x4028 >",
            'zephyr,reference = "ADC_REF_INTERNAL"',
        ):
            require(token in channel[1], f"ADC channel {index} mismatch: {token}")
    for symbol in (
        "power_warning",
        "sys_poweroff",
        "nrfx_power_clock_irq_handler",
        "page_ticket",
        "page_may_pair",
        "bt_bas_set_battery_level",
    ):
        require(symbol in linker, f"Missing {symbol} from image")
    return "AIN3 gain 2, VDD gain 1/6, 40 µs, coin gauge, BAS and power-off interrupt linked"


def main():
    logs.mkdir(parents=True, exist_ok=True)
    check("Firmware input policy", host)
    check("PCB and firmware pin agreement", board)
    if revised:
        check("Battery conversion mutation", mutation)
        check("Generated firmware events", generated)
        check("Bounded C verification", bounded)
    else:
        record(
            "Recovery and input guard",
            "fail",
            "No weak-cell guard or edge-time link identity",
        )
    if check("Pinned sources", prepare):
        if revised:
            check("USB callback sequence", usb)
        if check("ARM application and bootloader", lambda: linux("arm")):
            check("ARM image bounds", images)
            check("Generated pins and USB descriptors", descriptors)
            check("Battery reporting and shutdown", sensor)
            check("ARM GCC analysis", lambda: linux("analyze"))
        check("Native arrow reports", lambda: linux("native"))
        if check("Linux simulator builds", lambda: linux("sim-build")):
            check("BabbleSim scenarios", lambda: linux("sim-run"))
    record(
        "Physical firmware checks",
        "needs hardware",
        "Cell calibration, shutdown margin, flash integrity, wake, USB enumeration and actual BLE hosts",
    )
    (out / "firmware.json").write_text(json.dumps(results, indent=2) + "\n")
    return int(any(row["status"] in ("fail", "incomplete") for row in results))


if __name__ == "__main__":
    revision = digest()
    work = cache / revision
    sys.exit(main())
