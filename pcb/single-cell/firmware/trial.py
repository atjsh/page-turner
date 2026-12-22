"""Non-shipping nRF52840 single-cell experiments. Use a private build cache."""

import argparse
import json
import os
import platform
import re
import shutil
import subprocess as sp
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
OUT = Path(
    os.getenv("SINGLE_FIRMWARE_OUT", ROOT / "var/single-cell/firmware")
).resolve()
CACHE = Path(os.getenv("FIRMWARE_CACHE", ROOT / "var/firmware-work")).resolve()
FW = ROOT / "firmware"
WORK = OUT / "work"
BLE = OUT / "ble"
IMAGE = "zmkfirmware/zmk-dev-arm:4.1-branch"
AMD = "zmkfirmware/zmk-build-arm:4.1"
PINS = {
    "zmk": "603bc3c75759ae59ead26d7e772f91157833a2e8",
    "zmk/zephyr": "10ba6d0cb38bc3d258775d27982f707599320085",
    "zmk/modules/hal/nordic": "37ca068d7b013fb65a2acc9306bffa48a3e72839",
    "uf2": "9f86eeda2210f1820b53d4fc42fac1435bec986a",
}

# Zephyr uses 1.25 ms interval ticks and 10 ms supervision ticks.
PROFILES = {
    "baseline": (36, 48, 9, 400),
    "sleep": (36, 48, 9, 400),
    "relaxed": (72, 96, 9, 600),
    "slow": (120, 144, 6, 600),
    "quiet": (120, 144, 9, 600),
}
PARAMS = ("MIN_INT", "MAX_INT", "LATENCY", "TIMEOUT")


def edit(path, old, new, count=1):
    text = path.read_text()
    if text.count(old) != count:
        raise ValueError(f"Unexpected source {path.name}: {old}")
    path.write_text(text.replace(old, new))


def profile(name):
    return "".join(
        f"CONFIG_BT_PERIPHERAL_PREF_{k}={v}\n"
        for k, v in zip(PARAMS, PROFILES[name], strict=True)
    )


def docker(target, cmd, log, *, simulator=False):
    cmdline = ["docker", "run", "--rm", "--network", "none", "-w", "/work"]
    image = IMAGE
    if simulator:
        if (
            cmd[0] == "build"
            and platform.machine() in ("arm64", "aarch64")
            and list((CACHE / "cross").glob("gcc-i686-linux-gnu*.deb"))
        ):
            cmdline += ["-v", f"{CACHE}/cross:/cross:ro"]
        else:
            image = AMD
            cmdline += ["--platform", "linux/amd64"]
        cmd = cmd[1:]
    for src, dest in (
        (target, "/work"),
        (FW, "/firmware:ro"),
        (FW / "tests", "/tests:ro"),
        (HERE, "/trial:ro"),
        (OUT / ("blecache" if target == BLE else "ccache"), "/ccache"),
    ):
        cmdline += ["-v", f"{src}:{dest}"]
    print(f"Starting {log}", flush=True)
    with (OUT / log).open("w") as out:
        sp.run(
            [*cmdline, image, "bash", *cmd],
            check=True,
            stdout=out,
            stderr=sp.STDOUT,
            timeout=2700,
        )


def patch_sim():
    with (BLE / "zmk/app/src/physical_layouts.c").open("a") as keys:
        keys.write("\n" + (HERE / "rapid.inc").read_text())
    central = BLE / "zmk/app/tests/ble/central/src/main.c"
    edit(
        central,
        '#include "central.h"',
        '#include "central.h"\n' + (HERE / "central.inc").read_text(),
    )
    edit(
        central,
        "static struct args_struct_t options[] = {",
        """static struct args_struct_t options[] = {
        {.is_switch = true, .option = "short_link", .type = 'b',
         .dest = &short_link, .descript = "Use 7.5 ms initially"},
        {.is_switch = true, .option = "refuse", .type = 'b',
         .dest = &no_renegotiation, .descript = "Keep first interval"},""",
    )
    edit(
        central,
        "param = BT_LE_CONN_PARAM_DEFAULT;",
        "param = short_link ? BT_LE_CONN_PARAM(6,6,0,400) : BT_LE_CONN_PARAM_DEFAULT;",
        2,
    )
    edit(
        central,
        "BT_CONN_CB_DEFINE(conn_callbacks) = {",
        """BT_CONN_CB_DEFINE(conn_callbacks) = {
    .le_param_req = choose_timing,
    .le_param_updated = timing_selected,""",
    )
    edit(
        central,
        'LOG_DBG("[Connected]: %s", addr);',
        'LOG_DBG("[Connected]: %s", addr);\n    timing_initial(conn);',
    )
    for name in PROFILES:
        (BLE / f"{name}.conf").write_text(profile(name))


def patch_arm():
    app = WORK / "zmk/app/src"
    activity = app / "activity.c"
    text = activity.read_text()
    original = text[
        text.index("    if (inactive_time > MAX_SLEEP_MS") : text.index(
            "#endif", text.index("    if (inactive_time > MAX_SLEEP_MS")
        )
    ]
    edit(activity, original, "    try_sleep();\n")
    edit(
        activity,
        "void activity_work_handler(struct k_work *work) {",
        """#if IS_ENABLED(CONFIG_ZMK_SLEEP) && DT_NODE_HAS_COMPAT(DT_ROOT, atjsh_page_turner)
#include "keys.h"
#include <hal/nrf_gpio.h>
#include "sleep.inc"
#endif
void activity_work_handler(struct k_work *work) {""",
    )
    # A successful sys_poweroff() never returns. Fall back to the usual idle state otherwise.
    shutil.copyfile(HERE / "sleep.inc", app / "sleep.inc")
    edit(
        app / "physical_layouts.c",
        "    struct zmk_kscan_event ev = {",
        """    extern void page_press(void);
    if (pressed) page_press();
    struct zmk_kscan_event ev = {""",
    )
    edit(
        app / "page.c",
        "static atomic_t can_pair;",
        """static atomic_t can_pair;
atomic_t page_sample_busy;""",
    )
    edit(
        app / "page.c",
        "    int16_t raw[2];",
        """    atomic_set(&page_sample_busy, 1);
    int16_t raw[2];""",
    )
    edit(
        app / "page.c",
        "    atomic_set(&can_pair, cell.can_pair);",
        """    atomic_set(&can_pair, cell.can_pair);
    atomic_set(&page_sample_busy, 0);""",
    )
    for name in PROFILES:
        if name != "baseline":
            (WORK / f"{name}.conf").write_text(
                profile(name)
                + "CONFIG_ZMK_SLEEP=y\nCONFIG_ZMK_IDLE_SLEEP_TIMEOUT=900000\n"
            )


def subset(file, start, end, output):
    text = file.read_text()
    (OUT / output).write_text(
        text[text.index(start) : text.index(end, text.index(start))]
    )


def host(standalone=False):
    app = WORK / "zmk/app/src"
    subset(
        FW / "prepare.py" if standalone else app / "physical_layouts.c",
        "static atomic_t enabled;\nvoid page_enable(",
        "#else",
        "enable.inc",
    )
    tests = [HERE / "test.c", FW / "tests/keys.c"]
    subset(
        FW / "page.c",
        "static bool usb_power(",
        "static const struct device *const adc",
        "warning.inc",
    )
    if not standalone:
        subset(
            app / "usb.c",
            "static enum usb_dc_status_code usb_status",
            "static int zmk_usb_init",
            "usb_cb.inc",
        )
        tests.append(FW / "tests/usb.c")
    loader = (FW / "bootloader/entry.h").read_text()
    (OUT / "loader.inc").write_text(loader[loader.index("static bool page_usb(") :])
    flags = [
        "cc",
        "-std=c11",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-Wno-unused-parameter",
        "-fsanitize=undefined,address",
        "-fno-sanitize-recover=all",
        "-I",
        FW,
        "-I",
        OUT,
    ]
    result = {}
    for file in tests:
        target = OUT / file.stem
        sp.run([*flags, file, "-o", target], check=True)
        result[file.stem] = sp.check_output([target], text=True).strip() or "pass"
    assert "24576 timeout and suspend checks" in result["test"]
    # Negative controls must fail an assertion, not crash or stop in the compiler.
    bad = OUT / "mutants"
    bad.mkdir(exist_ok=True)
    shutil.copyfile(HERE / "test.c", bad / "test.c")
    (bad / "assert.h").write_text(
        "#include <stdlib.h>\n#define assert(x) do { if (!(x)) exit(21); } while (0)\n"
    )
    mutations = {
        "early": ("elapsed >= MAX_SLEEP_MS", "elapsed >= MAX_SLEEP_MS-1"),
        "lost_wake": (
            " && nrf_gpio_pin_sense_get(pin) == NRF_GPIO_PIN_SENSE_LOW",
            " || nrf_gpio_pin_sense_get(pin) == NRF_GPIO_PIN_SENSE_LOW",
        ),
        "late_key": ("if (ready_to_sleep()) {", "if (true) {"),
        "pending": ("!NRF_GPIOTE->EVENTS_PORT", "true"),
        "warning": ("!NRF_POWER->EVENTS_POFWARN", "true"),
    }
    for name, (old, new) in mutations.items():
        shutil.copyfile(HERE / "sleep.inc", bad / "sleep.inc")
        edit(bad / "sleep.inc", old, new)
        sp.run([*flags, "-I", bad, bad / "test.c", "-o", bad / name], check=True)
        assert sp.run([bad / name], check=False).returncode == 21, name
    result["rejected_mutations"] = list(mutations)
    return result


def policy():
    adapter = OUT / "policy.so"
    sp.run(
        ["cc", "-shared", "-fPIC", FW / "tests/adapter.c", "-o", adapter], check=True
    )
    generated = sp.check_output(
        [sys.executable, "-B", FW / "tests/scenarios.py", adapter],
        text=True,
        cwd=OUT,
        env={**os.environ, "HYPOTHESIS_STORAGE_DIRECTORY": str(OUT / "examples")},
    ).strip()
    assert "500 traces" in generated and "200 startup sequences" in generated
    cbmc = os.getenv("CBMC") or shutil.which("cbmc") or CACHE / "cbmc/6.11.0/bin/cbmc"
    report = sp.check_output(
        [cbmc, FW / "tests/bounds.c", "--unwind", "5", "--unwinding-assertions"],
        text=True,
        cwd=OUT,
        timeout=180,
    )
    (OUT / "cbmc.log").write_text(report)
    assert "VERIFICATION SUCCESSFUL" in report and "main.assertion" in report
    return {"generated": generated, "bounded": report.splitlines()[-2].lstrip("* ")}


def clone(dest):
    if dest.exists():
        raise FileExistsError(f"Use an unused workspace for a full rebuild: {dest}")
    cmd = ["cp", "-cR"] if sys.platform == "darwin" else ["cp", "-a", "--reflink=auto"]
    sp.run([*cmd, CACHE / "cache", dest], check=True)
    for sub, pin in PINS.items():
        git = ["git", "-C", dest / sub]
        assert sp.check_output([*git, "rev-parse", "HEAD"], text=True).strip() == pin, (
            sub
        )
        sp.run([*git, "diff", "--exit-code", "HEAD", "--"], check=True)
    sp.run([sys.executable, "-B", FW / "prepare.py", dest], check=True)
    ccache = OUT / ("blecache" if dest == BLE else "ccache")
    if not ccache.exists() and (CACHE / "ccache").exists():
        sp.run([*cmd, CACHE / "ccache", ccache], check=True)
    ccache.mkdir(exist_ok=True)


def arm_build():
    clone(WORK)
    docker(WORK, ["/tests/build.sh", "arm"], "arm.log")
    patch_arm()
    docker(WORK, ["/trial/arm-build.sh", *list(PROFILES)[1:]], "profiles.log")


def check_profile(folder, name):
    text = (folder / ".config").read_text().splitlines()
    assert all(line in text for line in profile(name).splitlines()), name
    for conf in (
        "BT_GAP_AUTO_UPDATE_CONN_PARAMS=y",
        "BT_CONN_PARAM_UPDATE_TIMEOUT=5000",
        "BT_BAS=y",
        "ZMK_BATTERY_REPORT_INTERVAL=2",
    ):
        assert "CONFIG_" + conf in text, conf
    return text


def inspect_arm(name):
    from elftools.elf.elffile import ELFFile

    variant = name != "baseline"
    folder = WORK / (name if variant else "app-build") / "zephyr"
    text = check_profile(folder, name)
    for conf in (
        "SOC_NRF52840_QIAA=y",
        "ZMK_USB=y",
        "ZMK_BLE=y",
        "ZMK_STUDIO_TRANSPORT_UART=y",
        "ZMK_STUDIO_LOCKING=y",
        "USB_DEVICE_HID=y",
        "BT_MAX_PAIRED=1",
        "BT_MAX_CONN=1",
        "BT_SETTINGS=y",
        "SETTINGS_NVS=y",
        "ADC_NRFX_SAADC=y",
        "NRFX_POWER=y",
        "POWEROFF=y",
        "FLASH_LOAD_OFFSET=0x26000",
        "FLASH_LOAD_SIZE=0xc6000",
    ):
        assert "CONFIG_" + conf in text, conf
    assert ("CONFIG_ZMK_SLEEP=y" in text) == variant
    if variant:
        assert "CONFIG_ZMK_IDLE_SLEEP_TIMEOUT=900000" in text
        for conf in (
            "PM_DEVICE_SYSTEM_MANAGED",
            "ZMK_PM_DEVICE_SUSPEND_RESUME",
            "ZMK_KSCAN_GPIO_DIRECT",
            "GPIO_NRFX_INTERRUPT",
            "NRFX_GPIOTE0",
        ):
            assert f"CONFIG_{conf}=y" in text, conf
        assert "CONFIG_ZMK_KSCAN_DIRECT_POLLING=y" not in text
    dts = (folder / "zephyr.dts").read_text()
    assert (
        "wakeup-source;" in dts
        and "input-gpios = < &gpio0 0x1a 0x11 >, < &gpio0 0x8 0x11 >;" in dts
    )
    assert "reg = < 0xec000 0x8000 >;" in dts
    with (folder / "zmk.elf").open("rb") as handle:
        elf = ELFFile(handle)
        names = {s.name for s in elf.get_section_by_name(".symtab").iter_symbols()}
        for symbol in (
            "power_warning",
            "bt_bas_set_battery_level",
            "zmk_usb_is_hid_ready",
            "zmk_hid_report_desc",
            "page_may_pair",
            "page_link_changed",
            "page_ble_ready",
            "nrfx_power_pof_enable",
        ):
            assert symbol in names, symbol
        assert ("page_press" in names) == variant
        assert ("page_sample_busy" in names) == variant
        sizes = {"flash_B": 0, "ram_B": 0}
        for seg in elf.iter_segments():
            if seg["p_type"] != "PT_LOAD":
                continue
            if seg["p_filesz"]:
                start = seg["p_paddr"]
                end = start + seg["p_filesz"]
                assert 0x26000 <= start < end <= 0xEC000
                sizes["flash_B"] = max(sizes["flash_B"], end - 0x26000)
            if seg["p_memsz"] and seg["p_vaddr"] >= 0x20000000:
                end = seg["p_vaddr"] + seg["p_memsz"]
                assert end <= 0x20040000
                sizes["ram_B"] = max(sizes["ram_B"], end - 0x20000000)
    assert min(sizes.values()) > 0
    images = OUT / "images" / name
    images.mkdir(exist_ok=True, parents=True)
    for src in (WORK / "bootloader.hex", folder / "zmk.hex", folder / "zmk.uf2"):
        shutil.copyfile(src, images / src.name)
    check = sp.check_output(
        [sys.executable, "-B", FW / "check_images.py", images], text=True
    )
    assert "UF2 matches HEX. Storage is clear." in check
    lo, hi, idle, timeout = PROFILES[name]
    return {
        **sizes,
        "request_ms": [lo * 5 // 4, hi * 5 // 4],
        "latency": idle,
        "supervision_ms": timeout * 10,
        "sleep_s": 900 if variant else None,
    }


# Both the control and sleep trials have the same timing on an awake link.
TIMINGS = ("baseline", "relaxed", "slow", "quiet")
SCENARIOS = [n + suffix for n in TIMINGS for suffix in ("", "-short", "-refused")]


def sim_build():
    clone(BLE)
    patch_sim()
    docker(
        BLE, ["build", "/trial/sim-build.sh", *TIMINGS], "sim-build.log", simulator=True
    )
    docker(BLE, ["run", "/tests/build.sh", "native"], "native.log", simulator=True)
    docker(BLE, ["run", "/trial/sim-run.sh", *SCENARIOS], "sim-run.log", simulator=True)


def read_trace(name):
    timing = name.split("-")[0]
    check_profile(BLE / "zmk/app/build/tests/ble" / timing / "zephyr", timing)
    central = (BLE / f"{name}.central").read_text()
    device = (BLE / f"{name}.peripheral").read_text()
    bad = (
        "ASSERTION FAIL",
        "Kernel Panic",
        "FATAL ERROR",
        "queue full",
        "GATT error",
        "discovery error",
        "Error notifying",
    )
    assert not any(t in (central + device) for t in bad), name
    assert central.count("[Connected]") == 2 and central.count("[Disconnected]") == 1
    assert "Pairing complete" in central
    assert re.findall(r"PAGE_TEST deferred (\d+)", device) == ["1"]
    assert re.findall(r"PAGE_TEST (read \d+|notify \d+)", central) == [
        "read 50",
        "notify 0",
        "notify 100",
    ], name
    assert re.findall(r"TRIAL request (\d+ \d+ \d+ \d+)", central) == [
        " ".join(map(str, PROFILES[timing]))
    ], name
    _, hi, idle, timeout = PROFILES[timing]
    initial = 6 if "-" in name else 40
    assert (
        re.findall(r"TRIAL initial (\d+ \d+ \d+)", central) == [f"{initial} 0 400"] * 2
    )
    accepted = not name.endswith("-refused")
    timing_update = re.findall(r"TRIAL timing (\d+ \d+ \d+)", central)
    assert timing_update == ([f"{hi} {idle} {timeout}"] if accepted else []), (
        timing_update
    )
    final = (hi, idle, timeout) if accepted else (initial, 0, 400)
    assert f"interval {final[0]} latency {final[1]} timeout {final[2]}" in device

    def timestamps(log, field):
        return [
            round(float(t) * 1000000)
            for t in re.findall(r"@00:00:(\d+\.\d+)[^\n]*" + field, log)
        ]

    # Drop the pre-pairing edge deliberately deferred until the link is ready.
    sources = timestamps(device, "position: [01], pressed: true")
    sends = timestamps(central, "PAGE_TEST key ")
    assert len(sources) == 103 and len(sends) == 204, (name, len(sources), len(sends))
    expected = [79, 0, 80, 0] + [80, 0, 79, 0] * 50
    assert list(map(int, re.findall(r"PAGE_TEST key (\d+)", central))) == expected
    latencies = [tx - rx for tx, rx in zip(sends[::2], sources[1:], strict=True)]
    releases = [tx - rx for tx, rx in zip(sends[1::2], sources[1:], strict=True)]
    assert min(latencies) > 0 and all(
        x < y for x, y in zip(latencies, releases, strict=True)
    )
    first, connected = timestamps(central, "TRIAL initial ")
    (paired,) = timestamps(central, "Pairing complete")
    (disconnected,) = timestamps(central, r"\[Disconnected\]")
    (subscribed,) = timestamps(central, r"\[SUBSCRIBED\]")
    request = timestamps(central, "TRIAL request ")[0]
    grant = timestamps(central, "TRIAL timing ")
    assert first < paired < disconnected < connected < subscribed < request
    assert request - connected >= 5000000
    assert not grant or request < grant[0] < sources[1]
    return {
        "initial_interval_ms": initial * 1.25,
        "pairing_after_first_link_ms": (paired - first) / 1000,
        "reconnect_after_disconnect_ms": (connected - disconnected) / 1000,
        "subscription_after_reconnect_ms": (subscribed - connected) / 1000,
        "request_after_reconnect_ms": (request - connected) / 1000,
        "grant_after_reconnect_ms": (grant[0] - connected) / 1000 if grant else None,
        "final_interval_ms": final[0] * 1.25,
        "final_latency": final[1],
        "final_timeout_ms": final[2] * 10,
        "hid_taps": len(latencies),
        "down_median_ms": round(
            (sorted(latencies)[50] + sorted(latencies)[51]) / 2000, 3
        ),
        "down_max_ms": max(latencies) / 1000,
        "release_max_ms": max(releases) / 1000,
        "bas_percent": [50, 0, 100],
    }


def verify_wake():
    """Guard the reviewed interrupt path against source or driver drift."""
    zmk = WORK / "zmk"
    for repo in (WORK, BLE):
        for sub, pin in PINS.items():
            assert (
                sp.check_output(
                    ["git", "-C", repo / sub, "rev-parse", "HEAD"], text=True
                ).strip()
                == pin
            ), sub
        for board_file in ("keys.h", "coin.h"):
            assert (repo / "zmk/app/src" / board_file).read_bytes() == (
                FW / board_file
            ).read_bytes()
    assert (zmk / "app/src/sleep.inc").read_bytes() == (HERE / "sleep.inc").read_bytes()
    assert (HERE / "rapid.inc").read_text() in (
        BLE / "zmk/app/src/physical_layouts.c"
    ).read_text()
    assert (HERE / "central.inc").read_text() in (
        BLE / "zmk/app/tests/ble/central/src/main.c"
    ).read_text()
    assert (FW / "bootloader/entry.h").read_bytes() == (
        WORK / "uf2/src/boards/page_turner/entry.h"
    ).read_bytes()
    assert (OUT / "warning.inc").read_text() in (zmk / "app/src/page.c").read_text()
    ordered = {
        "app/module/drivers/kscan/kscan_gpio_direct.c": (
            "#define USE_INTERRUPTS (!USE_POLLING)",
            "kscan_direct_interrupt_configure(dev, GPIO_INT_LEVEL_ACTIVE)",
            "kscan_direct_interrupt_disable(data->dev)",
            "kscan_direct_interrupt_enable(dev)",
            "data->callback(dev, 0, gpio->index, pressed)",
            "zmk_debounce_is_active(deb_state)",
            "kscan_direct_read_continue(dev)",
            "kscan_direct_read_end(dev)",
        ),
        "zephyr/include/zephyr/drivers/gpio.h": (
            "#define GPIO_INT_LEVEL_ACTIVE",
            "GPIO_INT_LEVELS_LOGICAL",
            "GPIO_INT_HIGH_1",
            "data->invert & (gpio_port_pins_t)BIT(pin)",
            "flags ^= (GPIO_INT_LOW_0 | GPIO_INT_HIGH_1)",
            "if ((flags & GPIO_ACTIVE_LOW) != 0)",
            "data->invert |= (gpio_port_pins_t)BIT(pin)",
        ),
        "zephyr/drivers/gpio/gpio_nrfx.c": (
            "mode == GPIO_INT_MODE_LEVEL",
            "trig == GPIO_INT_TRIG_LOW ? NRFX_GPIOTE_TRIGGER_LOW",
            "nrfx_gpiote_trigger_disable",
            "mode == GPIO_INT_MODE_EDGE",
            "trigger_config.p_in_channel = &ch",
            "nrfx_gpiote_trigger_enable",
        ),
        "modules/hal/nordic/nrfx/drivers/src/nrfx_gpiote.c": (
            "nrfy_gpio_cfg_sense_set(pin, NRF_GPIO_PIN_NOSENSE)",
            "trigger == NRFX_GPIOTE_TRIGGER_LOW",
            "sense = NRF_GPIO_PIN_SENSE_LOW",
            "nrfy_gpio_cfg_sense_set(pin, get_initial_sense(p_instance, pin))",
        ),
        "app/src/physical_layouts.c": (
            "held = (!nrf_gpio_pin_read(LEFT_PIN))",
            "if (pressed) page_press()",
            "if (!deliver(&held, position, pressed, ev.ticket, page_ticket()))",
            "pm_device_wakeup_enable(pl->kscan, true)",
        ),
        "app/src/pm.c": (
            "pm_device_wakeup_is_enabled(dev)",
            "continue;",
            "pm_device_action_run(dev, PM_DEVICE_ACTION_SUSPEND)",
        ),
        "zephyr/soc/nordic/common/poweroff.c": ("nrf_power_system_off(NRF_POWER)",),
        "app/src/activity.c": (
            '#include "sleep.inc"',
            "try_sleep();",
            "K_SECONDS(1), K_SECONDS(1)",
        ),
        "app/src/main.c": (
            "settings_load();",
            "command == (0xA0 | PAIR)",
            "command == (0xA0 | STUDIO)",
            "page_enable();",
        ),
    }
    for path, tokens in ordered.items():
        remaining = (zmk / path).read_text()
        for token in tokens:
            _, match, remaining = remaining.partition(token)
            assert match, (path, token)
    return list(ordered)


def main():
    if not __debug__:
        raise SystemExit("Run with Python assertions enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--host-only",
        action="store_true",
        help="Run sleep, shutdown, input and mutation checks with a C compiler",
    )
    mode.add_argument(
        "--check-only",
        action="store_true",
        help="Recheck an existing build and traces without Docker",
    )
    mode.add_argument(
        "--replay",
        action="store_true",
        help="Run all radio cases again with existing simulator images",
    )
    args = parser.parse_args()
    OUT.mkdir(exist_ok=True, parents=True)
    if args.host_only:
        print(json.dumps(host(standalone=True), indent=2))
        return
    if args.replay:
        docker(
            BLE, ["run", "/trial/sim-run.sh", *SCENARIOS], "sim-run.log", simulator=True
        )
    elif not args.check_only:
        arm_build()
        sim_build()
    assert "PASS: arrows" in (OUT / "native.log").read_text()
    assert (BLE / "arrows.log").read_text().split() == (
        FW / "tests/arrows/keycode_events.snapshot"
    ).read_text().split()
    result = {
        "pins": PINS,
        "host": {**host(), **policy(), "native": "arrows passed"},
        "wake_source_checks": verify_wake(),
        "arm": {n: inspect_arm(n) for n in PROFILES},
        "ble": {n: read_trace(n) for n in SCENARIOS},
    }
    (OUT / "results.json").write_text(json.dumps(result, indent=2) + "\n")
    print(
        f"Passed {len(PROFILES)} builds and {len(SCENARIOS)} BLE scenarios. See {OUT / 'results.json'}"
    )


if __name__ == "__main__":
    main()
