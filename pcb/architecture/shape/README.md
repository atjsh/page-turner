# Moving keycaps and shell proportions

**Keep the original pad size.** The [deeper stack](long.png) adds 2 mm of depth to clear the nRF5340 antenna exclusion. For the nRF52 comparisons, retain the 44 × 36.5 mm footprint where the cells fit below the board. Growing downward keeps the dish, finger reach, switch spacing and shoulder width of revision C. The 26.6 mm stack gains 5.8 mm below the controls, so check grip and slider access on a physical sample. If the cells must sit side by side, try the wide body with half the pad growth. The larger skirt still moves as one piece with the pad.

[Open all 27 comparison sheets](profiles.pdf) · [Compare pad sizes](pads.png) · [Compare heights](bases.png) · [See the stepped ribs](extended.png) · [Inspect the battery cutaway](../cutaway.svg)

![Top, USB edge, left and corner views at a common scale](ratios.png)

The first four sheets compare proportions, height, pad growth and switch visibility. Each following sheet shows the same four cameras at rest and with each key individually held down by 3.05 mm. Dimensions include feet. Add 1.65 mm to body depth for the slider. Ratios use body depth to width.

## What changes with size

The [eleven bodies](cases.json) produce 23 comparisons including revision C. Width increases outboard of each switch. Depth grows at both ends, and the USB-C port and slider follow the front together. Height grows below the single recessed band. The skirts and shoulders follow the whole base with no fixed upper rim. Only the raised, dished pads take zero, half or all of each cap's growth. Those options coincide when only height changes.

The 19.9 mm switch pitch and 1.2 mm seam stay fixed. In [the CAD frame](../../../cad/single.py), positive Y faces the port, positive X is left when viewing the port and the PCB's key face sits at Z −1.2 mm. The control cap matches the existing underside and socket to within 0.00001 mm³ of Boolean difference.

**The widest pad matters mechanically.** On the wide body, the original pad leaves 9.43 mm of flat shoulder outboard. Full growth keeps that shoulder at 1.90 mm but puts the outer pad root 17.68 mm from its switch, up from 10.15 mm. Half growth brings reach back to 13.91 mm and leaves 5.66 mm of shoulder. The corresponding cap volumes are 2,592, 3,245 and 2,918 mm³ in the first trial. These are proxies for mass and leverage. They cannot predict corner force, wobble or return.

## Concealment changed the switch plate

![Revision C and the first inner lip trial from the slider corner](seam.png)

From the illustrated corner, the depth buffer detects **22.31 mm²** of exposed switch on revision C with the left key down and 1.25 mm² at rest. The first trial adds 0.90 mm moving lips under the seam, a 3.9 × 22.8 mm slot in the plate and four short ribs beside the switch housings. All 22 alternatives clear the four illustrated views. Those are the meshes in the PDF and [first trial results](results.csv).

**Exclude the short ribs from routing.** The [additional corner sweep](angles.csv) found up to 1.21 mm² still visible from shallower angles. The second trial extends the lips locally and steps each rib up into the available cap pocket. The exterior is unchanged. Seven combinations from the main trial and the [deeper stacked appendix](long.png) cleared the **extended** geometry tests in [angles.py](angles.py) and [long.py](long.py). Other proportions remain comparisons pending the same test. Battery fit and electrical checks are separate.

![Stacked body with the left key held down, switch exposure at 21.25 degrees, two switch plates and the underside of a wider moving key](extended.png)

The inset shows the same 9 mm region from the same camera in both trials. Orange highlights the visible switch faces and teal identifies the plate. The short ribs expose 485 switch pixels at the measurement resolution. The extended trial hides all 485 at this angle. The wider case uses the same stepped plate and moving lip.

| Body and pad growth | W × D × H with feet, mm | Depth over slider, mm | Smallest sampled gap to fixed parts, mm |
|---|---:|---:|---:|
| Compact, original | 44 × 36.5 × 20.8 | 38.15 | 0.093 |
| Taller, original | 44 × 36.5 × 23.2 | 38.15 | 0.093 |
| High base, original | 44 × 36.5 × 24.8 | 38.15 | 0.093 |
| Stacked, original | 44 × 36.5 × 26.6 | 38.15 | 0.093 |
| 3:4, half | 48.67 × 36.5 × 20.8 | 38.15 | 0.093 |
| Deeper, full | 48.67 × 40.5 × 20.8 | 42.15 | 0.090 |
| Wide + tall, half | 59.06 × 36.5 × 23.2 | 38.15 | 0.093 |

## Scope of the checks

- Each motion run samples 62 straight presses, opposing 3° tilts at 72 axes and four depths, and 84 nearby poses around the closest approach. The 434 poses compare both moving caps with fixed parts and with each other. Lateral separation uses conservative bounding boxes. The first trial retained at least 0.681 mm with both keys tilted and 0.940 mm with one key at rest.
- The original 26.5 mm underside relief catches the wider sleeve at 2.8 mm travel and 3° tilt on the golden-ratio body. Extending the relief by the added width clears that pose. The script repeats both checks as a regression test.
- The slider moves through 55 positions with a cable present. USB checks include 41 cable positions, a 12 × 6.5 mm shoulder gauge and ±0.24 mm vertical placement shifts. The smallest sampled slider and USB gaps were 0.155 and 0.140 mm respectively.
- The depth buffer samples every 0.05 mm in orthographic projection. The extended trial found no switch pixels in the four standard views or twelve corner directions at rest and with either key down. The standard corner repeats in the sweep. This tests discrete directions and straight presses, and leaves tilted visibility and other viewing angles open.
- **Hold fabrication.** The external models use the Rev C PCB blank at the switch datums, simplified switches and a closed underside. Internal carriers, screws, bosses, board outlines and service openings belong to the [packing study](../packing.py). Recheck their combined solids, assembly path, tolerances and plate flexibility, especially beside the new slot. Measure corner presses, simultaneous return, grip and concealment on samples. The small nominal gaps leave little tolerance for warp or finish.

## Reproduce

Use the [validation environment](../../../validation/README.md), Blender 5.3 with Cycles and Poppler's `pdftoppm`. Run from the repository root. Replace the Blender path where needed. Set `CPU=1` to skip Metal on macOS.

```sh
export PYTHONDONTWRITEBYTECODE=1
validation/.venv/bin/python pcb/architecture/shape/study.py
validation/.venv/bin/python pcb/architecture/shape/angles.py
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 -P pcb/architecture/shape/render.py
validation/.venv/bin/python pcb/architecture/shape/plates.py
validation/.venv/bin/python pcb/architecture/shape/extended.py
```

The first two commands regenerate the CSVs without Blender. Meshes, per-case travel logs and render frames live under `var/architecture/shape/`. Use `study.py --mesh-only` to rebuild only the render inputs. The scripts leave production CAD and PCB files untouched.

To reproduce only the stepped rib comparison, run the extended.py command with the supplied `angles.csv`. It builds three assemblies, invokes Blender and writes `extended.png`. Set `BLENDER` to the executable path if needed.

## Appendix · Long stack

[Compare both stacked bodies at the same scale](long.png) · [Inspect the clearances and outline coordinates](long.json)

The antenna setback study adds 1 mm at each end of Stacked, giving **44 × 38.5 × 26.6 mm** with feet and 40.15 mm depth over the slider. The port and slider move together. The original pads leave 2.9 mm of shoulder at the front and rear, up from 1.9 mm. Both bodies in this comparison use the extended shield.

Long stack retained **0.0916 mm** to fixed parts across 434 motion samples, versus 0.0930 mm on Stacked. The opposing key gap stayed above 0.681 mm. The USB gauge retained 0.140 mm and the slider 0.155 mm. No switch pixels appeared in the four standard views or twelve corner directions with either key down or at rest.

The 2.4 mm blank follows Tapered. Vertices at |Y| ≥ 12.25 mm move 1 mm outward with the ends. The USB and slider drills move forward. Screw notches and key drills stay fixed. The ordered polygon in `profile_xy_mm` uses centered coordinates with positive Y toward USB. With the lower collar and base removed, both bare boards clear the projected upper sleeve by 0.150 mm and the M2 towers by 0.375 mm. All four 1.6 mm shim seats remain covered. Inserting the board with the lower collar present would trap the USB tab. Integrated carrier fit, electronics, antenna performance and populated insertion remain separate checks.

Run `validation/.venv/bin/python pcb/architecture/shape/long.py` to rebuild this appendix alone. Add `--check-only` for measurements without Blender. The original case list and CSVs stay unchanged.
