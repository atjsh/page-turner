"""Build isolated Page Turner radio trials from the project's pinned inputs.

See README.md. The source cache is only copied. Git and the network-disabled
container operate on the private copy. No probe, USB device or board is used.
"""

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = Path(os.getenv("FIRMWARE_CACHE", ROOT / "var/firmware-work")) / "cache"
OUT = ROOT / "var/architecture/radio"
WORK = OUT / "work"
FW = WORK / "firmware"
IMAGE = "zmkfirmware/zmk-dev-arm:4.1-branch"


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def replace(path, old, new):
    data = path.read_text()
    require(old in data, f"Missing {old} in {path.name}")
    path.write_text(data.replace(old, new))


def extras():
    # The standard nRF52 build does not fetch IPC or ST. Keep these pins in
    # sync with the existing Zephyr and ZMK west manifests, respectively.
    for name, path, repo, rev in (
        (
            "libmetal",
            "hal/libmetal",
            "zephyrproject-rtos/libmetal",
            "3e8781aae9d7285203118c05bc01d4eb0ca565a7",
        ),
        (
            "open-amp",
            "lib/open-amp",
            "zephyrproject-rtos/open-amp",
            "52bb1783521c62c019451cee9b05b8eda9d7425f",
        ),
        (
            "hal_stm32",
            "hal/stm32",
            "zmkfirmware/hal_stm32",
            "4fcc3a3f32abe1c4cb76d9d1cef967728dd03908",
        ),
    ):
        manifest = WORK / (
            "zmk/app/west.yml" if name == "hal_stm32" else "zmk/zephyr/west.yml"
        )
        require(
            f"name: {name}\n      revision: {rev}" in manifest.read_text(),
            f"Unexpected {name} pin",
        )
        folder = WORK / "zmk/modules" / path
        if not folder.exists():
            subprocess.run(["git", "init", "-q", folder], check=True)
            subprocess.run(
                [
                    "git",
                    "-C",
                    folder,
                    "fetch",
                    "--depth",
                    "1",
                    f"https://github.com/{repo}.git",
                    rev,
                ],
                check=True,
            )
            subprocess.run(
                ["git", "-C", folder, "checkout", "-q", "--detach", "FETCH_HEAD"],
                check=True,
            )
        require((folder / ".git").is_dir(), f"Missing {name} checkout")
        require(
            subprocess.check_output(
                ["git", "-C", folder, "rev-parse", "HEAD"], text=True
            ).strip()
            == rev,
            f"Wrong {name} version",
        )


def prepare():
    OUT.mkdir(parents=True, exist_ok=True)
    if not WORK.exists():
        copy = (
            ["cp", "-cR"]
            if sys.platform == "darwin"
            else ["cp", "-a", "--reflink=auto"]
        )
        subprocess.run([*copy, CACHE, WORK], check=True)
    require(
        not WORK.is_symlink() and WORK.resolve() != CACHE.resolve(),
        "Private workspace required",
    )
    for repo, rev in (
        ("zmk", "603bc3c75759ae59ead26d7e772f91157833a2e8"),
        ("uf2", "9f86eeda2210f1820b53d4fc42fac1435bec986a"),
        ("zmk/zephyr", "10ba6d0cb38bc3d258775d27982f707599320085"),
    ):
        require((WORK / repo / ".git").is_dir(), f"Missing {repo} checkout")
        got = subprocess.check_output(
            ["git", "-C", WORK / repo, "rev-parse", "HEAD"], text=True
        )
        require(got.strip() == rev, f"Wrong {repo} version")
    shutil.copytree(
        ROOT / "firmware",
        FW,
        dirs_exist_ok=True,
        ignore=shutil.ignore_patterns("out", "__pycache__"),
    )
    board = FW / "boards/page_turner"
    for path in (
        board / "board.yml",
        board / "Kconfig.page_turner",
        board / "page_turner.dts",
        FW / "bootloader/board.cmake",
        FW / "bootloader/board.h",
    ):
        replace(path, "52840", "52833")
    # S140 v7, 276 KiB application, 32 KiB settings, 48 KiB loader area.
    for old, new in (
        ("26000", "27000"),
        ("c6000", "45000"),
        ("ec000", "6c000"),
        ("f4000", "74000"),
    ):
        replace(board / "page_turner.dts", old, new)
    cmake = WORK / "uf2/CMakeLists.txt"
    original = "set(DFU_DEV_REV 52833)\n  set(DFU_APP_DATA_RESERVED 7*4096)"
    if original in cmake.read_text():
        replace(cmake, original, original.replace("7*4096", "8*4096"))
    require(
        original.replace("7*4096", "8*4096") in cmake.read_text(), "Bad DFU reserve"
    )
    subprocess.run([sys.executable, "-B", FW / "prepare.py", WORK], check=True)


def build(target):
    args = [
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
        f"{HERE}:/study:ro",
        IMAGE,
        "bash",
        "/study/build.sh",
        target,
    ]
    log = OUT / f"{target}.log"
    with log.open("wb") as stream:
        process = subprocess.run(
            args, stdout=stream, stderr=subprocess.STDOUT, timeout=1800, check=False
        )
    require(not process.returncode, f"Build failed. See {log}")


def dual_core():
    # Reuse Page Turner's two-key layout, battery sensor and settings. Keep the
    # DK memory map and IPC. P0.05 is AIN1 on this part, not AIN3.
    board = FW / "boards/page_turner"
    dts = (board / "page_turner.dts").read_text()
    overlay = dts[dts.index("#include <dt-bindings") : dts.index("&reg1 {")]
    overlay = re.sub(r"^        zephyr,.*\n", "", overlay, flags=re.MULTILINE)
    overlay += '&{/buttons} { status = "disabled"; };\n'
    # ISP2053 R11 p. 8. The module already supplies the 32.768 kHz loads.
    overlay += """
&lfxo {
    load-capacitors = "external";
    /delete-property/ load-capacitance-picofarad;
};
"""
    overlay += (
        dts[dts.index("&adc {") :]
        .replace("AIN3", "AIN1")
        .replace("U1.36", "U1.B8")
        .replace("nRF52840", "nRF5340")
    )
    (WORK / "page.overlay").write_text(overlay)
    conf = (board / "page_turner_defconfig").read_text()
    # Passing KEYMAP_FILE bypasses the DK's auto-selected conf in ZMK. Use its
    # larger HCI RPMsg stacks explicitly.
    conf += "\nCONFIG_MAIN_STACK_SIZE=2048\nCONFIG_ZMK_BLE_THREAD_STACK_SIZE=1024\n"
    (WORK / "page.conf").write_text(
        conf.replace("CONFIG_BUILD_OUTPUT_UF2=y", "CONFIG_NRFX_POWER=y")
    )
    src = WORK / "zmk/app/src"
    files = {path: path.read_text() for path in [src / "main.c", src / "page.c"]}
    try:
        for path in files:
            replace(path, "NRF_POWER->GPREGRET2", "NRF_POWER->GPREGRET[1]")
            replace(
                path,
                "NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk",
                "NRF_USBREGULATOR->USBREGSTATUS & USBREG_USBREGSTATUS_VBUSDETECT_Msk",
            )
        build("nrf5340")
    finally:
        for path, source in files.items():
            path.write_text(source)


def stm32():
    # Compile the two keys and USB Studio with Zephyr's STM32WB HCI transport.
    # No nRF-specific hooks or substitute battery data on this path.
    board = FW / "boards/page_turner"
    dts = (board / "page_turner.dts").read_text()
    overlay = dts[dts.index("#include <dt-bindings") : dts.index("#include <zephyr")]
    overlay += "/ { chosen { zmk,physical-layout = &layout; };\n"
    overlay += dts[dts.index("    layout: layout") : dts.index("&reg1 {")]
    overlay = overlay.replace("&gpio0 26", "&gpioa 4").replace("&gpio0 8", "&gpioa 5")
    overlay += """
&flash0 {
    partitions {
        storage_partition: partition@70000 {
            label = "storage";
            reg = <0x70000 0x8000>;
        };
    };
};
"""
    (WORK / "st.overlay").write_text(overlay)
    conf = (board / "page_turner_defconfig").read_text()
    conf = conf[: conf.index("CONFIG_ZMK_BATTERY_REPORTING=")]
    conf = conf.replace("CONFIG_BUILD_OUTPUT_UF2=y", "CONFIG_ZMK_BATTERY_REPORTING=n")
    (WORK / "st.conf").write_text(conf)
    build("stm32wb")


if __name__ == "__main__":
    from check import verify

    prepare()
    extras()
    build("nrf52833")
    dual_core()
    stm32()
    verify()
