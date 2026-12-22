# One-piece base and cell access

**Try the 44 × 37.5 × 20.8 mm CR2032 body first if it meets the power gates.** It keeps both key dishes and the existing screw length. The next 24.5 mm option, CR2450, takes 5 mm more depth and 2 mm more height than this trial and has fewer clear approaches to the rim. Neither has demonstrated a reliable finger grip. Compare them using inert gauges and a captive lift strip before deciding on access.

[Exterior views at rest and with either key pressed](views.pdf) · [Base removal and lift strip](service.pdf) · [Power, sourcing and costs](../README.md)

![Five same-scale enclosures at rest in top, front, side and oblique views](sizes.png)

## What changes

Dimensions include feet. Add 1.65 mm to depth for the slider. Each row uses a single cell and its own backing and stops. Sharing a body does not make the batteries interchangeable.

| Cell | Body W × D × H in mm | Diameter × thickness in mm | Positive contact | PH0 length | Ø9 mm probe pairs |
| --- | --- | --- | --- | --- | --- |
| Revision C control | 44 × 36.5 × 20.8 | 20 × 3.2 | 110 | 6 mm | 19/36 |
| CR1632 | 44 × 37.5 × 20.8 | 16 × 3.2 | 110 | 6 mm | 25/36 |
| CR2025 | 44 × 37.5 × 20.8 | 20 × 2.5 | 110 | 6 mm | 13/36 |
| CR2032, CR2032R | 44 × 37.5 × 20.8 | 20 × 3.2 | 110 | 6 mm | 21/36 |
| CR2050B2 | 44 × 37.5 × 22.8 | 20 × 5 | 122 | 8 mm | 21/36 |
| CR2430 | 44 × 42.5 × 22.8 | 24.5 × 3 | 110 | 8 mm | 10/36 |
| CR2450, CR2450R | 44 × 42.5 × 22.8 | 24.5 × 5 | 122 | 8 mm | 10/36 |
| CR2477 | 44 × 42.5 × 25.8 | 24.5 × 7.7 | 122 | 11 mm | 10/36 |

See [cell data sheets](../cells.csv) for the nominal envelopes. The [Murata variants](https://www.murata.com/en-us/news/batteries/micro/2018/1015) reuse the corresponding maximum-size CAD cases. The R suffix does not guarantee identical rim shape or electrical performance. Check the recessed negative face, can seam and smallest actual diameter on every proposed brand. The validation samples use thickness spans as design assumptions.

The assembly datum is between the keys. +Y points to USB and +Z to the keycaps. The 19.9 mm pitch, dished surfaces, switch type, stepped shell profile, side of the slider, screw axes and four board supports stay fixed. The shoulders and skirts follow the longer ends. Stepped ribs behind the keys screen the switch housings. Each end grows by 0.5 or 3 mm, carrying the USB connector and slider at +Y and the radio at −Y. Added height goes below the PCB.

The trial blanks have 979.563 or 1125.693 mm² of laminate after holes and cutouts, versus 951.512 mm² for the control. Each nut tower connects to the sleeve with a short bridge through its notch. All models accept the bare board from below with 0.15 mm projected clearance and retain all four support lands. **These are unrouted blanks.** The assembled parts use the existing Rev C placement file, switch solids and component envelopes. Changes to the power circuit, traces, connector lands, solder fillets and assembly paths still require a fresh PCB review.

## Access trial

![Complete underside, open assembly and cell removed for CR2032 and CR2450](replacement.png)

1. Switch off, unplug USB and face the bottom upward. Use an inert gauge for fit testing. Keep batteries and unsecured units away from children.
2. Use one PH0 driver on both fasteners. Lift off the **whole base**. Feet, four fitted shims and pressure pad stay on it. The solder-joint insulation and both contacts stay fixed to the board. There is no separate battery hatch. The trial base has a flat exterior and a 0.85 mm floor beneath the internal pad recess. Verify stiffness.
3. Lift straight out without levering against the board. Reject a fit that dislodges the film or requires a pry tool. Put the replacement in with its positive face toward the base and negative face toward BT2. A permanent polarity mark and an electrical reverse-insertion check remain necessary. The plus signs in the figures mark the gauges only.
4. Refit the complete base without using screw force to seat it. Check both fasteners, restart and verify pairing and key assignments. Test data retention separately from mechanical service.

Each of eight distinct assemblies includes 78 solids and 3,003 pair checks. [Service results](service.json) include the contact, pad, film, support, screw and control envelopes. Straight withdrawal checks sample 0–16 mm in 0.2 mm steps for screws, plate and gauge. This tests an idealized installation with the rim spring already deflected. It cannot predict extraction force, tilted removal or loose-cell retention with the base off.

**Finger access remains open.** Opposed rigid cylinders approach tangent to the rim and extend 0.65 mm down its side. The screen tests 36 pairs at 5° increments with over 0.05 mm clearance on both sides. Diameters are 4, 6, 9 and 12 mm. Only the CR1632 admits opposing 12 mm gauges, at 8 of 36 angles. The counts describe access for those gauges. A finger, nail or limited-grip hand behaves differently.

### Keep the pull strip attached

![Optional orange PET strip folded, partially raised and upright over each cell](lift.png)

The [lift experiment](lift.json) leaves the fixed 0.10 mm film in place. It adds a 4 × 0.05 mm insulating PET strip along +X, centered at Y = 1.2 mm. The proposed 4 × 4 mm weld sits wholly on uncut film. Two 0.30 mm inside bends wrap the rim. An 8 mm return provides a grasping end. The strip stays 1.4 mm from both contacts at the closest point and 0.175 mm or more from hard guides. See [PET film gauges](https://www.dupontteijinfilms.com/wp-content/uploads/2024/01/Mylar-Specialty-Films-Flexible-Electronics-Brochure.pdf#page=3). No bond process or stock grade has been qualified.

Leaving the folded tail under a flat pad takes the CR2032 face spring down to 1.18 mm in two of 576 samples. A 4.8 mm wide, 0.10 mm deep relief with refitted backing brings that range to 1.230–1.585 mm. CR2450 gives 1.385–1.618 mm. Both clear the sampled base removal and 19 free-end poses from folded to upright. The raised end projects at least 7.575 mm past the collar. These are positional checks with an ideal hinge, no added weld thickness and nominal strip registration. They omit bending forces and the cell's actual lifting path.

**First physical test.** Compare direct pinch and strip on the two shell sizes at both gauge thicknesses. Check that a user can find the end, raise it and lift the gauge without peeling the insulating film, exposing solder, disturbing either spring or pinching the tail during reassembly. Test repeatedly, then inspect weld peel, strip fatigue, pressure distribution, contact continuity and insulation. A failure to keep the film fixed rules out this anchor.

### Two screw options

| Feature | Ordinary countersunk | Proposed captive |
| --- | --- | --- |
| Tool and operations | One PH0, remove both, lift base | One PH0, back out both gradually while lifting base |
| Detached parts apart from cell | Base and two loose screws | Base only if both retainers work |
| Check | Ø4 mm axial tool gauge leaves 0.155 mm to base | Matched movement of screws and plate clears, individual release binds with plate seated |
| Open issue | Loose parts and repeated thread engagement | Neck length, washer, retention force and binding |

The [current screw](https://accu-components.com/us/phillips-countersunk-screws/65898-SIK-M2-6-A2) and [Accu SIKA-M2-6-A2](https://www.accu.co.uk/phillips-countersunk-captive-screws/282185-SIKA-M2-6-A2) provide the 6 mm references. The comparison keeps nominal countersunk heads, M2 × 0.4 threads, two nuts and one driver. An ideal 1.4 mm neck passes a hypothetical split washer of 1.65 mm ID, 4.2 mm OD and 0.25 mm thickness bonded into a Ø4.4 × 0.33 mm pocket. A plain threaded shaft hits that washer. The assumed 3 mm threaded tip leaves only 0.72 mm free travel before catching the retainer. One turn clears, two bind while the base is seated. A coordinated removal sweep clears in the model. Thread geometry, torque, tolerance, head fit, retainer availability, actual neck lengths and longer screw lengths remain unverified.

Keep the ordinary screws as a comparison fixture. A captive closure needs a matched fastener and retainer trial before claiming easier access. Neither passes a child-safety review by simulation. Follow [CPSC guidance](https://www.cpsc.gov/Business--Manufacturing/Business-Education/Business-Guidance/Button-Cell-and-Coin-Battery) and verify secure access, repeated service and abuse resistance.

## Holder comparison

The [Keystone selector](https://www.keyelco.com/userAssets/file/K75p12.pdf) and [mounting guide](https://www.keyelco.com/userAssets/file/K75p38.pdf) support the 110 and 122 families above. CR2050B2 is screened as a 2050 envelope. Keystone lists its own matching negative contacts. Retaining Rev C's [Harwin S7121R](https://content.harwin.com/asset/b2065811-22ac-4b29-8497-b8b2be4014ae/DRG-02326-Technical-Drawing-Datasheet-S7121R-pdf.pdf) face spring is a custom pairing. The 122 trial stretches the 110 proxy to a 5.4 mm body with a 3.5 mm square foot. Actual lip shape, rim contact height and preload require a sample.

| Stock part | Listed cells | Centered rotations without collision | Examples of interference |
| --- | --- | --- | --- |
| [1060 SMT](https://www.keyelco.com/product.cfm/product_id/726) | 2025, 2032 | 0/24 | Switch posts, radio and base |
| [3034 SMT](https://www.keyelco.com/product.cfm/product_id/798) | 2020, 2025, 2032 | 0/24 | Switch posts, Q2 or USB |
| [3008 SMT](https://www.keyelco.com/product.cfm/product_id/786) | 2450 | 0/24 | Radio, USB or sleeve |
| [3009 through-hole](https://www.keyelco.com/product.cfm/product_id/787) | 2450 | 0/24 | Switches, radio or USB, even ignoring uncut lead holes |

[All 96 orientations](holders.json) use the largest solid of each [KiCad STEP model](https://gitlab.com/kicad/libraries/kicad-packages3D/-/tree/master/Battery.3dshapes), flipped 180° about X to the component face, at footprint origin X = Y = 0 in 15° increments. The first two use the standard blank, the others the large one. Remove the custom contacts, film, pad and guides first. Even this partial envelope intersects. Moving the center or redesigning the switch board could change that result. Custom contact pairs are the only candidates advanced to removal and tolerance checks. No stock holder has demonstrated qualified retention.

### Placement changes and failed cases

- The proposed clips sit at radius D/2 + 2.932 mm from center, rotated about +Z from the −X axis. Use 144° for 16 mm, 30° for 20 mm and 299° for 24.5 mm. At the old 30° position the largest clip overlaps C3 and D1. The larger insulating film also touches U2, so move U2 1 mm toward −X.
- A 24.5 mm cell at 297° leaves less than 0.05 mm around the clip land at the screw notch. Narrow the upper notch by 1.15 mm beyond the original screw arc and use 299°. The extra margin around the rotated 3.5 mm square land now screens at 0.45 mm on the large blank, 1.10 mm on the standard one with 20 mm cells, and 0.40 mm with a CR1632. This checks laminate under the land, without copper design rules.
- The short CR2025 stop lost engagement in 9/576 cases. A raised rear stop and two front tangents at ±34° clear the USB metal and recover positive engagement. Other trials use fore and aft flats at radius +0.30 mm and curved guides at +0.43 mm.
- With a 0.50 mm radial enlargement as a displacement stress, the CR2032 trial keeps 0.35 mm to the projected antenna zone and 0.23 mm to the USB shield. The CR2450 trial gives 0.60 and 0.48 mm respectively. The original CR2032 control already reaches the shield at 0.30 mm enlargement. This overtravel comparison deliberately exceeds nominal stops. The zone covers ±9 mm across X from Y = −10.35 mm shifted rearward with the radio. Check actual lateral play, seam geometry, spring travel and RF performance separately.

### How far must the rim contact move?

The [guide measurements](radial.json) sweep each of seven sizes with the full base closed. Use the two trial thickness limits and two diameters, nominal and nominal minus 0.30 mm. Intersect the molded base 0.10 mm into the bottom of the seated gauge. Find the first touch in 72 directions at 5° steps. The following are extremes across the resulting 288 shifts per size.

| Gauge | Largest shift | Reach toward a receding rim | Pushback from an approaching rim | Antenna Y gap | Shield Y gap |
| --- | --- | --- | --- | --- | --- |
| CR1632 | 0.765 | 0.744 | 0.428 | 2.550 | 2.430 |
| CR2025 | 0.761 | 0.721 | 0.535 | 0.550 | 0.337 |
| CR2032, CR2050B2 | 0.761 | 0.729 | 0.535 | 0.550 | 0.430 |
| CR2430, CR2450, CR2477 | 0.638 | 0.723 | 0.448 | 0.800 | 0.680 |

All figures are in millimeters. For the CR2032, keeping the contact centerline on the rim through these positions would require **1.264 mm of total spring movement**, before extra travel for preload. For the CR2450 the span is **1.171 mm**. Test that travel and continuity with both diameter gauges. The screen holds the base at nominal registration and ignores spring force, foam friction and strip restraint. The displacement extremes describe available space at the stops. They do not establish actual slip or safe operation. Oblique travel can exceed the earlier 0.50 mm radial stress. Inspect the strip bend and pad channel at both lateral limits.

### Motion and tolerance limits

[Motion results](motion.json) come from [the existing enclosure generator](../../architecture/shape/study.py), its [stepped internal ribs](../../architecture/shape/angles.py) and [Rev C assembly](../../../cad/single.py). The switch and cap paths sample 434 positions per body through 3.05 mm travel with straight and opposing 3° tilts. The new bodies show no switch housing in the 4 default and 12 extra views across three poses at 0.05 mm pixel pitch. The control shows housing at oblique angles. Minimum key-to-fixed gaps are **0.092 mm and 0.089 mm** on the two trial depths. Check real parts for rubbing, shrinkage and warp. The slider samples 55 positions over ±1.35 mm and leaves 0.155 mm. A cable gauge at 41 positions and three vertical offsets through ±0.24 mm, plus three shield heights, gives 0.140 mm minimum.

The [Rev C stack assumptions](../../../cad/verification.md#fitting-and-servicing-the-battery) use board thickness 2.16–2.64 mm, pad seat error ±0.20 mm, solder 0–0.08 mm, finish 0–0.05 mm and switch-post error ±0.10 mm. Thickness ranges go from nominal minus 0.30 mm to nominal for cells up to 3.2 mm, and minus 0.40 mm to nominal above that. Each assembly gets 64 extreme combinations and 512 Latin hypercube samples with seed 4215. Fit the supports individually once at assembly. Select insulating backing in 0.025 mm increments from measured seat-to-board depth less nominal cell height, 1.425 mm contact space and 0.25 mm compressed foam. The assumed foam recovers two thirds of any reduction in cell thickness. Adhesive thickness must fit inside these allowances.

All revised stacks with fitted shims and plain pads pass the modeled limits. Shims span 0.060–0.990 mm, BT2 spans 1.230–1.568 mm within the geometric 1.2 to below 1.7 mm window, post-to-film clearance stays at least 0.075 mm and stop engagement stays at least 0.233 mm. A CR2430 in the taller shell would need 2.075–3.025 mm backing. Actual spring force at both thickness limits, foam creep and lateral retention remain unverified. Sample counts do not estimate production yield.

## Repeat the checks

From the repository root, `python3 -B pcb/single-cell/fit/verify.py` checks the saved results and expected failures with only the standard library. For a full re-run use [the validation environment](../../../validation/pyproject.toml) with NumPy, SciPy, Manifold, CadQuery, Pillow, ReportLab, plus Numba and Matplotlib. Install KiCad 10 with `kicad-cli` and the STEP library. Set `KICAD10_3DMODEL_DIR` to its 3dmodels directory if outside the standard macOS bundle. Rendering uses Blender 5.3 and Poppler's `pdftoppm`. Run with Python assertions enabled.

```sh
set -e
export PYTHONDONTWRITEBYTECODE=1
PY=validation/.venv/bin/python
FIT=pcb/single-cell/fit
BLENDER=/Applications/Blender.app/Contents/MacOS/Blender
"$PY" "$FIT/motion.py"
"$PY" "$FIT/service.py"
"$PY" "$FIT/holders.py"
"$PY" "$FIT/lift.py"
"$PY" "$FIT/radial.py"
"$PY" "$FIT/underside.py"
"$BLENDER" -b --factory-startup --python-exit-code 1 -P "$FIT/exterior.py"
"$BLENDER" -b --factory-startup --python-exit-code 1 -P "$FIT/underside.py" -- --render
"$PY" "$FIT/views.py"
"$PY" "$FIT/verify.py"
```

Set `CPU=1` to skip Metal on macOS. Intermediate meshes and images go under `var/single-cell/fit/`. The scripts replace the reports and figures in this folder. They leave the production board, shell and firmware unchanged.
