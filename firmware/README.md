# Page Turner firmware

The keyboard supports one Bluetooth profile, USB HID and wired ZMK Studio. Each debounced press sends one tap. The left switch uses P0.26 and the right uses P0.08. A press must reach the same ready endpoint at capture and at dispatch. The Bluetooth host must have enabled keyboard notifications on an encrypted link. Unconfigured or suspended USB, startup holds and stale input after disconnect are ignored.

## Startup and recovery

For normal startup leave both keys released. **Setup now requires confirmation.** Hold the keys shown below while switching on from fully off. Release both for at least 50 ms, then repeat the same hold for at least 200 ms. Complete the sequence within three seconds, without changing USB power. Release the keys after startup.

| Cold start and repeated hold | Action |
| --- | --- |
| Both on a healthy battery | Clear the saved bond and advertise |
| Left with USB | Unlock Studio |
| Right with USB | Enter TURNBOOT for UF2 updates |
| Otherwise | Normal startup |

The updated bootloader and application must be installed together. Warm resets and VBUS wake skip the gestures. Complete power loss looks like a cold start, so simply holding a key during cell replacement cannot confirm setup. Keep the original bond by leaving both keys released.

If wireless input stops, switch off and replace the cell or attach a powered USB cable. A valid VBUS rising edge wakes the nRF52840 from System OFF. If the supply supervisor has already removed power, allow the supply to start or cycle the slider. USB input works without a cell. A low cell that recovers at rest cannot by itself wake a powered chip from System OFF. Hard power interruptions and repeated starts still need testing on the board.

## Battery estimate

U1 pad 36, P0.05/AIN3, measures the cell before source selection. Two 2 MΩ resistors in series feed two parallel 300 kΩ resistors and 10 nF to ground. At 3 V the divider draws about 0.72 µA even while off. The 12-bit SAADC uses its 600 mV reference, gain 2 and 40 µs acquisition. A second channel measures VDD at gain 1/6. The firmware waits 15 ms before the first conversion and requests offset calibration. The divider has a nominal 1.45 ms time constant. Sampling continues every two seconds while idle.

[The Panasonic CR2032 data sheet](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2032_Datasheet_EN.pdf) gives 225 mAh nominal and a 15 kΩ discharge curve. [The estimate](coin.h) uses approximate points along the room-temperature curve, rounded for a 2.50 V stop. Bluetooth Battery Service conveys the estimate to compatible hosts. A host decides how often to refresh its display.

| Filtered cell voltage | ≤2.50 V | 2.70 V | 2.80 V | 2.90 V | 2.95 V | ≥3.00 V |
| --- | --- | --- | --- | --- | --- | --- |
| Provisional level | 0% | 10% | 25% | 50% | 80% | 100% |

On USB, a detected transition from absent to present triggers another conversion after 15 ms to let the filter settle. This sample establishes the new level. Later samples contribute one eighth of the filtered voltage to reduce jumps from radio bursts. On USB, an absent cell below 0.50 V reports 0% as specified by the [Battery Service](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BAS_v1.1/out/en/index-en.html). Firmware tracks absence, depletion and unknown readings separately. Three invalid readings force an unknown value and 0% on USB or shutdown on battery. Startup requires a valid reading on battery.

**Calibration remains provisional.** Opposite 1% resistor corners alone move a 3 V estimate by roughly 58 mV. Check voltage at the cell, VSENSE and VDD over temperature and under load. Compare reported percentage with charge delivered up to the actual cutoff in reading and standby cycles. Refit the curve after accounting for ADC offset, part spread, leakage, cell impedance and transient load.

## Low-power limits

A battery start or a detected USB-to-cell transition requires at least 2.65 V at the cell and 2.40 V at VDD. While running on battery, an unfiltered sample at or below 2.50 V at the cell or below 2.25 V at VDD shuts the unit down. A separate 2.3 V power-fail interrupt can stop operation between readings. [Nordic documents](https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/power.html) that the comparator is inactive while HFCLK is stopped and inhibits flash writes below its threshold when active. The external supervisor remains necessary.

[The emergency path](page.c) disables key wake and enters System OFF directly. It starts no storage writes and avoids ZMK’s 100 ms soft-off delay. Already saved settings remain in the reserved flash region. There is no guaranteed time for another Bluetooth packet, a pending settings write or a final release report. Measure the rail and interrupt timing under actual load, including rapid presses, initial pairing, held keys and loss of USB during a save. Verify that the host releases keys and that the saved bond and assignments survive the next boot.

The requested BLE interval is 45–60 ms, with peripheral latency 9 and a 4 s supervision timeout. The central chooses the actual interval. Check response time and [power margin](../pcb/README.md) during initial pairing and continuous input. The request follows [Apple’s interval constraints](https://developer.apple.com/library/archive/qa/qa1931/_index.html).

## Build and validate

[CI](../.github/workflows/firmware.yml) shows the pinned product build with Zephyr SDK 0.16.9. The board hooks in [prepare.py](prepare.py) modify only disposable upstream checkouts. The bench USB identities are 1D50:615E for the application and FFFF:5054 for TURNBOOT. First programming requires SWD and the case open, with the debug probe matched to VDD. Never feed USB voltage to the cell pads. The combined bootloader includes Nordic S140 6.1.1 under its own license. The validators use open-source tools.

The complete local validation stage needs Git, a C compiler, Docker, CBMC 6.11 and the repository’s validation environment. Set `CBMC` to the executable path if it is outside PATH. Prepare the cache once from the repository root. Keep these upstream sources unpatched. The validator uses a separate worktree copy keyed by the firmware inputs.

```sh
export FIRMWARE_CACHE="$PWD/var/firmware-work"
mkdir -p "$FIRMWARE_CACHE/cache"
docker pull zmkfirmware/zmk-dev-arm:4.1-branch
docker pull --platform linux/amd64 zmkfirmware/zmk-build-arm:4.1
(
    cd "$FIRMWARE_CACHE/cache"
    git clone --filter=blob:none https://github.com/zmkfirmware/zmk.git zmk
    git -C zmk checkout 603bc3c75759ae59ead26d7e772f91157833a2e8
    git clone --filter=blob:none https://github.com/adafruit/Adafruit_nRF52_Bootloader.git uf2
    git -C uf2 checkout 9f86eeda2210f1820b53d4fc42fac1435bec986a
    git -C uf2 submodule update --init --depth 1 lib/nrfx lib/tinycrypt lib/tinyusb lib/uf2
)
docker run --rm --platform linux/amd64 -v "$FIRMWARE_CACHE/cache/zmk:/work/zmk" \
    -w /work/zmk zmkfirmware/zmk-build-arm:4.1 bash -ec '
    west init -l app
    west config manifest.group-filter -- +babblesim
    west update --fetch-opt=--filter=tree:0
    make -C tools/bsim everything'
uv sync --project validation --frozen
VALIDATION_OUT="$PWD/var/validation" validation/.venv/bin/python validation/firmware.py
```

On Apple Silicon the Linux backend must support running amd64 and i386 executables. The default simulator compiler runs under amd64 emulation. For faster compilation on arm64 Linux, the following optional download supplies the i686 toolchain used in the local review. The build extracts these packages only inside a disposable container. The 64-bit native arrow test runs on the host architecture and the 32-bit BLE programs run in the amd64 container.

```sh
mkdir -p "$FIRMWARE_CACHE/cross"
docker run --rm -v "$FIRMWARE_CACHE/cross:/cross" zmkfirmware/zmk-dev-arm:4.1-branch bash -ec '
    apt-get -o Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources -o Dir::Etc::sourceparts=- update
    apt-get --no-install-recommends --download-only -y install gcc-i686-linux-gnu g++-i686-linux-gnu libc6-dev-i386-cross
    cp /var/cache/apt/archives/*.deb /cross/'
```

The stage writes `firmware.json` and logs under `VALIDATION_OUT`. The stage exports `bootloader.hex`, `zmk.hex`, `zmk.uf2` and their SHA-256 values under `firmware/images/` in that output directory. Older local files under `firmware/out/` are left unchanged. [Image checks](check_images.py) verify payload equality, application start at 0x26000 and the 0xEC000 storage boundary. Use a fresh cache for a completely independent rebuild.

- The C cases exercise boot, confirmation, held keys, rail and ADC boundaries, including a deliberately wrong conversion. CBMC checks four consecutive arbitrary edges and power samples with an unwind limit of five and unwinding assertions. The proof covers the policy functions within that bound.
- Hypothesis drives the compiled C policies with delayed dispatch, power changes, link changes and warm resets. Failures and minimized traces remain in the generated-event log. GCC analyzes the hooked ARM translation units at `-O2`, using Nordic’s declaration-only SVC interface because inline assembly return registers are opaque to the analyzer.
- The native arrow test and upstream reconnect regression run alongside a board-specific BabbleSim central. The latter reads a half-full battery after reconnect, subscribes, sees 0% on removal and 100% after replacement, and checks both HID press/release pairs. An early press deliberately stays queued until notifications are ready. The emulated nRF52833 lacks the physical ADC and USB, so it uses injected ADC codes.
- The USB test invokes the patched ZMK status callback with a synchronous mock work queue. The local Docker kernel lacks the USB/IP virtual host controller. Physical USB enumeration, suspend behavior, Studio authorizations, TURNBOOT recovery and actual host battery displays remain bench checks.
