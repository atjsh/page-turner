# Simplifying the Page Turner PCB

Aim for a two-layer Page Turner with fewer parts, easier assembly and a lower total build cost for prototypes and small batches. Preserve how it looks, feels and works.

**First result.** The [placement and outline study](placements/README.md) compared eight routed alternatives with revision C. The leading two-layer layout uses a tapered USB tab and angled screw cutouts. It fits the current shell in the model. Keep the four-layer alternative available while verifying the complete USB path, power margin and cost.

## In scope

- **Prefer two copper layers.** Allow four if needed for reliability or if four layers lower total build cost. Apply the same validation criteria to both.
- **Change the PCB outline where useful.** Compare the length and complexity of the cut, tool access, panel use, copper clearances, support and insertion. Keep the exterior unchanged when the board alone can solve the problem.
- **Reduce the part count.** Compare both placements and distinct parts with [revision C](parts.csv). Count any extra parts needed in the shell.
- **Simplify manufacturing.** Favor standard fabrication. Allow extra hand soldering, fitting and assembly when they lower the total cost. Check that each task is repeatable and can be inspected.
- **Lower total cost.** Compare each candidate with revision C at **3, 10 and 50 complete devices**.
- **Preserve the design character.** Allow up to 4 mm change per body dimension as a working range. Consider a larger change only when it has a clear benefit and still preserves the proportions, grip and control feel.
- Keep USB-C and the power slider on their current edge and in the same order.
- Preserve the low-profile tactile switches, keycap shape, 19.9 mm pitch and two-key layout.
- Keep the coin cell replaceable. USB-C must supply power and data with the cell removed and must never charge the cell.
- Retain Bluetooth battery reporting, clean low-battery shutdown and saved settings.
- Repeat the [software checks](../validation/README.md), including the unresolved 7.5 ms Bluetooth load case. Keep fabrication on hold.

## Small batches

Use the same number of working devices for each comparison. The [existing purchase list](../validation/evidence/purchasing.csv) covers two complete devices and one spare board. Keep that order separate from the cost estimates.

The [current assembly sequence](../cad/verification.md#fitting-and-servicing-the-battery) puts the board in the shell before fitting the plate and soldering the two key switches. Each device also needs four individually fitted board shims and one backing for the battery pad.

| Complete devices | Key switches to install | Solder joints on the keys | Board shims to fit | Battery pad backings to size |
| ---: | ---: | ---: | ---: | ---: |
| 3 | 6 | 12 | 12 | 3 |
| 10 | 20 | 40 | 40 | 10 |
| 50 | 100 | 200 | 200 | 50 |

### How to compare costs

Show cash outlay and total cost including labor, both per batch and per finished device. Separate setup, minimum orders and excess parts from the cost of boards, parts used, printing, assembly, testing and shipping. Label estimates and unknown costs. Flag where the least expensive design or assembly method changes with quantity.

For each extra hand operation, show cash saved after tools, supplies and expected rework, plus extra minutes for assembly and inspection. Divide the net saving by the extra hours to show the hourly labor rate at which the saving disappears.

For three devices, cost five bare boards with either three or five assembled. [PCBWay’s assembly page](https://www.pcbway.com/assembly-capabilities.html) lists a five-piece minimum, while its [earlier guidance](https://www.pcbway.com/blog/PCB_Basic_Information/PCBWay_Q_A_004___Common_Questions_for_PCB_Assembly_Service_on_PCBWay_02.html) applies that minimum only to bare boards. Count tooling, stencil and labor once if included in the [assembly estimate](https://www.pcbway.com/assembly-faq.html).

### Hand assembly options

- Keep hand soldering the two key switches as the baseline. Include factory installation costs if fitting the plate and shell would also move to the factory.
- Compare hand soldering the [four USB-C shield tabs](PageTurner.pretty/USB4215.kicad_mod) before fitting the shell. The factory would still solder all 12 surface contacts. This increases the number of hand solder joints from four to eight per device. Count savings only if the factory charge falls. Check support in transit, access, solder fill and plug retention.
- Compare the fitted shims and battery pad with standard supports and a stock cell holder. Keep manual fitting if it saves money and passes the same checks for board flex, contact pressure, insulation, cell replacement and USB clearance.

## Shell and controls

Use the [revision C body](README.md#revised-assembly) as the reference. Show each candidate from the top, front and side at the same scale. Record the depth including the slider separately, starting at 38.15 mm.

| Body dimension | Revision C | With 4 mm added |
| --- | ---: | ---: |
| Width | 44 mm | 48 mm |
| Depth | 36.5 mm | 40.5 mm |
| Height including feet | 20.8 mm | 24.8 mm |

These are individual allowances. Favor the smallest local change that solves a specific problem. Keep the cap outline and seam visible in comparisons so extra housing around the keys is easy to judge.

## Placement and outline findings

The [earlier two-layer layout](../validation/evidence/baseline.md) had three power crossings under USB and an estimated 131 Ω impedance. The [new layouts](placements/comparison.png) keep the existing 2.4 mm board thickness and preserve ground beneath the pair. The tapered profile reduces the outline from 112 line segments to 20. It retains the four shims and all 45 components. The board still occupies the same 37.60 × 30.92 mm rectangle, so pricing remains open.

Keep the [USB target](../validation/factory.md) of 90 Ω ±15%. The wide section on the two-layer board passes the nominal screen but misses that range in some stress cases. Verify the narrow ends and transitions, the actual materials and both plug orientations. The [software results](placements/evidence.json) still leave physical USB and radio tests and the [7.5 ms supply failure](../validation/README.md#remaining-electrical-failure).

## Further options to compare

| Candidate | What it might simplify | What needs checking |
| --- | --- | --- |
| Existing 44 × 36.5 × 20.8 mm body | Preserve the exterior and reuse the current control positions | Room for USB routing, battery contacts and switch posts |
| Slightly deeper front collar | Add routing room around USB-C and the slider | Plug reach, slider travel and how far the collar projects beyond the caps |
| Thinner board with revised supports | Use a more common thickness if it lowers the build cost | Switch posts, insulation and contact height must fit together |

With the key side fixed, a 1.6 mm board would move the connector and slider 0.8 mm toward the keys. If the cell follows the board at the same gap, the [modeled switch post and insulation](dimensions.csv) go from 0.425 mm clearance to 0.375 mm overlap. Check the exact Whale Mini underside and a revised cell support before relying on this option.

### Candidate parts to compare

- A [two-channel USB protection device](https://www.ti.com/lit/ds/symlink/tpd2e2u06.pdf) could replace D3 and D4. Check routing and protection at the connector.
- A [two-pole power slider](https://www.littelfuse.com/assetdocs/littelfuse-ck-slide-js-series-datasheet?assetguid=aba42b08-0d2c-423b-813d-a2faa5a3bb14#page=8) could control two circuits with one thumb movement. Compare it with the current slider and USB power switch. Check the 2 mm travel, fit, startup current, contact bounce, shutdown and automatic USB handover before counting any savings. Preserve the cell protection and measure the cost of any extra parts.

The proposed slider needs a deeper internal fork and guide. At the thickest board and largest actuator in the initial fit estimate, only about 0.04 mm remains above the pocket floor. Check both switch positions and cable clearance before changing the outside of the shell.

