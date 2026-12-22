# Source changes and shutdown

**Isolated nRF52840 trial.** [build.py](build.py) patches a disposable copy of the pinned bootloader and ZMK sources. The control in the repository's top-level firmware folder remains intact. The [build record](build.json) includes a 90–120 ms request, latency 9, 6 s supervision and 900 s inactivity sleep. No images are distributed or installed.

### Decisions at the power boundary

- The interrupt now disables key wake and powers off on a warning even if VBUS is detected. It writes no settings. The [nRF52840 power specification](https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/power.html) describes both VBUS detection and the comparator's clock dependence. A detected cable does not guarantee a supported rail. A physical supervisor is necessary when the comparator cannot run.
- [Supply selection](transition.inc) invalidates the link generation, purges pending reports and restarts the inactivity window. After the last detected edge, wait at least 50 ms for a fresh two-channel scan. Serialize the two possible callers. Discard a sample if the source changes mid-conversion. A periodic scan can detect a missed callback. [The host test](adc.c) injects both a missed callback and a second caller inside an ongoing conversion.
- The [rail and cell policy](supply.h) requires at least 2.40 V at startup or a source change. Battery startup needs at least 2.65 V at the cell. Running at or below 2.30 V on VDD or 2.50 V on the cell while battery powered stops the device. USB operation can continue with no cell. The raw cell and the filtered percentage are distinct.
- H4 has no independent regulator-ready input. Raw VBUS and the ADC cannot establish source isolation or prove that USB is carrying the load. The power experiments require X1 to qualify reset and supply readiness. The 50 ms check cannot authorize a restart on its own. A warning that takes the control to System OFF may require an external power transition for recovery.
- A [known-peer guard](../reconnect/guard.inc) ignores input for approximately 1.2 s after BLE reconnect. The peer must still be encrypted and subscribed. A held or stale press is never replayed. A wake press after 15 minutes of inactivity only wakes the device. A low-voltage shutdown disables key wake. The guard does not delay USB input.

### Evidence and limits

[Host checks](host.json) cover 85,484 voltage cases, 24,576 sleep checks, 1,212 cable removal and held-key cold starts, 240 transition cases including clock wrap, exclusive ADC ownership, USB configuration, reset, suspend and resume. The saved-bond [radio experiment](../reconnect/) compares the guard with the same code and the timer disabled. The earlier [confirmed startup sequence](../../../firmware/README.md#startup-and-recovery) remains in force. Test accidental gesture repetition, reset-pin assertions and bootloader entry on actual hardware. The host tests cover the selector with a valid image. They do not exercise every boot ROM or update state.

All 15 pinned Zephyr NVS tests passed in native simulation, including an interrupted write. The 64-bit target needed the suite's explicit 1 KiB erase-block overlay. An initial run using the default 4 KiB failed its three-sector rollover assertion. [Zephyr NVS](https://docs.zephyrproject.org/latest/services/storage/nvs/nvs.html) records data and metadata separately. The flash simulation cannot establish atomicity across several settings, saved assignments under real brownout or a physical host clearing its final held report. The radio experiment restarts from previously saved virtual settings.

### Rebuild

Use the local pinned [firmware cache and containers](../../../firmware/README.md#build-and-validate). From the repository root run the following in the validation Python environment. The first command expects a fresh `var/cr2032/firmware/work` and protects existing checkouts.

```sh
python -B pcb/cr2032/firmware/build.py
python -B pcb/cr2032/firmware/host.py
```

For an existing exact checkout, `python -B pcb/cr2032/firmware/build.py --steps check` repeats image and storage log checks. Rebuild from the pinned sources if the trial changed. The desktop tests compile the prepared handlers with AddressSanitizer and UndefinedBehaviorSanitizer. Follow [the radio harness](../reconnect/README.md) for a fresh virtual link test.
