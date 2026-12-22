# CR2032 board comparison

**H4 is the interior review model.** Its USB traces keep the same width to the radio, each capacitor group follows a common pitch, and the two-layer hybrid uses one more via and 23.97 mm more track. F4 is the better choice if minimizing copper length comes first. V4 gives the most even arrangement around the battery.

**Keep fabrication on hold.** All six layouts use the same [revision C schematic](../../page-turner.kicad_sch) and [parts](../../parts.csv) because the [new power paths](../power/) still have unresolved faults. These are placement and assembly experiments. None establishes safe cell isolation, reliable reconnect, six-month operation, USB compliance or production tolerances.

[Six-page comparison](comparison.pdf) · [Functional groups](groups.png) · [Front](front.png) · [Back](back.png) · [Inner planes](inner.png) · [Control overlay](overlay.png) · [Checks by board and net](checks.json)

![Three placements with the complete base removed, first with the CR2032 seated and then with the cell lifted](placements.png)

## What moved

The [overlay](overlay.png) compares the routed reference, the longer rounded fit blank and the straight-edged trial. The [mechanical drawing](../fit/interfaces.pdf) shows the fastener sections. Both look from the service side with the port up, so positive X points left. The board lies between two keys on a 19.90 mm pitch. It measures 37.60 × 31.92 × 2.40 mm within a 44 × 37.5 × 20.8 mm shell. The USB and slider move 0.50 mm toward the port and the radio moves 0.50 mm toward the other end. The key, contact, support and screw centers stay fixed.

The Ø6.90 pillars and matching shoulders recover 6.66 mm² against the same outline with the original clearance. The finished blank after the 12 component holes and shield slots has 972.668 mm² before vias. The rounded trial had 979.563 mm² and revision C had 951.512 mm². All six use the [same retained M2 closure](../fit/README.md).

| Placement | Circuit groups and compromises |
| --- | --- |
| Visual | Two rows of three 1206 capacitors mirror each other at X = ±15.05 with 2.25 mm between centers. The RESET and VDD probes move to free the contact side. |
| Functional | Five capacitors stand across the supply route near U4. The key hole and a shim require separate rows of three and two. C3 stays by the battery branch. R5 and R7 line up beside Q2. |
| Hybrid | A straight row of three at X = 15.10 faces two at X = −14.35, both at 2.45 mm pitch. The contact, protection diode and resistor split off C8. U2, C1, C2, R6 and D2 group together. |

The three layouts keep D3, D4 and both CC resistors by the port, C13 near the sense input, the regulator by its bypass parts and TP2 and TP3 beside the radio. The four-layer versions use two inner ground planes. Both versions route signals only on the outer faces. The two-layer board reserves the reverse side below the pair, widening the parallel traces while keeping connector and radio lands unchanged.

## Routed boards

Distances sum segment centerlines across both faces. Supply includes CELL, LIMIT, SOURCE, USB5, VBUS, REG, SOFT and VDD. SOURCE includes all branches to the storage bank. These totals exclude via barrels and copper pours. Loop inductance and voltage loss need separate analysis. The shim gap measures the nearest component land to a Ø1.60 support shim, excluding tented vias.

| Board source | Total mm | Supply mm | SOURCE mm | Vias | Shim gap mm | Minimum bearing area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [V2](V2.kicad_pcb) | 444.19 | 269.43 | 68.61 | 54 | 0.326 | 96.66% |
| [V4](V4.kicad_pcb) | 443.69 | 269.43 | 68.61 | 54 | 0.326 | 96.66% |
| [F2](F2.kicad_pcb) | 443.95 | 270.59 | 77.87 | 51 | 0.300 | 96.89% |
| [F4](F4.kicad_pcb) | 408.23 | 236.00 | 77.89 | 51 | 0.300 | 96.89% |
| [H2](H2.kicad_pcb) | 451.81 | 280.69 | 81.47 | 53 | 0.326 | 96.66% |
| [H4](H4.kicad_pcb) | 427.84 | 256.37 | 91.08 | 52 | 0.326 | 96.89% |

F4 saves 19.61 mm and one via over H4. V4 uses the shortest SOURCE network and the longest overall routing among the four-layer candidates. The 2.40 mm thickness is a mechanical constraint in this comparison. A thinner two-layer board would need a new stack and another closure, contact and key-height study.

### Failed attempts and corrections

- **Visual.** Early routes trapped RESET or SWDIO beside U1. Moving TP4 to (−17.82, −6.10) and TP5 to (−10.20, −12.35) allowed the two-layer route. Reusing those non-USB routes on four layers cleared the probe connections. Both placements remained identical.
- **Functional.** A disconnected ground island by R10 needed a stitch. An early connected version still hit the base at C9 and the shim at R7. Moving R7 beside R5 and shifting C9 cleared the package bodies. The land check then found a 0.20 mm shim overlap even though the 3D bodies cleared. Moving C9 toward the port again to Y = −3.60 and adjusting C8, C10 and C11 leaves 0.30 mm to the land.
- **Hybrid.** A 426.76 mm route passed KiCad DRC but a via met a mask opening and the return under USB_N was missing 0.00117 mm². New ground stitches and a wider exclusion for other vias restored mask and return clearance. The replacement uses 1.08 mm more track.

### USB and export checks

All six have a continuous connected reference under both traces and a 0.10 mm margin in the plotted-copper check. The two orientations have 2.827 and 1.082 mm skew on two layers, 2.935 and 0.974 mm on four. The [separate impedance sweep](../usb.json) samples local cross sections along both traces. It cannot model the complete connector, terminations or transition fields.

| Stack | Parallel portion | Important limitation |
| --- | --- | --- |
| Two | 0.96 mm wide, 0.28 mm gap, 11.90 mm long, side ground 0.36 mm away | The 0.20 mm ends reach about 118–181 Ω in the local screen, beyond the project's 76.5–103.5 Ω window. A combined 26.38 mm of the two signals misses. |
| Four | 0.20 mm wide, 0.30 mm gap, 16.715 mm parallel, nearest side ground 0.181 mm away | Side ground varies along the pair. Nominal sections lie inside the window, but the close etch corner falls near 74 Ω. Confirm actual stack and etch limits, then test a coupon and both plug orientations. |

[Build checks](build.py) compare component positions across layer counts and every USB segment across layouts in each stack. KiCad 10.0.9 ERC, DRC, unconnected and schematic parity checks returned no issues at enabled severities. KiCad leaves global-label, junction, simulation-model and footprint-filter ERC checks and via-centering, tuning, footprint-filter and component-type DRC checks disabled. Independent checks compare all 154 logical pins to [circuit intent](../../../validation/intent.txt), verify 52 courtyards, 45 BOM references and 43 SMT poses, then re-read fresh drill, mask, paste, copper and IPC exports. See [CAM implementation](../../placements/cam.py) for the radio land pattern, antenna exclusions and USB continuity tests. Each project records its board and input hashes.

**Physical risks.** Verify the actual Whale MINI -03 sample before freezing its drill pattern. The extra stake from the related -01 drawing would approach or intersect C9 on V/H and C8 on F. All seven top probes clear a vertical Ø0.65 gauge by at least 0.695 mm. The best of eight Ø0.80 iron-tip approaches at each of four key pins leaves at least 0.170 mm. Check real fillets and tool angle. Confirm via tenting under the supports, radio behavior with the cell installed and repeated removal with the [mechanical checks](../fit/README.md).

## Space for a future power circuit

The [36 packing trials](space.csv) use the [candidate package dimensions](../power/parts.csv). Retain the actual courtyards of unchanged components, then replace the removed or resized packages. Keep the first two, four or six storage positions in C3, C7, C8, C9, C10, C11 order. A 0.10 mm grid excludes the rim, screw cutouts, supports, terminal access, antenna and the wider USB corridor. Above 1.10 mm height it also excludes the central 10.43 mm radius. Tall packages go first, largest area first, choosing the nearest opening to the original group in either orientation.

With four capacitors, all three layouts accept the 14 shared, 13 split or 19 converter-related replacement envelopes. Some packages land 13.18–22.76 mm from their intended group. With six capacitors, the hybrid shared path leaves U7 unplaced. This is a greedy placement result. A compact current loop still needs a new layout. Inspect the [3D package checks](../space/results.csv) before inferring height clearance. None of these power experiments is present on the six routed boards.

## Assembly and small batches

The [batch estimates](batch.csv) apply to all three placements. They retain the [single-cell cost model](../../single-cell/batch.py), adjusting bare-board cost for the trial area. They include a CR2032, a $2 captive hardware allowance per unit and labor at $20/hour. These estimates omit yield losses and supplier-specific impedance, process and tooling charges.

| Finished / populated / bare | Two-layer cash | Four-layer cash | Two-layer each with labor | Four-layer each with labor |
| --- | ---: | ---: | ---: | ---: |
| 3 / 3 / 5 | $235.94 | $246.16 | $87.87 | $91.28 |
| 3 / 5 / 5 | $293.50 | $303.72 | $107.06 | $110.46 |
| 10 / 10 / 10 | $580.60 | $601.04 | $65.73 | $67.77 |
| 50 / 50 / 50 | $2,584.13 | $2,686.35 | $58.82 | $60.86 |

All six assume one populated face, selective solder for the USB shell, and hand fitting two reverse-side switches. The proposed sequence leaves the seven probes and four terminals accessible before installing the collar, slider, insulation, fitted shims and full base. Use an inert cell gauge for service tests. An energized prototype requires separate electrical clearance.

## Reproduce

Run from the repository root with the [validation environment](../../../validation/README.md), KiCad 10 and Poppler. The checked-in boards preserve the exact routed copper and UUIDs. The build copies each source into its own project with the control schematic, purchasing list, design rules, models, libraries and closure manifest. Existing board edits block replacement.

```sh
set -e
export PYTHONDONTWRITEBYTECODE=1
PY=validation/.venv/bin/python
B=pcb/cr2032/boards
"$PY" "$B/build.py" --materialize-only
"$PY" "$B/build.py" --record
"$PY" "$B/space.py"
"$PY" "$B/draw.py"
python3 -B "$B/verify.py"
```

Open `var/cr2032/boards/H4/page-turner.kicad_pro` for the review project. Use `build.py H4` to repeat just that board's checks without changing the saved comparison. The standard-library verification reads archived hashes, geometry, costs and adverse cases. After changing a board, regenerate the [assembly checks](../fit/README.md#repeat) and [USB sweep](../usb.py) as well.
