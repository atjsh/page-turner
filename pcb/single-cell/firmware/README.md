# Single-cell firmware experiments

**The reader controls the link.** All four interval requests delivered correct reports in a virtual link. A reader that started at 7.5 ms kept that timing for at least 5.05 seconds after reconnect, even when it accepted our slower request. A reader that refused the change kept 7.5 ms and zero allowed skips for the whole test. A cell that cannot sustain the initial traffic may fail before it gets any benefit from longer intervals.

The [experiment plan](../../single-cell-plan.md) separates sleep from radio timing. These trials leave [revision C](../../../firmware/README.md) untouched. They produced local images for inspection only. No device was programmed. The [full results](results.json) record source revisions, compiled settings and individual timings.

## Five ARM builds

| Image | Requested interval | Allowed skips | Timeout | Battery sleep | Flash / RAM in bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| baseline | 45–60 ms | 9 | 4 s | Disabled | 218,536 / 48,306 |
| sleep | 45–60 ms | 9 | 4 s | 15 min | 219,064 / 48,314 |
| relaxed | 90–120 ms | 9 | 6 s | 15 min | 219,064 / 48,314 |
| slow | 150–180 ms | 6 | 6 s | 15 min | 219,064 / 48,314 |
| quiet | 150–180 ms | 9 | 6 s | 15 min | 219,064 / 48,314 |

Built for the page_turner nRF52840 board with USB HID, locked Studio, Bluetooth HID, one bond, NVS, the two-channel ADC, Battery Service and low-voltage warning. The checker reads each generated configuration, devicetree and ELF. Sizes are the occupied spans of load segments. Each application begins at 0x26000. The [image checker](../../../firmware/check_images.py) verifies the bootloader and UF2/HEX payloads and keeps NVS at 0xEC000 clear. Preserving this partition is necessary for settings to survive a wake or a cell change. A write interrupted by power loss is still a bench test.

## Simulated Bluetooth results

The [Zephyr central](central.inc) paired once, disconnected, reconnected and subscribed. Each of four awake timings ran with three reader policies for 36 virtual seconds each. The sleep-only build shares the baseline timing. BabbleSim uses nrf52_bsim with a mock keyboard and [injected ADC codes](../../../firmware/tests/test_sensor.h). It runs the Bluetooth controller and host, HID, key filtering and Battery Service. The simulation does not run the ARM System OFF path or draw current from a modeled cell.

| Initial interval | Pairing after first link | Reconnect after disconnect | HID subscription after reconnect | Timing request after reconnect | Grant after reconnect |
| --- | ---: | ---: | ---: | ---: | ---: |
| 50 ms | 801.479 ms | 110.004 ms | 601.776 ms | 5,051.571 ms | 5,399.400 ms |
| 7.5 ms | 128.980 ms | 111.651 ms | 91.776 ms | 5,004.071 ms | 5,054.399 ms |
| 7.5 ms, refused | 128.980 ms | 111.651 ms | 91.776 ms | 5,004.071 ms | None |

Every link started with zero skips and a four-second supervision timeout. Both simulated peers logged the effective parameters. An accepting reader granted the longest interval, skips and timeout in the ARM table. A refusing reader kept its original values. The initial pairing link ended before the negotiation timer. The test used a deliberate disconnect with immediate scanning. Link loss, sleeping reader recovery and firmware boot time can all extend the wait.

Each cell below gives the **maximum time to receive key down / key up in milliseconds** from the debounced software press. The firmware generates a tap on press. The second number measures time from that same press to the HID release. These times exclude physical debounce, reader processing and display refresh.

| Awake timing | 50 ms start | 7.5 ms start | 7.5 ms held |
| --- | ---: | ---: | ---: |
| 45–60 ms | 55.645 / 56.109 | 52.376 / 52.840 | 7.601 / 8.065 |
| 90–120 ms | 95.730 / 96.194 | 112.376 / 112.840 | 7.601 / 8.065 |
| 150–180 ms, 6 skips | 175.645 / 176.109 | 171.937 / 172.401 | 7.601 / 8.065 |
| 150–180 ms, 9 skips | 175.645 / 176.109 | 171.937 / 172.401 | 7.601 / 8.065 |

Each run delivered exactly 102 taps in order, including [100 alternating turns at 5 Hz](rapid.inc). A press captured before pairing and processed once connected delivered nothing. Battery Service read 50% then notified 0% and 100% during simulated removal and replacement under USB power. These values exercise reporting, without establishing a discharge curve. None of these tests establish battery life, reader compatibility or how many events the controller actually skips. In particular, successful HID traffic at 7.5 ms is compatible with a failing supply-voltage simulation.

## Sleep, wake and low voltage

[The experiment](sleep.inc) timestamps every debounced key down at capture, including input suppressed during reconnection. The ZMK activity worker polls once per second. With no press since boot the timer starts at boot. On battery, after at least 900,000 ms without a press, either a connected or disconnected device can enter System OFF. The poll and work queue can delay entry. Both raw inputs must be released, both wake triggers armed, and no GPIO PORT event, ADC sample or power warning pending. Both the USB software state and the VBUS register must indicate battery operation.

The worker checks these conditions before device suspension and checks again with interrupts locked afterward. Failed suspension or a failed second check restores devices and the previous activity state. A held key or a driver that never rearms can keep the device awake indefinitely. Releasing a long-held key after the deadline permits sleep on the next eligible poll. The 32-bit millisecond subtraction tolerates a timer rollover. After an entire 49.7-day count cycle without a press, an otherwise blocked sleep may wait another 15 minutes.

The source review and automated checks follow the actual pinned interrupt path.

1. The ARM devicetree marks P0.26 and P0.08 active-low with pull-ups on the wake-capable direct scanner. Polling is disabled. [ZMK direct scan](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/module/drivers/kscan/kscan_gpio_direct.c#L99-L121) uses GPIO_INT_LEVEL_ACTIVE. Its interrupt handler disables sensing while it scans. [Scanning continues](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/module/drivers/kscan/kscan_gpio_direct.c#L203-L224) until release and debounce finish.
2. [Zephyr inverts logical active](https://github.com/zmkfirmware/zephyr/blob/10ba6d0cb38bc3d258775d27982f707599320085/include/zephyr/drivers/gpio.h#L918-L925) to physical low. [GPIO nrfx](https://github.com/zmkfirmware/zephyr/blob/10ba6d0cb38bc3d258775d27982f707599320085/drivers/gpio/gpio_nrfx.c#L329-L390) allocates a dedicated GPIOTE IN channel only for edges. This level trigger uses the PORT event and [Nordic SENSE LOW](https://github.com/zephyrproject-rtos/hal_nordic/blob/37ca068d7b013fb65a2acc9306bffa48a3e72839/nrfx/drivers/src/nrfx_gpiote.c#L550-L563). The experiment reads back both SENSE fields.
3. [Physical layout initialization](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/src/physical_layouts.c#L597-L610) enables scanner wake. [ZMK suspension](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/src/pm.c#L37-L56) skips wake-enabled devices. Normal sleep leaves the pins armed. The separate [critical warning path](../../../firmware/page.c#L24-L35) clears both pins before power-off on battery, preventing a held key from immediately waking a depleted cell.
4. A warm wake leaves a nonzero reset reason in the [loader](../../../firmware/bootloader/entry.h). This skips cold pairing, Studio and update gestures. The application loads settings and seeds the held-key mask from the two inputs. The [input policy](../../../firmware/keys.h) requires a fresh press, a ready endpoint at capture and the same link when dispatched. Release and press again once reconnected.

[Host C tests](test.c) run the same sleep code, warning handler, loader and held-key initialization with modeled registers. The 24,576 combinations include the timeout boundary, 14 and 16 minutes, signed and unsigned rollover, both held keys, loss of sense during scanning, a latched PORT event, USB insertion, warning, ADC busy, suspension failure and a press during suspend. Five deliberately broken versions failed assertions. The native arrow snapshot, USB callback and existing C tests run separately. Hypothesis exercised 500 traces and 200 startup sequences. CBMC found zero failures in 179 checks of the existing power and input policies within four steps. Those bounded checks do not model the scheduler or sleep hardware.

**Before qualifying a prototype**, capture both key pins, supply current, rail voltage and reset reason during timed entry, a press on the boundary, held keys, USB insertion and comparator trip. Software checks cannot exclude an edge or voltage transient between the final register read and System OFF. Confirm a key wakes a healthy board without sending a turn, settings survive, and no key wakes a depleted one. Measure first connection traffic and retries with each target reader, including one that refuses updates. Repeat at the low usable rail and check for a stuck wake, reboot loop or lost page. USB isolation and actual sleep current need instrumented measurements.

## Reproduce

Run from the repository root. A C11 compiler with AddressSanitizer and UndefinedBehaviorSanitizer and Python 3.12 suffice for the quick test.

```sh
python3 -B pcb/single-cell/firmware/trial.py --host-only
```

For the complete trial use the [pinned firmware cache and container setup](../../../firmware/README.md#build-and-validate), including the validation Python environment and CBMC 6.11. Set `CBMC` or `FIRMWARE_CACHE` if needed. The inherited S140 bootloader component has a separate vendor license. The builds run in offline containers on private copies. Allow space for two upstream workspaces, build directories and caches.

```sh
validation/.venv/bin/python -B pcb/single-cell/firmware/trial.py
validation/.venv/bin/python -B pcb/single-cell/firmware/trial.py --check-only
validation/.venv/bin/python -B pcb/single-cell/firmware/trial.py --replay
```

The first command requires unused `work` and `ble` directories under `var/single-cell/firmware`. Set `SINGLE_FIRMWARE_OUT` to another fresh directory for an independent build. The second command reruns host checks and inspects existing images, source paths and traces without Docker. The third repeats the 12 radio runs and checks the existing builds. Rebuild after source changes. Logs, local images and the generated results.json stay in the output directory. Compare the result with [this review snapshot](results.json).
