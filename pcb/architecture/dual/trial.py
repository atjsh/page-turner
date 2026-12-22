"""Generate and compile the non-shipping, two-input nRF5340 application."""

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RADIO = HERE.parent / "radio"
OUT = ROOT / "var/architecture/dual"
WORK = OUT / "work"
BASE = OUT.parent / "radio/work"
APP = WORK / "zmk/app/src"
sys.path.insert(0, str(RADIO))
from study import IMAGE, replace, require


def prepare():
    OUT.mkdir(parents=True, exist_ok=True)
    require(BASE.is_dir(), "First run pcb/architecture/radio/study.py")
    if not WORK.exists():
        cp = (
            ["cp", "-cR"]
            if sys.platform == "darwin"
            else ["cp", "-a", "--reflink=auto"]
        )
        subprocess.run([*cp, BASE, WORK], check=True)
    require(
        WORK.resolve() == WORK and APP.resolve() == APP, "Private workspace required"
    )
    for src in (
        "page.c",
        "main.c",
        "ble.c",
        "hog.c",
        "usb.c",
        "battery.c",
        "coin.h",
        "physical_layouts.c",
    ):
        shutil.copyfile(BASE / "zmk/app/src" / src, APP / src)
    shutil.copyfile(HERE / "pair.h", APP / "pair.h")
    for name in ("preflight.inc", "watch.inc"):
        shutil.copyfile(HERE / name, APP / name)
    for src in ("coin.h", "page.c"):
        require(
            (APP / src).read_bytes() == (ROOT / "firmware" / src).read_bytes(),
            f"stale {src}",
        )
    for src in ("page.overlay", "page.conf"):
        shutil.copyfile(BASE / src, WORK / src)
    dts = WORK / "page.overlay"
    replace(dts, "nRF52833 SAADC", "nRF5340 SAADC")
    with dts.open("a") as stream:
        stream.write("""
&adc {
    // ISP2053-AX F10 P0.25/AIN4, second independent divider.
    channel@2 {
        reg = <2>;
        zephyr,gain = "ADC_GAIN_2";
        zephyr,reference = "ADC_REF_INTERNAL";
        zephyr,acquisition-time = <ADC_ACQ_TIME(ADC_ACQ_TIME_MICROSECONDS, 40)>;
        zephyr,input-positive = <NRF_SAADC_AIN4>;
    };
};
""")
    page = APP / "page.c"
    for path in (page, APP / "main.c"):
        replace(path, "NRF_POWER->GPREGRET2", "NRF_POWER->GPREGRET[1]")
        replace(
            path,
            "NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk",
            "NRF_USBREGULATOR->USBREGSTATUS & USBREG_USBREGSTATUS_VBUSDETECT_Msk",
        )
    replace(
        page,
        '#include "coin.h"',
        '#include "pair.h"\n#include <hal/nrf_reset.h>\n#include <zmk/workqueue.h>',
    )
    keys = APP / "physical_layouts.c"
    replace(
        keys,
        "    atomic_set(&enabled, 1);",
        "    extern void page_start_watch(void);\n    page_start_watch();\n    atomic_set(&enabled, 1);",
    )
    replace(
        keys,
        "struct zmk_kscan_event {",
        '#include <zmk/workqueue.h>\n#include "preflight.inc"\nstruct zmk_kscan_event {',
    )
    replace(
        keys,
        "if (!deliver(&held, position, pressed, ev.ticket, page_ticket())) continue;",
        "if (!immediate_press(position, pressed, ev.ticket)) continue;",
    )
    replace(page, "static struct battery cell;", "static struct required_pair cell;")
    replace(
        page,
        "    sys_poweroff();",
        "    nrf_reset_network_force_off(NRF_RESET, true);\n    sys_poweroff();",
    )
    text = page.read_text()
    replace(
        page,
        text[text.index("static void sample(") : text.index("static int init_sensor(")],
        (HERE / "sample.inc").read_text() + "\n",
    )
    replace(
        page,
        "    static const nrfx_power_pofwarn_config_t",
        "    const struct adc_channel_cfg second = ADC_CHANNEL_CFG_DT(DT_CHILD(DT_NODELABEL(adc), channel_2));\n    static const nrfx_power_pofwarn_config_t",
    )
    replace(
        page,
        "!adc_channel_setup(adc, &rail);",
        "!adc_channel_setup(adc, &rail) && !adc_channel_setup(adc, &second);",
    )
    replace(
        page, "return page_ble_ready()", "return page_radio_ok() && page_ble_ready()"
    )
    ble = APP / "ble.c"
    replace(
        ble,
        "int update_advertising(void) {",
        "int update_advertising(void);\n"
        + (HERE / "ble.inc").read_text()
        + "\nint update_advertising(void) {",
    )
    replace(
        ble,
        "    if (zmk_ble_active_profile_is_open()) {\n        desired_adv",
        "    if (!page_radio_ok()) {\n        desired_adv = ZMK_ADV_NONE;\n    } else if (zmk_ble_active_profile_is_open()) {\n        desired_adv",
    )
    replace(
        ble,
        '    LOG_DBG("Connected %s", addr);',
        '    if (!page_radio_ok()) { release_peer(conn, NULL); return; }\n    LOG_DBG("Connected %s", addr);',
    )
    replace(
        ble,
        "static void zmk_ble_ready(int err) {",
        "static void zmk_ble_ready(int err) {\n    atomic_set(&profiles_ready, !err);",
    )
    replace(
        ble,
        "    if (info.role == BT_CONN_ROLE_PERIPHERAL && !pairing_allowed_for_current_profile(conn)) {",
        "    extern bool page_may_pair(void);\n    if (!page_may_pair()) return BT_SECURITY_ERR_PAIR_NOT_ALLOWED;\n    if (info.role == BT_CONN_ROLE_PERIPHERAL && !pairing_allowed_for_current_profile(conn)) {",
    )
    replace(
        APP / "hog.c",
        "    while (k_msgq_get(&zmk_hog_keyboard_msgq, &report, K_NO_WAIT) == 0) {",
        "    extern bool page_radio_ok(void);\n    while (k_msgq_get(&zmk_hog_keyboard_msgq, &report, K_NO_WAIT) == 0) {\n        if (!page_radio_ok()) { page_purge_reports(); return; }",
    )
    replace(
        APP / "battery.c",
        "static void zmk_battery_start_reporting() {",
        """static atomic_t sensor_ready;
void page_power_event(void) {
    if (atomic_get(&sensor_ready)) zmk_battery_timer(NULL);
}
static void zmk_battery_start_reporting() {
    atomic_set(&sensor_ready, 1);""",
    )
    replace(
        APP / "usb.c",
        "    usb_status = status;",
        """    extern void page_power_event(void);
    if (status == USB_DC_DISCONNECTED || status == USB_DC_CONNECTED) page_power_event();
    usb_status = status;""",
    )


def build():
    with (OUT / "arm.log").open("wb") as log:
        subprocess.run(
            [
                "docker",
                "run",
                "--rm",
                "--network",
                "none",
                "-w",
                "/work",
                "-v",
                f"{WORK}:/work",
                "-v",
                f"{RADIO}:/study:ro",
                IMAGE,
                "bash",
                "/study/build.sh",
                "nrf5340",
            ],
            check=True,
            timeout=1800,
            stdout=log,
            stderr=subprocess.STDOUT,
        )


def settings():
    shutil.copytree(HERE / "settings", WORK / "nvs", dirs_exist_ok=True)
    with (OUT / "native.log").open("wb") as log:
        subprocess.run(
            [
                "docker",
                "run",
                "--rm",
                "--network",
                "none",
                "-v",
                f"{WORK}:/work",
                "-v",
                f"{HERE}:/trial:ro",
                IMAGE,
                "bash",
                "/trial/settings.sh",
            ],
            check=True,
            timeout=900,
            stdout=log,
            stderr=subprocess.STDOUT,
        )


def verify():
    import check

    for source, generated in (
        (HERE / "pair.h", APP / "pair.h"),
        (HERE / "preflight.inc", APP / "preflight.inc"),
        (HERE / "watch.inc", APP / "watch.inc"),
        (ROOT / "firmware/coin.h", APP / "coin.h"),
        (HERE / "settings/main.c", WORK / "nvs/main.c"),
        (HERE / "settings/prj.conf", WORK / "nvs/prj.conf"),
        (HERE / "settings/app.overlay", WORK / "nvs/app.overlay"),
    ):
        require(
            source.read_bytes() == generated.read_bytes(), f"Stale {generated.name}"
        )
    for fragment, source in (("sample.inc", "page.c"), ("ble.inc", "ble.c")):
        require(
            (HERE / fragment).read_text() in (APP / source).read_text(),
            f"Stale {fragment}",
        )
    check.WORK = WORK
    summary = {k: check.app(k) for k in ("nrf5340", "network")}
    arm = WORK / "nrf5340/zephyr"
    dt = (arm / "zephyr.dts").read_text()
    ch = re.search(r"channel@2 \{([^}]*)", dt)
    require(
        ch
        and all(
            s in ch[1]
            for s in [
                "zephyr,input-positive = < 0x5 >",
                '"ADC_GAIN_2"',
                '"ADC_REF_INTERNAL"',
                "zephyr,acquisition-time = < 0x4028 >",
            ]
        ),
        "F10 / AIN4",
    )
    for p in (arm, WORK / "native/zephyr"):
        cfg = (p / ".config").read_text().splitlines()
        require(
            "CONFIG_SETTINGS_NVS_SECTOR_COUNT=8" in cfg
            and "CONFIG_SETTINGS_NVS_SECTOR_SIZE_MULT=1" in cfg,
            "NVS pages",
        )
    require(
        "CONFIG_ZMK_BATTERY_REPORT_INTERVAL=2"
        in (arm / ".config").read_text().splitlines(),
        "BAS cadence",
    )
    require(
        "if (!immediate_press(position, pressed, ev.ticket)) continue;"
        in (APP / "physical_layouts.c").read_text(),
        "Missing key admission",
    )
    interval = int(
        re.search(r"#define SLOT_RECHECK_MS (\d+)", (HERE / "watch.inc").read_text())[1]
    )
    require(interval == 250, "Slot timer period")
    summary["monitor"] = {
        "target_delay_ms": interval,
        "BAS_period_s": 2,
        "nominal_acquisition_us_per_scan": 3 * 40,
        "nominal_extra_acquisition_us_per_s_at_4_Hz": 3 * 40 * 1000 // interval,
    }
    symbols = (arm / "zmk.map").read_text()
    for name in [
        "page_power_event",
        "page_radio_changed",
        "page_radio_ok",
        "bt_bas_set_battery_level",
        "page_check_press",
        "page_start_watch",
    ]:
        require(name in symbols, name)
    native = (OUT / "native.log").read_text()
    require(
        native.count("NVS reopen and stop OK") == 2
        and "NVS images identical" in native,
        "NVS",
    )
    session = max(
        (WORK / "native").glob("session-*"), key=lambda p: p.stat().st_mtime_ns
    )
    flash = (session / "flash.bin").read_bytes()
    require(
        flash == (session / "baseline.bin").read_bytes()
        and b"trial/bond" in flash[0xF8000:0x100000]
        and b"trial/keys" in flash[0xF8000:0x100000],
        "Missing or changed persistent records",
    )
    summary["storage"] = (
        "Two simulated restarts, synthetic bond and key markers, unchanged flash"
    )
    src = (APP / "battery.c").read_text()
    (OUT / "bas.inc").write_text(
        src[
            src.index("static int zmk_battery_update(") : src.index(
                "static void zmk_battery_work("
            )
        ]
    )
    usb = (APP / "usb.c").read_text()
    (OUT / "usb_cb.inc").write_text(
        "static int power_events;\nvoid page_power_event(void){ power_events++; }\n"
        + usb[
            usb.index("static enum usb_dc_status_code usb_status") : usb.index(
                "static int zmk_usb_init"
            )
        ]
    )
    original = WORK / "firmware/tests/usb.c"
    modified = original.with_name("usb_trial.c")
    modified.write_text(
        original.read_text().replace(
            "assert(events == 8", "assert(power_events == 2 && events == 8"
        )
    )
    for name, source in [
        ("policy", HERE / "test.c"),
        ("bas", HERE / "report.c"),
        ("usb", modified),
    ]:
        exe = OUT / name
        subprocess.run(
            [
                "cc",
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unused-parameter",
                "-Wno-return-type",
                "-I",
                ROOT / "firmware",
                "-I",
                OUT,
                source,
                "-o",
                exe,
            ],
            check=True,
        )
        summary[name] = (
            subprocess.check_output([exe], text=True).strip()
            or "USB states and two power events OK"
        )
    summary["preflight"], summary["bas"] = summary["bas"].splitlines()
    text = json.dumps(summary, indent=2) + "\n"
    (OUT / "results.json").write_text(text)
    print(text)


if __name__ == "__main__":
    if sys.argv[1:] != ["--check-only"]:
        prepare()
        build()
        settings()
    verify()
