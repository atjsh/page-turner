# One replaceable coin cell for Page Turner

Aim for **six months between battery changes** on one replaceable coin cell while preserving the Page Turner’s signature design. Among reliable options that meet this goal, **choose the one that makes the battery easiest to find and replace**.

## In scope

- Consider all suitable non-rechargeable coin cells, including CR2032, CR2450 and CR2477. Compare pulse performance, usable capacity, availability, holder size and battery access. Keep the CR2032 as the reference.
- Prefer widely sold cells and standard holders. Keep the [screw-secured bottom plate](refinement-plan.md#L75) in one piece, with **no separate battery hatch**. Give replacement convenience priority over the smallest possible shell or the lowest parts cost.
- Trace the [KeebMaker Ferris Sweep](https://keebmaker.com/products/ferris-sweep), [Geekhack discussion](https://geekhack.org/index.php?topic=111207.0) and [Reddit post](https://www.reddit.com/r/olkb/s/CzcJwMWLAX) to public designs where available. Check which battery powers each controller and which parts of the design are open.
- Compare their radio activity, battery protection and USB power paths with the [earlier single-cell results](architecture/README.md#power-and-firmware-decide-whether-to-route). Explain what could prevent a missed page turn or an unexpected shutdown.
- Favor long Bluetooth intervals to save power during reading. Sustained 7.5 ms traffic is a stress test. Passing it is optional for a design that works reliably at the supported timings.
- Enter deep sleep after 15 minutes without a keypress on battery, even if the reader is still connected. The first press wakes the device. A fresh press after reconnection turns the page.
- Keep wired USB-C operation without charging the cell, Bluetooth battery reporting and clean shutdown.
- Preserve the dished keycaps, recessed shell band, mechanical switch type and port and slider positions. Allow small changes in dimensions.
- Favor simple boards for prototypes and small batches. Prefer two layers, allow four and account for hand assembly.
- Identify what software can verify before fabrication and which claims still need measurements.

## Changing the battery

**Remove the full base as one piece.** Preserve the continuous underside and the existing exterior. The [current base](../cad/verification.md#L49-L54) comes off with two small Phillips screws. It carries the feet, the battery pressure pad and four fitted supports for the PCB.

![Proposed battery swap with the entire bottom plate removed and both screws retained](single-cell/access.png)

**Proposed access trial.** Compare the current screws with two captive Phillips screws that stay with the full plate when loosened. Keep supports and pads attached and insulation fixed over the solder joints. Try standard holders and the current contacts, checking that fingers can lift out the cell without prying against the PCB. The [concept sketch](single-cell/access.svg) uses a CR2032 as an example. The holder and captive screws still need fit and retention checks.

**What a successful swap looks like.** Switch off, unplug USB, loosen both screws and lift off the full base. Lift out the cell, match the new cell to the polarity mark inside and refit the base. The user should never need to realign insulation, adjust a support or handle a loose spring. On restart, the paired reader and key assignments should still work.

Evaluate each option with the same list of checks.

- Confirm replacement cells are sold individually without welded tabs. Compare at least two readily available brands where possible. Identify any design that depends on a particular brand or high-drain version.
- Count tools, loose parts and steps. Check finger access, removal clearance, polarity, screw access and whether the holder retains the cell at both thickness limits.
- Check the holder and closure after repeated swaps. Use [CPSC coin-cell guidance](https://www.cpsc.gov/Business--Manufacturing/Business-Education/Business-Guidance/Button-Cell-and-Coin-Battery) as a safety reference. Secure access and physical tests for accidental release remain necessary. A CAD fit check alone cannot establish compliance.

## What the keyboard designs show

**One replaceable cell looks feasible.** The [Trident40 Wireless kit](https://booth.pm/en/items/9203688) combines one CR2450, wired USB-C, Bluetooth and host battery reporting. Its [controller configuration](https://github.com/darakuneko/keyboard/blob/271529a86bd6c870518143bf7d48cc9d910b023f/qmk/trident40_wireless/config.h#L17-L31) describes a voltage booster. Its [radio firmware](https://github.com/darakuneko/keyboard/blob/271529a86bd6c870518143bf7d48cc9d910b023f/wireless/keyboards/trident40_wireless/ble/trident40_ble/ble.cpp#L151-L226) tries several timing requests and checks what the host accepts. Its two processors and power circuit differ from ours. Its published behavior leaves cell isolation and performance under our heaviest load unverified.

| Reference | Evidence | Lesson for Page Turner |
| --- | --- | --- |
| [KeebMaker Sweep](https://keebmaker.com/products/ferris-sweep) | The Bluetooth version charges over USB-C. KeebMaker recommends a [3.7 V rechargeable battery](https://keebmaker.com/collections/micro-controllers/products/wireless-controller-battery) for each wireless controller. | Separate the [open switch board](https://github.com/davidphilipbarr/Sweep) from the controller that supplies power. |
| [BLe Chiffre](https://geekhack.org/index.php?topic=111207.0) | The [board files and parts list](https://github.com/tominabox1/BLe-Chiffre) include an MCP73831 charger and explicitly exclude primary cells. | Compact packaging is relevant. Its charger is incompatible with our cell. |
| [Kretsträd](https://github.com/wj-zhe/Kretstrad) | The [author](https://www.reddit.com/r/olkb/comments/whqcsr/kretstrad_a_seeeduino_xiao_ble_based_34_keys/) reports different runtimes for the two halves using rechargeable LIR2032 cells. | Compare the half talking to the host. A lighter workload can make the other half last longer. |
| [Lütt un Lütt](https://github.com/weteor/LuttUnLutt) | Open hardware for a Bluetooth split keyboard powered by CR2032 cells. | Useful precedent for a primary cell at each controller. Verify wired USB operation and protection separately. |
| [μ’con](https://github.com/tadakado/mucon) | This five-key Bluetooth remote runs on one CR2032. Its author requires removing the cell before connecting the separate USB board. | A small remote can run on one cell. Our USB port must work with the cell installed. |
| [kan42row](https://github.com/c-bata/zmk-config-kan42row) | The builder reports reverse voltage when USB is attached despite a protection transistor. | Verify the cell terminals during USB insertion, removal and faults. A working Bluetooth keyboard alone cannot establish isolation. |

## What could make one cell work

### Six-month target

Use 183 days as the working estimate for six months. The table shows the average current the **whole device** could draw over 24 hours if it could use the full rated capacity. These numbers set optimistic upper limits for planning. They do not predict runtime.

| Example Panasonic cell | Bare diameter × height | Rated capacity | Average current for 183 days at full capacity |
| --- | ---: | ---: | ---: |
| [CR2032](https://energy.panasonic.com/na/business/products/lithium/coin-cr-standard/models/CR2032) | 20 × 3.2 mm | 225 mAh | 51 µA |
| [CR2050B2](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2050B2_Datasheet_EN_240701.pdf#page=1) | 20 × 5.0 mm | 345 mAh | 79 µA |
| [CR2450](https://energy.panasonic.com/na/business/products/lithium/coin-cr-standard/models/CR2450) | 24.5 × 5.0 mm | 620 mAh | 141 µA |
| [CR2477](https://energy.panasonic.com/ap/business/products/lithium/coin-cr-standard/models/CR2477) | 24.5 × 7.7 mm | 1,000 mAh | 228 µA |

Divide usable capacity in mAh by 4,392 hours and multiply by 1,000 for the average current in µA. For example, if the device can use only half of a CR2032’s capacity before it can no longer wake reliably, the budget falls to about 26 µA. Determine usable capacity under load for each candidate. Screen other suitable sizes too.

### Space for the battery

The [current 20 mm cell stops](../cad/verification.md#L35) leave 0.25 mm at the antenna and 0.13 mm at the USB shield at opposite limits of travel. A thicker 20 mm cell is worth checking before widening the battery compartment. The CR2050B2 is a specialty example. Verify availability without welded tabs, contact geometry and ease of replacement before considering it for a prototype.

The CR2450 and CR2477 need more room from front to back or a different holder position. Check the cell, contacts, insulating film, pressure pad and service plate together. Compare the resulting outside dimensions with the existing 44 × 36.5 × 20.8 mm body. Bare cell dimensions alone cannot establish fit.

### Voltage during page turns

The [revision C circuit](README.md#cell-and-sensing) uses a diode and a 390 Ω resistor to limit current back into the cell. That resistance also slows how fast the cell can refill the capacitors between radio events. Any alternative needs to meet the chosen cell maker’s [protection guidance](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604#page=2) during normal use and faults, including when USB is plugged in.

The [existing simulations](../validation/evidence/radio-check.csv) assume a 3.0 V cell with 20 Ω internal resistance and a 7 mA pulse lasting about 1.5 ms at every opportunity. The warning threshold is 2.30 V.

| Time between pulses | Minimum supply voltage | What happens in this model |
| --- | ---: | --- |
| 7.5 ms | 2.064 V | Crosses the warning after about 0.31 seconds |
| 15 ms | 2.374 V | Stays just above warning |
| 45 ms | 2.598 V | More time to recover |
| 100 ms | 2.674 V | More margin under the same load |

**Proposed comparison.** Start with the existing CR2032 circuit at longer intervals. Compare other sizes and [high-drain versions](https://www.murata.com/en-eu/news/batteries/micro/2018/1031) under the same load. If needed, compare lower-loss protection and a voltage converter. Report failures with partly depleted cells and account for idle drain, voltage losses and USB backfeed. A high-current rating measured down to 2.0 V cannot establish operation above 2.30 V.

## Bluetooth while reading

**Allow a slower response to save power.** The [current firmware](../firmware/README.md) requests 45–60 ms between radio opportunities. Try longer intervals and let the radio skip idle events while keeping the connection open. The reader can choose different timing under the [Bluetooth connection rules, section 4.5.1](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/Core-54/out/en/low-energy-controller/link-layer-specification.html).

| Timing to compare | Requested interval | Idle events the radio may skip | Longest planned gap when idle | Link timeout |
| --- | ---: | ---: | ---: | ---: |
| Current | 45–60 ms | 9 | 0.60 s | 4 s |
| Proposed first trial | 90–120 ms | 9 | 1.20 s | 6 s |
| Proposed slower trial | 150–180 ms | 6 | 1.26 s | 6 s |
| Proposed longer idle gap | 150–180 ms | 9 | 1.80 s | 6 s |

The idle gap is the longest requested interval times one plus the allowed skips. A new press can use an earlier opportunity. Measure the time to deliver both press and release, including rapid presses.

The proposed six-second timeout follows [Apple’s general Bluetooth guidance, section 57.6](https://developer.apple.com/accessories/Accessory-Design-Guidelines.pdf#page=350). It can take two seconds longer to detect a reader that silently goes out of range. Retain four seconds for the [revision C reference](../validation/firmware.py#L363-L376). Check each trial’s built settings and the timing the reader actually grants.

**Check what the reader accepts.** Record timing during pairing, the first five seconds after connecting, normal reading and retries. Include readers that keep fast intervals or refuse idle skips. A short interval alone does not mean every event draws the same current. Flag unreliable combinations and verify clean shutdown without repeated restarts or delayed input.

## Sleep and wake

**Sleep after 15 minutes of inactivity.** On battery, allow the Bluetooth link to close even when connected. Wait for both keys to be released before sleeping. Follow the [ZMK activity logic](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/src/activity.c#L69-L88) and keep wired operation available while USB supplies power.

**Wake without turning a page.** Either key starts reconnection. The [board defines both keys as wake sources](../firmware/boards/page_turner/page_turner.dts#L35-L40). [Deep sleep can add a few seconds](https://zmk.dev/docs/features/low-power-states) before the reader is ready. Ignore presses during reconnection, including a wake key held through reconnect. Preserve the [existing check for a ready connection](../firmware/keys.h#L32-L37).

| Reader action | Expected result on battery |
| --- | --- |
| Press after 14 minutes while still connected | Turn one page and restart the timer. |
| Pause for 16 minutes, then press either key | Wake and reconnect to the paired reader. Send no page turn. |
| Release and press again once connected and ready | Send one press and release in the chosen direction. |
| Press after a low-battery shutdown | Remain off. A key cannot restart a depleted device. |

**Keep shutdown separate.** The [low-voltage handler](../firmware/page.c#L24-L35) disables key wake. Check that it takes priority over normal sleep. Check both keys held, presses as the timer expires, USB insertion and loss of the radio link. Waking must preserve saved settings, skip [cold-start setup gestures](../firmware/bootloader/entry.h) and avoid delayed or duplicate turns.

## Approved experiments

Approved on 21 December 2026 for software trials and design comparison. Keep the existing board and firmware as controls. The [trial report](single-cell/README.md) records the evidence and limits.

### First comparison · One reading session or four

Start with the existing CR2032 circuit. Compare the current firmware with the same Bluetooth timing plus 15-minute sleep, then try each longer interval with sleep enabled. This separates the effect of sleeping between sessions from the effect of changing the radio timing.

Use two hours of reading and 100 successful page turns a day as a starting point from the [earlier study](architecture/power/README.md#conditional-replacement-intervals). Leave the slider on and start already paired. The current firmware stays connected overnight if the reader allows it. The sleep trials start asleep and include enough time between sessions to enter deep sleep again.

| Daily schedule with sleep enabled | Page turns | Wake presses and reconnects | Total waiting time before sleep |
| --- | ---: | ---: | ---: |
| One 120-minute session | 100 | 1 | 15 minutes |
| Four 30-minute sessions | 25 each | 4 | 60 minutes |

End each session with the last page turn. Count the wake press separately. Include all connection attempts, radio activity, battery checks and the 15-minute wait after the final session. Deduct those times and the two hours of reading from the same 24-hour day without counting overlapping work twice. Treat first-time pairing as a separate test.

Use a range for deep-sleep current until it can be measured. The earlier estimates for the physical switch being off and for a live Bluetooth connection describe different states. Check that every cycle can wake and reconnect on a partly depleted cell before crediting the remaining capacity.

### Parallel checks

| Investigation | What to compare | Evidence needed |
| --- | --- | --- |
| Firmware | Current timing, sleep alone and slower timing with sleep | One page per intended press, no page on wake, reliable reconnects and clean shutdown |
| Power | Standard and high-drain cells, fresh and partly depleted, under the same schedules | Minimum voltage, energy per day, safe USB isolation and an estimated range of days between replacements |
| Enclosure | Standard holders and existing contacts under a one-piece base, with current or captive screws | Replacement steps, cell retention, outside dimensions, antenna clearance, key movement and preserved exterior features |

Combine these results before choosing a circuit or changing the shell. Compare more complex protection or conversion circuits if simpler options fall short. Include the cost of the added parts and assembly work.

## How to judge the result

Compare each design against the six-month goal for **both daily schedules separately**. Report a range and the assumptions behind it. Flag a design that reaches six months only with a favorable cell or a single long reading session. If none reaches the target, report the best supported result and explain what limits it.

Only advance candidates that fit the shell, keep the cell isolated from USB and reliably deliver page turns at supported timings. Among candidates that meet the six-month goal, rank replacement availability and ease of access first. Show what each option costs in outside dimensions, parts and manual assembly for 3, 10 and 50 units.

## Deliverables and stopping point

Keep trial files separate from revision C. Provide the following for review.

1. A comparison of cells, holders, access methods, timing, power circuits and costs, including the reasons for rejecting candidates.
2. Same-scale enclosure views and a battery replacement sequence for promising options. Check full base removal, screw access, key travel, USB clearance and support locations in the same model.
3. Firmware trials, power simulation inputs, repeatable checks and results for both daily schedules. Include failed cases and a list of claims that need actual current measurements, reader tests or physical samples.
4. A recommended prototype or the specific blocker and smallest test that could resolve it. Keep fabrication, orders, supplier contact and flashing on hold.
