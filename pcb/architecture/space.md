# Spare placement area on Tapered

**Seven branch parts and one test pad fit the existing Tapered outline in plan view.** The closest two placement boxes are 0.30 mm apart. The nearest front trace box is 0.345 mm away, the board edge 3.507 mm and the antenna exclusion 4.675 mm. Both original contact sites remain reserved. This supports a placement trial with the ISP1907-HT board. A second powered path still needs schematic, routing and mechanical verification.

## One possible arrangement

The parts duplicate the [second branch in the transient model](power/transient.py). The extra probe site is a separate allowance for access to the second sense node. The table uses millimetres on F.Cu, positive Y toward USB. Add 100 to both center coordinates for KiCad. Dimensions are oriented placement boxes including the pads. Reference names identify copies and leave existing parts in place.

| Added part | Existing footprint | Center X | Center Y | Width × depth |
|---|---|---:|---:|---:|
| Blocking diode D1B | D1 | 4.0 | −4.0 | 3.50 × 3.35 |
| Current limiter R3B | R3 | 7.2 | −4.3 | 1.15 × 2.75 |
| Divider R12B | R12 | 3.6 | 2.7 | 0.85 × 1.75 |
| Divider R13B | R13 | 2.4 | 2.7 | 0.85 × 1.75 |
| Divider R14B | R14 | 4.8 | 2.7 | 0.85 × 1.75 |
| Divider R15B | R15 | 3.6 | 4.3 | 1.75 × 0.85 |
| Filter C13B | C13 | 3.6 | 5.5 | 1.75 × 0.85 |
| Sense test pad | TP1 | −2.6 | 2.7 | 1.30 × 1.30 |

## Method and limits

[The script](space.py) verifies the board against the local inspection hash and reads its actual Edge.Cuts. It checks each new box against the source lands, front courtyard and [package envelope](packing.py). It reserves existing bodies, lands, rectangular front courtyards, 59 vias, all 232 front trace bounding boxes including trace width, screw towers, shims, connector and slider, switch holes and possible additional stakes. The key bodies sit on the opposite face. The 18 mm antenna strip starts at Y −10.35 mm and the central 3.2 mm USB corridor stays free of added parts.

A 0.1 mm grid tests both orthogonal orientations with 0.30 mm clearance. The search places the power parts near (4, −4) and sensing parts near (3.6, 2.7), choosing the nearest remaining center each time. A second polygon check verifies all eight boxes together. [The results](space.json) count overlapping candidate sites before adding new parts. Those counts do not represent simultaneous capacity.

In projection the new boxes clear the four switch soldering sweeps by at least 0.506 mm with a 0.8 mm tip offset 0.77 mm. The test pad has 0.675 mm around a centered 0.65 mm probe before tray installation. Check tool shafts, heights, insulation, lid and tray contact routes in the combined assembly. The pad lies across the USB corridor from the divider, so connecting it may need a different position. No new copper, vias, nets, carrier terminals or ADC assignment were tested. Ground fill, return paths, reverse-current limits, DRC, radio changes and alternative protection packages remain open.

## Reproduce

Use the [validation environment](../../validation/README.md). Run `boards.py` first only when creating a fresh board workspace. With the inspected boards already present, run just the second command from the repository root.

```sh
validation/.venv/bin/python pcb/architecture/boards.py
validation/.venv/bin/python pcb/architecture/space.py
```
