# Supply follow-up for the nRF5340

**No circuit here is ready for layout.** A lower-loss branch helps under repeated 7.5 ms events. A short, heavier burst can still trip the warning when it follows normal traffic. The order matters. Use the [replay tool](#replay-a-current-capture) to test measured module current before committing to a battery holder or changing revision C.

## How much changed

The table shows ngspice VDD minima in volts. Both emulated sources start at 3.0 V. Use 45 Ω per CR2032 or 100 Ω per CR1632, +1% limiters, six effective 55 µF reservoirs, and 95.7 µA of extra drain above the original fixture. The first three loads repeat every 7.5 ms for two seconds. A value under 2.300 V fails, even with no hardware cutoff. All numbers are simulations.

| Two required cells | 4.7 mA | 7.7 mA | 10.1 mA | Three bursts from idle | Same bursts after traffic |
| --- | ---: | ---: | ---: | ---: | ---: |
| CR2032, BAS70 and 390 Ω control | 2.337 | 2.181 | 2.059 | 1.990 | — |
| CR2032, active then 390 Ω, rejected | 2.720 | 2.578 | 2.464 | 2.321 | — |
| CR2032, 390 Ω then active then 330 Ω | 2.545 | 2.304 | 2.110 | 2.264 | Cutoff |
| CR1632, 150 Ω then active then 200 Ω | 2.712 | 2.566 | 2.449 | 2.319 | 2.071 |
| CR1632, 226 Ω then active then 250 Ω | 2.645 | 2.461 | 2.313 | 2.292 | Cutoff |

**The promising 2.578 V result has a protection problem.** Putting all series resistance downstream leaves the local bypass capacitors without a resistor between them and the cell. The model cannot establish a safe reverse fault limit there. The split options add resistance upstream of the first local capacitor and retain another resistor between the second local capacitor and the large shared bank. The added drops account for much of the lost margin. The active trials also need a separate negative-input solution and validated hardware protection.

- [209 rail trials](rails.csv) repeat the [original fixture](../power/README.md), varying the cell model, isolation and resistance. The 4.7 mA figure is the first study's nRF5340 proxy. Adding 3 mA gives 7.7 mA. Adding the [ISP2053 radio and both core figures](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf#page=7) gives a 10.1 mA stress. These are 1.5 ms rectangles with 3 µs rise and fall edges. Actual simultaneous current, event length, retry traffic, flash activity and scanning overhead are unknown.
- [24 history trials](burst.csv) follow 133 of the 7.7 mA events with three 16 mA, 5 ms pulses spaced 10 ms apart, then resume ordinary traffic. They replace four normal periods. They do not add two loads simultaneously. The first burst starts at 1002.5 ms. The table compares that with three identical bursts starting at 5 ms after an unloaded DC solution. Sustained traffic leaves less stored charge for the burst. The [waveform exporter](waves.py) retains both extrema in each 0.5 ms bucket from 20 ms before to 120 ms after the first burst. For CR1632 at 150 + 200 Ω only the 120 µF effective trial of the four capacitance values held above warning after traffic at 3.0 V. It reached 2.323 V and dropped to 2.223 V with 2.9 V cells. Effective capacitance under bias, aging and temperature needs measurement.
- [60 USB trials](usb.csv) apply the original USB feed with a 12 mA wired load, unplug at 1.5 s and deliberately request 7.7 mA events after removal. These use the nominal 3.3 V regulator, six 55 µF effective capacitors, extra drain and +1% branch resistors. Source resistances are 20 Ω for CR2032, 50 Ω for CR1632 and 60 Ω on the weak slot. The no-cell case holds about 2.370 V then falls to zero. A weak cell can hide behind a healthy rail. [Wired supply changes](../wired/README.md) have been tested separately.
- [45 fault calculations](faults.csv) use −1% resistance and zero source resistance. The 3.5 V reservoir, 5.5 V bypass and 7 V combined reversal stresses are assumptions. The local capacitor case assumes that capacitor discharges directly through the upstream resistor when the blocker fails. At 3.5 V the CR1632 150 Ω result is 23.57 mA. A hypothetical local capacitor driven to 5.5 V raises this to 37.04 mA and fails the comparison. The 226 Ω alternative lowers that result to 24.58 mA while reducing usable voltage. No proof excludes regulator failure, excess heating, ADC paths or hot insertion.

## Cells and blockers under evaluation

The Panasonic control and strict rows retain the existing [baseline limitations](../power/README.md#usb-and-primary-cell-isolation). All alternative rows assume specific Renata models for this screen. The [Renata design guide](https://www.renata.com/en-us/downloadfile/designers-guide-2026/?fileid=d3b56b06ac44be5f5234865809) lists 10 mA abnormal charge for CR2032 MFR and 25 mA for CR1632. These figures are for faults. Never charge either cell. The [137 mAh CR1632](https://www.renata.com/en/downloads/?fileid=d97c64a0b5788b3c2db6ec45db&product=cr1632) has a 1.5 mA continuous discharge figure under its test conditions. The 225 mAh CR2032 MFR has a 3 mA figure. The guide calls for consultation on pulsed use. The assumed resistance cases are independent sensitivities. The 150 Ω split trial draws about 7.27 mA from each modeled source at insertion in the high-resistance case. Confirm pulse limits and multicell use with the supplier before selection. Do not assume equivalent limits for any other brand with the same dimensions. Generic replacements make reliance on a brand-specific fault rating especially problematic.

The [MAX40203 data sheet](https://www.analog.com/media/en/technical-documentation/data-sheets/max40203.pdf#page=5) motivates the active model. Use one device model on each separate branch, a 1 µF allowance on each side and the [same two independent measurement networks](../dual/README.md). Each active split pair adds six placements relative to two BAS70 branches, plus changes to the IC footprints. The original price table excludes these changes and the wired switch experiment.

- Forward conduction uses a 35 mV offset and 10 Ω slope, 650 nA operating drain and a 200 nA reverse-current sensitivity rising over 100 mV. These are behavioral choices. The data sheet's 35 mV maximum at 1 mA and leakage at particular biases do not specify the whole transfer function. A net cell current may hide leakage consumed by the sense divider. The USB table integrates both gross modeled reverse-path charge and positive net source current. Neither proves isolation.
- The model fades in over 1.15–1.20 V. Its startup behavior below the 1.2 V specified supply range is unverified. The split trial records time below 1.2 V after the insertion ramp. Actual turn-on, reverse turn-off, stability with the resistor-separated reservoir bank, bypass capacitor charge at replacement, output fault current and biased divider leakage require characterization. The sensing network is on the raw terminal. No software action prevents charging through a failed part.
- The [manufacturer's application notes](https://www.analog.com/media/en/technical-documentation/data-sheets/max40203.pdf#page=12) rule out a negative input for the active device. The [cassette index](../tray/README.md) addresses holder orientation only. A reversed loose cell still requires mechanical exclusion or a separately proven protective circuit. Do not connect batteries to these experiments.

## Replay a current capture

Use an isolated, regulated instrument supply and a separate current trace for the complete module. The [Nordic profiling sample](https://nrfconnectdocs.nordicsemi.com/ncs/latest/nrf/samples/bluetooth/peripheral_power_profiling/README.html) describes the measurement workflow. Include both cores and record actual page turns, retries, pairing, scan work and quiet time. Use the correct power measurement point to exclude debugger, LEDs and regulator loads that are absent from the product. No instrument was connected for this study.

Export a CSV with the exact header `time_us,current_mA`. Start at zero, use strictly increasing timestamps and nonnegative finite current samples and include the end of the full interval. Use consecutive complete intervals if behavior varies. The tool linearly interpolates each segment and repeats the whole file, including any idle gap it contains. Review the reported duration, charge and maximum sample gap against the capture. The [included example](example.csv) is synthetic and contains one 7.5 ms event. It draws 11.5731 µC per cycle. Keep the default background for a module-only trace. Adjust `--dark` only for known currents outside the capture. Battery-side current is unsuitable because the reservoir smooths the load.

```sh
PY=validation/.venv/bin/python
$PY pcb/architecture/supply/replay.py
$PY pcb/architecture/supply/replay.py pcb/architecture/supply/example.csv --option 1632-split --oc 2.9 --esr 100
```

[replay.py](replay.py) solves the periodic boundary condition of a linear RC model with two identical conducting branches, 331.2 µF effective storage, a 0.5 Ω output switch and 103.2 µA background by default. It checks voltage inside each ramp and at the boundaries. The extra local capacitors, startup, faults, cutoff and asymmetric sharing are omitted. Values below warning represent unsustainable demand. For the six matched active cases the synthetic 7.7 mA replay and refined ngspice minima differ by at most 0.755 mV. They share the same device assumptions. Real capture, loaded battery curves and isolation remain outstanding.

## Reproduce

Use the [validation environment](../../../validation/README.md) with ngspice. From the repository root, run the last command alone to verify the saved deck hashes, fault table, malformed-input rejection and replay without rerunning ngspice. Full results, decks and logs use `var/architecture/supply/` with directories named `rail-NNN`, `burst-NNN` and `usb-NNN` matching the ID in each CSV.

```sh
PY=validation/.venv/bin/python
$PY pcb/architecture/supply/simulate.py
$PY pcb/architecture/supply/isolation.py
$PY pcb/architecture/supply/burst.py
$PY pcb/architecture/supply/waves.py
$PY pcb/architecture/supply/verify.py
```
