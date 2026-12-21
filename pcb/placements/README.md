# Page Turner placement and outline trials

**Carry the two-layer Tapered layout forward for engineering review.** The connector, slider, antenna, key switches and coin cell stay at their revision C locations. The proposed board fits the existing shell in the model. Its angled screw cutouts and tapered USB tab give a shorter perimeter with more room for rounded inside corners.

**Fabrication remains on hold.** The USB width changes need verification, and the common supply circuit still fails the sustained 7.5 ms Bluetooth simulation. Keep [revision C](../README.md) as the reference. These trials use its circuit, parts and 2.40 mm board thickness.

[Full comparison image](comparison.png) · [Measurements and warnings](evidence.json) · [Simplification plan](../simplification-plan.md)

![Eight trial boards and revision C at the same scale. Orange marks moved parts and changed edges.](comparison.png)

## What changed

The table shows the eight routed alternatives retained after screening. A move includes rotation. The test points are bare copper. Every candidate has the same 43 factory placements and two hand-soldered keys. Counts exclude rejected drafts.

| Layout | Layers | Moved parts + test points | Vias | Drawn tracks, mm | Purpose |
| --- | ---: | ---: | ---: | ---: | --- |
| Revision C | 4 | 0 + 0 | 65 | 517.05 | Current hardware |
| Gate | 2 | 2 + 0 | 57 | 486.50 | Move R5 and C12 closer to the USB power switch |
| Regulator | 2 | 5 + 0 | 59 | 476.75 | Regroup U2, C1, C2, D2 and R6 |
| Power | 2 | 10 + 0 | 60 | 478.95 | Combine both groups, rotate C9–C11 and taper the outline |
| Original-edge | 2 | 10 + 2 | 59 | 452.24 | Move TP2 and TP3 toward U1 and retain the original outline |
| Stepped | 2 | 10 + 2 | 59 | 452.33 | Rectangular reliefs at the two screw towers |
| Notched | 2 | 10 + 2 | 59 | 452.33 | Open the outer ends of the screw reliefs |
| **Tapered** | **2** | **10 + 2** | **59** | **452.24** | **Angle both sides of each screw relief and taper the USB tab** |
| Fallback | 4 | 10 + 2 | 54 | 425.21 | Same placement and profile as Tapered with the original USB pair geometry |

Moving the programming pads shortened the combined SWCLK and SWDIO tracks from 36.96 to 17.14 mm on Tapered. The modeled probe still has at least 0.695 mm clearance with the cell and backing removed. A production fixture would need the revised pad positions. The Power layout preserves the current probe locations.

Drawn lengths sum track centerlines and exclude via barrels and poured copper. Revision C uses 23.25 mm of explicit ground tracks. The alternatives use ground pours in their place. Excluding those ground tracks, the reduction from revision C to Tapered is 41.56 mm. Fewer vias and shorter tracks alone do not establish lower cost or electrical performance.

## Choosing the board shape

The outline comparison holds all 12 position changes constant. Each board spans **37.60 × 30.92 mm** and has a nominal 0.15 mm insertion gap. The final column models a hypothetical 1 mm inside milling radius by rounding internal corners before inserting the board. The actual cutter and machining tolerances remain unknown.

| Outline | Edge segments | Perimeter, mm | Area, mm² | Minimum pad to edge, mm | Insertion gap at R1, mm |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original | 112 | 147.18 | 1,002.24 | 0.290 | 0.015 |
| Stepped | 20 | 140.38 | 978.03 | 0.255 | 0.004 |
| Notched | 18 | 140.00 | 983.04 | 0.255 | 0.139 |
| **Tapered** | **20** | **137.12** | **988.55** | **0.290** | **0.139** |

Tapered has the shortest perimeter and preserves the original minimum pad clearance. Stepped removes the most material but leaves almost no room at the USB shoulders in the R1 study. A flush edge at the main body depth cuts into the USB shield lands. Extending the entire front to meet the tab would interfere with the sleeve.

The tapered outline leaves 0.375 mm at the screw towers and 0.25 mm around the support shims. Ledge contact decreases from 157.48 to 149.68 mm². Check board flex and finished part tolerances before accepting that reduction. All four shims remain in this trial.

The related Whale Mini -01 drawing shows an extra stake. At both possible slot positions, Tapered leaves at least 0.27 mm to routed traces, vias and pads. No slots were added. Confirm the actual -03 underside and regenerate the copper fills and hole checks if slots are required.

## Electrical results and limits

- **Layout.** KiCad 10.0.9 found no DRC violations, open connections or schematic mismatches on any saved trial. The independent check reopens the Gerbers, drills and IPC-D-356 data. It checked the board edge, mask, paste, holes, copper, connectivity, radio exclusion, both USB plug orientations and ground beneath each data trace. The Tapered board has 51 joined net groups and zero uncovered trace area under either USB data line.
- **USB.** Tapered uses a 10.90 mm straight section with 0.96 mm traces, a 0.28 mm gap and 0.36 mm clearance to ground on each side. Adjacent ground runs the full length on both sides. The Gate and Regulator trials lose some of that coverage. At the ends, all two-layer trials narrow to 0.20 mm traces. Maximum path mismatch is 2.83 mm on Tapered.
- **Impedance.** Of the 48 nominal cross sections tested, the one used on Tapered gave 102.61 Ω in the bare KiCad model and 84.41 Ω with mask and side copper at 5 µm resolution in atlc. Both fall within the project's 76.5–103.5 Ω screen. Combined material and geometry variations gave 70.23–104.81 Ω. Only 44–51% of each end-to-end path uses the wide section. Verify the actual stack, transitions, narrow runs and complete link before choosing two layers for manufacture.
- **Four-layer fallback.** This version uses revision C's uniform USB trace width, retains an inner ground plane and has five fewer vias than Tapered. Ground beside the pair varies along its length. Recheck impedance and the finished stack if the two-layer option fails or a four-layer build costs less.
- **Power.** A fresh ngspice run on the unchanged circuit covered 148 cases plus 19 finer repeats. At a 7.5 ms interval, the 3 V, 20 Ω case reached 2.064 V at both time steps, below the 2.3 V firmware warning. Placement alone cannot resolve this modeled failure. The model excludes layout parasitics.
- **Assembly and cost.** The mechanical screen checks nominal insertion, package and cell clearance, probe and iron access and slider movement. The enclosure, shim procedure and switches are unchanged. The same rectangular envelope can limit panel savings. No supplier pricing or physical measurements were obtained. Compare total costs for 3, 10 and 50 complete units before selecting a build.

The [full validation suite](../../validation/README.md) still targets revision C. Its fixed outline, exact USB width, CAD placements and manufacturing outputs need updating for any adopted layout. Repeat the full suite, including firmware, and review physical test requirements before ordering.

## Reproduce the trials

Use the [validation environment](../../validation/README.md#run-locally) and run from the repository root with KiCad 10 CLI on PATH. The project also recognizes the standard macOS installation. The first command creates isolated projects under `var/placements/` and writes `checks.json`. Use a new output folder to regenerate a study after edits.

```sh
validation/.venv/bin/python pcb/placements/study.py
validation/.venv/bin/python pcb/placements/study.py --check-only
validation/.venv/bin/python pcb/placements/study.py --out var/more-trials Tapered Fallback
validation/.venv/bin/python pcb/placements/compare.py --output var/placements/tapered.png \
  pcb/page-turner.kicad_pcb var/placements/Tapered/page-turner.kicad_pcb
```

[Layouts](layouts.json) specify positions and outline vertices in KiCad millimetres. The assembly origin is (100, 100) with positive Y toward USB. Each case names a version of each rerouted net in [routes.json](routes.json). Each track row gives width, start X and Y, and end X and Y. Each via row gives X, Y, diameter and drill. Unlisted nets come from the reference board. The generator checks its source hash before applying the saved changes.

[study.py](study.py) rebuilds the selected layouts from saved geometry. [fit.py](fit.py) and [cam.py](cam.py) also accept individual boards. The original validators are unchanged. To repeat the section study, install the [local field solvers](../../validation/factory.md#setup) and run `validation/.venv/bin/python pcb/placements/impedance.py`. Results go to `var/placement-usb/`. Run `validation/.venv/bin/python pcb/power.py --strict` to repeat the shared supply check. It exits with a failure while the radio case remains unresolved.
