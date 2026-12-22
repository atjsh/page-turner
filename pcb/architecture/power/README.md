# Supply and service study

**No option clears the full 7.5 ms and primary-cell protection requirements.** The first combination worth measuring is an ISP2053-AX with two independently protected CR2032 branches, both required for Bluetooth. Its 4.7 mA event estimate clears the lossy 390 Ω test but an additional 3 mA of logic activity breaks it. At 750 Ω per branch even the 4.7 mA estimate fails that corner. The applicable fault limit remains unresolved. No routing or manufacturing approval follows from these estimates.

The [follow-up simulations](../supply/README.md) test lower-loss paths, cell mismatch and bursts after sustained traffic. See the [two-input firmware trial](../dual/README.md) for the required-pair policy on the nRF5340.

## Reproduce the results

From the checkout root with ngspice on PATH and the [validation](../../../validation/) Python environment available, run

```sh
validation/.venv/bin/python -B pcb/architecture/power/transient.py
validation/.venv/bin/python -B pcb/architecture/power/sweep.py
validation/.venv/bin/python -B pcb/architecture/power/faults.py
validation/.venv/bin/python -B pcb/architecture/power/caps.py
cc -std=c11 -Wall -Wextra -Werror pcb/architecture/power/policy.c -o var/architecture/policy
var/architecture/policy > pcb/architecture/power/policy.csv
```

[transient.py](transient.py) uses the existing [deck generator](../../power.py) and [circuit](../../power.cir) read-only. It writes complete inputs, logs and traces under `var/architecture/power/case-NNN` in zero-based [CSV order](transient.csv), including an unchanged control. It rejects aborted or short simulations and checks the deck hash and minimum against [032-radio](../../../validation/evidence/power.csv). [sweep.py](sweep.py) independently checks the sustained trough and compares the numerical buck model at two step sizes. [faults.py](faults.py) produces short-circuit bounds. The programs test reproducibility. A successful run includes adverse outcomes.

## Same traffic, different radios

The [135 ngspice cases](transient.csv) include two seconds of 1.5 ms pulses with 3 µs linear edges from 5 ms at a 7.5 ms period. All module tests apply the same Rev C reservoir, switch, idle load and supervisor circuit as a common fixture. The extra branch has its own protection and sensing. An absent slot has 1 TΩ source resistance. The unchanged control reproduced **2.063904 V**. All table values are simulated VDD minima for 3.0 V, 20 Ω cells. Each dual column gives nominal / lossy results.

| Candidate | TX / RX reference, mA | Event proxy, mA | Supply floor / warning, V | Single 390 Ω, nominal | Dual 390 Ω | Dual 750 Ω |
|---|---:|---:|---:|---:|---:|---:|
| [ISP1807-LR](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf) | 6.4 / 6.26 | 7.0 | 1.7 / 2.3 | 2.064 | 2.376 / 2.257 | 2.122 / 2.002 |
| [ISP1907-HT](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1907/isp_ble_DS1907.pdf) | 6.1 / 6.0 | 6.7 | 1.7 / 2.3 | 2.090 | 2.390 / 2.272 | 2.147 / 2.027 |
| [ISP2053-AX](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf) | 4.1 / 3.7 | 4.7 | 1.7 / 2.3 | 2.269 | 2.485 / 2.373 | 2.315 / 2.201 |
| [STM32WB5MMG](https://www.st.com/resource/en/datasheet/stm32wb5mmg.pdf) | [5.2 / 4.5, chip only](https://www.st.com/resource/en/datasheet/stm32wb35cc.pdf) | 5.8 | 1.71 / 2.3 | 2.170 | 2.432 / 2.317 | 2.222 / 2.105 |
| [DA14695MOD](https://www.renesas.com/en/document/dst/da14695-module-datasheet#page=19) | 5.8 / 4.9 | 6.4 | 2.4 / 2.6 proposed | 2.117 | 2.404 / 2.287 | 2.172 / 2.053 |

The Nordic references use 3 V, DC/DC enabled, normal supply mode, 0 dBm TX and 1 Mbps RX. ST's module current is unknown. The Renesas module figures use 3 V, 32 MHz clock, CPU idle, flash off and DC/DC enabled. Use its module table over the [product listing](https://www.renesas.com/en/products/da14695mod) for this comparison. A Rev C warning at 2.3 V is already below its specified floor. The 2.6 V screen would need an earlier supervisor and validated shutdown path. Exclude Renesas until its integrated charger is physically isolated in all power, boot and fault states. ST also needs independent verification of its USB supply. The stated operating floors do not cover flash writes, USB or other peripheral requirements.

**Full-system currents are unknown.** The proxy adds 0.6 mA to the larger TX/RX number to preserve Rev C's 7 mA stimulus. It assumes no radio power increase, little CPU overlap and no incremental activity outside the event beyond the modeled idle load. [direct.csv](direct.csv) also covers 0.753 and 3.003 ms equal-charge rectangles and an extra 3 mA during the 1.503 ms event. These are sensitivities. They do not bound all possible firmware behavior. For scale, the ISP2053 datasheet lists 3.6 mA application CPU at 64 MHz and 2.4 mA network CPU. Simultaneous CPU, TX, flash and key scanning need a trace. ISP1807 at +8 dBm alone reaches 16.4 mA. Three 16 mA, 5 ms bursts every 10 ms starting at 5 ms pull the lossy matched 390 Ω pair to 2.080 V.

### What would change the decision

The 7 mA proxy requires 10.521 µC every 7.5 ms, or 1.403 mA before idle draw. Larger capacitors only address ripple. For the ISP2053 proxy the threshold most useful on the bench is the **charge per complete event**, including wake, both processors, retries, scanning, ADC and any deferred work. [budgets.csv](budgets.csv) gives amplitude, width and host-interval boundaries at 3.0, 2.9 and 2.7 V. For 3.0 V / 20 Ω and 2.3 V warning the conservative 1.503 ms current boundaries are

| Supply | Nominal | Lossy | Lossy with high dark drain |
|---|---:|---:|---:|
| Single 390 Ω | 4.28 mA | 3.04 mA | 2.58 mA |
| Single 750 Ω | 2.41 mA | 1.76 mA | 1.30 mA |
| Dual 390 Ω | 8.34 mA | 5.82 mA | 5.38 mA |
| Dual 750 Ω | 4.78 mA | 3.47 mA | 3.01 mA |

Thus a measured ISP2053 4.7 mA rectangle shorter than about **0.82 ms** on one 390 Ω path or **0.96 ms** on two 750 Ω paths would warrant retesting the high-drain corner. At 7.7 mA for 1.503 ms the lossy dual 390 Ω steady trough is bracketed by 2.202–2.237 V. Requesting a longer host interval offers no guarantee. The [firmware](../../../firmware/README.md#low-power-limits) asks for 45–60 ms but the central decides.

The independent calculation uses equal matched branches. Solve average demand divided by branch count, include the 4.15 MΩ ADC load on each terminal, and subtract series loss and the Shockley diode drop. The resulting SOURCE voltage lies between the periodic trough and crest since charging current is monotonic in voltage. Subtract the peak pass loss for the upper trough bound, then a full pulse discharge `I × t / C` with no recharge for the lower bound. Values below cutoff describe unsustainable demand only. The actual supervisor can disconnect and restart. All 27 continuously enabled radio comparisons above 1.8 V fall inside this bracket with a 4 mV allowance for finite time and the static-load approximation.

Nominal / lossy use the Rev C diode parameters (10 nA, 1.12, 5 Ω / 1 nA, 1.23, 9 Ω), 0.25 / 0.5 Ω pass, six effective 100 / 55 µF capacitors plus 1.2 µF, and nominal / +1% protection resistance. The analytic idle drain is 7.5 µA or 103.2 µA for the leaky sensitivity. These diode and leakage corners are hypothetical. In [direct.csv](direct.csv), `restart_OC_est_V` estimates the equal-cell voltage needed to meet 2.65 V terminal startup, 2.643 V upper supervisor threshold at idle, 2.50 V mean running terminal and the loaded lower rail bound. It excludes contact bounce, ADC error and startup current. For the dual 390 Ω ISP2053 proxy it rises from 2.822 V nominal to 2.940 V lossy and 3.010 V with high leakage. Even favorable running results can strand capacity.

### Could fewer reservoirs simplify assembly?

[66 additional ngspice runs](caps.csv) generated by [caps.py](caps.py) change only the number of bulk capacitors, preserving the resistors, blocking paths and warning limits. Input decks start at case 1000 under the same temporary directory. Matched 3 V / 20 Ω cells with two 390 Ω branches give these results.

| Bulk placements | Nominal time to 2.4 V on insertion | Lossy 4.7 mA at 7.5 ms | Lossy 7 mA at 7.5 ms | Three 16 mA bursts, lossy | Ideal hold after warning at 16 mA |
|---|---:|---:|---:|---|---:|
| 6 | 332 ms | 2.373 V | 2.257 V | 2.080 V, warning | 5.23 ms |
| 4 | 224 ms | 2.369 V | 2.251 V | Hardware cutoff | 3.49 ms |
| 3 | 170 ms | 2.364 V | 2.245 V | Hardware cutoff | 2.62 ms |

The calculated hold window assumes no recharge, 55 µF effective per part, and the 2.04633 V upper falling threshold. Reducing count saves two or three 1206 placements and may free local height, but gives up substantial time to shut down. Even six fail the burst warning test. Keep all six for clearance studies until measured burst current, DC bias, ESR and shutdown timing support removal. Fewer parts do not improve the USB steady-state floor.

## Modes, sensing and faults

Each independent path uses its own R3 and [BAS70](https://assets.nexperia.com/documents/data-sheet/BAS70.pdf) feeding common SOURCE. Replicate the two 2 MΩ, two 300 kΩ and 10 nF ADC network upstream of selection. This adds seven placements plus contacts, a test point and a second analog input. Never directly parallel the cells. No model grants credit for firmware mitigating a failed blocking device.

- **Required pair.** At 7 mA, 390 Ω and 45 Ω ESR in each cell, equal 3.0 V sources reach 2.358 V. Reducing B to 2.95 / 2.90 V gives 2.333 / 2.308 V, B terminal minima 2.920 / 2.872 V, and final 75 ms sharing A/B of 0.757/0.653 and 0.809/0.601 mA. Lossy minima fall to 2.215 / 2.190 V. Two 2.7 V sources still show 2.668 V terminals but only 2.058 V VDD. One 2.50 V weak cell reaches 2.489 V beside a healthy cell. Disallow BLE if either slot fails startup or operating limits. The analog rail alone cannot enforce this.
- **Either slot.** Insertion into A or B alone reaches 2.4 V at about 657 ms versus 332 ms matched. Each slot alone reaches 2.064 V in the control load, as does removing A from a matched pair. A reversed or exhausted second cell cannot rescue it. This mode fails at the one-cell endpoint. In unguarded lossy single-path tests the model cuts power three times and restarts twice in two seconds.
- **Active/reserve.** The swap fixture opens A at 500 ms and closes B after 5 ms using idealized 70 mΩ contacts downstream of the protection devices. With both cells healthy the new active path still falls to 2.064 V. Blind selection of an empty B cuts power. Require verified presence before change and a defined power-up selection from either slot. A manual break-before-make selector would add a switch and access feature. Automatic selection also needs independent control, quiescent draw and reverse-leakage qualification. Neither can credit simultaneous current.
- **Reporting and stop policy to implement.** Keep external power separate from [Bluetooth Battery Service](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BAS_v1.1/out/en/index-en.html). Use a calibrated limiting-cell estimate for required pairs, and a calibrated usable-charge estimate across valid slots for either/reserve. Retain per-slot state and unknown flags. An ordinary unipolar ADC cannot distinguish a reversed cell from an empty slot reliably. Require polarity keying, negative input protection and validated ADC fault behavior. The existing 1% divider error alone is about ±58 mV at 3 V, enough to hide 50 mV imbalance. On USB with no cells report absent / 0%, permit wired input, and inhibit battery startup when the cable leaves. Never rely on a final BLE message after removal. Recheck both raw channels and VDD before enabling the radio. On a warning, disable wake and radio, perform no new writes, and latch off until an explicit valid restart. The [calculated hold-up table](../../../validation/evidence/radio-guard.csv) gives only 5.23 ms at 16 mA and 330 µF before the upper falling corner. Verify warning latency, flash integrity, USB removal and restart suppression physically. No two-cell firmware is implied by these circuit tests.

### Expected host behavior

The [host-side specification](policy.c) reuses the [existing CR2032 curve](../../../firmware/coin.h) with ideal settled millivolts. It checks 100 voltage pairs per mode at startup, under USB, after unplugging and after a change from two full cells. It also injects a power warning and rail rebound. [Selected results](policy.csv) use −1 for no publication after shutdown. The tests describe the Battery Service value to request if a host can read it. No final message is assumed on power loss.

| Example with healthy VDD | Required | Either | Active/reserve |
| --- | --- | --- | --- |
| 3.0 V and 2.9 V | 50% | 75% | 75%, A active |
| A removed, B full | Latch off | 50%, B | 50%, transfer to B if eligible |
| USB, neither cell installed | Wired, 0% | Wired, 0% | Wired, 0% |
| Unplug with neither cell | Latch off | Latch off | Latch off |
| Battery warning followed by recovery | Stay off | Stay off | Stay off |

The required pair uses the lower slot estimate. The other two examples divide estimated available charge by the full capacity of two equal cells. This provisional choice keeps the percentage stable when an empty cell is removed. An invalid or reversed reading inhibits battery operation. A stop holds until an explicit new startup. These cases assume reliable independent polarity detection, ideal isolation and switching, and a valid USB rail. Actual ADC faults, switch transfer delay, unpowered inputs, warning latency, flash protection, host receipt and retention remain unverified. The model does not run on the device and gives no credit toward the 7.5 ms supply test.

### Regulated series alternative

[series.csv](series.csv) places one resistor per cell in series, then a 0.41 V blocking drop, a precharged 100 µF effective high-voltage input bank and a 3.1 V buck. A [TPS62745](https://www.ti.com/lit/ds/symlink/tps62745.pdf) illustrates 3.3–10 V input, selectable output and 400 nA typical quiescent current. Use properly derated high-voltage capacitors, an inductor, regulation capacitors, protected midpoint/pack monitoring and independent output blocking against USB. The 6.3 V Rev C bank is unsuitable across a possible 7 V input.

The input ODE supplies the pulse through a constant-power converter at assumed 70, 85 or 90% efficiency. Stop below 3.3 V. The positive high-voltage root of the average-power equation checks sustainability separately. At 85% and two 3 V / 20 Ω cells, two 750 Ω resistors allow 5.02 mW maximum. The 7 mA event requires 5.14 mW and crosses the input limit in 729 ms. The 4.7 mA case reaches 4.329 V minimum but at 7.7 mA stops at 466.5 ms. Two 390 Ω resistors improve the 7 mA minimum to 4.647 V with the same unresolved 10 mA condition.

These are input screens only. Output stability, post-blocker rail margin, USB arbitration, cold charge, converter startup cycling and shutdown are unproved. An absent cell opens the intended circuit. A reversed cell can cancel the other source or be driven backwards by its mate. Monitor each cell independently and inhibit draw before a weak cell reverses. A midpoint divider can bypass isolation or unbalance cells. A failed regulator can expose the radio to pack voltage, and a charged input bank or USB backfeed can drive the string through a shorted blocker. Require validated isolation, overvoltage protection and reverse-insertion controls before pursuing a series design.

### USB and primary-cell isolation

The nominal 4.75 / 5.25 V USB cases plug in at 20 ms, draw 12 mA from VDD for about 699 ms, disconnect at 1.5 s and request the same 7 mA radio sequence 5 ms later even when the new mode should be blocked. `wired_min_V` covers sustained wired demand. `min_V` for USB cases covers the post-unplug interval. With no cells at 4.75 V host, VDD crosses 2.4 V around 80 ms from simulation start, holds 2.378 V under the wired load and cuts off after removal. A or B alone falls to 2.064 V after removal. Both matched cells hold 2.376 V. The physical slider OFF cases leave VDD off. This says nothing about enumeration, keyboard reports, cable bounce, real inrush or reverse behavior of the LDO at low voltage.

**Wired operation has its own margin risk.** At a hypothetical 3.207 V regulator output, 47.47 Ω R6 and 0.5 Ω pass loss, no cells and the same 12 mA load, VDD reaches 2.277 V. A 39.39 Ω USB resistor probe improves this to 2.374 V but still reaches only 2.199 V at sustained 16 mA. This changes no cell protection. Check actual wired load, dissipation, startup, inrush and warning behavior before considering a USB change. Neither current is a measurement.

[Panasonic's North American guidance](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604#page=2) and its [European handbook, printed pages 28–31](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=15) call for protection against reverse charging, multicell consultation and joint replacement. The CR2032 / CR2025 references differ at **5 vs 10 mA**. Both list **4 mA** for CR1632. Confirm applicability to the exact cell and market before selecting values. Require joint replacement with matching cells even if the circuit tolerates one slot. The analyses do not authorize mixing old and new cells.

- [Fault bounds](faults.csv) use zero ESR, a shorted blocking diode and −1% resistors. At an assumed 3.5 V drive into a depleted 0 V cell the direct-path limits are 9.065 mA / 31.7 mW for 390 Ω and 4.714 mA / 16.5 mW for 750 Ω. Two resistors against a 7 V series input bank give the same current and dissipation per resistor. The assumed drive ceilings require confirmation, including transients.
- Reversal plus blocker failure can double differential voltage. The 390 Ω example then reaches 18.13 mA and 126.9 mW above the existing 100 mW rating. A 750 Ω path sees 9.43 mA and 66.0 mW. Reversed polarity changes the significance of the current direction. Treat these as electrical and thermal stress, separate from normal charging limits. A direct 5.5 V regulator bypass is an additional fault. Check pulse derating, enclosure temperature, cell polarity keying and accessible short paths. The simulated shorted B diode with USB and a correctly oriented 1.8 V cell already admits 2.43 mA at 390 Ω. The resistor limits this fault, it cannot prevent charging by itself.
- The manufacturer's cumulative 3% reverse-charge budget over an illustrative five years is about 154 nA per CR2032, 113 nA per CR2025 and 96 nA per CR1632. Include all diode, PCB, ADC, selector and programming paths over temperature. A GPIO stuck at 3.393 V toward a 1.8 V cell through 4 MΩ could drive about 398 nA. Validate pin states and leakage with the MCU powered, unpowered and faulted. In the CSV, positive current enters the modeled source's marked terminal. For a reversed source that direction corresponds to discharge. Net source current includes the divider and can mask diode leakage. Zero simulated positive charge does not prove isolation.

## Conditional replacement intervals

[Runtime scenarios](runtime.csv) use two hours of reading each day plus 100 page turns, each with two extra events, one minute of advertising daily, one minute of pairing per week and the remainder of the 22 hours in standby. Reading uses one 1.503 ms event at each host interval, pairing uses 7.5 ms intervals, advertising uses 3.003 ms per 100 ms and connected idle uses 0.753 ms per interval. No credit for peripheral latency. Light / high assumptions are 7.5 / 24 µA awake background, 5 / 12 µA physical OFF background plus 1 / 79.2 µA reservoir leakage and approximately 0.72 µA per cell divider. The high leakage illustrates extending the [capacitor insulation assumption](https://search.murata.co.jp/Ceramy/image/img/A01X/G101/ENG/GRM31CR60J227ME11-01A.pdf) as constant resistance at 3 V. Neither leakage point predicts installed behavior.

For example, before the dividers the light ISP2053 scenario at 30 ms averages 244 µA reading, 150 µA advertising, 950 µA pairing, 126 µA connected idle and 6 µA with the slider off. The [module data](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf) give 1.5 µA with RTC wake under one configuration. Actual complete-board sleep, emergency System OFF and shutdown transition currents are unknown. Characterize each mode, especially with residual power on a weak cell. The physical OFF scenario represents deliberate slider use.

At 30 ms, 390 Ω per branch and slider-off standby, the following **charge budgets in days** illustrate spending 25% of nominal capacity before cutoff with high drain through 75% with light drain. Those fractions are explicit scenarios because the loaded discharge curves are uncalibrated. A required pairing or startup failure can make usable service zero. A host that always requires 7.5 ms cannot use a 30 ms projection.

| Proxy | One CR2032 | Two matched CR2032 | 7.5 ms dual 390 Ω nominal and lossy |
|---|---:|---:|---|
| ISP1807-LR | 19–193 | 38–378 | Nominal only |
| ISP1907-HT | 19–200 | 38–391 | Nominal only |
| ISP2053-AX | 21–263 | 41–512 | Both, overlap fails |
| STM32WB5MMG | 20–224 | 40–438 | Both, chip data only |
| DA14695MOD | 20–207 | 39–406 | Neither |

The single-cell projections all fail the 7.5 ms pairing proxy even at nominal. The matched ISP2053 light budget falls from 512 to 102 days if connected idle replaces slider OFF, and to 27 days when both reading and connected idle use 7.5 ms intervals. Equal paths assume balanced use. Reserve assumes ideal sequential use with no added switch current. Series budgets divide rail energy by a hypothetical 4.5 V at 85% efficiency, accounting for 400 nA bias and two dividers. Series `input_screen` checks input only. No result demonstrates measured lifetime or establishes a longest-lived build.

[CR2032](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2032_Datasheet_EN.pdf) lists 225 mAh and 0.2 mA continuous drain, [CR2025](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2025_Datasheet_EN.pdf) 165 mAh and 0.2 mA, [CR1632](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR1632_Datasheet_EN.pdf) 140 mAh and 0.1 mA. These reference values do not guarantee delivery under pulses. Smaller-cell ESR test points, 40 / 80 Ω and 50 / 100 Ω respectively, are sensitivities pending cell-specific measurements. At 4.7 mA, 7.5 ms, nominal dual CR2025 with 750 Ω and 40 Ω ESR brackets 2.298–2.309 V. Dual CR1632 with 910 Ω and 50 Ω ESR brackets 2.217–2.229 V. Neither justifies a smaller-cell recommendation. Measure fresh, cold and aged cells with the full load profile before changing holder geometry.
