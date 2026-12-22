# Single-cell power trials

**A single cell can sustain slow reading in the model. Connecting to the reader can still fail.** With revision C and the 2.9 V, 45 Ω source, 90 ms activity held 2.562 V. The initial 15 ms pairing load reached 2.256 V before the change to 90 ms. The warning is 2.300 V. A short reconnect event every 7.5 ms reached 2.251 V.

**Keep fabrication on hold.** No circuit established reliable operation across startup, pairing, wiring faults and battery-free USB use. The next useful measurement is the complete current trace from wake through pairing, negotiation and the first page turn. Capture both new and previously paired connections and the interval the reader grants. Repeat with a partially discharged cell emulator. Do not attach primary cells to these unverified paths.

[Phase summary](screen.csv) · [2,400 rail trials](rails.csv) · [153 sensitivities](sensitivity.csv) · [72 USB and fault cases](faults.csv) · [224 arithmetic bounds](limits.csv) · [Reproduce](#reproduce)

## Reading and joining the reader

The table gives simulated minimum VDD in volts for the nRF52840 at 3.0 V and 20 Ω. Each column starts from a separate DC solution. The first four use the nominal model. The last two repeat the 90 ms reading and the burst with more loss. A cutoff means the supervisor disconnected power. All results at or below 2.300 V already fail, even if the rail later recovers.

| Option | Pair at 15 ms | Read at 90 ms | Read at 150 ms | Burst after 90 ms activity | Read, higher loss | Burst, higher loss |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revC | 2.373 | 2.665 | 2.698 | 2.302 | 2.496 | Cutoff |
| strict | 2.119 | 2.622 | 2.673 | 2.253 | 2.417 | Cutoff |
| wide | 2.489 | 2.685 | 2.711 | 2.329 | 2.532 | Cutoff |
| active | 2.403 | 2.857 | 2.893 | 2.490 | 2.772 | 2.123 |
| twin | 2.322 | 2.440 | 2.470 | 2.121 | Off | Off |
| boost | 2.324 | 2.715 | 2.729 | 2.367 | 2.583 | Cutoff |
| boost2450 | 2.434 | 2.715 | 2.729 | 2.368 | 2.583 | Cutoff |

The 2 mV burst margin for revision C is too small for confidence. The three heavy pulses are a diagnostic stress, not an assumed reading workload. The full 7.5 ms traffic test remains diagnostic too. At 3.0 V, 20 Ω and nominal losses, revision C crossed the warning in about 314 ms at that rate. The minimum was 2.064 V. At the same interval with shorter idle packets it reached 2.369 V. Real pulse charge matters as much as interval.

A warm voltage check can also miss a cold start failure. At 2.7 V and 45 Ω, revision C first reached 2.4 V around 2.257 seconds after insertion with nominal losses. The higher-loss case never reached it within five seconds. At 3 V and 20 Ω the strict resistor gave a 2.417 V minimum for the higher-loss 90 ms run, but never started from an empty reservoir under those same assumptions.

## Paths under test

All variants retain the [revision C USB supply and load switch](../../power.cir), the high resistance battery divider and six reservoir capacitors. Changing the battery diameter alone does not change the circuit in this model. Test the same source range for each cell and use the [individual discharge curves](../cells.csv) for runtime. A source named `fresh` or `used` represents one sensitivity point. Actual impedance, available charge, aging and temperature will differ.

| Name | Battery path to the shared reservoir | Implication |
| --- | --- | --- |
| revC | 390 Ω then BAS70 | Exact reference topology |
| strict | 750 Ω then BAS70 | Smaller short-circuit current, slower refill |
| wide | 226 Ω then BAS70 | Trial specific to the higher fault-current allowances of the indicated CR2450 models |
| active | 750 Ω then active blocker | Replaces the BAS70, adds two local 1 µF capacitors |
| twin | Two BAS70 diodes | Removes the series limiter, gives up voltage and surge control |
| boost | Two BAS70 diodes, buck-boost stage, BAS70 output steering | Requires independent qualification of each blocking diode |
| boost2450 | 226 Ω, BAS70, buck-boost stage, BAS70 output steering | Retains the resistor before the converter input capacitor |

**Direct paths.** The nominal [ngspice deck](trials.py) uses the existing component models, 100 µF effective per reservoir capacitor and 0.25 Ω pass resistance. The higher-loss case uses 55 µF each, 0.5 Ω, +1% resistance, the existing adverse diode and supervisor parameters and an extra 95.7 µA load. This last stress combines the [earlier background and leakage sensitivities](../../architecture/power/README.md#conditional-replacement-intervals). It is additional to the deck’s own static current.

**Active path.** The [MAX40203 data sheet](https://www.analog.com/media/en/technical-documentation/data-sheets/max40203.pdf#page=5) motivates the [earlier behavioral model](../../architecture/supply/README.md#cells-and-blockers-under-evaluation). Assume a 35 mV offset, 10 Ω slope, 650 nA operating drain, 200 nA reverse sensitivity and a 1.15–1.20 V turn-on ramp. The operating check requires at least 1.20 V input. The transfer curve, bypass stability and response to a quickly reversed voltage are unverified. A reversed cell can apply a prohibited negative input. A physical polarity barrier or separately qualified protection is essential.

**Converter paths.** The [TPS63900 data sheet, sections 6.5 and 7.3](https://www.ti.com/lit/ds/symlink/tps63900.pdf#page=5) describes a programmable input current limit. The averaged model draws up to 1 mA through the protected input, with 100 nA added for operating current. It supplies 80% of the switched input power at the output up to a 3.0 V target. Below 1.8 V output the current calculation uses 1.8 V as the denominator to avoid a startup singularity. The modeled input limit fades to zero between 1.75 and 1.73 V. Any input below the specified 1.8 V operating range during evaluation fails the screen.

For a placement estimate use the TPS63900DSK, a 2.2 µH inductor, 10 µF input and 22 µF output capacitors and two configuration resistors. Assume SEL high, CFG1 20.5 kΩ, CFG2 6.49 kΩ and CFG3 grounded. See [tables 7-2 and 8-5](https://www.ti.com/lit/ds/symlink/tps63900.pdf#page=14). This adds seven placements including the output diode. The model omits switching ripple, the inductor, discrete startup sequence, real current-limit tolerances, control stability, PCB losses and internal fault paths. Input capacitor inrush bypasses the converter’s programmed current limit. At 3 V and 20 Ω the nominal insertion peaks reached 6.30 mA on revC, 68.32 mA on twin, 27.25 mA on boost and 8.75 mA on boost2450. Confirm pulse limits before selecting a cell.

### Additional sensitivity checks

The [sweep](sensitivity.py) varies effective reservoir size, converter efficiency and current limit under the higher-loss assumptions. For a 3 V, 20 Ω source the active trial held 2.410 V in the 90 ms burst case with 100 µF per capacitor, versus 2.123 V at 55 µF. A nominal capacitor marking cannot establish either value under bias.

For boost2450, a 2.5 mA input setting raised the 15 ms pairing minimum to 2.535 V with 55 µF per capacitor but gave only 2.015 V in the burst. A 3.3 V target with that limit (CFG1 36.5 kΩ, CFG2 5.11 kΩ) improved the burst floor to 2.306 V. It drew up to 2.50 mA from the battery under the 12 mA USB load. At 2.9 V and 45 Ω the converter input fell to 1.749 V during the burst. Increasing reservoir capacity to 100 µF each left that input outside its operating range despite a 2.554 V output rail. These variants are excluded from the main runtime table.

## How to read the trials

[rails.csv](rails.csv) contains the circuit inputs and observations for each independently reproducible deck. [screen.csv](screen.csv) groups those trials by option, source, corner and phase. Read `pass_ms` as the intervals that passed only the indicated checks. Zero denotes a trial with no interval selection. Blank denotes no pass. A wired row reports USB performance and lists the battery result after removal separately.

- **Insertion** ramps a source from zero to its open voltage between 1 and 2 ms. It allows five seconds to charge with the slider on. Evaluate 15 ms after the first rise past 1.7 V, without CPU demand. `start_ms` is the first 2.40 V crossing. Use the [continuous wake trials](../wakes.py) to check boot and connection loads.
- **Pair and reconnect** request 7 mA events of 1.503 and 0.753 ms equivalent duration respectively. Start at 5 ms. Hold the initial timing for at least five seconds then switch to 90 ms traffic for three seconds. Pair uses 7.5, 15 and 30 ms, reconnect uses 7.5 and 15 ms. A rejected timing request could leave fast events running longer.
- **Advertising, reading and idle** use 7 mA with equivalent durations of 3.003, 1.503 and 0.753 ms. Advertise every 100 or 150 ms. Read every 45, 60, 90, 120, 150 or 180 ms. Repeat four idle events at gaps of 600, 1,200, 1,260 or 1,800 ms. The gaps assume fully granted peripheral latency.
- **Burst** replaces ordinary activity after about three seconds at 90 or 150 ms with three 16 mA pulses lasting 5.003 ms each, 10 ms apart. `initial_min_V` and `after_min_V` split the waveform at the transition.
- **USB** attaches 4.75 V at 20 ms, requests 12 or 16 mA after 800 ms, opens the cable near 1.5 s and requests 90 ms events at 1.505 s. The model applies this demand even without a battery to expose rail collapse.

The [firmware thresholds](../../../firmware/README.md#low-power-limits) set the battery screen. Require initial VDD ≥2.40 V, sensed cell ≥2.65 V and subsequent sensed voltage above 2.50 V. Require VDD above 2.30 V and at most 3.60 V, no falling enable edge and adequate blocker or converter input. The analog screen checks even between actual ADC samples. The model does not stop demand at the firmware warning. The hardware supervisor can still drop the load switch, producing a cutoff. Reading trials begin at DC, so check cold insertion separately. `demand_uC` is the requested radio charge, including demand after failure. Finite traces include changes in capacitor charge. Do not use their average current as a lifetime estimate.

## USB and cell protection

**USB remains a common limit.** In all seven designs, the battery-free minimum with 12 mA wired demand was 2.378 V nominal and 2.277 V with higher losses. At 16 mA the values were 2.174 and 2.072 V. The wired flag checks only the 2.30 V supply threshold from 801 to 1,499 ms. Check enumeration, attachment current and cable removal separately. The [earlier staged USB experiment](../../architecture/wired/README.md) requires an additional switch and failed its stuck-on test.

**Count every path back to the cell.** The [fault study](protection.py) raises VBUS to 5.25 V and the regulator target to 3.393 V. It exercises a 1.8 V weak source, 3 V source, reversed and missing cells, contact insertion on USB, failed components and a voltage-sense input driven high through 10 Ω. The last case forces an unintended output mode at the ADC pin. It is a fault injection, never a firmware setting. The model omits negative-input clamp behavior and actual leakage over temperature.

In [faults.csv](faults.csv), the gross return through the power path is reconstructed at the battery terminal from cell current and divider current. The weak revC example shows roughly 10 nA returning through the blocking diode even though local consumption leaves zero positive net battery current. Driving the ADC input high gives about 357 nA net into the cell during the wired window. Shorting the diode instead gives a peak of 2.86 mA. In [rails.csv](rails.csv), the gross return probe is at the shared reservoir end, so it can also include converter output or local capacitor current. For a reversed cell the signed terminal convention no longer represents charging. The negative terminal and ADC voltages themselves flag a hazard. All converter reverse-path results are inconclusive because the behavioral current sources omit internal paths.

**Apply the exact cell maker’s restrictions.** The [arithmetic checks](limits.csv) use a shorted blocker, zero cell impedance, −1% resistor tolerance and differential voltages of 3.393 V, 3.5 V and 5.5 V. The 7 V column models reversed discharge under additional faults. Remaining series diodes need separate qualification. The [BAS70 data sheet](https://assets.nexperia.com/documents/data-sheet/BAS70.pdf#page=3) gives 100 nA at 50 V and 25 °C. Neither that point nor ngspice extrapolation establishes actual leakage.

- [Panasonic North America, page 2](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604#page=2) gives 5 mA for CR2032 while [Panasonic Europe, pages 30–31](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) lists 10 mA. The 390 Ω reference yields 8.79 mA under the regulator fault, exceeding the stricter value. The 750 Ω alternative limits a 3.5 V differential to 4.71 mA but reaches 7.41 mA under the 5.5 V bypass stress. Check fault applicability with the manufacturer before selecting parts.
- Both Panasonic references give 30 mA for CR2450. [Renata’s guide, printed pages 47–48](https://www.renata.com/en/downloadfile/designers-guide-2026/?fileid=d3b56b06ac44be5f5234865809#page=48) lists 25 mA for CR2450N and 10 mA for CR2032 MFR. The 226 Ω option gives 24.58 mA at 5.5 V and dissipates 135 mW, exceeding the [existing 100 mW resistor rating](../../parts.csv) if sustained. **This option cannot be assumed suitable for CR2032.** The North American table flags CR2477 for technician replacement, and Renata marks CR2477N ineligible for user replacement. Treat these as exclusions for the named parts under that guidance.
- Renata allows two independently suitable blockers in series with polarity assurance. [Its leakage allowance](https://www.renata.com/en/downloadfile/designers-guide-2026/?fileid=d3b56b06ac44be5f5234865809#page=34) uses 1% of nominal capacity, versus 3% in the Panasonic references. Table limits for 183 days and five years express those budgets as constant currents. They do not authorize any charging function. No equivalent approval is inferred for another brand, high-drain cell or integrated switch. Do not connect an actual battery until the electrical and mechanical safeguards have been independently verified.

## Reproduce

From the checkout root with [validation dependencies](../../../validation/README.md) and ngspice installed, run the following. The final command alone checks the saved evidence without rerunning simulations. Use a fresh run after editing the code.

```sh
PY=validation/.venv/bin/python
$PY -B pcb/single-cell/power/trials.py
$PY -B pcb/single-cell/power/protection.py
$PY -B pcb/single-cell/power/sensitivity.py
$PY -B pcb/single-cell/power/summarize.py
$PY -B pcb/single-cell/power/check.py
```

Decks and logs go to `var/single-cell/power/NNNN/` using the CSV ID. To reproduce one trace, run `ngspice -b -r trace.raw run.cir` from its directory. Set `KEEP_SPICE_TRACES=1` to retain all raw files. The main sweep accepts `--jobs N` and `--reuse` to resume an interrupted run with unchanged code.

[check.py](check.py) regenerates 2,625 deck hashes and 224 arithmetic bounds. Six controls agree with the [independent revision C check](../../../validation/evidence/radio-check.csv) within 1 mV. Reducing the timestep limit from 320 to 40 µs across 56 selected cases changed the rail floor by at most 0.307 mV with no change in classifications. These checks verify numerical consistency, not physical accuracy.
