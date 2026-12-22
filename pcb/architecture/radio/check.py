"""Fail closed on incompatible Page Turner trial images, partitions or features."""

import hashlib
import json
import re
import subprocess
import sys
from struct import pack_into, unpack_from

from elftools.elf.elffile import ELFFile
from study import FW, OUT, ROOT, WORK, require

sys.path.insert(0, str(ROOT / "firmware"))
from check_images import load_hex

# Slot and storage offsets are relative to each MCU's flash origin.
SLOTS = {
    "nrf52833": (0x27000, 0x45000, 0x6C000),
    "nrf5340": (0x10000, 0x40000, 0xF8000),
    "stm32wb": (0xC000, 0x64000, 0x70000),
}
FAMILY = 0x621E937A


def symbol(elf, name):
    value = elf.get_section_by_name(".symtab").get_symbol_by_name(name)
    require(value, f"Missing {name}")
    section = elf.get_section(value[0]["st_shndx"])
    start = value[0]["st_value"] - section["sh_addr"]
    return section.data()[start : start + value[0]["st_size"]]


def features(target, elf, cfg, dts):
    if target == "network":
        for name in (
            "SOC_NRF5340_CPUNET",
            "BT_HCI_RAW",
            "BT_LL_SW_SPLIT",
            "OPENAMP",
            "IPC_SERVICE",
        ):
            require(cfg.get(name) == "y", name)
        return
    for name in (
        "ZMK_USB",
        "ZMK_BLE",
        "USB_DEVICE_HID",
        "ZMK_STUDIO",
        "ZMK_STUDIO_TRANSPORT_UART",
        "ZMK_STUDIO_LOCKING",
        "SETTINGS_NVS",
        "BT_SMP",
        "BT_PERIPHERAL",
        "BT_SETTINGS",
    ):
        require(cfg.get(name) == "y", name)
    require(cfg.get("ZMK_STUDIO_TRANSPORT_BLE") != "y", "Studio must be wired")
    for name, expected in {
        "BT_MAX_CONN": 1,
        "BT_MAX_PAIRED": 1,
        "BT_PERIPHERAL_PREF_MIN_INT": 36,
        "BT_PERIPHERAL_PREF_MAX_INT": 48,
        "BT_PERIPHERAL_PREF_LATENCY": 9,
        "BT_PERIPHERAL_PREF_TIMEOUT": 400,
    }.items():
        require(cfg[name] == str(expected), name)
    slot, length, nvs = SLOTS[target]
    require(
        int(cfg["FLASH_LOAD_OFFSET"], 0) == slot
        and int(cfg["FLASH_LOAD_SIZE"], 0) == length,
        "App slot",
    )
    require(f"reg = < {slot:#x} {length:#x} >;" in dts, "DTS slot")
    require(f"reg = < {nvs:#x} 0x8000 >;" in dts and nvs >= slot + length, "NVS")
    require("zephyr,cdc-acm-uart" in dts, "CDC ACM")
    require(
        symbol(elf, "common_desc")[8:12] == bytes.fromhex("501d5e61"),
        "Application USB ID",
    )
    require(b"\x18\x03Page Turner" in symbol(elf, "string_descr"), "Product name")
    require(
        symbol(elf, "zmk_hid_report_desc").startswith(bytes.fromhex("05010906a101")),
        "Keyboard HID",
    )
    if target == "stm32wb":
        require(
            "input-gpios = < &gpioa 0x4 0x11 >, < &gpioa 0x5 0x11 >;" in dts, "PA4/PA5"
        )
        require(
            cfg.get("BT_STM32_IPM") == "y" and cfg.get("BT_BAS") != "y",
            "ST HCI and no false BAS",
        )
        return
    require(
        "input-gpios = < &gpio0 0x1a 0x11 >, < &gpio0 0x8 0x11 >;" in dts, "P0.26/P0.08"
    )
    if target == "nrf5340":
        lfxo = re.search(r"lfxo: lfxo \{([^}]*)", dts)
        require(
            lfxo
            and 'load-capacitors = "external"' in lfxo[1]
            and "load-capacitance-picofarad" not in lfxo[1],
            "ISP2053 crystal loading",
        )
        require(
            cfg.get("BT_HCI_IPC") == "y"
            and cfg["MAIN_STACK_SIZE"] == "2048"
            and cfg["ZMK_BLE_THREAD_STACK_SIZE"] == "1024",
            "HCI IPC and DK stack sizes",
        )
    else:
        require(
            cfg.get("SOC_NRF52833_QIAA") == "y" and cfg.get("BT_LL_SW_SPLIT") == "y",
            "nRF52833 controller",
        )
    for name in (
        "ADC_NRFX_SAADC",
        "BT_BAS",
        "POWEROFF",
        "NRFX_POWER",
        "ZMK_BATTERY_REPORTING_FETCH_MODE_STATE_OF_CHARGE",
    ):
        require(cfg.get(name) == "y", name)
    require("zmk,battery = &coin;" in dts and '"atjsh,coin-cell"' in dts, "Cell driver")
    for i, pin in enumerate((4 if target == "nrf52833" else 2, 9)):
        block = re.search(rf"channel@{i} \{{([^}}]*)", dts)
        require(
            block and f"zephyr,input-positive = < {pin:#x} >;" in block[1], "ADC input"
        )
        gain = "2" if i == 0 else "1_6"
        require(f'zephyr,gain = "ADC_GAIN_{gain}"' in block[1], "ADC gain")
        require(
            'zephyr,reference = "ADC_REF_INTERNAL"' in block[1]
            and "zephyr,acquisition-time = < 0x4028 >" in block[1],
            "ADC reference and 40 us acquisition",
        )
    names = {s.name for s in elf.get_section_by_name(".symtab").iter_symbols()}
    for name in (
        "page_may_pair",
        "page_link_changed",
        "power_warning",
        "nrfx_power_pof_enable",
        "sys_poweroff",
        "page_ticket",
        "bt_bas_set_battery_level",
        "zmk_studio_core_unlock",
    ):
        require(name in names, name)


def app(target):
    folder = WORK / target / "zephyr"
    cfg = dict(
        re.findall(
            r"^CONFIG_(\w+)=(.*)$", (folder / ".config").read_text(), re.MULTILINE
        )
    )
    file = folder / ("zephyr.elf" if target == "network" else "zmk.elf")
    with file.open("rb") as stream:
        elf = ELFFile(stream)
        features(target, elf, cfg, (folder / "zephyr.dts").read_text())
        flash = int(cfg["FLASH_BASE_ADDRESS"], 0) + int(cfg["FLASH_LOAD_OFFSET"], 0)
        ram = int(cfg["SRAM_BASE_ADDRESS"], 0)
        flash_max = int(cfg["FLASH_LOAD_SIZE"], 0) or int(cfg["FLASH_SIZE"]) * 1024
        ram_max = int(cfg["SRAM_SIZE"]) * 1024
        extra = {}
        segments = [seg for seg in elf.iter_segments() if seg["p_type"] == "PT_LOAD"]
        flash_used = (
            max(seg["p_paddr"] + seg["p_filesz"] for seg in segments if seg["p_filesz"])
            - flash
        )
        ram_used = (
            max(
                seg["p_vaddr"] + seg["p_memsz"]
                for seg in segments
                if ram <= seg["p_vaddr"] < ram + ram_max
            )
            - ram
        )
        # STM32WB's interprocessor mailbox lives in a separate shared bank.
        outside = [seg for seg in segments if seg["p_vaddr"] >= ram + ram_max]
        if target == "stm32wb":
            (region,) = outside
            require(
                region["p_vaddr"] == 0x20030000 and 0 < region["p_memsz"] <= 10240,
                "ST SRAM1",
            )
            extra = {"SRAM1_used_B": region["p_memsz"], "SRAM1_region_B": 10240}
        else:
            require(not outside, "Unexpected memory region")
        require(
            0 < flash_used <= flash_max and 0 < ram_used <= ram_max,
            "ELF exceeds region",
        )
        require(
            min(seg["p_paddr"] for seg in segments if seg["p_filesz"]) == flash,
            "ELF origin",
        )
    return {
        "flash_start": hex(flash),
        "flash_used_B": flash_used,
        "flash_slot_B": flash_max,
        "RAM_used_B": ram_used,
        "RAM_region_B": ram_max,
        **extra,
        "NVS_offset": hex(SLOTS[target][2]) if target in SLOTS else None,
    }


def decode(data):
    require(len(data) and len(data) % 512 == 0, "UF2 length")
    mapped = {}
    for offset in range(0, len(data), 512):
        start, magic, flags, addr, size, idx, count, family = unpack_from(
            "<8I", data, offset
        )
        require(
            (start, magic) == (0x0A324655, 0x9E5D5157)
            and unpack_from("<I", data, offset + 508)[0] == 0x0AB16F30,
            "UF2 magic",
        )
        require(flags == 0x2000 and family == FAMILY, "UF2 family")
        require(idx == offset // 512 and count * 512 == len(data), "UF2 order")
        require(size == 256 and 0x27000 <= addr and addr + size <= 0x6C000, "UF2 range")
        for j, b in enumerate(data[offset + 32 : offset + 32 + size]):
            require(addr + j not in mapped, "Repeated UF2 address")
            mapped[addr + j] = b
    return mapped


def loader():
    path = WORK / "boot"
    (boot_path,) = path.glob("page_turner_bootloader-*_s140_7.3.0.hex")
    boot = load_hex(boot_path)
    app_dir = WORK / "nrf52833/zephyr"
    flash = load_hex(app_dir / "zmk.hex")
    require(
        0 in boot
        and 0x74000 in boot
        and all(
            a < 0x27000 or 0x74000 <= a < 0x80000 or 0x10001000 <= a < 0x10002000
            for a in boot
        ),
        "Bad bootloader ranges",
    )
    require(
        bytes(boot[0x10001014 + i] for i in range(4))
        == (0x74000).to_bytes(4, "little"),
        "UICR",
    )
    require(
        min(flash) == 0x27000
        and max(flash) < 0x6C000
        and not (flash.keys() & boot.keys()),
        "Overlapping images",
    )
    commands = json.loads((path / "compile_commands.json").read_text())
    require(
        commands
        and all('-DDFU_APP_DATA_RESERVED="8*4096"' in c["command"] for c in commands),
        "DFU reserve",
    )
    with (path / "bootloader.elf").open("rb") as stream:
        elf = ELFFile(stream)
        require(
            symbol(elf, "desc_device")[8:12] == bytes.fromhex("ffff5450")
            and symbol(elf, "desc_configuration_cdc_msc")[4] == 3,
            "Loader descriptors",
        )
    payload = bytes(boot[a] for a in sorted(boot))
    require(
        b"TURNBOOT" in payload and b"Page-Turner-nRF52833" in payload,
        "Board and drive label",
    )
    data = (app_dir / "zmk.uf2").read_bytes()
    memory = decode(data)
    require(
        all(memory.get(a) == b for a, b in flash.items())
        and all(b in (0, 255) for a, b in memory.items() if a not in flash),
        "UF2/HEX mismatch",
    )
    for pos, value, reason in [
        (28, 0xADA52840, "UF2 family"),
        (12, 0x6C000, "UF2 range"),
    ]:
        faulty = bytearray(data)
        pack_into("<I", faulty, pos, value)
        try:
            decode(faulty)
        except ValueError as exc:
            require(str(exc) == reason, "Wrong failure")
        else:
            raise ValueError(f"Fault missed: {reason}")
    return {
        "app_UF2_blocks": len(data) // 512,
        "UF2_family": hex(FAMILY),
        "first_address": hex(min(memory)),
        "last_address": hex(max(memory)),
        "settings_first": "0x6c000",
        "settings_end_exclusive": "0x74000",
        "rejected": ["nRF52840 family", "first settings page"],
        "application_sha256": hashlib.sha256(data).hexdigest(),
        "merged_loader_sha256": hashlib.sha256(boot_path.read_bytes()).hexdigest(),
    }


def host():
    cb = (WORK / "zmk/app/src/usb.c").read_text()
    (OUT / "usb_cb.inc").write_text(
        cb[
            cb.index("static enum usb_dc_status_code usb_status") : cb.index(
                "static int zmk_usb_init"
            )
        ]
    )
    for name in ("keys", "usb"):
        subprocess.run(
            [
                "cc",
                "-std=c11",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-Wno-unused-parameter",
                "-I",
                OUT,
                FW / f"tests/{name}.c",
                "-o",
                OUT / name,
            ],
            check=True,
        )
        subprocess.run([OUT / name], check=True)
    adapter = OUT / "adapter.so"
    subprocess.run(
        ["cc", "-std=c11", "-shared", "-fPIC", FW / "tests/adapter.c", "-o", adapter],
        check=True,
    )
    generated = subprocess.check_output(
        [sys.executable, "-B", FW / "tests/scenarios.py", adapter], cwd=OUT, text=True
    ).strip()
    require(
        "500 traces" in generated and "200 startup sequences" in generated,
        "Missing generated coverage",
    )
    return ["keys.c with coin.h", "usb.c with ZMK callback", generated]


def verify():
    results = {name: app(name) for name in (*SLOTS, "network")}
    results.update(boot_nrf52833=loader(), host_tests=host())
    output = json.dumps(results, indent=2) + "\n"
    (OUT / "results.json").write_text(output)
    print(output)


if __name__ == "__main__":
    verify()
