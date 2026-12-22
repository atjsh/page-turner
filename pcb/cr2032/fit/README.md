# CR2032 enclosure and full-base access

**Engineering model for H4.** Keep two diagonal M2 screws, narrow both pillars and capture each screw independently in the removable base. The model clears the trial motions. A real retainer and contact-pressure test are still necessary. Keep manufacturing on hold. The drawing and media use the plain pressure pad. The insulating pull strip remains an access experiment.

[Dimensioned overlay and screw sections](interfaces.pdf) · [Closure trials](closures.json) · [H4 assembly checks](H4.json) · [H4 opening and cell gauges](H4-access.json)

![Board outline over revision C and axial sections of the seated and loosened captive screw](interfaces.png)

## What moved

The board sits between the dished keys and the removable underside. Coordinates are in mm with +Y toward the port, +Z toward the keys and X = Y = 0 halfway between keys. Looking at the port from outside, the slider is on the left. Viewing the underside with USB at the top also puts +X on the left.

| Interface | Rev C | Previous single-cell trial | New engineering model |
| --- | --- | --- | --- |
| Outer W × D × H with feet | 44 × 36.5 × 20.8 | 44 × 37.5 × 20.8 | 44 × 37.5 × 20.8 |
| USB front Y and slider center XY | 16.73 and (11.65, 12.65) | 17.23 and (11.65, 13.15) | Same as trial |
| Radio center and rear antenna exclusion start Y | −10.35 | −10.85 | −10.85 |
| PCB area excluding component holes and slots, before vias | 951.512 mm² | 979.563 mm² | 972.668 mm² |
| Posts and fasteners | Ø7.35, loose screws | Ø7.35, loose screws | Ø6.90, retained screws |

The [control CAD](../../../cad/single.py), [earlier cases](../../single-cell/fit/motion.json) and [new interfaces](../boards/interface.py) keep key centers at X = ±9.95, the USB centerline at X = 0, board faces at Z = −1.20 and −3.60, and the negative spring at (−2.55, −3.05). The 20-edge laminate uses straight chamfers. The previous curved-outline trial has more area overall. Isolating the pillar change on the same 20-edge outline recovers 6.660 mm².

[Key checks](keys.json) use the same blank and assembled housing profiles as the retained model. Across 434 straight and tilted key poses through 3.05 mm travel the lowest key-to-fixed gap is 0.092 mm, at 2.75 mm travel. The minimum seam gap is 0.682 mm. Four standard and twelve additional view directions at rest and with each key held show no exposed switch pixels at 0.05 mm sampling. The port gauge at three vertical offsets through ±0.24 mm and 41 insertion positions, plus three shield checks, leaves 0.140 mm minimum. Slider travel through ±1.35 mm leaves 0.155 mm over 55 samples. Check printed tolerances, warp and texture before relying on these small gaps.

## Isolating the closure changes

These cases hold the H4 component locations fixed and substitute the indicated plate, sleeve and blank. Areas are projected laminate before any drills or slots. Web is nominal radial material at a hex-pocket corner. Driver access uses a Ø4 mm cylinder for M2 and Ø3.2 for M1.6. Thread engagement assumes parallel ideal mating threads. All dimensions below are in mm.

| Trial | Pillar / relief radius | Web | Area in mm² | Driver gap | Finding |
| --- | --- | --- | --- | --- | --- |
| M2 control | 7.35 / 4.05 | 1.135 | 1016.733 | 0.155 | Two loose screws |
| Narrow pillar | 6.90 / 3.85 | 0.910 | 1023.393 | 0.155 | Keeps axes, frees laminate |
| Thinner pillar | 6.40 / 3.60 | 0.660 | 1031.441 | 0.155 | Less support near hex corners |
| Move axes to (−13.8, 11.25) and opposite | 6.90 / 3.85 | 0.910 | 1036.619 | 0.155 | Mechanically plausible if another placement needs room |
| M1.6 | 5.90 / 3.35 | 0.900 | 1039.167 | 0.127 | Smaller seat and nut, still two loose screws |
| **Two retained M2** | **6.90 / 3.85** | **0.910** | **1023.393** | **0.155** | **No loose hardware in the modeled opening** |
| Third retained M2 | 6.90 / 3.85 | 0.910 | 957.164 | 0.155 | Extra step and overlaps C3, C7, D1 and BT1 |
| One retained M2 and two rigid tabs | 6.90 / 3.85 | 0.910 | 1089.622 | 0.155 | Static fit, tilt and slide blocked |

The existing axes are sufficient for all six routed controls. Keep the 0.910 mm corner web and the existing exterior screw locations for review. Only the retained pair on those axes has a matching set of routed boards. The other closure areas are geometry comparisons. They cannot establish routability. The one-screw alternative gains 66.229 mm² before routing. Its lips engage pockets inside the right wall without consuming board area. In the [tilt trial](tabs-access.json), pivot about X = 19, Z = −7.58 from 0 to 10° in 0.25° steps, slide 2 mm away from the tabs, then withdraw 16 mm. Of 141 poses, 66 collide in every gauge case. Interference begins at 0.25°. The largest overlap involves the collar, the base and a support shim near U4. Do not force this motion.

[Stock M2 PH0](https://accu-components.com/us/phillips-countersunk-screws/65898-SIK-M2-6-A2) and [M2 hex nut](https://www.accu.co.uk/hexagon-nuts/456429-HPN-M2-C8-Z) provide the ordinary control. The [M1.6 × 6 PH0](https://www.accu.co.uk/phillips-countersunk-screws/65875-SIK-M1-6-6-A2) comparison uses a Ø3.0 × 0.96 head, 0.35 pitch, [3.2 AF × 1.3 nut](https://www.grainger.com/product/Hex-Nut-Std-Hex-38DZ92) and a scaled drive recess. Engagement is approximately 3.71 pitches versus four for M2. These are catalog references, without stock guarantees.

## Retained screw section

The [earlier captive arrangement](../../single-cell/fit/README.md#two-screw-options) had only 0.72 mm of free movement against 2.52 mm needed to clear its nut. Use the [Accu M2 captive head and neck](https://www.accu.co.uk/phillips-countersunk-captive-screws/282185-SIKA-M2-6-A2) as a starting envelope. The **threaded length, washer and seat are custom hypotheses**. No matched hardware, quotation or retention process has been qualified. For budgeting only, carry the [previous estimate](../../single-cell/batch.py) of two additional minutes and USD 2 per unit separately.

1. Retain the screw axes (−13.30, 10.85) and (13.30, −10.85). Move each 4 AF × 1.6 nut up 0.8 to Z = −5.28 through −3.68 in a 4.4 AF pocket. Confirm the nuts stay secured when the screws disengage.
2. Retain the countersunk head at Z = −9.56. Reduce the neck to Ø1.40. Use a 2.20 threaded end from −5.76 to −3.56. The proposed split washer has a 1.65 bore, 4.20 outside diameter, 0.18 slit and 0.25 thickness. Its seat starts at −8.23 inside the Ø4.40 recess. Bond fixation, assembly over the neck and adhesion under load require samples.
3. With the plate seated, back out either screw 2.00 mm, five nominal turns. Each screw clears 41 axial positions independently with the other seated. A nominal tip clears the nut by 0.28 mm. Capture begins at 2.22 mm. At 2.30 mm the unreleased washer and ideal thread envelope overlap, which is a geometric stop. Actual pull-through, thread runout and cross-threading remain open.

Across 64 combinations of nut location ±0.10, retainer top ±0.05, threaded length ±0.10, end location ±0.10, bore ±0.05 and neck diameter ±0.05, the available stroke exceeds required travel by 0.25–0.75 mm. Engagement spans 1.52–1.60 mm and radial neck clearance spans 0.075–0.175 mm. Required and available travel vary together. **Do not prescribe exactly five turns on a real unit.** At some corners the washer stops the screw at 1.97 mm. Confirm release by feel without pulling against the stop.

## Routed-board fit and access

[H4](H4.json) · [H2](H2.json) · [V4](V4.json) · [V2](V2.json) · [F4](F4.json) · [F2](F2.json)

Each assembly uses the matching KiCad board, including its positions and rotations, with the Rev C component-body envelopes. The checks compare 20 cut edges, thickness, 52 references and all 12 non-via holes and slots from KiCad drill exports. Board solids omit copper and via perforations. The via drill projections are checked separately. Test pads are flat copper without component bodies. Each design clears 3,160 body pairs across 80 solids, with 0.15 mm nominal bare-board insertion clearance and 0.40 mm to the towers. The initial F layouts overlapped C9 with a post and R7 with shim 4. Moving R7 to (11.70, 3.45) and the capacitor row toward USB cleared both. An intermediate C9 position at (17.30, −4.10) cleared by body but its solder land still overlapped a shim. The final position is (17.30, −3.60).

**Check the supports at assembly.** The four Ø1.6 insulating shims fit Ø1.75 posts at (−17.75, −9.60), (−17.75, 4.70), (17.75, −6.95) and (17.75, 4.80). One via partly covers the edge of shim 1 on every board. An additional via meets shim 4 on H2, V2 and V4. Subtracting drill area leaves a minimum bearing projection of 96.89% for H4, F4 and F2 and 96.66% for the others. Verify tenting, local copper height, insulation, board bow and grip after compression. Fit shims individually, including adhesive in the measured gap.

[H4 opening](H4-access.json) · [H2](H2-access.json) · [V4](V4-access.json) · [V2](V2-access.json) · [F4](F4-access.json) · [F2](F2-access.json)

- **Use inert gauges.** Power off, unplug USB, loosen both screws using one PH0 driver and lift the entire base with feet, supports, pressure pad and screws attached. Leave the insulating film and contacts on the board. There is no separate hatch. The positive face points toward the base. Refit without screw force and verify pairing and key assignments. The actual closure needs durability, wear, drop and abuse tests against [CPSC guidance](https://www.cpsc.gov/Business--Manufacturing/Business-Education/Business-Guidance/Button-Cell-and-Coin-Battery).
- **Removal.** Each routed assembly uses all combinations of 19.7 and 20.0 diameters, 2.90 and 3.20 thicknesses and plain or grooved pads. The plate clears 81 straight-lift poses to 16 mm. A swept cylinder clears the complete 16 mm axial cell path. The Ø9 opposing gauge reaches 21 of 36 angles. Ø12 reaches none. Direct finger grip is unresolved.
- **Pull strip.** The [optional 0.05 PET strip](../../single-cell/fit/lift.png) checks a 4.8 × 0.10 relief and 19 free-end poses per gauge. It clears hard guides by at least 0.175 and both contacts by at least 1.40 mm. The model adjusts the folded leg by 0.20 mm across thicknesses. It omits flexing, slack, actual peel and traction during the lift. Confirm a captive bond without lifting the solder-joint film before adding this to the product.
- **Pressure.** Repeat the [prior stack ranges](../../single-cell/fit/README.md#motion-and-tolerance-limits) for 64 corners and 512 sampled stacks for each pad type. The fitted shims span 0.06–0.99, the face spring 1.230–1.535 plain or 1.230–1.585 with the groove, and the post-to-film gap stays at least 0.075 mm. The smaller diameter leaves a 0.15 mm rim gap before spring flex. [The original radial trial](../../single-cell/fit/radial.json) still implies about 1.264 mm of spring movement over the guides. Verify preload, pressure distribution, continuity and retention physically. These simulations predict geometric travel only.

## Repeat

The saved-results test requires only Python. Full regeneration uses the [same validation environment](../../single-cell/fit/README.md#repeat-the-checks), KiCad 10 with its CLI, and Poppler. Run from the repository root with assertions enabled.

```sh
set -e
export PYTHONDONTWRITEBYTECODE=1
PY=validation/.venv/bin/python
FIT=pcb/cr2032/fit
"$PY" pcb/cr2032/boards/build.py --materialize-only
"$PY" "$FIT/registration.py"
"$PY" "$FIT/closures.py"
"$PY" "$FIT/access.py"
"$PY" "$FIT/drawing.py"
python3 -B "$FIT/verify.py"
```

The media entry point is `enclosure.build(board_path, captive=True, pull=False)`. Pass the actual board path. Omitting it intentionally creates a provisional geometry fixture with control placements. Intermediate drill files and travel data go to `var/cr2032/fit/`.
