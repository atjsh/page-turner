# Page Turner PCB and parts refinement

**Approved for implementation on 21 December 2026.** This brief records the starting design and proposed tests. The [revision C comparison](../validation/) and [current circuit](README.md) supersede its preliminary circuit choices and counts. Physical test arrangements follow the software report. Fabrication remains on hold.

Refine the complete Page Turner for reliable page turns over Bluetooth and USB-C. Preserve its appearance, keep the battery replaceable and use software to catch problems before fabrication. The [current prototype](README.md) remains on hold pending power and fit checks.

The first deliverable is a baseline report on the unchanged design. The next is a revised PCB, parts list, enclosure and firmware with a second report showing which problems were resolved. Use the [software validation study](software-validation.md) for test methods and tools. Choose the physical testing arrangement after reviewing the software results.

## In scope

- **Exterior.** Preserve the silhouette, keycap proportions and control layout. Allow minor dimensional changes only when necessary for fit, reliability or manufacturing.
- **Battery.** Use one or more user-replaceable primary coin cells. USB-C powers the keyboard and carries data. It must never charge the cells. Preserve wired use with the battery removed.
- **Battery reporting.** Show estimated remaining battery life over Bluetooth on compatible hosts. Keep the exterior unmarked, with no battery light.
- **Low battery.** Stop wireless operation cleanly before the supply becomes unstable. Keep the saved pairing and key assignments. Avoid repeated restarts.
- **Key switches.** The Whale Mini may change. Choose a model with strong sales and dependable supply. Check the exact variant before finalizing the PCB and keycaps.
- **PCB.** Review the schematic, component footprints, USB routing, antenna clearance, programming access and alignment with the case.
- **Mechanical parts.** Check both switches, keycaps, slider, USB opening, cell contacts, insulation, fasteners and printed enclosure as an assembly.
- **Purchasing and assembly.** Specify exact parts, quantities, acceptable substitutions and who installs each item. Include printed parts and consumables.
- **Full validation suite.** Use open-source software and allow proprietary freeware where it improves coverage. Install missing tools during implementation. Check the design files and factory archive independently. Simulate power, mechanical fit and firmware behavior before ordering.
- **Manufacturing readiness.** Separate checks needed before ordering from tests that need the first assembled board. Include [firmware behavior](../firmware/README.md) affected by hardware changes.

## Design constraints

The [starting design](dimensions.csv) has a 44 × 36.5 × 20.8 mm body including feet, or 38.15 mm deep with the slider. It uses one 37.60 × 30.92 × 2.40 mm PCB, a replaceable CR2032 and two Whale Mini switches on 19.9 mm centers.

Try internal changes first. For any exterior adjustment, record the constraint, the before and after dimensions, and how the change affects the assembled profile. Compare the same views against the [current enclosure](../cad/README.md) and repeat the key, slider, cable and assembly checks.

## Approved implementation sequence

| Stage | Work | Evidence to move on |
| --- | --- | --- |
| 1. Establish the baseline | Set up the tools and a single validation command. Preserve the starting design. Test the checks against deliberately faulty copies. | Reproduce or explain the 11 saved power failures and eight slider cases beyond the existing sweep. Confirm each injected fault triggers the intended check. |
| 2. Select power and parts | Compare protected coin-cell circuits, controlled startup, shutdown and sensing. Check available switches, contacts, passives and their dimensions in parallel. | Record exact candidate part numbers, source evidence, electrical margins, model limitations and the space each option requires. Reject unsafe or unsupported combinations. |
| 3. Revise the board and enclosure | Update the schematic, footprints, PCB, keycaps, supports, slider, insulation and service plate together. Preserve programming and test access. | Verify clearances, routing, antenna exclusion, drills, solder access, movement and assembly over the specified tolerances. Record any external dimension changes. |
| 4. Integrate firmware | Connect the battery sensor, estimate remaining life and coordinate shutdown with the power circuit. Exercise the production input logic with simulated power and connection events. | Confirm battery reporting, USB recovery and one keystroke per accepted press. Verify that recovery preserves settings and cannot trigger a setup gesture accidentally. |
| 5. Verify the complete revision | Run the full suite on the revised design and independently inspect the generated manufacturing and assembly files. | Provide a comparison with the baseline, the exact candidate files and a list of unresolved risks. Rerun affected stages after corrections. |
| 6. Review physical testing | Use the report to identify which measurements or fit samples are still needed, who can provide them and what they will cost. | Select a test arrangement before committing to the prototype build. |

The proposed build remains three populated boards and two printed sets. Separate factory placements, locally fitted switches, replaceable cells, fasteners, insulation, pads and printed parts in the purchasing list. Plan for two complete units and one spare board. No order, supplier contact or paid service is part of the software phase.

## Battery behavior

The keyboard reports the cell’s estimated remaining life through the Bluetooth Battery Service. A reader or computer decides [how it displays updates](https://zmk.dev/docs/features/battery). A host notification may never appear, so the keyboard must handle low power on its own.

| Situation | Proposed behavior and acceptance check |
| --- | --- |
| Reading on battery | Report a calibrated 0–100% estimate. Check the first reading, updates and reconnect with fresh, partly used and depleted cells. A brief radio burst should not cause an abrupt jump in the display. |
| Battery too weak for Bluetooth | Stop accepting input and shut down once. A weak cell’s voltage can recover at rest. Verify that this does not trigger repeated boots, extra keystrokes or setup gestures. |
| USB attached with power on | Keep wired input available. Report the cell level if Bluetooth remains connected. Attaching the cable must not produce a false full reading. With no cell installed, use [0% for the Bluetooth Battery Level](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BAS_v1.1/out/en/index-en.html) and distinguish absence from a depleted cell internally. |
| USB removed or cell replaced | Recheck available power. Resume wireless use when the cell can sustain it. Otherwise remain off. Confirm that a fresh cell restores normal operation and the previous pairing. |
| Slider off | Stay off with or without USB. Include the sensing circuit in leakage and reverse-current tests. |

### Hardware and firmware design targets

**Measure the cell directly.** USB can power the shared rail. The initial footprint omitted one candidate analog input, [U1 pad 48, P0.28/AIN4](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=11). Revision C uses [pad 36 and a split, continuous divider](README.md#electrical-limits) to bound input voltage even when one resistor opens or shorts. Check that it cannot feed power into the cell or the unpowered module. Keep the symbol, footprint, routing, pin checks and [board definition](../firmware/boards/page_turner/page_turner.dts) in sync.

**Calibrate for the chosen coin cell.** The pinned [ZMK divider driver](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/module/drivers/sensor/battery/battery_voltage_divider.c#L72) uses a [conversion that reports 0% at 3.45 V and below](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/module/drivers/sensor/battery/battery_common.c#L29-L40). Supply a coin-cell estimate through [ZMK’s battery sensor interface](https://zmk.dev/docs/hardware-integration/battery) and reuse its Bluetooth reporting. Start with supplier discharge curves and simulated loads. Calibrate the estimate on a prototype under typical reading and standby loads.

**Make shutdown independent of reporting.** Compare separate stop and restart thresholds with a cutoff that stays off until fresh power arrives. Set provisional limits from part ratings and conservative startup and radio loads. Confirm them with first-board measurements. Test sudden drops between reports, including while both keys are held. Recovery must not trigger [bond clearing, Studio or update mode](../firmware/keys.h).

**Check shutdown timing.** The pinned [ZMK shutdown routine](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/src/pm.c#L83-L100) clears keyboard reports and then waits 100 ms. Measure how much time remains after the low-voltage warning. Reserve enough power to release keys and finish any pending storage writes, or shorten that sequence. A hardware cutoff must still work if firmware stalls.

## Parts to compare

### Replaceable coin cells

**Try one standard CR2032 first.** It fits the existing battery compartment. Compare fresh and partly depleted cells during startup, pairing and repeated presses. Check whether the protection circuit can supply those loads before changing the cell format.

| Candidate | What would justify it | What to verify |
| --- | --- | --- |
| One [CR2032](https://energy.panasonic.com/ap/business/products/lithium/coin-cr-standard/models/CR2032) | Reliable operation with ordinary replacements. | Test more than one readily available brand. Check contacts at both thickness limits. |
| One [high-drain CR2032R](https://www.murata.com/en-us/news/batteries/micro/2018/1015) | Better measured voltage during short radio bursts in the same nominal space. | Confirm availability and performance on this circuit. Check behavior if someone fits an ordinary CR2032. |
| A larger coin cell or several cells | A measurable benefit that the smaller options cannot deliver within the design constraints. | Recheck the antenna, holder, service access and case. Two CR2032s side by side span 40 mm before contacts, wider than the 37.6 mm board. |

Keep the service plate secured with screws. Check polarity markings inside the compartment, insulation, cell retention and repeated replacement. With a rigid back support, a [2.9 mm cell](https://www.murata.com/-/media/webrenewal/products/batteries/micro/cr/high-drain/ds-cr2032r-004-je_202307.ashx?cvid=20231214062953000000&la=en#page=3) could increase the contact gap to 1.725 mm, beyond the spring’s 1.7 mm free height. Test the pressure pad with inert samples before relying on its compression.

Verify reverse leakage over the chosen cell’s life and single-fault current against its maker’s limits. For multiple cells, check the [manufacturer’s circuit guidance](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16), prevent one cell from charging another and assess missing, reversed and unevenly depleted cells with emulators. Do not connect cells directly in parallel.

### Quiet, widely sold switches

Use reported sales for the model and confirm multiple established suppliers for the exact variant. Store rankings show demand at those shops. They cannot establish worldwide volume.

- **First candidate — Kailh Deep Sea Silent Mini Whale.** The low-profile Brown/Whale ranked second at DIYKEY and seventh at Yusha Kobo in [October 2026](https://kbd.news/Best-selling-keyboard-switches-of-October-2026-2934.html). [TALP lists the tactile model](https://www.talpkeyboard.com/entry/kailh-chocv2-lineup-info-202608) as CPG1353S01D02-03. Confirm that code with suppliers and measure samples. The project’s reference drawing covers the related -01.
- **Alternative — Gateron KS-33 Silent Red 2.0.** This silent linear switch appears in the [January 2026 sales rankings](https://kbd.news/Best-selling-keyboard-switches-of-January-2026-2798.html). [Gateron specifies a different mounting system](https://www.gateron.com/products/gateron-ks-33-low-profile-red-silent-20-mechanical-switches-set). Plan for new holes and a fresh check of keycap fit, travel, noise and feel if selected.

Before choosing a footprint, check the pin and post pattern, plate latches, solder access, stem dimensions and contact rating at low voltage against supplier drawings. After software review, test both orientations on a board sample of the intended thickness. Check stem grip, press the center and corners of each cap and verify return without sticking or unintended double input.

## Original evidence and proposed checks

| Area | Evidence so far | Proposed check |
| --- | --- | --- |
| Startup and radio | The [power model](README.md#electrical-limits) reports one slow rise, one low startup voltage, five burst failures and four sustained-load failures. | Retain all 11 cases. Compare lower-loss cell protection and controlled startup. Measure the supply at the radio module through reset, pairing and repeated input. |
| Board layout | Saved KiCad checks report no errors. The design rules omit missing component courtyards. | Verify package clearances, USB return paths and the antenna exclusion area against the actual board stack and installed cell. |
| Battery contacts | The nominal 1.425 mm gap leaves 0.225 mm above [Harwin’s minimum compressed height](https://www.harwin.com/products/S7121-42R). | Measure contact force and continuity with an inert cell gauge across the expected tolerances. Check insulation and retention with the service plate fitted. |
| Moving parts | Eight of 24 [slider cases](../cad/verification.md) need more than ±1.10 mm of travel, reaching ±1.25 mm. The sampled endpoints show no overlap. | Check the full path and both stops with the actual lever and a cable attached. Sample the switch underside, cap grip, thin walls and screw seats before printing full sets. |
| Parts list | The [export](verify.py) lists 36 components, including 34 factory placements and two hand-soldered switches. All 21 resistor and capacitor entries lack ordering codes. | Match supplier codes, ratings, dimensions and orientation to each placement. Keep a separate list for hand assembly and the seven printed parts per unit. |

### Power and radio

The [sustained-load simulation](README.md#electrical-limits) predicts a minimum of 1.950 V at a 45 ms Bluetooth interval and 1.375 V at 7.5 ms for the same 2.7 V, 45 Ω cell model. The host sets the interval. Check the actual radio current and timing before ruling out the CR2032 or promising a battery life.

Time the wait for the capacitors to charge separately from the supply rise at the module. [Nordic specifies](https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/recommended_op_conditions.html) at most 60 ms from 0 to 1.7 V, at least 1.75 V during power-on reset and 1.7–3.6 V in operation. The existing [startup check](power.py) tests the 1.75 V threshold upstream. Measure at the module’s supply pins.

The [board](page-turner.kicad_pcb) leaves an 18.2 mm opening in both ground pours. [Insight SiP recommends](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=14) a metal exclusion area at least 18 mm wide extending to the board edge, with an exception for mechanical pads. Check every layer after rerouting, confirm solder mask coverage over vias beneath the module and test Bluetooth with the cell installed and the case closed.

## Prototype verification

**Before ordering boards.** Use the [proposed checks and release criteria](software-validation.md#6-what-to-automate-and-what-to-leave-optional). Produce a report tied to the source revision and the exact manufacturing files. Resolve failed checks and missing critical inputs. List remaining physical measurements separately.

| Evidence | What it should establish |
| --- | --- |
| Static checks | Circuit intent, pin assignments, component limits, PCB layout, tolerances and factory files agree. |
| Circuit and motion simulations | The design operates or shuts down as intended across the specified cases, and the controls clear the case throughout their travel. |
| Firmware tests | Production code handles battery readings, a low cell, reconnects, startup keys and USB transitions without losing settings or replaying presses. |

**Tooling.** Prefer open-source tools and allow proprietary freeware. Run the suite locally without a paid license or design upload. Use ngspice for repeatable simulations and [LTspice for macOS](https://www.analog.com/en/resources/design-tools-and-calculators/ltspice-simulator.html) for optional comparisons. Keep restricted supplier models outside required runs.

**Deliverable.** One command produces a Markdown report and JSON results per revision. Separate failures from incomplete checks and physical measurements. Keep fabrication on hold for failed requirements, unresolved safety risks or missing critical evidence.

**On the first populated board.** Capture supply voltage and current during startup, pairing, key presses, cutoff and USB handover. Use a controllable cell simulator for weak-cell and fault cases. Check isolation before connecting USB and a real cell together. Save the traces, firmware version and limits that were tested. Then check both keys, reporting and recovery on the closed unit before assembling the second.

## Deferred decision

Choose who will perform the first-board tests after reviewing the revised design’s software report. Use the unresolved measurements, equipment needs and acceptance limits to compare [PCBWay functional testing](https://www.pcbway.com/pcb_prototype/PCB_Assembly_Functional_Testing.html) with an independent lab or another equipped bench. Confirm feasibility and cost before selecting a provider.
