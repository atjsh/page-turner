# Single PCB

**Engineering prototype.** The [existing CAD](../cad/) is the two-board reference. The [new fit study](../cad/single.py) uses one two-layer board and the same keycaps, switches and centered CR2032.

| Bevel | Round | Squircle |
| --- | --- | --- |
| ![Bevel](views/bevel.png) | ![Round](views/round.png) | ![Squircle](views/squircle.png) |

| Section | Component side |
| --- | --- |
| ![Section](views/section.png) | ![Placement envelopes](views/components.png) |

## Fit study

The switch seating plane stays fixed. A 2.4 mm blank raises the USB and power openings by 0.845 mm. The port and slider cut directly into the tapered face. The board has two open slots for the M2 nut towers. Feet move inboard to land on the flat.

Run `python cad/single.py --render` from the repository root with Python 3.12, manifold3d 4, NumPy and KiCad 10 CLI. [layout.py](layout.py) defines the common dimensions. The screenshots show mechanical envelopes. The primary Blender scenes and film retain the earlier design.

The script checks static interference for all three profiles. The squircle test also sweeps 124 key positions, 144 tilted key positions and 45 slider positions against the printed housing and board. Nominal overlap must stay below 0.0001 mm³.

**Print hold.** The sleeve in front of the PCB tongue is only 0.39 mm thick. The keycap socket also needs review. Check real switch pin protrusion, USB anchor wetting, cable seating, battery contacts and assembly order before releasing parts.
