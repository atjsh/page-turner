"""Build the reset and source trial in a disposable, pinned ZMK + UF2 checkout."""

import argparse
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
os.environ["SINGLE_FIRMWARE_OUT"] = str(ROOT / "var/cr2032/firmware")
sys.path.insert(0, str(HERE.parents[1] / "single-cell/firmware"))
import trial as t

APP = t.WORK / "zmk/app/src"
PAGE = APP / "page.c"


def prepare():
    t.clone(t.WORK)
    t.patch_arm()
    for file in ("supply.h", "transition.inc"):
        shutil.copyfile(HERE / file, APP / file)
    t.edit(PAGE, "    if (usb_power()) return;\n", "")
    t.edit(
        PAGE,
        "static void sample(void) {",
        """#include "supply.h"
#include "transition.inc"

static void sample(void) {
    const int epoch = atomic_get(&source_epoch);
    if (!source_settled()) return;
    const bool wired = usb_power();""",
    )
    start = PAGE.read_text().index("    if (observe(&cell")
    end = PAGE.read_text().index("    atomic_set(&can_pair")
    t.edit(
        PAGE,
        PAGE.read_text()[start:end],
        """    unsigned int key = irq_lock();
    if (epoch != atomic_get(&source_epoch) || wired != usb_power() ||
        wired != atomic_get(&last_source)) {
        atomic_clear(&approved);
        atomic_clear(&page_sample_busy);
        irq_unlock(key);
        k_work_reschedule(&check_source, K_MSEC(SETTLE_MS));
        return;
    }
    if (supply_stop(&cell, mv, vdd, wired, false)) power_warning();
    atomic_set(&approved, supply_for(&cell, wired));
    atomic_clear(&pending);
    irq_unlock(key);
""",
    )
    t.edit(
        PAGE,
        "    k_busy_wait(15000);",
        """    atomic_set(&last_source, usb_power());
    k_busy_wait(15000);""",
    )
    t.edit(
        PAGE,
        "    uint32_t id = atomic_get(&generation);",
        """    uint32_t id = atomic_get(&generation);
    if (!ticket_allowed()) return 0;""",
    )
    t.edit(
        APP / "usb.c",
        "    if (usb_status != status) page_link_changed();",
        """    extern void page_source_changed(void);
    page_source_changed();
    if (usb_status != status) page_link_changed();""",
    )
    # Suppress a normal sleep while a transition sample is still pending.
    t.edit(
        APP / "sleep.inc",
        "extern atomic_t page_sample_busy;",
        "extern atomic_t page_sample_busy, approved;",
    )
    t.edit(
        APP / "sleep.inc",
        "return elapsed >=",
        "return atomic_get(&approved) && elapsed >=",
    )

    guard()
    pause_known_peer()


def guard():
    # The delayed cable check and the regular reporter use different work queues.
    t.edit(
        PAGE,
        "    atomic_set(&page_sample_busy, 1);",
        """    if (!atomic_cas(&page_sample_busy, 0, 1)) {
        if (atomic_get(&pending)) k_work_reschedule(&check_source, K_MSEC(SETTLE_MS));
        return;
    }""",
    )
    t.edit(
        PAGE,
        "static struct battery cell;",
        "static struct battery cell;\nstatic atomic_t published_level;",
    )
    t.edit(
        PAGE,
        "    atomic_clear(&pending);",
        """    atomic_set(&published_level, cell.level);
    atomic_clear(&pending);""",
    )
    t.edit(PAGE, ".val1 = cell.level", ".val1 = atomic_get(&published_level)")
    t.edit(
        PAGE,
        "return atomic_get(&can_pair) && !usb_power();",
        "return ticket_allowed() && atomic_get(&can_pair) && !usb_power();",
    )


def pause_known_peer():
    shutil.copyfile(HERE.parent / "reconnect/guard.inc", APP / "guard.inc")
    t.edit(
        APP / "ble.c",
        '    LOG_DBG("Connected %s", addr);',
        """    LOG_DBG("Connected %s", addr);
    extern void page_ble_connected(bool known);
    page_ble_connected(is_conn_active_profile(conn));""",
    )
    t.edit(
        PAGE,
        "extern bool page_ble_ready(void);",
        """#include "guard.inc"
extern bool page_ble_ready(void);""",
    )
    t.edit(
        PAGE,
        "return page_ble_ready() ?",
        "return page_ble_elapsed() && page_ble_ready() ?",
    )


def arm():
    t.docker(
        t.WORK,
        [
            "-c",
            """set -eu
export PATH=/opt/zephyr-sdk-0.16.9/arm-zephyr-eabi/bin:$PATH CCACHE_DIR=/ccache
cmake -S /work/uf2 -B /work/boot -G Ninja -DBOARD=page_turner -DCROSS_COMPILE=arm-zephyr-eabi-
cmake --build /work/boot -j3 --target merged-hex
cp /work/boot/page_turner_bootloader-*_s140_6.1.1.hex /work/bootloader.hex
bash /trial/arm-build.sh relaxed
""",
        ],
        "arm.log",
    )


def storage():
    t.docker(
        t.WORK,
        [
            "-c",
            """set -eu
cd /work/zmk/zephyr
export CCACHE_DIR=/ccache
west zephyr-export
west build -d /work/nvs64 -b native_sim/native/64 -o=-j3 tests/subsys/fs/nvs -- -DDTC_OVERLAY_FILE=boards/native_sim.overlay
/work/nvs64/zephyr/zephyr.exe
""",
        ],
        "storage.log",
    )


def check():
    arm = t.inspect_arm("relaxed")
    log = (t.OUT / "storage.log").read_text()
    assert (
        "PASS - test_nvs_corrupted_write" in log
        and "PROJECT EXECUTION SUCCESSFUL" in log
    )
    assert "if (usb_power()) return;" not in PAGE.read_text()
    assert (APP / "supply.h").read_bytes() == (HERE / "supply.h").read_bytes()
    assert (APP / "transition.inc").read_bytes() == (
        HERE / "transition.inc"
    ).read_bytes()
    assert "atomic_cas(&page_sample_busy, 0, 1)" in PAGE.read_text()
    assert "0x400" in next(
        line
        for line in (t.WORK / "nvs64/zephyr/zephyr.dts").read_text().splitlines()
        if "erase-block-size" in line
    )
    sources = {
        p.name: hashlib.sha256(p.read_bytes()).hexdigest()
        for p in (
            PAGE,
            APP / "guard.inc",
            APP / "ble.c",
            APP / "physical_layouts.c",
            APP / "usb.c",
            APP / "sleep.inc",
            APP / "supply.h",
            APP / "transition.inc",
            APP / "coin.h",
            APP / "keys.h",
            t.WORK / "uf2/src/boards/page_turner/entry.h",
        )
    }
    return {"arm": arm, "native_sim_nvs": log.count("PASS - test_"), "sources": sources}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--steps", nargs="+", default=["prepare", "arm", "storage", "check"]
    )
    t.OUT.mkdir(exist_ok=True, parents=True)
    for step in parser.parse_args().steps:
        if step == "check":
            record = check()
            (HERE / "build.json").write_text(json.dumps(record, indent=2) + "\n")
            print(record)
        else:
            {"prepare": prepare, "arm": arm, "storage": storage}[step]()
