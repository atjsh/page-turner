# Long stack · Underside service trial

**The cover and cassette clear the populated envelopes on the way out. The new contact sites require copper changes.** This test preserves the [44 × 38.5 × 26.6 mm exterior](../shape/long.png), existing screw centers and four PCB supports. It proposes a lift-out, double-sided insulated holder carried on the base. Both cells can be accessed with the holder out. The radio remains an 8 × 8 × 1 mm ISP2053 envelope at Y −10.90 mm. No dual-cell board or production holder is implied.

![Center and screw sections, keyed tab and service path](service.svg)

## What the solids check

- The [model](study.py) splits the deeper shell into sleeve, collar and 1.20 mm service plate. It includes the elongated Tapered blank, stepped shield, control openings, USB metal and contacts, 53 electronic and mechanical envelopes including the [second branch](../space.md), plus captive nuts, two M2 × 12 screw envelopes, guide towers and shims. The old cell contacts are removed. The switch bosses use the circular 5.10 mm drills. Treating them as solid squares would spuriously clip C9.
- The checks reject positive intersection volume above 0.00001 mm³. They cover 1,521 nominal pairs and three separate axial paths, each in 121 positions from 0 to 12 mm in 0.10 mm steps. These are screw withdrawal, cover removal with the cassette and lifting the cassette from the detached cover. The cover clears the fixed assembly by 1.30 mm after this travel. The cassette clears the cover by 1.40 mm. The collar and board must stay seated while open. A 4 mm driver gauge clears the entry by 0.153 mm. Threads, torque and tool engagement are outside the model.
- The offset lug indexes on a 1.50 mm peg in a 1.70 mm blind seat, 0.65 mm deep. All 359 incorrect whole-degree orientations interfered at the centered position. This indexes the holder only. Individual reverse-cell insertion still needs protection. The first guide hit the lug by 0.0113 mm³. Starting the sector at 228° instead of 222° cleared it. The closest radial guide gap was 0.099 mm, falling to 0.019 mm after shifting the holder 0.08 mm in 72 directions. Check guide finish and warpage before committing to dimensions.
- Each 20 × 3.2 mm cell has 0.10 mm radial room in the 0.40 mm wall. Two opposed pockets share a 0.20 mm insulating separator. Four 0.20 mm laminates reserve space for face insulation and collectors. With the 0.35 mm pad the stack takes 7.75 mm. The two cells each clear their own open face in 21 axial samples. This assumes removable outer closures. End retention, opening tabs, flex paths and insulation at the positive rim are unresolved.

## Sensitivity

[Measurements](results.json) repeat the [setback study](../setback.json) with a 0.44 mm axial allowance, comprising 0.24 mm extra board thickness and 0.20 mm assembly error. Each radial allowance expands the complete cartridge and its tab toward obstacles. All dimensions are mm.

| Additional radial allowance | Antenna exclusion | USB pin projection | USB metal | Nearest electronic box |
|---:|---:|---:|---:|---:|
| 0 | 0.40 | 0.48 | 0.73 | 1.044 |
| 0.25 | 0.15 | 0.23 | 0.48 | 0.973 |
| 0.40 | 0.00 | 0.08 | 0.33 | 0.960 |

The 0.25 mm trial budgets 0.10 mm radial pilot play, 0.10 mm guide play and 0.05 mm residual error. This is a sensitivity test. Real rotation, feature tolerances, deflection and antenna performance need separate checks. The 0.40 mm trial consumes the entire rear clearance. The cover itself approaches U4 to 0.425 mm. Verify support stiffness and select the shims against actual PCB thickness.

## Four-terminal interface remains open

The lug near the former positive contact reserves four independent spring positions on 1.65 mm pitch. No intercell connection is modeled. At 3.65 mm assumed free height, the pins must compress 0.26–1.14 mm across the axial range. Nominal 1.25 mm pilot engagement starts before contact. A 0.50 mm tip on a 1.20 mm land allows 0.35 mm center error for full coverage. The removal model uses compressed pin solids and omits spring dynamics.

[The Tapered check](lands.json) removes the original two contacts but preserves front trace and via bounds. All four new lands approach legacy cell traces inside the chosen 0.30 mm margin. One also comes within 0.149 mm of a via box. Rework the copper and recheck the pilots, force, contact wipe, isolation, closure retention, flex wear and safe access before any build. These are custom contact envelopes without a selected part.

## Reproduce

From the repository root with the [validation environment](../../../validation/README.md), run `validation/.venv/bin/python pcb/architecture/tray/study.py` to generate the measurements and SVG. Add `--board` to regenerate the land comparison after creating the [inspected Tapered project](../README.md#reproduce). No physical loading, battery test or manufacturing release.

## Active protection appendix

**The larger packages fit both trays if copper and vias can move.** Each branch replaces its BAS70 with a 3.70 × 3.60 × 1.45 mm MAX40203 SOT-23-5 allowance and adds three 0603 boxes for one resistor and two local capacitors. The inventory grows from 53 to 59 envelopes. [The results](active.json) include both positions and the assumptions for height. Coordinates are in millimetres from board center, with positive Y toward USB.

| Envelope test | Deeper CR2032 stack | Staggered CR1632 row |
|---|---:|---:|
| Body with feet, mm | 44 × 38.5 × 26.6 | 44 × 36.5 × 23.2 |
| Space below PCB after 0.44 mm allowance | 2.51 | 2.91 |
| Vertical margin below 1.45 mm ICs | 1.06 | 1.46 |
| Farthest capacitor center from its IC | 3.25 | 3.41 |
| Limiting tray clearance | 0.40 to antenna | 0.394 to shim |

The 0.10 mm grid reserves the relocated radio, antenna strip, USB corridor, four 1.20 mm square contact sites and existing component boxes. With old vias retained the terminal box beside VIA/215 has just 0.075 mm clearance, versus 0.149 mm for the circular land. With routing reopened, the smallest new package gap is 0.30 mm and the terminal box gap is 0.425 mm. The example placements approach nine old front trace segments on each board, five via boxes on the deeper board and four on the shorter one inside the 0.30 mm margin.

The deeper assembly repeated all three 121-position service sweeps with the active boxes. Its nearest spring body clears MAX-A by 0.575 mm nominally. The CR1632 trial uses the same terminal reservation and tray envelopes only. Its contact paths, guides and service assembly need separate design. Neither example verifies current loops, footprints, capacitor effectiveness or routing. After generating the Tapered project, run `validation/.venv/bin/python pcb/architecture/tray/active.py` to repeat.
