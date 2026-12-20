# Mechanical checks

Engineering samples only. Run from the repository root after the [board checks](../pcb/README.md#checks).

```sh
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

Before printing complete sets, check the socket on a Whale Mini, both slider stops, USB plug clearance, screw seating and the collar joint. Verify finish allowances with PCBWay for white resin, beige paint and polished transparent resin. The clear version uses a frosted slider. Keep paint and polish off fit surfaces.

[Electrical release checks](../pcb/README.md#release-checks) also apply.
