# Fallback USB cross-section experiment

**A candidate for a coupon only.** A 25 µm mask model, an 11 µm wider straight section at U1 and greater clearance to side pours put both tested sections within 76.5–103.5 Ω at the two combined ±10% corners. The closest atlc result clears the limit by **0.112 Ω**, smaller than the difference between solvers. The material stack, copper placement, transitions and USB behavior remain unverified. No board or fabrication files changed.

## Geometry

Preserve the [Fallback](../README.md) four-layer centerlines, inner ground return and nominal 2.4 mm finished thickness. The straight U1 breakout pair at board y = 90.94 mm has 650 µm pitch. Target 211 µm width and 439 µm gap there. The straight trunk and USB approach at y = 99.00 and 107.51 mm retain 200 µm width and 300 µm gap. Keep transitions symmetric and check the actual bends and branches separately. The short breakout is only about 1.5 mm long and its lands disturb the field.

Use 120 µm dielectric between F.Cu and In1.Cu, Dk 4.45, 35 µm copper and 25 µm mask with Dk 3.7. If both masks change from 10 to 25 µm in the original symmetric KiCad thickness accounting, reduce the middle core from 2.000 to 1.970 mm. Confirm how the fabricator defines finished thickness. Clear lateral ground by at least 280 µm **after** etch. Allow roughly 310 µm drawn clearance as a starting trial. The current nearest pour is only 180.5 µm away. Refill, reroute where needed and check islands and return continuity. Moving only the signal edges cannot implement the trial.

## Results

[sections.csv](sections.csv) uses positive width change for the low-impedance corner. Width increases 10% at fixed pitch, outer dielectric decreases 10%, copper and mask increase 5 µm, dielectric Dk increases 0.2 and symmetric side copper is 280 µm away. Reverse all changes and omit side copper for the high-impedance corner. The nominal check includes both side assumptions. These are paired stress tests, with no statistical or production tolerance guarantee.

| Trial | Nominal KiCad bare | Nominal atlc with mask | ±10% atlc | ±10% independent finite volume |
|---|---:|---:|---:|---:|
| 500 µm pitch | 100.919 Ω | 88.190–88.534 Ω | 76.612–101.552 Ω | 77.548–102.866 Ω |
| 650 µm pitch | 100.512 Ω | 88.128–88.468 Ω | 76.668–101.822 Ω | 77.624–103.295 Ω |

The original width and mask fail the high corner at 104.754 and 107.714 Ω even with the same side-fill assumptions. Changing only the widths to 205 and 216 µm leaves 103.532 and 103.636 Ω. Increasing the trial U1 width from 211 to 212 µm gives 76.292 Ω in atlc. The exact-edge solver still clears the limit there. This disagreement makes one-micron dimensional optimization unreliable. Leaving side copper at 160 µm at the low corner fails in both solvers. The atlc values are 75.456 and 75.478 Ω.

## Reproduce

After [setting up the solvers](../../../validation/factory.md#setup) and running [boards.py](../boards.py), execute from the repository root

```sh
OPENBLAS_NUM_THREADS=1 validation/.venv/bin/python -B pcb/architecture/usb/study.py
```

[study.py](study.py) checks the board hash and pitches. Temporary bitmaps and solver outputs go under `var/architecture/usb/`. Use `--reuse` only for those exact solver inputs and software versions. [probe.py](probe.py) uses atlc's odd-mode half-box with 1 µm grid, relaxation 1.975, 0.00005 convergence criterion and approximately 1 mm grounded air and side boundaries. At fixed symmetric pitch the raster width rounds to the nearest even µm. The CSV records that width. [field.py](field.py) solves an independent sparse finite-volume Laplace system with exact copper and material interfaces and graded corner spacing. It computes capacitance from field energy with dielectric and vacuum, then doubles the odd-mode impedance. FV columns record mesh density and box size. The final screen uses the 42-density, 2 mm box estimate, atlc and the bare nominal check where present.

## Fabrication and cost

The [published general capabilities](https://www.pcbway.com/capabilities.html) include 35 µm copper and 0.1 mm trace and space. Those minima do not establish the required [controlled impedance](https://www.pcbway.com/helpcenter/ordering_parameter_instruction/What_is_Impedance_Control_.html), a 25 ±5 µm cover over copper, mask shape beside traces, exact pressed dielectric, Dk or central core availability. The trial adds no layers, components, board area or placements. Carry the four-layer [cost estimate](../costs.md) only as a starting point. Special mask processing, stack changes, impedance control, coupons and testing are unpriced.

Before selection, obtain the actual etched trapezoid and stack limits, model asymmetric nearby conductors, mask openings, the ESD and connector lands, tapers and both plug paths in 3D, then recheck DRC and exported copper. Require coupon and assembled USB verification. This section study cannot clear the separate battery or radio risks.
