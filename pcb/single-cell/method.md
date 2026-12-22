# Reproducing the single-cell comparison

The [decision](README.md) combines four distinct sources of evidence. The Bluetooth simulator supplies connection timings and checks reports. A circuit model tests synthetic current pulses against voltage thresholds. Published discharge plots provide approximate charge at the last supported voltage. A separate CAD model checks access and clearances. None measures a live battery or reader.

## Run the checks

Use the [project validation environment](../../validation/README.md) in the full checkout, with assertions enabled. The following rebuilds the offline page from the saved data, verifies the review and writes a ZIP under `var/single-cell/`. It does not require a board or a network connection.

```sh
set -e
PY=validation/.venv/bin/python
S=pcb/single-cell
"$PY" -B "$S/report.py"
"$PY" -B "$S/check.py" --package
```

Open `var/single-cell/review.html` in a browser. The same page is at the top of `Page-Turner-single-cell-review.zip`. The archive includes study source, tables, drawings and notes. The shared project files and software dependencies for reruns stay in the checkout. The archive excludes firmware images and manufacturing files.

[check.py](check.py) verifies the archived power decks against regenerated inputs, failure classifications, negative controls, CAD invariants, firmware settings and timing evidence. It independently regenerates the daily, runtime and cost tables, checks time and charge totals, compares the HTML to the current data and checks local Markdown paths. Add `--spot` to repeat nine wake traces using ngspice. A saved-result check alone cannot detect every numerical or model error.

For a full rerun, first follow the [power](power/README.md#reproduce), [firmware](firmware/README.md#reproduce) and [CAD](fit/README.md#repeat-the-checks) instructions. Compare the firmware results with the checked snapshot before refreshing that file. Then run the following in the same shell.

```sh
"$PY" -B "$S/wakes.py" --jobs 4
"$PY" -B "$S/runtime.py"
"$PY" -B "$S/batch.py"
"$PY" -B "$S/report.py"
"$PY" -B "$S/check.py" --spot --package
validation/.venv/bin/ruff check "$S"
validation/.venv/bin/ruff format --check "$S"
```

The optional browser test uses Node, the Playwright package on the module search path and Chromium. Set `BROWSER_CHANNEL=chrome` to use installed Chrome. It checks 1,848 timing selections, 308 cost selections, embedded illustrations and overflow at three narrow widths with networking disabled.

```sh
node pcb/single-cell/browser-check.cjs var/single-cell/review.html
```

## Voltage before capacity

The [power sweep](power/README.md) includes 2,625 decks for isolated phases, sensitivities and faults, plus 224 arithmetic fault bounds. [wakes.py](wakes.py) adds 1,820 uninterrupted traces across seven circuit choices, two electrical conditions, 13 source voltages and ten link sequences. [Fourteen reruns](refined.csv) reduce the requested step from 350 to 50 µs. The largest change among the voltage checkpoints was 0.100 mV with unchanged classifications. The combined sweep contains 4,459 simulated decks, excluding repeat verification.

[Each trace](wakes.csv) uses a DC operating point with the switch on and reservoir charged. A 3 mA boot demand starts at 5 ms for 8.003 ms equivalent duration. The 20 ms sample checks both VDD and the divider. Ten advertisements start at 40 ms, 100 ms apart. They draw 7 mA for 3.003 ms each. The first connection starts at 1.050 s. After negotiation the simulator continues for three seconds. Short and long events draw 7 mA for 0.753 or 1.503 ms, including the charge of the ramps. These are hypotheses. The separate cold-insertion, USB and high-current burst checks remain necessary.

| [Scenario](links.py) | Initial connection | Following traffic for the charge model |
| --- | --- | --- |
| granted | 50 ms long events for 5.55 s | Longest requested interval, all permitted idle skips used |
| reading | 30 ms short events for 5.01 s | Shortest requested interval, all permitted idle skips used |
| noSkip | Same 30 ms start | Shortest interval, long events during reading, no skips |
| lossy | Same timing as noSkip | Higher loss and leakage, no skips |
| busy | 15 ms long events for 5.01 s | 90 ms, no skips |
| short | 7.5 ms short events for 5.1075 s | 90 ms, no skips |
| retry | 134 short events at 7.5 ms, ten new advertisements at 100 ms, then the 30 ms start | 90 ms, no skips |
| refused | 7.5 ms short events for 5.505 s | Same interval, short events between full HID taps, no skips |

Only the relaxed request has the last four diagnostic scenarios. In the voltage model, use full consecutive events during the three-second reading segment even for optimistic skip budgets. Refusal uses one full press and release immediately after the initial phase followed by short events. In the retry case the second advertising train starts one event interval after the last short pulse begins. Actual disconnect latency and advertising behavior can change the dip. The [Bluetooth results](firmware/results.json) bound the two simulated grants used here. No real host or waveform capture is implied.

[Wake classification](wakes.py) requires 2.40 V before wake and at the 20 ms check, at least 2.65 V reconstructed at that check, over 2.50 V at the cell terminal throughout, and VDD above 2.30 V for boot, advertising, negotiation and turns. A converter needs at least 1.80 V input. The first failing condition in the check order is recorded. The deck keeps demanding current after failure so a later recovery is visible. The continuous comparison does not replace the [independent input, supervisor and reverse-current checks](power/README.md#how-to-read-the-trials).

For each sequence descend from 3.100 to 2.650 V with 25–100 mV spacing. Stop on the first failure. Only credit the contiguous passing range from the top. The 45 Ω reference and 100 Ω stress assumptions apply to every size. The latter also changes component losses, effective capacitance and leakage. Neither is fitted to the internal resistance of an individual part. Showing every combination lets readers see sensitivities. It does not qualify an incompatible cell, holder or protective circuit.

## Compute charge for one day

[Daily budgets](daily.csv) use µAh at the battery. [runtime.py](runtime.py) counts 7,200 seconds of reading and 100 turns. Sleeping profiles add one boot, advertising, connection and a 900-second wait per session, plus the failed attempt where selected. Subtract all those times from 86,400 seconds. The continuously connected control has no boot or reconnect in a steady day. It spends the other 22 hours in connected idle. Its voltage limit still requires the separate wake sequence to pass before assigning capacity.

1. Charge for a pulse in µC equals mA times ms. Add 200 full events for 100 press/release pairs. Remove those opportunities from the time used to calculate background radio events. Model idle as short events separated by the selected period times one plus the number of skips. Fractional event counts describe average days.
2. Allow an extra 3 µA for awake work, 12 µA in stress, and 1.5 µC every two seconds for measurements while awake. These are charge allowances only. No extra ADC or CPU pulse was injected into the rail model beyond the specified startup and radio loads. Measure their peak overlap before relying on a small margin.
3. Multiply those incremental loads by 3 V divided by 80% of the lowest modeled converter input when a converter is present. Divide µC by 3,600 to obtain µAh. Add the highest quiescent **battery** current over the passing range for all 24 hours. This includes the static circuit and its 600 kΩ load. No second converter adjustment is applied to that measured model current. Stress adds 95.7 µA at the modeled load. Physical slider-off current and System OFF current are different.
4. Multiply the daily sum by 183 and divide by 1,000 to obtain mAh needed. The background ceiling holds incremental demand constant and solves the same equation for the largest affordable always-on current. A negative value means even zero background would miss the target. A sequence without a passing voltage range receives no runtime credit.

## Estimate usable charge

[The 11 curve inputs](cells.csv) include source URLs and approximate, hand-read hours and millivolts from manufacturers’ room-temperature **loaded** discharge plots. The tests differ. For example, the [Panasonic CR2032](https://energy.panasonic.com/content/dam/panasonic-energy/master/pdf/en/datasheet/lithium/CR2032_Datasheet_EN.pdf) uses 15 kΩ at 20 °C and the [Energizer CR2032](https://energizer.com/wp-content/uploads/2024/09/cr2032.pdf) uses 15 kΩ at 21 °C. The [Panasonic CR2477](https://energy.panasonic.com/content/dam/panasonic-energy/master/pdf/en/datasheet/lithium/CR2477_Datasheet_EN.pdf) curve starts around 2.65 V under 2.7 kΩ. A zero for that curve can simply mean the published test never enters our supported window.

Integrate V/R by trapezoids until the **first** downward crossing of the last supported source voltage. Interpolate the crossing time, ignore any subsequent recovery, never extrapolate past the last knot and cap the result at rated capacity. Repeat with another 50 mV reserved. The explicit series loss on top of the loaded curve can count some voltage drop twice. That choice tends to reduce credited charge. Other effects, including cold, calendar aging, repeated current pulses, contact wear and part variation, can reduce it further. High-drain types use their own plots with the same sensitivity grid. A pulse advantage requires actual impedance measurements.

[Runtime comparisons](runtime.csv) divide usable µAh by daily µAh. A row marked **budget** covers 183 days even with the added reserve. **Sensitive** covers it only without that reserve. **Short** misses it, and **no window** means the model assigned no usable capacity. Check both schedules and each brand separately. A range based on 50 mV is a sensitivity test, with no statistical confidence attached.
