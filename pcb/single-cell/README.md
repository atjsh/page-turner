# Can Page Turner run for six months on one coin cell?

**One ordinary CR2032 is worth testing first. Keep fabrication on hold.** With two hours of reading and 100 turns a day, the model needs **84–92 mAh** over 183 days when the reader starts at 30 ms, changes to 90 ms and skips no events. Two CR2032 discharge curves give roughly 200–205 mAh before the modeled wake limit. With a faster start the device can shut down while the battery still holds much of its charge.

The most useful next test is the **first six seconds of a reconnect** on a partly depleted source. No circuit passed all of the startup, protection and wired-power checks. The study keeps the [existing hardware](../README.md) and [shipping firmware sources](../../firmware/README.md) unchanged. No trial board was routed, ordered or flashed.

[Replacement sequence](fit/service.pdf) · [Bodies at the same scale](fit/views.pdf) · [Power](power/README.md) · [Firmware](firmware/README.md) · [Fit checks](fit/README.md) · [Costs](costs.md) · [Method and reruns](method.md) · [Approved plan](../single-cell-plan.md)

## What changes for the reader

Keep the nRF52840, dished mechanical keys, recessed perimeter band, port and slider sides. Request **90–120 ms**, up to nine idle skips and a six-second link timeout. On battery, sleep after 15 minutes without a press, even if still connected. A press at 14 minutes turns a page and restarts the timer. After sleep, either key wakes the device. **Release it and press again once connected** to turn the page. A held wake key or a press captured too early must never produce a delayed turn.

The [trial firmware](firmware/README.md#sleep-wake-and-low-voltage) keeps normal sleep separate from low-voltage shutdown. A depleted device disables key wake. USB power inhibits the inactivity timer. The five ARM builds and host checks cover these paths. Actual shutdown, settings retention, USB operation and wake under load still need hardware tests.

## Sleep provides the biggest saving

Each column uses the same two hours and 100 successful page turns. One session adds one wake and 15 minutes of waiting. Four sessions add four wakes and an hour of waiting. The continuously connected control never sleeps. This comparison assumes full radio activity during reading and shorter events during waiting, without skipped events. The requested interval ranges appear in the [firmware table](firmware/README.md#five-arm-builds).

| Revision C supply, reference losses | One session, mAh for 183 days | Four sessions, mAh for 183 days | Largest simulated press / release delay on an accepting link |
| --- | ---: | ---: | ---: |
| 45 ms, always connected | 610.2 | 610.2 | 55.6 / 56.1 ms |
| 45 ms with sleep | 129.2 | 145.9 | Same awake timing |
| **90 ms with sleep** | **83.7** | **92.4** | **112.4 / 112.8 ms** |
| 150 ms with sleep, 6 or 9 skips requested | 65.5 | 71.0 | 175.6 / 176.1 ms |

The charge comparison uses the shortest requested intervals. The accepting simulated readers granted the longest. Delays start at the debounced software event and exclude display refresh. **All 12 virtual links delivered all 102 intended taps**, including 100 at five taps per second. The tests also verified the Bluetooth battery level read and two notifications with injected measurements. Actual skip counts, current and battery calibration remain unknown.

At 90 ms the reference model averages 19.1 or 21.0 µA. With nine skips actually used between turns and a 120 ms grant, the charge requirement falls to 40.2 or 41.5 mAh. Conversely, with 100 Ω source resistance, smaller effective capacitors and higher leakage it rises to 504.6 or 514.6 mAh. The full-day background current alone needs to stay below about 32.8 µA in the four-session reference case, holding the other loads and available charge constant. Its modeled value is 8.34 µA.

## Why the first seconds matter

The simulated reader granted a slower interval **5.05–5.40 seconds after reconnect**. A refusing reader kept 7.5 ms throughout the trial. The requested timing cannot protect those first seconds. The following [continuous simulations](wakes.csv) start asleep, wake, advertise, connect and then turn pages without resetting the capacitors. All use 45 Ω. The 2.300 V warning applies during every phase.

| Source | Initial traffic | Subsequent interval | Minimum while connecting | Minimum after transition | Outcome |
| --- | --- | ---: | ---: | ---: | --- |
| 2.90 V | 30 ms, short events | 90 ms | 2.530 V | 2.521 V | Above warning |
| 2.90 V | 50 ms, long events | 120 ms | 2.505 V | 2.505 V | Above warning |
| 2.90 V | 15 ms, long events | 90 ms | 2.256 V | 2.256 V | Fails while connecting |
| 2.90 V | 7.5 ms, short events | 90 ms | 2.259 V | 2.251 V | Fails before slower timing |
| 2.90 V | 7.5 ms drop, advertise again, 30 ms retry | 90 ms | 2.245 V | 2.521 V | Fails during retry sequence |
| 2.95 V | 7.5 ms, short events | 7.5 ms | 2.309 V | 2.292 V | First full tap fails |

For a [Panasonic CR2032](https://energy.panasonic.com/content/dam/panasonic-energy/master/pdf/en/datasheet/lithium/CR2032_Datasheet_EN.pdf), the 30 → 90 ms example gives **424–437 days of modeled charge for one session and 384–396 for four**. The range reserves 0–50 mV. At 7.5 → 90 ms, only 59.3 mAh is credited, at most **129 and 117 days**. The extra reserve leaves no supported range in that case. These are charge estimates from a loaded discharge plot, without aging or a measured pulse model. They cannot predict a replacement date.

In the retry case the extra traffic costs only 0.19 mAh over 183 days with four sessions. The closely spaced events still push the rail below warning. Later recovery cannot undo a shutdown.

Sustained 7.5 ms operation is an optional stress case. A short initial link is a separate risk even for a reader that accepts the slower interval. Exclude reader and timing combinations that fail the initial sequence until a measured trace shows otherwise.

## Replacement through the whole base

![Full-base replacement with the keys and electronics left in place](fit/replacement.png)

**No battery hatch.** Switch off and unplug, loosen two Phillips screws, lift the full plate with feet, supports and pad attached, replace the cell according to the internal polarity mark, then refit the plate. Keep ordinary screws for the first test. The proposed captive screws stay with the base, but bind after two turns if loosened while the plate stays seated. They need more free travel or coordinated lifting. The insulation stays over the solder joints. A folded pull strip would let the owner lift the cell without touching the springs. Its anchor, grip, clearance during actual lifting and retention after repeated swaps still need testing.

| Size | Body W × D × H with feet, mm | Decision for a replacement trial |
| --- | --- | --- |
| **CR2032** | **44 × 37.5 × 20.8** | First choice. Adds 1 mm of depth to improve clearance. Individual Panasonic and Energizer packs found. |
| CR1632 or CR2025 | 44 × 37.5 × 20.8 | Both can cover the 90 ms reference charge budget. Less reserve and no body reduction in these layouts. The thinner cell needs revised stops. |
| CR2050B2 | 44 × 37.5 × 22.8 | More capacity at 20 mm diameter. No verified individual retail pack without tabs. |
| CR2430 or **CR2450** | 44 × 42.5 × 22.8 | CR2450 is the fallback. Two retail brands, more charge, larger body, less finger access and PCB changes. CR2430 gives less charge in the same tested envelope. |
| CR2477 | 44 × 42.5 × 25.8 | Tallest. The cited [maker guidance](power/README.md#usb-and-cell-protection) restricts owner replacement for the evaluated parts. |
| CR2032R or CR2450R | Same envelope as the corresponding standard cell | Specialty high-drain parts. No verified interchangeable pair of common bare retail brands. |

The [retail survey](prices.csv) and [discharge data](cells.csv) are separate. A listed retail brand still needs approval for the exact electrical path. All four catalog holders interfered with existing components at all 24 rotations each. Retain the separate contacts for the next test. The 9 mm grip gauges cleared 21 of 36 angles on the CR2032 and 10 on the CR2450. Neither cleared 12 mm. A grooved pressure pad with a 0.05 mm strip passed 576 sampled stacks per size. The plain pad missed two CR2032 cases. With the undersize gauge the positive rim spring would need 1.264 mm of travel across the CR2032 stops before preload. Check continuity at both extremes. CAD cannot certify child resistance or retention. Use the [CPSC guidance](https://www.cpsc.gov/Business--Manufacturing/Business-Education/Business-Guidance/Button-Cell-and-Coin-Battery) when planning physical tests.

## What would justify changing the circuit?

- **Keep the existing circuit as the control.** Its 390 Ω path exceeds the stricter cited CR2032 fault limit in one calculation. Increasing to 750 Ω restricts capacitor refill. The two-diode path loses more voltage and has high inrush. See the [seven circuit comparisons](power/README.md#paths-under-test).
- **The active blocker is marginal on the fast start.** It gives 186 days for four sessions on the Panasonic CR2032 curve with no reserve, falling to 19 days with another 50 mV. A reversed cell also threatens its input.
- **If fast starts are unavoidable, test the CR2450 option next.** With a 226 Ω path and the 7.5 → 90 ms load, both example curves cover 93.0 mAh for four sessions, even with the voltage reserve. The path is specific to selected cells. A modeled fault exceeds the existing resistor’s power rating. The revised contact, regulator location, board outline and copper require review. The converter alternatives add seven placements, and input voltage and reverse paths remain unresolved.
- **All seven share the USB problem.** With no battery and a 12 mA load the rail held 2.378 V nominally and fell to 2.277 V with higher losses. There is no charging function. Reverse current, including via the sensing network and under faults, still requires verification. See the [USB tests](power/README.md#usb-and-cell-protection).

## What the three keyboard references contribute

The [reference survey](../single-cell-plan.md#what-the-keyboard-designs-show) links the original product, discussion and author posts. Each of the three wireless configurations uses rechargeable power. No reference design files were copied.

- The upstream [Sweep design](https://github.com/davidphilipbarr/Sweep) publishes a [Solderpad Hardware License 2.1](https://github.com/davidphilipbarr/Sweep/blob/main/LICENSE). The retail controller and its rechargeable battery are separate from the switch board.
- [BLe Chiffre](https://github.com/tominabox1/BLe-Chiffre) publishes KiCad files and a parts list under MIT with a separate ZMK configuration. Its onboard charger rules out our primary cells.
- [Kretsträd](https://github.com/wj-zhe/Kretstrad) publishes case and PCB folders. No top-level license was visible in the reviewed tree. Treat its split-board runtime as a workload comparison.

For primary cells, [μ’con](https://github.com/tadakado/mucon) illustrates a small CR2032 remote and [Trident40](https://booth.pm/en/items/9203688) a wired and wireless CR2450 design. The useful lesson from the [Trident40 firmware](https://github.com/darakuneko/keyboard/blob/271529a86bd6c870518143bf7d48cc9d910b023f/wireless/keyboards/trident40_wireless/ble/trident40_ble/ble.cpp#L151-L226) is to log what the reader grants. None of these projects establishes safe USB isolation or six months in Page Turner.

## Smallest next test

1. On an instrumented development setup with a current-limited cell emulator, capture current, cell terminal voltage, VDD, requested and granted Bluetooth timing, warning and HID events from wake through the first turn. Start with 3.0 V / 20 Ω and 2.90 V / 45 Ω. Compare 7.5, 15, 30 and 50 ms starts, first pairing, bonded reconnect, retries and refusal. Verify the initial supply check, no crossing of 2.30 V, one turn per fresh press and no restart loop.
2. Measure the complete sleeping current and repeat the two daily budgets with real traces. Test USB alone at 12 and 16 mA and measure both directions at the emulated cell terminals during attach, loss and fault conditions. Resolve the component limits before using a real primary cell.
3. Separately test the full base and captive closure with inert thickness gauges, then repeated swaps, drop and retention tests. Check polarity prevention, removal without tools near the board, key travel, saved settings and reconnection. Only then select the cell, close the circuitry and route a board.

The [software checks and inputs](method.md) are ready for reruns. The two-layer and four-layer figures are [planning comparisons](costs.md). No manufacturing approval follows from these results.
