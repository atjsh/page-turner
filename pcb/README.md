# Page Turner PCB

**Latest interior study** · [H4 design review](cr2032/) · [Six routed boards](cr2032/boards/) · [Power experiments](cr2032/power/) · [Captive closure](cr2032/fit/)

The files at the top of this directory remain the revision C control. The H4 viewer, film and photos use the 37.5 mm deep body in the separate study.

**Revision C · Engineering review only · Do not fabricate.** The design retains the two keys, slider, USB-C port, single replaceable Panasonic CR2032 and removable screw-fastened base. It uses a four-layer 2.40 mm board with 43 factory placements. SW1 and SW2 are fitted on the reverse face and hand soldered. There is no charge controller or intended charging path. Verify isolation before using USB with a real cell.

[KiCad 10 project](page-turner.kicad_pro) · [Schematic PDF](../validation/evidence/schematic.pdf) · [Assembly drawing](../validation/evidence/assembly.pdf) · [Parts](parts.csv) · [Software results](../validation/) · [Firmware](../firmware/)

[Copper, drill and stencil overlay](../validation/evidence/factory-overlay.svg) · [Research and tool selection](software-validation.md) · [Approved brief](refinement-plan.md)

The [radio, shell and battery experiments](architecture/README.md) compare five chipsets and six cell layouts. The test boards and deeper enclosure remain separate from revision C.

The [single-cell study](single-cell/README.md) compares six-month battery budgets, slow Bluetooth links, sleep and replacement through the full base. A CR2032 has enough modeled charge under several schedules. Fast reconnection and USB isolation remain unresolved.

## Revised assembly

[Current sections](../validation/evidence/sections.svg) · [Materials](../cad/materials.csv) · [Service and fit study](../cad/verification.md) · [Purchase quantities](../validation/evidence/purchasing.csv)

| Model | Nominal size in mm |
| --- | --- |
| Body with feet | 44 × 36.5 × 20.8, depth 38.15 with slider |
| Keycap | 21.4 × 36.5 × 8.66, 19.9 switch pitch, 1.2 seam |
| PCB including USB extension | 37.60 × 30.92 × 2.40 |
| ISP1807-LR | 8 × 8 × 1 |
| [USB4215](https://gct.co/connector/usb4215) | 8.94 × 6.50 × 3.16 shield, 4.06 high with stakes |
| CR2032 | Ø20 × 3.2 |
| Recessed screws | M2 × 6, 0.4 pitch, Ø3.8 head, PH0 |

The body, key pitch and PCB outline are unchanged. The plug opening grows from 8.71 × 2.94 to 9.10 × 3.45 mm. The guide, switch plate region, cell stops, supports, pressure pad seat and insulation change inside the existing silhouette. Use the mechanical study for the fitted shim procedure and assumptions.

With USB-C facing the user, SW1 on the left uses P0.26 and SW2 on the right uses P0.08. TP1 through TP7 expose GND, SWDIO, SWCLK, RESET, VDD, VBUS and CELL after disassembly. TP5 is a voltage reference. Keep external power off the primary-cell path.

### Switches and procurement

Retain the **Kailh Deep Sea Silent Mini Whale tactile** provisionally. The model placed second at DIYKEY and seventh at Yusha Kobo in [October’s shop rankings](https://kbd.news/Best-selling-keyboard-switches-of-October-2026-2934.html). These are shop rankings. No global sales figure or assurance of continuing supply is available. [TALP identifies CPG1353S01D02-03](https://www.talpkeyboard.com/entry/kailh-chocv2-lineup-info-202608). The [related -01 drawing](https://www.kailhswitch.com/uploads/15927/files/CPG1353S01D02-01-data-sheet.pdf) has a third stake whose slot is absent here. Require the exact -03 drawing or measured samples before freezing the drill pattern. Verify solder access through 2.4 mm, stem grip, return, force and dry-contact performance. A change to [Gateron KS-33 Silent Red](https://www.gateron.com/products/gateron-ks-33-low-profile-red-silent-20-mechanical-switches-set) would require new mounting geometry.

The purchase worksheet assumes three populated boards and two complete enclosures, hence four switches and two separate cells. The third board is a spare. Check current stock, package height, polarity, rotations, nozzle and selective solder requirements with the assembler. Approve a substitute only after rechecking the affected circuit, footprint, placement, mechanical and firmware tests. Adhesive, pad force, shim selection, printed finish and switch fit remain provisional.

## Electrical limits

[Simulation deck](power.cir) · [Scenario generation](power.py) · [Independent pin specification](../validation/intent.txt) · [Independent radio calculation](../validation/radio.md)

### Cell and sensing

- BT1 contacts the positive rim and BT2 contacts the negative face. Use one [Panasonic CR2032](https://energy.panasonic.com/ap/business/products/lithium/coin-cr-standard/models/CR2032). R3 and [D1 BAS70](https://assets.nexperia.com/documents/data-sheet/BAS70.pdf) feed SOURCE. The lower forward drop improves the radio margin. Six [220 µF reservoirs](https://search.murata.co.jp/Ceramy/image/img/A01X/G101/ENG/GRM31CR60J227ME11-01A.pdf) supply pulse current. Effective capacitance, impedance and leakage under bias need measurements.
- Apply the [Panasonic handbook](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) to the actual cell and use conditions. For a correctly installed cell and shorted D1, the modeled 3.393 V upper source and 386.1 Ω minimum R3 give 8.79 mA into 0 V, below the handbook’s 10 mA fault figure. This screens one fault. A 3% example budget on 225 mAh over five years averages 154 nA. D1 alone specifies up to 100 nA at 50 V and 25 °C. Establish total reverse current over temperature, time and all powered states. Never recharge a primary cell.
- [U1 pad 36, P0.05/AIN3](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=11) measures CELL before either diode. R14 and R12 in series give 4 MΩ. R13 and R15 in parallel give 150 kΩ with C13 at 10 nF. The continuous divider draws 0.72 µA at 3 V. A single divider fault and 1% tolerance give at most 0.249 V on the unpowered ADC at 3.5 V input. A driven-high pin can inject current back into the cell. Check the pin through reset, boot, sensing, SWD and shutdown.
- OFF grounds UV and releases the USB gate. The battery still supplies the reservoirs, supervisor and divider. R4 and the sensing resistors draw about 5.13 µA at 3 V before device and capacitor leakage. The [firmware](../firmware/README.md#battery-estimate) separately reads VDD and publishes an estimated percentage over Bluetooth. The reporting curve and thresholds need calibration.

### Startup, cutoff and USB

- [U3 TPS3899PL16DSERQ1](https://www.ti.com/lit/ds/symlink/tps3899-q1.pdf) drives [U4 TPS22917](https://www.ti.com/lit/ds/symlink/tps22917.pdf). C15 on CTR delays release by about 6.2 ms. CTS stays open. R4, R10 and R11 give an estimated 2.328–2.643 V rising band and 1.879–2.046 V falling band on SOURCE. R7 pulls EN down on loss of drive. U4 CT is open and QOD discharges VDD. Measure the full start, turnoff and brownout sequences. The model approximates the ICs and their leakage.
- The [nRF52840 operating limits](https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/recommended_op_conditions.html) include 60 ms to reach 1.7 V, 1.75 V during power-on reset and 1.7–3.6 V during operation. Measure at U1. Upstream precharge can take much longer. At 3 V the model first reaches 1.7 V about 657 ms after insertion, with approximately 0.046 ms from 10 mV to 1.7 V. At 2.7 V the insertion test remains inhibited for its 1.8 s window. A precharged 2.7 V cell can behave differently.
- Firmware requires 2.65 V CELL and 2.40 V VDD to start on battery. The independent 2.3 V power warning enters System OFF directly. Under sustained 7 mA pulses lasting 1.5 ms, a 3 V, 20 Ω source gives 2.598 V minimum at 45 ms and **2.064 V at 7.5 ms**. A 2.7 V, 45 Ω source already reaches 2.293 V at 45 ms. Hosts choose the interval. See the [release decision](../validation/) before relying on the requested 45–60 ms range.
- USB-C retains both CC terminations, data and battery-free operation. SW3 drives Q2 through R9. R8 discharges switched VBUS. [U2 TPS70933DBVR](https://www.ti.com/lit/ds/symlink/tps709.pdf#page=13) has reverse protection with limits below 1.8 V output. EN uses its internal pull-up. Confirm [C2](https://www.lcsc.com/product-detail/C913474.html) stays within 1.5–47 µF effective and 0–0.2 Ω ESR. R6 and [D2](https://assets.nexperia.com/documents/data-sheet/BAT54H.pdf) isolate the bulk load. Calculated peak R6 dissipation is 247.4 mW at 3.393 V and −1% resistance. Check [330 mW at 70 °C](https://www.vishay.com/docs/20115/crcwhp.pdf), pulse duty, local heating and derating.
- The [custom stack and factory review](../validation/factory.md) use a continuous In1.Cu ground return below both 0.20 mm data traces. Confirm the stack, 0.30 mm gap, impedance, mask coverage, 8:1 through drills and connector slots with the supplier. Verify the [ISP1807 antenna exclusion](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=14) with assembled hardware and the cell fitted. Inspect the assembly drawing in place of a component legend.

## Checks

Run the [complete local suite](../validation/) before any manufacturing decision. For electrical diagnostics alone use `uv run --project validation --locked python pcb/verify.py --strict`. It writes a partial review to `pcb/out/review`. The independent factory, CAD, firmware and radio comparisons run only through the full suite.

## Revision C views

The [Blender scene](../cad/page-turner.blend), [mesh dimensions](dimensions.csv), [motion study](views/travel.mp4) and renders below use revision C. The switch internals, springs and solder joints are illustrative.

| Component side | Switch side |
| --- | --- |
| ![KiCad component view](views/board.png) | ![KiCad switch view](views/switches.png) |
| ![Assembly with the service plate and cell removed](views/components.png) | ![Section through a key and the cell](views/section.png) |

[Full-resolution schematic](views/schematic.png) · [Interactive assembly](https://atjsh.github.io/page-turner/)

| Assembled | Exploded |
| --- | --- |
| ![USB-C and power slider](views/assembled.png) | ![Assembly stack](views/exploded.png) |
| ![Cap and stem socket](views/keycaps.png) | ![Switch internals](views/switch.png) |
| ![Component side](views/circuit.png) | ![M2 screw and nut](views/fastener.png) |
| ![Service plate](views/underside.png) | ![Cell contacts](views/battery.png) |

| Bevel | Round | Squircle |
| --- | --- | --- |
| ![Bevel](views/bevel.png) | ![Round](views/round.png) | ![Squircle](views/squircle.png) |
