# Mechanical checks

Engineering samples only. Run from the repository root after the [board checks](../pcb/README.md#checks).

```sh
python cad/insertion.py
python cad/export_parts.py
python cad/fit_check.py
```

The scripts write seven manifold parts, seven fit samples and measurements to `pcb/out/fit/`. All STL dimensions are in millimetres.

| Test | Result |
| --- | --- |
| Enclosure | Bevel, round and squircle checked. The assembly uses the squircle. |
| Key travel | 124 straight and 144 tilted poses up to 3.05 mm, including ±3° tilt. No sampled interference with the fixed housing or switch covers. |
| Slider | 45 positions over ±1.10 mm. Minimum sampled detent clearance 0.220 mm. |
| Detent limits | 8 of 24 tolerance combinations require more than ±1.10 mm. Confirm lever stroke and fork fit on samples. |
| Sampled wall minima | Sleeve 0.835, caps 0.849, plate 1.050, collar 1.020, base 1.016, slider 1.020 mm. |

[PCBWay SLA](https://www.pcbway.com/rapid-prototyping/3D-Printing/3D-Printing-SLA.html) lists a 0.8 mm minimum wall. The 0.035 mm sleeve margin is smaller than ordinary print variation. The ray test samples opposing surfaces. It cannot certify every wall, stem grip, overhang, force, wear or print direction.

## Orientation

The CAD names use the top view with +Y up. The viewer opens from the port side, looking toward −Y. With the port facing you, SW1 at +X is the left arrow (CAD `Right plateau`). SW2 at −X is the right arrow (CAD `Left plateau`). Film cues refer to the screen side in the rear view.

## Assembly path

The fit model groups the 76 display meshes into 65 solids and simplified envelopes. The insertion test samples 20 mm of axial approach every 0.1 mm. All 4,513 candidate intersections passed. It assumes rigid parts, aligned axes, a smooth screw envelope and zero manufacturing error.

1. Seat both nuts through the key side of the sleeve. Support them while inverting the sleeve.
2. Insert the populated PCB from below. Fit the switch plate and switches from above. Confirm access to the solder joints before soldering. The locating posts and terminals must pass through the PCB.
3. From below, engage the slider fork and install the collar. Fit the keycaps from above.
4. Check the insulator, cell location and pressure pad using an inert dummy cell. Fit the service plate and the two M2 × 6 screws.

The assembly remains subject to electrical and thermal review. Test iron clearance and printed resin heat resistance before soldering in the shell. After soldering, the switch plate and sleeve may require desoldering for complete removal. The base remains removable for battery service.

Before printing complete sets, check the socket on a Whale Mini, both slider stops, USB plug clearance, screw seating and the collar joint. Verify finish allowances with PCBWay for white resin, beige paint and polished transparent resin. The clear version uses a frosted slider. Keep paint and polish off fit surfaces.

[Electrical release checks](../pcb/README.md#release-checks) also apply.
