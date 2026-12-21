# Mechanical checks

**Hold fabrication.** The revised assembly clears the sampled motions. Release still depends on the exact switch underside, contact force, dimensional tolerances and the [electrical checks](../pcb/README.md). The [materials list](materials.csv) covers one enclosure. The PCB parts list covers the electronics and hand-soldered switches.

[Current sections](../validation/evidence/sections.svg) · [Baseline sections](../validation/evidence/sections-baseline.svg) · [Combined report](../validation/)

## Reproduce the fit study

Run from the project root after installing the validation environment and KiCad 10 with its 3D library. Set `KICAD10_3DMODEL_DIR` if the library is outside the standard macOS or Linux path.

```sh
VALIDATION_OUT="$PWD/var/validation/fit-study" validation/.venv/bin/python validation/mechanical.py
```

The command returns a nonzero status for incomplete qualification. Read `mechanical.json` under the output directory. Open `fit/sections.svg` for the top view, horizontal section through the cell, USB section and slider section. Run the same validator from an archived project root with a separate output directory to compare identical views.

- `fit/board.step` is a board-only KiCad export. The checker adds back the missing outer copper and solder mask from the Gerber job for the thickness comparison. It compares all profile vertices, notches, holes and slots to [layout.py](../pcb/layout.py).
- `fit/index.csv` lists seven unscaled millimetre parts and seven inspection coupons. Each STL is reimported and checked for one closed solid. Check the wall rays and selected sections in `wall-rays.csv` and `sections.csv`. These meshes have no print or coating compensation.
- `fit/key-paths.csv`, `slider-paths.csv`, `detents.csv`, `cable.csv`, `tools.csv` and `stack.csv` record the motion, access and tolerance cases. Distances are capped at the search radius. Use the minima to locate near misses. The samples cannot rule out contact between poses.

The assembly datum sits between the keys. +Y points to USB and +Z to the keycaps. From the port side, SW1 at +X is the left arrow (CAD `Right plateau`) and SW2 at −X is the right arrow (CAD `Left plateau`). The [Blender scenes and web model](README.md) show revision C. The finish portraits and film show the earlier geometry.

## Changes from the original assembly

The body remains 44 × 36.5 × 20.8 mm including feet and 38.15 mm deep with the slider. Keycap profiles, 19.9 mm pitch, USB centre and slider face stay fixed. The squircle is the print candidate. The bevel and round variants receive static collision checks.

| Feature | Earlier | Revised | Why |
| --- | --- | --- | --- |
| Slider travel studied | ±1.10 mm | ±1.35 mm | Eight of 24 combinations previously exceeded the study. The worst stop needs ±1.25 mm. |
| Slider guide and backing widths | 4.44 and 9.90 mm | 4.90 and 9.40 mm | The fork floor also moves down 0.25 mm to accommodate the component face. The neck and thumb pad stay in place. |
| Front sleeve above the board ledge | Y up to 17.005 mm | Y up to 16.52 mm | Tilt clearance rises from 0.0049 to 0.0930 mm. |
| USB opening | 8.71 × 2.94 mm | 9.10 × 3.45 mm | The former throat touched the plug at a 0.24 mm board shift. The lowest revised gap is 0.140 mm at the shield. |
| Board supports | Four rigid posts at nominal board height | Four posts shortened by 0.55 mm with fitted shims | The board seats against the key-side ledge. The component face moves with thickness. |
| Pressure pad | Flat seat | Ø15.8 × 0.45 mm pocket | A local 0.15 mm underside boss preserves 0.90 mm of floor. It sits 0.20 mm above the nominal desk plane. |
| Cell stops | Four curved guides | Taller guides and two flats at Y = ±10.10 mm | For a centred Ø20 mm cell the stops leave 0.25 mm to the antenna zone and 0.13 mm to the USB shield at the respective travel limits. |

The slider study checks 24 paths with a cable fitted. Lever widths are 1.30 and 1.32 mm, half strokes are 0.75 and 0.85 mm, and offsets are −0.17, 0 and +0.17 mm. At the three board thicknesses the revised fork clears and engages in 72 of 72 stop cases. The former fork missed or interfered in 24. Minimum stop clearance is 0.255 mm, falling to 0.155 mm at the extra 0.10 mm of study travel. The KiCad PCM12 reference STEP has a 1.30 mm lever centred at −0.58 mm and Ø0.80 mm pegs in Ø0.90 mm holes. Check both real detents, location, force and retention.

The key study checks straight and opposing 3° tilts, including simultaneous presses to 3.05 mm. The closest fixed part occurs at 2.75 mm depth. The minimum projected gap between the caps is 0.682 mm. The [USB4215 drawing](https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/6328/USB4215-03-A.pdf) informs the 2.05 mm plug shoulder setback and 6.5 mm height. The 12 mm width is a test gauge. Verify actual cable mouldings.

## Open dimensional risks

- **Switch underside.** The [related Kailh -01 drawing, page 1](https://www.kailhswitch.com/uploads/15927/files/CPG1353S01D02-01-data-sheet.pdf) has the same terminal offsets of (3.8, −5) and (5.9, 0) relative to SW2, rotated 180° at SW1. The design enlarges the terminal and centre holes from Ø1.20 and Ø5.00 to Ø1.30 and Ø5.10 mm. The reference also shows a third stake and a 2 × 1.5 mm slot. **The PCB has no such slots.** Check the actual CPG1353S01D02-03 at assembly coordinates (−15.10, 5) and (15.10, −5). If present, provide the required holes and repeat routing and clearance checks before ordering. Confirm post projection, terminal length, plate engagement, stem cross, cap grip and key return. The internal switch model is illustrative.
- **Walls and alignment.** Sampled minima are 0.835 mm on the sleeve, 0.849 mm on the skirts and 0.900 mm on the base. [PCBWay SLA guidance](https://www.pcbway.com/rapid-prototyping/3D-Printing/3D-Printing-SLA.html) gives a 0.8 mm wall minimum and ±0.2 mm accuracy for small parts. Several margins are smaller. Measure coupons after curing and finishing. Keep paint and polish off the stem socket, guide, USB opening and seating surfaces. Check side play and registration under spring load, especially the cell, J1 and antenna. The lateral calculation assumes X = 0.
- **Contacts.** The [Keystone 110TR](https://www.keyelco.com/userAssets/file/K75p12.pdf) uses a 3.5 mm square pad at radius 12.932 mm. The [110/112 layout](https://www.keyelco.com/userAssets/file/K75p38.pdf) implies about 12.95 mm. BT2 is a different negative contact. Its 1.90 × 3.10 mm land follows the [Harwin S7121-42R drawing](https://content.harwin.com/asset/b2065811-22ac-4b29-8497-b8b2be4014ae/DRG-02326-Technical-Drawing-Datasheet-S7121R-pdf.pdf). Harwin gives 1.2 mm minimum height, 1.5 mm working height and 1.7 mm nominal free height. The 1.2 ≤ height < 1.7 mm range screens geometric travel only. Verify both contacts remain loaded and insulated at all extremes. The model assumes positive rim contact and omits spring deflection during insertion.

## Fitting and servicing the battery

**Use inert gauges during fit work. Disconnect USB and switch off.** Keep loose cells and any unit with a damaged or unsecured cover away from children. See [CPSC coin-cell safety guidance](https://www.cpsc.gov/Safety-Education/Safety-Education-Centers/Button-Cell-Coin-Battery-Information-Center). A screw closure alone does not establish child safety. Screw captivity, abuse resistance and retention through repeated service remain open.

1. Seat the two [M2 nuts](https://www.accu.co.uk/hexagon-nuts/456429-HPN-M2-C8-Z) from the key side. Insert the populated board from below. Fit the plate and switches from above. Verify iron clearance and resin heat resistance before hand soldering. Fit the slider fork and collar from below, then the caps from above.
2. With no cell fitted, check all four support gaps individually. Select insulating shims including adhesive so the board touches each support without bowing. Measure the closed distance from the pressure pad seat to the component face. For this study the backing thickness is that distance minus 4.875 mm, rounded to the nearest 0.025 mm with zero as the minimum. It is 0.475 mm nominal. Reject a fit that requires force or leaves the board loose.
3. Retain the 0.10 mm PET film over the solder joints with both contact cutouts aligned. Use isolated two-terminal dummy cells at 2.90 and 3.20 mm thickness. The negative face goes toward BT2 on the PCB. The positive face points toward the pressure pad, with the rim against BT1. Confirm insulation, contact height, continuity, clearance to the USB shield, and no load on switch posts. Never use the screws to force a misaligned cover shut.
4. Fit the base and both [M2 × 6 PH0 screws](https://accu-components.com/us/phillips-countersunk-screws/65898-SIK-M2-6-A2). Verify engagement, compression and continued isolation through repeated removal. For cell access remove both screws and lift the service plate with its pads. Check the film and shims each time. Use a real primary CR2032 only after the electrical safety review, including reverse current. Never charge the cell.

The sensitivity study uses [board thickness](https://www.pcbway.com/pcb_prototype/PCB_Manufacturing_tolerances.html) 2.16–2.64 mm, cell thickness 2.90–3.20 mm, assembled seat error ±0.20 mm, solder 0–0.08 mm, finish 0–0.05 mm and post length error ±0.10 mm. The assumed foam height changes linearly from 0.25 mm with the thick gauge to 0.45 mm with the thin gauge. The foam and backing share one CAD volume.

Across 64 corners and 512 Latin hypercube samples with seed 4215, the prior fixed supports and pad exceeded the screen in 447 cases. The fitted model stays within the screen with support gaps 0.060–0.990 mm, spring heights 1.330–1.535 mm and at least 0.075 mm post-to-film clearance. The assumed seat, finish, solder and post bounds need supplier confirmation. Measure the foam response, adhesive thickness, creep, seating forces and individual package heights before treating these figures as achievable.
