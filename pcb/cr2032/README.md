# Page Turner · CR2032 interior

**Use H4 for design review. Keep fabrication on hold.** The 44 × 37.5 × 20.8 mm shell gains 1 mm in depth. Two captive screws release the whole base for one replaceable CR2032. The blank, dished keys still move with their broad skirts. The centered USB-C port and left-hand slider stay on the same face. There is no battery hatch or charging circuit.

[Seven-page review](output/pdf/review.pdf) · [H4 assembly](model/page-turner.blend) · [Exploded model](model/exploded.blend) · [Per-unit parts](model/bom.csv) · [Placement drawing](model/assembly.pdf) · [20-second film](../../cad/media/film.mp4) · [Approved brief](../cr2032-interior-plan.md)

| Closed | Base removed | Cell removed |
| --- | --- | --- |
| ![Port and power slider](model/views/assembled.png) | ![The positive face points toward the base](model/views/battery.png) | ![Contact and insulation clearances](model/views/contacts.png) |

## What the model represents

Every routed trial uses the same [revision C circuit](../page-turner.kicad_sch). None of the [four new supply designs](power/) met all the electrical requirements. Following the brief, we kept the control electronics for the layout comparison, CAD and media. The separate power sheets, clearance exercises and firmware trial do not constitute a combined production design.

| Decision | Result | Evidence |
| --- | --- | --- |
| **Use the hybrid layout for review** | H4 places two straight capacitor banks along the sides and gives USB a continuous reference. F4 saves 19.61 mm of trace and one via. V4 has the shortest SOURCE network. | [Six routed boards](boards/README.md) · [Matched views](boards/comparison.pdf) |
| **Keep four layers for now** | All three two-layer boards fail the local USB estimate at the necks. The four-layer geometry fits at nominal dimensions but falls to about 74 ohms at a combined tolerance corner. | [Full path screen](usb.json) · [Actual exported layers](boards/front.png) |
| **Keep two screws** | Narrowing the bosses to 6.90 mm and the board relief to 3.85 mm radius recovered 6.66 mm². Both screws clear independently. The one-screw base struck the assembly in 66 of 141 opening poses. | [Sections and dimensions](fit/interfaces.pdf) · [Closure tests](fit/) |
| **Test separate supplies first** | With a 2.90 V, 45 ohm cell model, the split design reached 2.665 V during a 30 ms start and 2.272 V during a 7.5 ms start. The warning stays at 2.30 V. | [Schematics and 1,028 simulations](power/) · [Candidate envelopes](space/layouts.pdf) |
| **Gate input on power and link readiness** | Do not suppress the power warning for VBUS. Debounce supply changes for 50 ms. A 1.2 s hold on known BLE connections covered late notification setup in the simulated readers. | [ARM and host checks](firmware/) · [Peer restarts](reconnect/) |

### What the tests established

Each board passed refilled DRC, schematic parity, 154 pin checks, Gerber and drill reconstruction, both USB orientations in copper, probe access, hand solder access, registration of the 12 component holes and 3,160 nominal solid-pair checks. The [six snapshots](snapshots.json) bind these results to the saved boards. H4 has 0.15 mm nominal insertion clearance. A via under part of one shim leaves 96.89% projected support. Check mask coverage and compression.

The [3D package trials](space/) fitted every specified body in 35 of 36 arrangements. The hybrid shared-storage trial with six capacitors left U7 out. Raising component height by 0.20 mm exposed a Q2 interference. Moving Q2 cleared 11 of 12 four-capacitor cases. X1 still represents a control function without a real package, current budget or fault analysis. None of these package trials includes new copper.

**USB method.** [usb.py](usb.py) rebuilds the routed centerlines and connected ground from fresh plots. It divides every segment, branch and neck into pieces up to 0.10 mm long. The 3,048 midpoints have a connected reference below them. The local atlc model mirrors each trace across an approximate pair midpoint. It rounds gaps and lateral ground distances to 0.02 mm, caps distant conductors at 1.2 and 0.8 mm and uses a 5 or 10 µm field grid. Four-layer local results span about 85–91 ohms. The two-layer ends span about 118–181 ohms against a 76.5–103.5 ohm screen. The separate combined cases vary width and dielectric thickness by 10%, copper and mask by 5 µm and dielectric constant by 0.2. These sections omit 3D bends, exact pad transitions and reader terminations. Confirm the actual stack, coupon and eye behavior.

### Power and recovery

- For the split design at a 30 ms initial interval, [183-day demand](power/budget.csv) is 86.0 mAh for one session or 94.7 mAh for four, with two hours and 100 turns daily. The modeled Panasonic example has 164.1 mAh above the wake limit with an extra 50 mV reserve. Starting at 7.5 ms raises the four-session demand to 95.2 mAh and leaves only 59.3 mAh usable even before that reserve. **Six months is conditional.**
- An alternative with two active blockers and less resistance improves the energy balance. Leakage, reverse insertion and a failed barrier still require resolution against [Panasonic’s primary-cell guidance](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604#page=2). Never use improved runtime as evidence of isolation.
- A bouncing unplug caused one modeled restart on the split supply and reached a stable rail after 40.55 ms. The [separate radio experiment](reconnect/) measured 1.35–1.38 s to the first fresh key-down with reconnect or virtual reboot. The two clocks describe different experiments. Actual time from the connector to the host remains unknown.
- [Small-batch estimates](boards/batch.csv), including assembly labor and a provisional captive hardware allowance, are $91.28, $67.77 and $60.86 per H4 unit at 3, 10 and 50 units. The three-unit estimate assumes three populated boards from five bare boards. The alternative power parts and unpriced controller would change these estimates.

## Before any release

1. Resolve the cell maker’s protection and reverse-current limits. Replace X1 with specified circuitry. Check unpowered sensing pins, independent barriers, contact reversal, a collapsed connected cable and failed switches with current-limited emulators. Keep primary cells disconnected during fault testing.
2. Measure both input currents, raw cell voltage, VDD and reset. Repeat weak-source reconnects, empty-bank starts, repeated plugs, slider-off states, sleep, power interruption during saves and key holds. Verify at most one automatic restart, a valid bond and no stuck keys on the former host.
3. Use inert gauges to check the [base and retained screws](fit/README.md), driver access, insulation, finger access, contact force, wear and drop retention. Confirm the actual switch sample, USB stack, both cable orientations, enumeration, suspend, resume and wired setup.
4. Requalify the selected circuit on freshly routed boards. Test the assembled radio with the cell and housing present, verify battery reporting and measure current over the reading cycle before claiming a service interval.

## Reproduce the review

Use the [validation environment](../../validation/README.md#run-locally), including the local atlc executable, KiCad CLI, ngspice, Blender and FFmpeg. The saved board sources are immutable trial inputs. These commands materialize separate local projects in `var/cr2032/boards/` and exercise their own checks.

```sh
source validation/.venv/bin/activate
export PYTHONDONTWRITEBYTECODE=1
python pcb/cr2032/boards/build.py --materialize-only
python pcb/cr2032/verify.py
```

For a fresh calculation, follow [power](power/), [boards](boards/), [fit](fit/), [3D clearance](space/), [firmware](firmware/) and [radio](reconnect/) in their own workspaces. Run `python pcb/cr2032/snapshot.py` and `python pcb/cr2032/usb.py` after routing. These use the original validation snapshot and electrical checks with each project's actual board, rules and captive materials. Run the [CAD and media steps](model/) after freezing the review board. A green regression run confirms reproducible evidence, including the expected failures.

After copying the checked gallery and building the site, run `python pcb/cr2032/package.py` to create and verify the offline review bundle at `var/cr2032/Page-Turner-H4-review.zip`.
