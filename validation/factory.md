# Factory review on a local checkout

Run [factory.py](factory.py) from the project root after the KiCad exports and assembly drawing have been regenerated. It reads the current PCB, parts register, mechanical datums and the **same revision's** files in `$VALIDATION_OUT/review/`. An archived two-layer baseline can run from its own checkout with the current script and virtual environment. Neither the checks nor the solvers upload design data.

## Setup

Use the shared locked Python 3.12 environment, KiCad 10 CLI and Poppler’s `pdftotext`. The optional setup command needs curl, make, a C compiler and a C++20 compiler. It downloads checksum-pinned sources for [atlc 4.6.1](https://packages.debian.org/trixie/electronics/atlc) and the [KiCad 10.0.9 coupled microstrip calculator](https://github.com/KiCad/kicad-source-mirror/tree/10.0.9/common/transline_calculations), then compiles both locally. No system install or graphical application is required. Run setup once or provide those executables under the same paths.

```sh
export VALIDATION_TOOLS="$PWD/var/validation"
export VALIDATION_OUT="$VALIDATION_TOOLS/candidate"
validation/.venv/bin/python validation/fab_tools.py
validation/.venv/bin/python validation/factory.py
```

The offline check expects `atlc/bin/atlc` and `kicad-z/calc` in `VALIDATION_TOOLS`. Use `KICAD_CLI` if KiCad is outside PATH and the default macOS installation. A failed requirement or an incomplete calculation returns nonzero. Physical checks remain open even when all software checks pass.

## Reading the results

- `factory.json` contains the measured results. `review-only.zip` and `factory.sha256` identify the input files and archive. The ZIP is **on hold**, even when generated during a failed run. The checker extracts a fresh copy, verifies CRC and byte identity, then uses that copy throughout.
- `factory-overlay.svg` shows independently parsed Gerber layers with the drill cuts in their original registration. All layers are viewed from the component face. Red on the layer 2 data overlay indicates missing ground. The lighter red rectangle marks the radio exclusion. Curves in this visual aid are simplified to 2 µm. Inspect the original plots and all stake slots in a CAM viewer before ordering.
- `impedance/sections.csv` records the geometry and solver results. The corresponding RGB bitmaps are atlc inputs. The numbers in file names use zero-based row order. The last row uses `fine.bmp`.

## What is checked

The adapter supports this project's two- and four-layer stacks, through barrels, round holes, routed slots, straight tracks, filled zones, and rectangular, circular and oval pads. Unexpected CAM primitives, ambiguous regions, parser warnings or missing tools block a passing result. The X2 role, side, units, polarity and origin must agree with the KiCad job. The profile must be one ring matching both the board and the CAD centerline. The job span includes the 0.05 mm plot stroke.

Gerbonara reads each layer. Shapely applies exposures in order and subtracts the actual drill voids. A plated rim may join copper on any layer it touches. A clear internal antipad or an unplated hole creates no connection. The resulting islands are probed against IPC-D-356, including vias, repeated shell pads and individual no-connects. Probe positions allow 2 µm for IPC quantization. Source and plotted copper are also compared as filled shapes, with less than 0.00001 mm² residual per layer. This catches geometry changes even when connectivity survives.

The [PCBWay capability tables](https://www.pcbway.com/capabilities.html) inform a nominal 35 µm copper and green mask screen. These project checks use 0.127 mm routed width, 0.1524 mm outer and 0.127 mm inner different-net spacing, 0.25 mm copper to milled edge and unplated hole, 0.1016 mm mask webs, 0.15 mm minimum annulus and an 8:1 maximum drill aspect ratio. Via pairs need 11 mil edge spacing and other hole pairs 16 mil. Plated slots need at least 0.5 mm width and 2:1 length to width. **The supplier must review the selected process.** In particular the nominal 0.20 mm minimum component ring is below the 10 mil recommendation in the advanced 35 µm process table. Confirm slot plating, finished dimensions, selective soldering, actual tenting under U1, mask registration and stencil reduction.

The [ISP1807 drawing](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=13) supplies the reduced land geometry, including the detailed 0.375 and 0.775 mm dimensions. The drawing and rounded SMT prose merit supplier review. All copper layers and drill holes are checked against the 18 mm exclusion. Only U1's isolated mechanical pads 65–78 on the front are exempt. A centered 20 mm cell provides a nominal reference. The mechanical suite checks movement and nearby hardware. Confirm radio performance with the installed cell and enclosure.

The BOM, SMT centroids, drawing labels, position table and purchasing records are compared by reference. The current purchase plan covers three factory boards, two sets of hand-installed switches and hardware, and two separate cells. The two-layer archive predates the drawing and purchase register. The current front-only assembly uses a drawing in lieu of a legend. Confirm board side, pin 1, feeder rotations, BT1 at −30°, and acceptance of this drawing with the assembler.

## USB limits and model uncertainty

A disposable KiCad board with widened trunks must trigger both the actual width rule and the differential gap rule. Separate tests introduce a wrong connector pin assignment, copper in the antenna area, a routed slot deletion, a real Gerber trace cut and bridge, lost apertures, a rotated contact and wrong assembly inventories. A plated and unplated test fixture checks barrel joining independently.

The route graph is split at branches. It must be a tree on F.Cu with no extra dangling ends. For each plug orientation the check measures U1 to both J1 contacts and the unused branch. The [TI routing note](https://www.ti.com/lit/an/swca124/swca124.pdf#page=2) informs the 3.81 mm skew ceiling, branch length below 5.08 mm, continuous ground and 90 Ω target. The project also flags 5 mm or more beyond the nominal pair spacing plus 50 µm, as a proximity heuristic. Return coverage uses the full routed width on the neighboring filled layer, excluding drilled voids. Registration error, plane-edge fields, pads and launches still need review.

KiCad calculates the bare coupled microstrip at 100 MHz. atlc solves a symmetric odd-mode half-section, with a grounded symmetry wall, reference plane and finite grounded enclosure, doubling the odd impedance. The 4-layer case uses a 5 µm raster and 2.5 µm nominal repeat. The two-layer baseline uses 20 and 10 µm grids and assumed Dk 4.2 for a coarse comparison with an ideal plane. The actual baseline plane has breaks. Mask Dk 3.7 is assumed, with a uniform cover over horizontal surfaces. Side fill is represented at its nearest trunk spacing or omitted. Neither model includes the connector, discontinuities, roughness or etch taper.

A nominal screen requires both the KiCad bare and fine-grid atlc covered estimates within 90 Ω ±15%, with under 4 Ω grid change. This is an engineering screen, independent of any USB certification. Illustrative sensitivity cases change width and dielectric thickness by roughly 10% at fixed trace pitch, Dk by 0.2, copper and mask by 5 µm, and side fill. Those variations are assumptions. At least one corner can leave the nominal screen. Retain the supplier hold for [stack availability](https://www.pcbway.com/multi-layer-laminated-structure.html), the actual pressed dielectric and foil, solver differences, impedance coupon, and assembled USB behavior in both orientations.
