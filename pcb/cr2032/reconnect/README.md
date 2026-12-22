# Bluetooth reconnect and the first page turn

After both simulated peers restarted with their saved bonds, **all eight runs without the guard lost the first fresh tap**. The peripheral accepted it before the reader finished subscribing. A restored notification setting on the peripheral can make it look ready too soon. The same control delivered the tap after eight disconnects without a restart.

[The guard](guard.inc) holds input on a known Bluetooth link for 1,200–1,201 ms from connection, then still requires the normal readiness checks. It never queues taps for later. A key held through the wait must be released and pressed again. USB and an already active Bluetooth link retain their existing checks, including a fresh supply sample after at least 50 ms of stable power selection.

## Results

All 16 guarded traces delivered **102 complete taps each**. There were no extra turns from the held key or the queued old press. Each reader observed a 50% battery reading followed by 0% and 100% notifications on simulated cell removal and replacement while plugged in. The 16 controls used the same binaries with only the connection timer cleared. [Per-run results and ARM source hashes](results.json) include those eight expected failures.

The times below are worst observations in milliseconds over four guarded traces per interval. The first two columns of results start at simulated unplug concurrent with disconnect, or at virtual machine start for the saved-bond restart. The next column starts at the second unplug, while Bluetooth remains connected. The last starts at a rapid key press. The reader timestamps refer to received HID reports.

| Initial interval | Subscribed | First key down | Live link key down | Rapid tap through key up |
| ---: | ---: | ---: | ---: | ---: |
| 7.5 | 207.2 | 1,354.4 | 133.0 | 113.5 |
| 15 | 297.2 | 1,361.9 | 193.1 | 112.2 |
| 30 | 477.2 | 1,376.9 | 178.1 | 118.4 |
| 50 | 717.2 | 1,367.4 | 208.0 | 117.3 |

The first gate opened 1,313–1,320 ms after the reference point. The fixture polls every 5 ms, repeats the held key, releases it after 10 ms and makes the first fresh press 20 ms later. On the live link a stored press straddles an unplug, replug and unplug at 3 ms spacing. After release, a fresh tap and then 100 alternating taps at 200 ms intervals check ordering. Each 36-second trace starts with zero peripheral latency and a 4 s supervision timeout. After at least 5 s the central grants 120 ms, latency 9 and timeout 6 s from the requested 90–120 ms range, or refuses the request and keeps the initial timing.

The first connection uses a single empty profile, pairs once, disconnects and reconnects. Each fresh pairing logged one advertising error `-12` while the sole slot was occupied, before pairing succeeded. Neither the reconnect nor the subsequent restart with both simulated NVS files needed pairing again. [The checker](check.py) rejects this error on reconnect and any other error log.

## Reproduce

From the repository root, use the [firmware cache and Docker setup](../../../firmware/README.md) including BabbleSim, the validation Python environment and a host C compiler. Start with unused `var/cr2032/firmware` and `var/cr2032/reconnect` directories. Skip the first command if the matching guarded ARM trial has already been built.

```sh
validation/.venv/bin/python -B pcb/cr2032/firmware/build.py --steps prepare arm storage check
bash pcb/cr2032/reconnect/build.sh
bash pcb/cr2032/reconnect/run.sh
validation/.venv/bin/python -B pcb/cr2032/reconnect/check.py
```

[Preparation](prepare.py) copies the earlier BLE fixture privately or recreates it from the pinned cache when missing. It takes the generated ARM trial's connection, input, HID, supply and battery code, substitutes simulated ADC and cable inputs, and adds the test hooks. The control calls `page_ble_connected(false)` immediately after the usual connection hook. Logs remain under `var/cr2032/reconnect/work`. The checker compares source hashes, verifies actual link parameters, battery reports and every HID sequence, and runs [7,200 clock checks](test.c) on the extracted ticket function including rollover, blocked power and USB availability.

## What remains open

The radio fixture uses Zephyr's simulated reader and nRF52 target. The timer cannot guarantee delivery to a slower reader. A host still rediscovering after 1.2 s could lose a fresh tap. The timing excludes hardware reset and bootloader delays. The test injects source changes and healthy ADC values. It does not exercise physical power loss, interrupted flash writes, USB enumeration, stale keys on a former USB host or the real reader's display. Verify these on hardware, including long wired use, sleep, delayed subscriptions and refusal of slower intervals. The simulated radio traffic alone cannot demonstrate that the cell sustains these loads.
