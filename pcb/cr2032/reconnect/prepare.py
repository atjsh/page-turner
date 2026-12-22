"""Install the trial handlers in a private clone of the earlier BLE simulation."""

import hashlib
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
repo = here.parents[2]
out = repo / "var/cr2032/reconnect"
work = out / "work"
arm = repo / "var/cr2032/firmware/work/zmk/app/src"
app = work / "zmk/app"
src = app / "src"
old = repo / "pcb/single-cell/firmware"


def copy(source, target):
    if not target.exists():
        cmd = (
            ["cp", "-cR"]
            if sys.platform == "darwin"
            else ["cp", "-a", "--reflink=auto"]
        )
        subprocess.run([*cmd, source, target], check=True)


def fragment(text, start, stop):
    a = text.index(start)
    return text[a : text.index(stop, a)]


def replace(text, before, after, n=1):
    if text.count(before) != n:
        raise ValueError(f"Expected {n} occurrences of {before}")
    return text.replace(before, after)


def prepare():
    out.mkdir(exist_ok=True, parents=True)
    prior = repo / "var/single-cell/firmware/ble"
    if not prior.is_dir():
        # Never populate the control's directories. Recreate its source fixture privately.
        seed = out / "seed"
        prior = seed / "ble"
        if not prior.exists():
            seed.mkdir(exist_ok=True)
            subprocess.run(
                [
                    sys.executable,
                    "-B",
                    "-c",
                    "import trial as t; t.clone(t.BLE); t.patch_sim()",
                ],
                cwd=old,
                env={**os.environ, "SINGLE_FIRMWARE_OUT": str(seed)},
                check=True,
            )
    copy(prior, work)
    copy(prior.parent / "blecache", out / "cache")
    for name in [
        "guard.inc",
        "transition.inc",
        "supply.h",
        "coin.h",
        "keys.h",
        "hog.c",
        "endpoints.c",
    ]:
        shutil.copyfile(arm / name, src / name)
    page = (arm / "page.c").read_text()
    sleep = (arm / "sleep.inc").read_text()
    behavior = (here / "mock.inc").read_text()
    behavior += fragment(sleep, "void page_press(", "static bool released_and_armed(")
    behavior += fragment(page, '#include "supply.h"', "static int init_sensor(")
    behavior += """
void mock_power(bool cable) {
    atomic_set(&mock_cable, cable);
    page_source_changed();
    LOG_DBG("HAND edge %d allowed %d", cable, ticket_allowed());
}
static int init_sensor(const struct device *dev) {
    atomic_set(&mock_cable, getenv("TRIAL_RESTORE") ? 0 : 1);
    atomic_set(&last_source, usb_power());
    sample();
    return 0;
}
"""
    section = fragment(page, "#if DT_NODE_HAS_COMPAT(DT_ROOT", "static int fetch(")
    (src / "page.c").write_text(replace(page, section, behavior))
    ble = "#include <stdlib.h>\n" + (arm / "ble.c").read_text()
    hook = "page_ble_connected(is_conn_active_profile(conn));"
    ble = replace(
        ble,
        hook,
        hook + '\n    if (getenv("TRIAL_CONTROL")) page_ble_connected(false);',
    )
    (src / "ble.c").write_text(
        replace(
            ble,
            "    page_purge_reports();",
            "    page_purge_reports();\n    extern void trial_disconnect(void);\n    trial_disconnect();",
        )
    )
    physical = (arm / "physical_layouts.c").read_text()
    physical = replace(
        physical,
        fragment(physical, "static void drain_test_queue(", "#endif"),
        "static bool delay_input;\n",
    )
    physical = replace(
        physical,
        fragment(physical, "    if (k_uptime_get() < 1000)", "#endif"),
        "    if (delay_input) return;\n",
    )
    physical += (
        "\n" + (here / "edges.inc").read_text() + (old / "rapid.inc").read_text()
    )
    (src / "physical_layouts.c").write_text(physical)

    # Use the previous central, with an explicit starting interval in 1.25 ms units.
    main = Path("zmk/app/tests/ble/central/src/main.c")
    central = (prior / main).read_text()
    central = replace(
        central,
        "static bool short_link, no_renegotiation;",
        "static bool no_renegotiation;\nstatic uint32_t ticks = 40;",
    )
    central = replace(
        central,
        fragment(
            central,
            '        {.is_switch = true, .option = "short_link"',
            '        {.is_switch = true, .option = "refuse"',
        ),
        """        {.option = "ticks", .type = 'u', .name = "ticks",
         .dest = &ticks, .descript = "Initial BLE interval in 1.25 ms units"},
""",
    )
    central = replace(
        central,
        "short_link ? BT_LE_CONN_PARAM(6,6,0,400) : BT_LE_CONN_PARAM_DEFAULT",
        "BT_LE_CONN_PARAM(ticks,ticks,0,400)",
        2,
    )
    central = replace(
        central,
        "struct bt_le_conn_param *param;",
        "const struct bt_le_conn_param *param;",
        2,
    )
    central = replace(
        central,
        '    LOG_DBG("[Bluetooth initialized]");',
        """    if (settings_load()) {
        LOG_ERR("HAND settings load failed");
        return 1;
    }
    LOG_DBG("[Bluetooth initialized]");""",
    )
    (work / main).write_text("#include <zephyr/settings/settings.h>\n" + central)
    storage = """CONFIG_SETTINGS=y
CONFIG_BT_SETTINGS=y
CONFIG_NVS=y
CONFIG_SETTINGS_NVS=y
CONFIG_FLASH=y
CONFIG_FLASH_PAGE_LAYOUT=y
CONFIG_FLASH_MAP=y
CONFIG_BT_MAX_PAIRED=1
CONFIG_BT_MAX_CONN=1
"""
    for cfg in ("relaxed.conf", "zmk/app/tests/ble/central/prj.conf"):
        (work / cfg).write_text((prior / cfg).read_text() + "\n" + storage)
    keymap = Path("zmk/app/tests/ble/page_turner/nrf52_bsim.keymap")
    k = (prior / keymap).read_text()
    (work / keymap).write_text(
        replace(
            k,
            fragment(k, "    events =", "};"),
            "    events = <ZMK_MOCK_RELEASE(0,0,30000)>;\n",
        )
    )
    manifest = {
        p.name: hashlib.sha256(p.read_bytes()).hexdigest()
        for p in [
            arm / x
            for x in [
                "guard.inc",
                "transition.inc",
                "supply.h",
                "coin.h",
                "keys.h",
                "hog.c",
                "endpoints.c",
                "page.c",
                "physical_layouts.c",
                "ble.c",
                "sleep.inc",
            ]
        ]
    }
    (out / "inputs.json").write_text(json.dumps(manifest, indent=2) + "\n")


if __name__ == "__main__":
    prepare()
