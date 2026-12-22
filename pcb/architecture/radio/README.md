# Radio and firmware trials

**Keep the nRF52840 as the control. The ISP1907-HT is the closest replacement.** All 22 connected lands stay in place and the complete application fits. It saves no fitted parts and its typical radio current falls by only 0.3 mA in transmit and 0.26 mA in receive. See the [build outputs](results.json) and [component pricing](../costs.md).

The [power study](../power/README.md) rules out a manufacturing recommendation. For the next power measurement prioritize the ISP2053-AX with two protected branches. Include both cores and interprocessor traffic. Its lower radio current offers the most useful experimental lead, while its bootloader and antenna layout still require substantial work. Fabrication and flashing remain on hold.

The initial Nordic builds below use one cell input. The [two-input nRF5340 experiment](../dual/README.md) adds a scan before each Bluetooth tap and requests shutdown of both processors.

## Build results

| Module and target | Flash used / available bytes | Main RAM used / available bytes | Scope |
| --- | ---: | ---: | --- |
| ISP1807-LR, nRF52840 | 218,536 / 811,008 | 48,306 / 262,144 | Revision C reference from the existing [firmware validation](../../../validation/firmware.py) |
| ISP1907-HT, nRF52833 | 217,832 / 282,624 | 48,298 / 131,072 | Full two-key application and a matching TURNBOOT loader |
| ISP2053-AX, nRF5340 app core | 167,848 / 262,144 | 49,790 / 458,752 | Two-key application with battery driver, power warning and USB on the DK memory map |
| nRF5340 network core | 125,316 / 262,144 | 38,272 / 65,536 | Separate Zephyr HCI IPC controller image |
| STM32WB5MMG, Cortex-M4 | 151,660 / 409,600 | 38,838 / 196,608 | Keys, USB HID, Studio transport, NVS and ST Bluetooth host. Shared SRAM1 also uses 2,908 / 10,240 bytes |
| DA14695MOD | — | — | Rejected at the primary-cell protection screen |

The figures are linked footprints in the selected partitions. The ST image omits sensing and shutdown. On the nRF5340 the Bluetooth controller has its own flash and RAM. A link establishes neither runtime stack margin nor communication between cores. The trials keep both [USB and BLE enabled](https://zmk.dev/docs/keymaps/behaviors/outputs) with one selected destination for a key event. Studio uses the wired CDC interface. Only the two nRF52 builds include the Page Turner startup gesture producer for pairing, Studio unlock and UF2 entry.

## Pin and assembly review

Physical pad numbers below are module contacts. Keep USB D+ and D− on their specified contacts, switched VBUS separate from the system supply and a protected USB-powered system path with the cell absent. Preserve both CC resistors and data protection. A load model or a linked USB descriptor cannot verify cable insertion, backfeed or either plug orientation.

### ISP1907-HT-RS

The [HT pin table and drawings, rev 12 pp. 11–15](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1907/isp_ble_DS1907.pdf#page=11) match [ISP1807-LR](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf) on the reduced contact selection below. The LL variant grounds 8, 10 and 12. Substituting it would short switched USB power to ground.

| Signal | Contacts on both modules |
| --- | --- |
| Left, right | 6 P0.26, 32 P0.08 |
| D+, D−, switched VBUS | 8, 10, 12 |
| VDD, battery ADC | 26, 36 P0.05/AIN3 |
| RESET, SWDIO, SWCLK | 13 P0.18, 28, 30 |
| Internal antenna link | 20 to 22 |
| Ground | 1, 7, 14, 16, 18, 21, 23, 24, 25, 31 |

Both bodies are 8 × 8 × 1 mm. In the same orientation the isolated mechanical lands change from 65–78 to 49–62 in order. Keep the full 18 mm wide antenna clearance extending from the package midpoint to the PCB edge on every layer. Retain only the isolated lands in this zone. The three used interior contacts require clearance to tented vias. The [board checks](../boards.py) compare copper and actual net identities separately. The module integrates the crystals and DC/DC inductor. A second cell could use pad 38 P0.03/AIN1 for an independent, protected measurement. That needs new routing, calibration and a second channel in firmware.

The [3 V DC/DC radio figures](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1907/isp_ble_DS1907.pdf#page=6) are 6.1 mA TX at 0 dBm and 6.0 mA RX at 1 Mbps, versus [6.4 and 6.26 mA](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=6). These exclude any additional application or board demand. Neither estimate validates operation at the shortest host interval.

### ISP2053-AX-RS

The [74-land package and antenna guidance](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf#page=13) require new copper despite the same 8 × 8 × 1 mm body. Connect A4/A5/A2 to D+/D−/VBUS, E10/B9 to P0.26/P0.08, B8 to P0.05/AIN1, E11 to reset and C11/D11 to SWDIO/SWCLK. Bridge F7 to F8. Tie C1 and A6 together to the protected 1.7–3.6 V rail and leave A7 open in [normal voltage mode](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf#page=7). No external high-voltage inductor is needed in this mode. Recheck B8/B9/E10 escape and a 50 µm mask expansion before selecting a two-layer process. The reference antenna is optimized for 1 mm FR4, a 1 mm setback and 5 mm lateral exclusion on each side for a centered site. The existing 2.4 mm stack requires separate RF evaluation.

The overlay changes P0.05 from AIN3 to AIN1, uses the module's [external 32.768 kHz load capacitors](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf#page=8) and sets the [larger HCI stacks](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/boards/nordic/nrf5340dk/nrf5340dk_nrf5340_cpuapp.conf). The trial uses USBREGULATOR for VBUS and GPREGRET[1] for the startup command. The nrfx compatibility layer maps the 2.3 V warning to REGULATORS. The separate [HCI IPC controller](https://docs.zephyrproject.org/latest/samples/bluetooth/hci_ipc/README.html) and application link independently. The DK still has unrelated peripherals and a development-board partition map. Port the loader and gestures, coordinate both images and verify network-core shutdown and flash retention before treating this as a product port. The 4.1/3.7 mA TX/RX figures leave the application-core and IPC load unresolved.

### STM32WB5MMGH6TR

The [module drawing and pin recommendations](https://www.st.com/resource/en/datasheet/stm32wb5mmg.pdf#page=8) specify a 7.3 × 11 × 1.382 mm package at 0.45 mm pitch. The overlay selects 55 PA4 and 54 PA5 for left and right. USB uses 29 PA12 and 30 PA11 for D+ and D−. SWDIO/SWCLK use 25/26 and NRST uses 10. Ground 58 and 59 and solder 85 to an isolated land. Use 8 PC2/ADC1_IN3 as a possible sensor input. Recalculate the divider for ST reference voltage, sampling impedance and acquisition time. Provide independent rail detection and a power-warning handler.

The [VDDUSB supply on 32](https://www.st.com/resource/en/datasheet/stm32wb55vg.pdf#page=26) needs 3.0–3.6 V for operation. The filtered system rail can fall below that level. Check a separately sequenced USB-derived rail and VBUS sensing. Keep VDDUSB below VDD + 0.3 V while VDD is below 1 V. The [Zephyr board support](https://docs.zephyrproject.org/latest/boards/st/stm32wb5mmg/doc/stm32wb5mmg.html) requires a compatible ST HCI-only image on the Cortex-M0+. This trial builds only the M4 host and adds 32 KiB of NVS after its slot. No coprocessor firmware, battery reporting, emergency stop, product loader or Studio unlock path has been validated.

### DA14695MOD-00F3200C

The [module data sheet](https://www.renesas.com/en/document/dst/da14695-module-datasheet) gives 15.85 × 20 × 2.5 mm, a 15.85 × 4 mm antenna, 512 kB RAM and 32 Mbit QSPI flash. J18/J19 carry USB D+/D−, J17/A5 are VBUS, J4/J5 are M33 SWDIO/SWCLK and J15/A6/B6 are VBAT. Its minimum 2.4 V VBAT is above the existing 2.3 V warning. The [USB and charger design](https://www.renesas.com/en/document/apn/b-066-hardware-design-guidelines?r=1606281#page=30) supports charging a rechargeable battery. No circuit here proves hardware isolation of a primary cell from every charging or reverse path during reset, normal operation and faults. Firmware disable alone cannot establish that guarantee. Stop before porting or routing. The [Zephyr DK manifest](https://github.com/zmkfirmware/zephyr/blob/10ba6d0cb38bc3d258775d27982f707599320085/boards/renesas/da14695_dk_usb/da14695_dk_usb.yaml) lists USB device support and leaves the required Bluetooth controller integration unproven.

## Bootloader and settings boundary

The 52833 uses [S140 7.3.0](https://github.com/adafruit/Adafruit_nRF52_Bootloader/blob/9f86eeda2210f1820b53d4fc42fac1435bec986a/cmake/softdevice.cmake). Its merged HEX occupies bytes through 0x26497 in the low region. Reusing the revision C start of 0x26000 would overwrite part of that image. The trial starts the application on the next 4 KiB page and targets UF2 family 0x621E937A. Keep the revision C family 0xADA52840 and its loader separate.

| Region on nRF52833 | Start | End, exclusive |
| --- | --- | --- |
| MBR and SoftDevice | 0x00000 | 0x27000 |
| Application | 0x27000 | 0x6C000 |
| Bonds and keymap in NVS | 0x6C000 | 0x74000 |
| Loader and system pages | 0x74000 | 0x80000 |

[Adafruit's default](https://github.com/adafruit/Adafruit_nRF52_Bootloader/blob/9f86eeda2210f1820b53d4fc42fac1435bec986a/CMakeLists.txt#L265-L268) reserves seven pages for nRF52833. That would expose the first NVS page to the [updater's address range](https://github.com/adafruit/Adafruit_nRF52_Bootloader/blob/9f86eeda2210f1820b53d4fc42fac1435bec986a/src/usb/uf2/uf2cfg.h). The trial increases it to eight pages. The checker inspects the compiled reserve, UICR loader pointer, bench USB descriptors, drive name and all 851 UF2 blocks. It matches the application to HEX and rejects two deliberately damaged files in memory. One uses the revision C family ID and one targets the first settings page. These are tests of the offline checker.

All three host applications link USB keyboard descriptors, wired Studio, Bluetooth peripheral support with one bond and one connection, and a 32 KiB settings area. Both Nordic application trials link the voltage sensor, Battery Service and immediate power warning. They retain the single-cell 4 MΩ over 150 kΩ divider and 10 nF filter. Neither can identify a weak second cell or report the selected slot without additional hardware and policy changes. Use the [original firmware limits](../../../firmware/README.md#low-power-limits) for interpreting low-voltage behavior.

The host tests execute the C policy for startup, key delivery, ADC codes and shutdown, exercise the ZMK USB status callback, and generate 500 event traces and 200 startup sequences. They provide no target-level evidence of BLE pairing, enumeration, battery-free USB boot, Studio edits, a real update, host key release, power-loss recovery or retention after flash writes. For a candidate with adequate supply margin, test both connector orientations, confirm one report per press over each transport and verify encrypted reconnect. Save a remap and bond, reboot and update, then repeat with interruptions during saves and updates. Check USB removal with an absent or depleted cell, monitor the warning ISR and rail, and verify a held key cannot cause a restart loop. Use bench identities only. Obtain production USB IDs before release.

## Rerun

Use the project [firmware cache setup](../../../firmware/README.md#build-and-validate), Docker, a host C compiler, Git and the locked validation environment. The script copies the pinned checkouts, fetches missing OpenAMP, libmetal and STM32 HAL revisions from their manifests into the private copy, then runs the ARM builds without network access. No probe or device is required. Launch from the repository root.

```sh
validation/.venv/bin/python -B pcb/architecture/radio/study.py
validation/.venv/bin/python -B pcb/architecture/radio/check.py
```

The first command includes verification. The second repeats checks on the existing outputs. Compare `var/architecture/radio/results.json` with [the reviewed snapshot](results.json). Logs are beside that file. Generated overlays, private firmware sources and trial images remain under `var/architecture/radio/work`. To start a clean run, move only that private work folder aside.

The loaded Docker image is `zmkfirmware/zmk-dev-arm:4.1-branch` with Zephyr SDK 0.16.9. The loader uses its pinned upstream commit time for the UF2 volume timestamp so recompiling it yields a stable comparison. The legacy KSCAN and duplicate peripheral-address warnings remain. The optional adafruit-nrfutil ZIP was skipped. The combined loader includes Nordic's separately licensed SoftDevice. No binaries are distributed here.
