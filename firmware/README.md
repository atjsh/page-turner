# Page Turner firmware

One BLE profile, USB HID and USB ZMK Studio. Physical left is P0.26 and right is P0.08. The scanner sends one tap per debounced press. Presses processed without a connected endpoint are discarded.

| Held at power-on | Action |
| --- | --- |
| Both on battery | Clear the bond and advertise |
| Left with USB | Unlock Studio |
| Right with USB | Enter TURNBOOT for UF2 updates |
| Otherwise | Normal startup |

Release the keys after startup. The gestures require both the custom bootloader and application. Bench USB identifiers only.

The keyboard requests 45–60 ms between BLE events, peripheral latency 9 and a 4 s supervision timeout. The central chooses the actual interval. Check response time and [battery rail margin](../pcb/README.md#electrical-limits) during initial pairing and continuous input. The request follows [Apple’s interval constraints](https://developer.apple.com/library/archive/qa/qa1931/_index.html).

## Build

Use fresh checkouts. [CI](../.github/workflows/firmware.yml) pins both revisions and shows the exact ZMK preparation, build and tests. Run the commands with the repository root as `GITHUB_WORKSPACE`. The preparation script modifies those two disposable checkouts.

For the bootloader use the Zephyr SDK Arm compiler on PATH after preparation.

```sh
git -C uf2 submodule update --init --depth 1 lib/nrfx lib/tinycrypt lib/tinyusb lib/uf2
cmake -S uf2 -B out/boot -G Ninja -DBOARD=page_turner -DCROSS_COMPILE=arm-zephyr-eabi-
cmake --build out/boot
```

First flash requires SWD with the case apart. Use the combined S140 6.1.1 bootloader HEX and the application at 0x26000. Storage begins at 0xEC000. Verify voltage compatibility with the debug probe before attaching it. Never feed USB power to the cell pads.

Run `python3 firmware/check_images.py out` on the three files named in CI to compare the HEX and UF2 payloads and check the flash regions.

The C test covers input policy. Native simulation checks arrow reports. BabbleSim exercises the upstream reconnect scenario. Physical startup, USB enumeration, Studio, pairing and power consumption require hardware.
