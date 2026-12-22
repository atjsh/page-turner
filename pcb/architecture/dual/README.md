# Required-pair nRF5340 firmware experiment

**Bench study only. Keep fabrication and flashing on hold.** A real ARM application now reads two slots and the supply rail, and reports the lower cell estimate. It uses the same two keys, wired USB HID and Studio transport as the [first nRF5340 trial](../radio/README.md). The [power study](../power/README.md) still lacks a validated current margin at 7.5 ms. These builds do not establish safe operation.

## Hardware assumptions

The [ISP2053-AX pin table, pp. 13–15](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf#page=13) gives the following assignment. F10 is between two ground lands on the F row. Its escape and isolation near the antenna require a new layout. No PCB has been wired for these inputs.

| Scan position | Source | Input | Gain |
| --- | --- | --- | --- |
| 0 | Cell A at B8 | P0.05 / AIN1 | 2 |
| 1 | Internal supply | VDD | 1/6 |
| 2 | Cell B at F10 | P0.25 / AIN4 | 2 |

Each cell needs a separate 4 MΩ over 150 kΩ divider with 10 nF ahead of selection. Use the [protected independent branches](../power/README.md#modes-sensing-and-faults) for calculations. The SAADC scan uses a 600 mV internal reference, a 40 µs acquisition per channel and 12-bit samples. Both slot readings are raw, without smoothing. The [CR2032 percentage curve](../../../firmware/coin.h) is provisional. A unipolar converter cannot reliably distinguish an empty slot from a reversed cell. Reject invalid readings and require physical polarity keying and negative input protection. The divider and ADC can create leakage paths while the system is off. Neither firmware nor this simulation protects a primary cell against charging.

## Behavior under test

- On first battery use and after USB, require both cells at or above 2.65 V, neither above 3.50 V, and VDD at or above 2.40 V. During battery operation stop on either cell at or below 2.50 V, VDD at or below 2.30 V, a power warning or a failed scan. Keep the stop latched until an explicit restart.
- The [policy](pair.h) retains individual millivolts and states. The [Battery Service](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BAS_v1.1/out/en/index-en.html) requests the lower estimate. Two cells at 3.0 and 2.9 V request 50% in either order. A stopped device has no final notification guarantee.
- USB supports wired operation with either or both slots missing. With no cells the local Battery Service value becomes zero. [Advertising and keyboard reports](ble.inc) are gated and an existing connection is asked to disconnect on an invalid pair. A host may never see that zero. Pairing is gated on healthy battery power and inhibited on USB.
- A change of VBUS blocks Bluetooth input tickets until the supply is resampled. Connection and removal events request sensor work. The periodic two-second Battery Service refresh continues during idle. A separate [battery-only check](watch.inc) requests another scan 250 ms after each completed sample. A scan already due when USB arrives skips measurement. A missed unplug event can still leave the two-second refresh as the fallback.
- The urgent low-rail path checks VBUS, locks interrupts, removes both key wake sources, clears the command register, asserts the network processor's [force-off control](https://github.com/zmkfirmware/zephyr/blob/10ba6d0cb38bc3d258775d27982f707599320085/soc/nordic/nrf53/nrf53_cpunet_mgmt.c#L57-L61) and enters System OFF without initiating writes or waiting for BLE. Check supply rebound, actual core current, warning latency, flash integrity, held-key behavior and recovery on hardware.

## Checking a Bluetooth press

The [keypress handler](preflight.inc) verifies the link and ignores duplicate downs. An eligible Bluetooth press then requests a fresh A, VDD and B scan on the same low-priority worker as routine sensing. The result returns to the system worker, which checks the original link again. Physical releases always clear held state. Once accepted, the local tap raises down and up together with no intervening ADC or link check. Wired input bypasses both added queues.

There are two four-event queues. A full queue discards the new tap. The worker also drops events older than 50 ms from admission to the start of a scan, older than 10 ms from scan start to dispatch, or belonging to an obsolete connection. These provisional expiry limits prevent delayed page turns. Measure latency, queue drops and stack margin on target, including rapid alternating presses. A release raised locally can still be lost in transit.

**A requested delay gives no maximum shutdown time.** A cell can disappear during a scan or its divider can retain charge. The worker can be delayed, a healthy branch can sustain VDD and the controller can continue autonomous radio events. Even at 250 ms, roughly 33 events at 7.5 ms can occur between scans. Hardware supervision and measured loss-to-stop timing remain necessary.

### Incremental sensing cost

Three configured 40 µs acquisitions give 120 µs per ordinary scan. At four extra scans per second that adds 480 µs/s, or 0.048% acquisition duty, to the two-second reporting schedule. Another 100 accepted scan requests add 12 ms per day. Other samples can postpone the one-shot timer. Retries, acquisition settling, interrupts, CPU wake, conversion and any additional traffic affect actual charge.

For scale, assume one full scan costs 1.5 µC, equivalent to an extra 3 mA for 0.5 ms. Four scans per second would then add 6 µA while on battery, or 12 µAh over two hours. A further 100 presses would add about 0.042 µAh. This illustrative estimate is separate from the [original runtime budgets](../power/README.md). Measure complete scans and overlap with BLE before using it in a battery-life projection.

## Results and limits

The [recorded build and test outputs](results.json) include the additional checks. The application uses 168,872 of 262,144 flash bytes and 50,102 of 458,752 RAM bytes. This adds 640 flash bytes and 272 RAM bytes over the two-second dual-cell trial. The separate HCI IPC image uses 125,316 flash bytes and 38,272 RAM bytes. The application starts at 0x10000 and retains eight 4 KiB settings sectors at 0xF8000. The linked applications retain the development-board partitioning. No product bootloader generates startup gestures or provides TURNBOOT, Studio unlock and coordinated two-core updates.

| Test | Evidence | Limit |
| --- | --- | --- |
| [C policy](test.c) | 27,000 transitions against the [electrical specification](../power/policy.c), all 4,096 ADC codes on both scales, invalid samples, low rail, warning, USB withdrawal and rebound | Uses exact inputs and a shared percentage curve |
| [Reporting](report.c) | Actual [scan routine](sample.inc) and extracted ZMK BAS update with 0%, 50% and 100%, reversed slot order, negative and failed samples, loss and stop | Host doubles replace the ADC, GATT and power interrupt |
| [Key and timer tests](key_test.inc) | Both slot losses before a press, failed conversion, duplicate presses, link and transport changes, queue overflow, expired events, timer wrap, release after a link change, idle loss and USB bypass | Deterministic workqueue doubles exercise the compiled trial functions without real scheduling or radio delivery |
| USB | Nine events through the patched ZMK status callback, including two power events | No physical USB, enumeration or host key delivery |
| [Settings](settings/main.c) | Three native Zephyr processes share file-backed simulated flash. The first commits two synthetic records using [Settings and NVS](https://docs.zephyrproject.org/latest/services/storage/settings/index.html). Each subsequent process verifies them, exercises loss and rebound, and exits with byte-identical flash. | No real bond, remap or interrupted writes. Bluetooth settings can be delayed by 1,000 ms. |
| ARM | Generated ADC channels, USB descriptors, Bluetooth and Studio configuration, application symbols, memory regions and HCI controller | No radio, pairing, on-air BAS, device wake or current measurements |

## Reproduce

First generate [the separate radio workspace](../radio/README.md#rerun). From the repository root run the full trial, or use the second command to check existing outputs only.

```sh
validation/.venv/bin/python -B pcb/architecture/dual/trial.py
validation/.venv/bin/python -B pcb/architecture/dual/trial.py --check-only
```

The script copies the radio workspace privately on first use and mounts only that working copy for writing. Docker builds have networking disabled. All generated sources, images, flash snapshots, logs and results stay under `var/architecture/dual/`. The application is under `work/nrf5340/zephyr` and the HCI image under `work/network/zephyr`. To repeat with a new radio baseline, move the private dual workspace aside first. The inherited KSCAN deprecation warning remains. No production source or original cache is patched.

The full rerun matched the saved results. The host reporting and press tests also passed AddressSanitizer and UndefinedBehaviorSanitizer, including overflow in each queue, a timer wrap and a high generation bit. After running the trial, repeat that check with a compiler supporting both sanitizers.

```sh
cc -std=c11 -Wall -Wextra -Werror -Wno-unused-parameter \
  -fsanitize=address,undefined -fno-sanitize-recover=all \
  -I firmware -I var/architecture/dual pcb/architecture/dual/report.c \
  -o var/architecture/dual/preflight_asan
var/architecture/dual/preflight_asan
```
