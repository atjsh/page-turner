# Page Turner PCB

**Engineering prototype. Fabrication on hold.** One 2.4 mm board, two copper layers, 34 factory placements. The two key switches are hand soldered on the opposite face. The target order is three assemblies and two printed sets.

[KiCad 10 project](page-turner.kicad_pro) · [Schematic](views/schematic.png) · [Motion study](views/travel.mp4) · [Firmware](../firmware/)

## Single-board assembly

[Blender 5.3](../cad/page-turner.blend) · [Part dimensions in mm](dimensions.csv)

| Assembled | Exploded |
| --- | --- |
| ![USB-C and power slider](views/assembled.png) | ![Assembly stack](views/exploded.png) |
| ![Cap and stem socket](views/keycaps.png) | ![Switch internals](views/switch.png) |
| ![Component side](views/circuit.png) | ![M2 screw and nut](views/fastener.png) |
| ![Service plate](views/underside.png) | ![Cell contacts](views/battery.png) |

| Model | Nominal size in mm |
| --- | --- |
| Body with feet | 44 × 36.5 × 20.8, depth 38.15 with slider |
| Keycap | 21.4 × 36.5 × 8.66, 19.9 switch pitch, 1.2 seam |
| PCB including USB extension | 37.60 × 30.92 × 2.40 |
| ISP1807-LR | 8 × 8 × 1 |
| [USB4215](https://gct.co/connector/usb4215) | 8.94 × 6.50 × 3.16 shield, 4.06 high with stakes |
| CR2032 | Ø20 × 3.2 |
| Recessed screws | M2 × 6, 0.4 pitch, Ø3.8 head, PH0 |

The CSV lists unmodified mesh bounds in assembly coordinates. The origin is the assembly datum between switch centers. +Y faces USB and +Z faces the keys. KiCad supplies copper, mask, drills, placement and standard packages. The switch internals, solder fillets, cell construction, screw drive and thread profiles are illustrative. Dimensions describe nominal geometry before print and assembly tolerances.

## KiCad

| Components | Switches |
| --- | --- |
| ![Component side](views/board.png) | ![Switch side](views/switches.png) |

| Bevel | Round | Squircle |
| --- | --- | --- |
| ![Bevel](views/bevel.png) | ![Round](views/round.png) | ![Squircle](views/squircle.png) |

| Section | Contact placement |
| --- | --- |
| ![Section](views/section.png) | ![Placement](views/components.png) |

## Checks

From the repository root with KiCad 10 CLI, Python 3.12, manifold3d 4, NumPy, ngspice and FFmpeg.

```sh
python pcb/verify.py --strict
python cad/hardware.py
python cad/single.py --render
python cad/single_motion.py
```

The first command currently exits 1 after reporting 11 power failures. Omit `--strict` for a diagnostic run. It runs ERC, filled-zone DRC, schematic parity, power simulations and a placement check. It writes review plots, drill files, BOM and positions to `pcb/out/review`. The CAD reads positions from KiCad and checks three shell profiles. The squircle sweep tests 124 straight presses, 144 tilted poses and 45 slider positions.

The tilt test checks the cap against the case, plate, board and both switch covers. It does not predict stem play, binding or force. Check socket fit on a sample switch.

With the KiCad 10 3D libraries and Blender 5.3 installed, rebuild the detail views from the same board. Set `CPU=1` to bypass Metal on macOS.

```sh
python cad/detail.py
blender -b --factory-startup --python-exit-code 3 -P cad/render_detail.py
```

The first step compares the modeled terminals and posts with the exported drills. The second checks the assembled dimensions before rendering. Append `-- measure` to the Blender command to refresh only the CSV.

## Electrical limits

SW3 controls Q1 and Q2. OFF isolates VDD and the switched USB supply, including the regulator. R4 discharges VDD. The USB-C CC resistors remain passive and the cell can still replenish the upstream capacitors. In four settled OFF simulations both rails were below 10 mV. Host CC current is outside the model.

[ngspice model](power.cir) · [Pin, value and power checks](power.py) · [nRF52840 limits](https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/recommended_op_conditions.html)

The test uses approximate diodes, MOSFETs and regulator behaviour. The six nominal 220 µF capacitors are swept at reduced effective capacitance. Results are calculated, with no physical measurements.

| Scenario | VDD or rise to 1.7 V |
| --- | --- |
| Battery insertion while ON, 2.7 V | **502.5 ms**, exceeds 60 ms |
| USB alone / USB with cell | 21.2 / 20.4 ms |
| Three seconds OFF before startup, 2.7 V, 100 µF each, 7 mA | 1.984 V minimum |
| Same startup, 2.5 V, 55 µF each | **1.683 V** |
| Three 16 mA pulses, 5 ms each at 10 ms intervals, 2.7 V, 45 Ω | **1.506 V** at 55 µF each, 1.805 V at 100 µF |
| Same pulses, 2.5 V, 60 Ω | **1.307–1.672 V** across all four capacitances |

Five of 32 burst cases fell below 1.7 V. See `pcb/out/review/power.csv` and `failures.txt`. Installing the cell with power OFF and waiting for precharge improves the simulated ramp. A slow-start interlock and low-cell behaviour still need resolution.

A separate two-second test applies 7 mA for 1.5 ms at each interval with 100 µF effective per capacitor. The firmware requests 45–60 ms. The host can select different timing. Four of 18 sustained cases cross the 1.7 V floor. See `pcb/out/review/sustained.csv`.

| Cell model | 7.5 ms | 15 ms | 30 ms | 45 ms | 60 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3.0 V, 20 Ω | 1.710 | 2.023 | 2.193 | 2.256 | 2.290 |
| 2.7 V, 45 Ω | **1.375** | 1.706 | 1.884 | 1.950 | 1.987 |
| 2.5 V, 60 Ω | **1.153** | **1.495** | **1.679** | 1.747 | 1.785 |

These minima assume a pulse on every interval. Actual radio activity, controller load and connection negotiation need measurement. Firmware preferences alone cannot enforce this supply margin.

The CR2032 is a primary cell. Never charge it. With D1 shorted, 3.366 V and R3 at 386.1 Ω bound the modelled current at 8.72 mA. Confirm fault conditions against the [cell handbook](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) and the chosen cell. Verify Q1 gate drive at low voltage and R6 pulse handling (modelled 0.208 W peak and 2.46 mJ).

## Release checks

- Measure the boot and radio current waveform, regulator inrush, rail decay, USB hot plug, cell reverse leakage and fault protection. Confirm MLCC bias curves and pulse ratings. A multimeter cannot capture the minimum rail voltage during bursts.
- Verify the ISP1807-LR reduced land pattern and antenna clearance with the installed cell. Check USB routing and return path against the actual stackup. DRC does not establish impedance or RF performance.
- Verify the Whale MINI -03 underside and stake protrusion with samples before ordering. The [related Kailh drawing](https://www.kailhswitch.com/uploads/15927/files/CPG1353S01D02-01-data-sheet.pdf) and [Whale photographs](https://keeb.io/products/kailh-choc-v2-silent-low-profile-switches-mx-stem) inform the model. Nominal travel is 2.8 mm. The sweep extends to 3.05 mm. Internal spring, leaf, latch and damper shapes are estimates.
- Check the [Keystone 110TR](https://www.keyelco.com/userAssets/file/K75p12.pdf) and [Harwin S7121-42R](https://www.harwin.com/products/S7121-42R) pair for compression, contact location and insulation. Nominal board-to-cell gap is 1.425 mm. This pairing is custom.
- Confirm the 0.835 mm front wall, 0.85 mm local skirt, cap socket, fastener seats, slide engagement and cable clearance with PCBWay. Check the print process, tolerances, assembly path and screw retention before a cell is installed. See [assembly sequence](../cad/verification.md).
- Resolve exact purchasing codes for passives, the switch variant and PCBWay assembly orientation. Validate USB, BLE, Studio and cold-start gestures on a bench unit.

With USB-C facing you, left is SW1 (P0.26) and right is SW2 (P0.08). TP1–TP7 expose GND, SWDIO, SWCLK, RESET, VDD, VBUS and CELL respectively after disassembly.
