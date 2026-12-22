# Power packages inside the closed enclosure

**Allow Q2 to move during the next layout.** Its original position leaves just 0.125 mm beneath the insulating film. Moving it away from the CR2032 allows 11 of the 12 four-capacitor trials to place all listed bodies and clear a 0.20 mm increase in package height. Hybrid with shared storage leaves U7 unplaced in that rerun. No trial contains a physical implementation of X1 or new copper. Continue the [power investigation](../power/comparison.csv) before routing.

[Two-page package maps](layouts.pdf) · [All 36 comparisons](results.csv) · [Coordinates and collisions](positions.json) · [Moving Q2](relocated.json)

![Fixed Q2 trial maps for three layout styles and four power circuits](layouts.png)

## What fits

Counts cover the visual, functional and hybrid placements. Each case must place every listed power body and have no positive-volume intersections at nominal height to count. SW3 uses the fixed slider assembly. The four-capacitor rerun also has to clear the extra 0.20 mm height screen. A placement miss applies only to this search order and these occupied positions.

| Source architecture | Two storage capacitors | Four | Six | Four with Q2 free and taller bodies |
| --- | --- | --- | --- | --- |
| Shared storage | 3/3 | 3/3 | 2/3 | 2/3 |
| Separate rails | 3/3 | 3/3 | 3/3 | 3/3 |
| Regulated battery | 3/3 | 3/3 | 3/3 | 3/3 |
| Common converter | 3/3 | 3/3 | 3/3 | 3/3 |

- **Original placement.** The two misses across the original and moved searches are both U7 on hybrid boards with shared storage. The original six-capacitor trial misses it. With four capacitors the first search fits U7 at (14.8, −0.05), 22.762 mm from its placement anchor. Releasing Q2 for the second search changes which space is available. The four-capacitor search then misses U7. An incomplete group cannot advance.
- **Contact with the film.** Holding Q2 at (10.22, 5.58) puts its 1.20 mm body under the edge of the 0.10 mm PET film. Adding 0.10 mm on every side of each package and 0.10 mm of height gives zero intersections among placed bodies. Increasing height alone by 0.20 mm intersects the film at Q2 in all 36 cases. These are geometric sensitivities with the film held fixed. They do not predict manufacturing yield or deformation.
- **Moving Q2.** Vacate its original site, preserve its package, keep the switch and USB fixed and rerun all added parts. Q2 moves 7.251 mm on V and H, and 6.393 mm on F. Among the 11 complete groups, the nearest package-to-body gap is at least 0.325 mm at nominal height. The smallest gap to film is 0.325 mm at L1 for H with battery conversion and 0.425 mm elsewhere. This trades local clearance for a new USB power layout.
- **Converter grouping.** With four storage capacitors, U8 and L1 land 6.810 mm apart center to center on V and F with battery conversion. H separates them by 17.933 mm. Common conversion gives 7.913–7.927 mm. Reserve the converter, inductor and local capacitors together before other parts in a routing attempt. Check the vendor layout and current loops explicitly. Center distance cannot establish electrical performance.
- **Fasteners.** At four storage capacitors we also compare the placed packages with [eight closure options](../fit/closures.json) and their matching cutouts. The extra third pillar conflicts on every layout. The one-screw tabs leave the static package volume clear but [fail the opening motion](../fit/tabs-access.json). Only the selected two retained M2s share a tested board interface across all six routed control boards.

## How to repeat

The input [part envelopes](../power/parts.csv) give width, depth and height. The [planar search](../boards/space.py) reserves solder access, drills, alignment features, USB routing space, the radio exclusion and existing courtyards. It places new parts on a 0.10 mm grid in either orientation. Two- and four-layer controls share their body positions within each style. The script checks this equality before using one physical fixture per style.

The closed 3D assembly uses the selected base, screws and retainers, shims, feet, both switches, insulation, pad, cell, contacts, radio, USB and fixed non-power bodies. Each proposed component uses a rectangular solid at Z = −3.60 extending toward the base by its tabulated height. Reused bodies retain their routed positions and angles. New or changed packages take the search coordinates. A pair screen measures gaps between each candidate package and the other packages and fixed obstacles. The second search reruns four-capacitor cases with Q2 also considered movable. Diagrams project the nominal boxes from below and use simplified gray symbols for fixed parts.

The search omits X1 because its implementation and physical package are unresolved. No allowance is made for its routing, programming, timing parts or probes. The geometry also omits new copper, land patterns, solder shape, supply tolerances, assembly order and joint motion. A space result cannot replace KiCad routing, DRC, a power test or a physical sample.

Use the [validation environment](../fit/README.md#repeat) and run from the repository root with the six board projects materialized.

```sh
set -e
export PYTHONDONTWRITEBYTECODE=1
PY=validation/.venv/bin/python
"$PY" pcb/cr2032/boards/build.py --materialize-only
"$PY" pcb/cr2032/space/assess.py
"$PY" pcb/cr2032/space/sheets.py
python3 -B pcb/cr2032/space/verify.py
```

The final command needs only the standard library and checked-in data. It verifies all 36 original and 12 moved package lists and dimensions against the current part table, checks agreement with the planar outcomes and preserves the negative controls.
