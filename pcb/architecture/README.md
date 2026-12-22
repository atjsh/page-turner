# Page Turner architecture results

**Keep fabrication on hold.** The two-cell firmware builds and the removable cassette clears its modeled service path. No supply met the [routing criteria](../architecture-plan.md#proposed-routing-and-validation) across the required load, isolation and fault cases. Revision C and the shipping firmware remain unchanged.

[Supply follow-up](supply/README.md) · [Dual-cell firmware](dual/README.md) · [Removable cassette](tray/README.md) · [USB power](wired/README.md) · [Four-layer USB geometry](usb/README.md) · [Reproduce](#reproduce)

## What changed after the first study

| Experiment | Software evidence | Remaining issue |
| --- | --- | --- |
| [Lower-loss battery paths](supply/README.md) | 293 new ngspice runs and 45 fault estimates. The CR2032 pair with split resistance held **2.304 V** under 7.7 mA pulses, then cut off during three heavier bursts | The 2.3 V warning leaves little room for more current or cell mismatch. The apparent benefit of putting all resistance after the blocker leaves a local fault path unbounded |
| [Smaller cells](supply/burst.csv) | An experimental Renata CR1632 pair with 150 + 200 Ω per branch held **2.566 V** under the same pulses. The three 16 mA bursts reached 2.319 V from idle and **2.071 V** after traffic | The fault allowance is model-specific. Negative input, leakage, pulsed discharge and cell replacement still need qualification |
| [nRF5340 trial](dual/README.md) | Linked the application with two ADC inputs, a limiting-cell Battery Service level and latched shutdown. 27,000 state transitions, a scan before each Bluetooth tap and simulated settings reloads passed | The 250 ms battery check is a scheduling target. Physical shutdown, actual bonds, firmware updates, host reports and extra current are unverified |
| [Battery-free USB](wired/README.md) | Starting through 47 Ω and switching in a parallel 39 Ω branch sustained **2.337 V** at 16 mA in the high-loss diode case | A stuck-on switch fails the attachment screen. No physical controller has been selected |
| [USB pair](usb/README.md) | Two solvers put an adjusted four-layer section inside the tested range. The smallest margin was **0.112 Ω** | Solver disagreement exceeds the margin. Keep it as a coupon experiment |
| [Service and placement](tray/README.md) | The CR2032 cassette, cover and screw removal cleared three 121-position sweeps. There is room for 59 component envelopes when copper and vias can move | All four contact sites conflict with the previous layout. No new traces or production holder were made |

The most informative next test is **a complete current capture of the two-input nRF5340 application**. Include a sequence of page turns after sustained traffic, both processors, battery checks and retries. [Replay that capture](supply/README.md#replay-a-current-capture) against emulated supplies. No device or measurement instrument was connected. Physical tests, supplier contact, orders and fabrication remain on hold.

![Two-sided removable cassette, screw and service sections](tray/service.svg)

## First study and enclosure reference

[Comparison table](comparison.csv) · [Same-scale views](shape/profiles.pdf) · [Deeper body](shape/long.png) · [Cell cutaways](cutaway.svg) · [Initial builds](radio/README.md) · [Initial power trials](power/README.md) · [Cost breakdown](costs.md)

The original comparisons below use conventional diodes and the starting cell models. The alternate active circuits, staged USB supply and extra sampling have separate evidence above. Their component and labor changes are excluded from the original cost and runtime estimates.

![The deeper package leaves 0.40 mm to the modeled antenna zone and 0.48 mm to the connector contacts](long.svg)

Use the **44 × 38.5 × 26.6 mm** model to plan the next fit test. It adds 2 mm of depth and 5.8 mm of height to revision C. The PCB extends 1 mm at each end. The USB-C port stays centered, and the slider remains on its left when facing the port. The two original dished pads, 1.2 mm seam, 19.9 mm pitch and low-profile tactile Whale switches stay in place. The moving shoulders and skirts extend front and back over a single recessed band. There is no fixed upper rim.

**Why the extra depth matters.** Keeping the original depth and centering a stacked pair looked promising with the nRF52. The [ISP2053 mounting guidance, page 18](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP2053/isp_ble_DS2053.pdf#page=18) moves the module 0.45 mm farther from the board edge. That puts the cells 0.20 mm inside the modeled exclusion zone. Even shifting the tray toward USB leaves 0.04 mm of interference. The deeper design clears both ends with a continuous guide. Its 2.4 mm board still differs from the 1 mm RF reference.

![Extended shields, 36.5 and 38.5 mm deep. Top, front, side and corner at rest and under either press](shape/long.png)

The [extended blank](shape/long.json) clears the housing with 0.150 mm nominal insertion space before fitting the collar. The moving parts came within 0.092 mm of fixed parts in 434 sampled poses. A stepped internal rib concealed the switch in the sampled views. These are small nominal gaps. The [27 comparison sheets](shape/profiles.pdf) show the first rib trial, including the golden ratio, 3:4, 4:5, 1:√2 and three pad treatments. A shallower camera caught exposed switch area. Use the [revised rib comparison](shape/extended.png) and [angle results](shape/angles.csv) for the concealment decision. Check tilted views, corner force, simultaneous return, warp, finish and grip on samples.

## What fits under the keys

All dimensions are millimetres with feet. The slider adds 1.65 mm to depth. The single-cell row measures only the bare cell to the antenna exclusion. For pairs the table gives minimum modeled gaps to the carrier. Negative numbers mean interference. Rows with two cells assume the extra branch components. The setback comparison reoptimizes the side-by-side cells for each module. Stacks in this table stay centered.

| Replaceable cells | Body W × D × H | nRF52 gap | nRF5340 gap | Constraint |
| --- | --- | ---: | ---: | --- |
| One CR2032 | 44 × 36.5 × 20.8 | 0.350 | −0.100 | Every single-path radio proxy fell below warning |
| Two CR1632 staggered | 44 × 36.5 × 23.2 | 0.416 | 0.394 | Original cell model fails under load. See the [Renata burst test](supply/README.md) for the alternate pair |
| Two CR2025 stacked | 44 × 36.5 × 24.8 | 0.040 | −0.200 | USB contacts and antenna leave too little room even with interrupted guides |
| Two CR2032 across | 59.06 × 36.5 × 23.2 | 0.148 | −0.047 | Needs wider board ears and relocated posts and towers. Half pad growth keeps a visible shoulder |
| Two CR2032 stacked | 44 × 36.5 × 26.6 | 0.130 | −0.200 | Interrupted guides needed for nRF52 |
| Two CR2032 stacked, deeper | 44 × 38.5 × 26.6 | 0.480 | 0.400 | Existing post centers and a deeper blank. Verify tray and retention |

The [original packing search](packing.json) screened 1,306,551 placements across 74 combinations of body, support layout and carrier, including repeated reference dimensions. It used 0.25 mm pitch and fore/aft increments, 0.5 mm stagger increments and centered stacks. A second [setback study](setback.json) included the [seven extra parts and test pad](space.md), varied the antenna location and swept the short stacks ±1 mm in 0.01 mm steps. A 0.30 mm separation between placement boxes leaves space on Tapered. The proposed sense pad is across the USB pair from its divider. The [firmware trial](dual/README.md#hardware-assumptions) assigns both ADC inputs. New traces, ground return and populated insertion remain open. ST and Renesas use different packages and have no verified tray clearances.

The [cutaways](cutaway.svg) assume a custom insulated carrier in place of BT1 and BT2. Allow 0.40 mm of rim, 0.10 mm lateral movement, 0.35 mm preload, 0.40 mm of contacts and film per cell, and a 0.20 mm separator between stacked cells. The 0.44 mm vertical allowance covers extra PCB thickness and axial assembly error. The screen compares disks with component boxes using separation in plan or height. The [assembled service study](tray/README.md) checks the opening and replacement path. Contact force, wiring, cell polarity keying and tolerances still need physical tests. The intended sequence is to remove the service plate and insulated carrier from below and replace both cells together. Stacking describes placement only.

## Power and firmware decide whether to route

At 3.0 V and 20 Ω per cell, the [201 ngspice runs](power/README.md) reproduced the 7.5 ms failure and tested component reductions. The table shows the 1.503 ms equivalent event, a single nominal 390 Ω path and two matched 390 Ω paths with the higher-loss device models. These resistances are test inputs. The [55 comparison rows](comparison.csv) use a separate steady-state lower estimate over **both** cell resistance cases. For the deeper nRF5340 pair this is 2.348 V at 45 Ω versus the transient result of 2.373 V at 20 Ω.

| Radio | Event proxy | Single nominal | Pair, higher loss | [Build and update evidence](radio/README.md) |
| --- | ---: | ---: | ---: | --- |
| nRF52840, ISP1807-LR | 7.0 mA | 2.064 V | 2.257 V | Existing revision C control |
| nRF52833, ISP1907-HT | 6.7 mA | 2.090 V | 2.272 V | Complete app and loader linked. Settings region excluded from UF2 writes |
| nRF5340, ISP2053-AX | 4.7 mA | 2.269 V | 2.373 V | App and controller linked on a development memory map. Product loader, gestures and physical shutdown verification remain open |
| STM32WB5MMG | 5.8 mA | 2.170 V | 2.317 V | Chip current only. Host linked without battery sensing or shutdown. Radio image and USB supply unresolved |
| DA14695MOD | 6.4 mA | 2.117 V | 2.287 V | Proposed warning 2.6 V. Excluded until charger isolation is proven |

**The nRF5340 lead is conditional.** With a 2.3 V warning, adding 3 mA of CPU activity puts the higher-loss pair at 2.202–2.237 V in the 20 Ω calculation. With 750 Ω per path, even the lighter event reaches only 2.201 V in the simulation. Dropping from six reservoir capacitors to four or three trips hardware cutoff during the [burst trials](power/caps.csv). Retain all six for measurement.

- **Both required** offers the strongest supply. Each branch needs independent protection and sensing. Bluetooth must stay off with one missing or weak cell. A regulated series pair adds conversion, midpoint monitoring and reverse-bias risks. Its [input simulation](power/series.csv) leaves output regulation and faults unresolved.
- **Either slot** and **active/reserve** must carry the full load on one cell. Neither passed. The selector trial also lost power when transferred to an empty slot.
- **USB with no cells** sustained the nominal modeled 12 mA load, but the low regulator corner fell to 2.277 V. Verify both cable orientations, inrush, startup, removal and reverse current. No charging path is permitted. [Panasonic North America](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604) and the [European handbook](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) give different 5 and 10 mA CR2032 fault figures. Resolve applicability and multicell protection before selecting components.
- **Host behavior** needs per-slot measurement, calibrated limiting-cell reporting for the required pair, absent-cell handling on USB and a latched stop without new flash writes. A [host-side policy model](power/README.md#expected-host-behavior) tests 100 voltage pairs per mode, including removal, reversal, USB unplugging and rail recovery. The initial Nordic builds retain single-cell sensing. The [later two-channel application](dual/README.md) implements the required-pair trial and still needs hardware verification.

The longest conditional charge budget was **41–512 days** for the matched nRF5340 CR2032 pair at 30 ms with two hours of reading, 100 daily turns and the slider off between sessions. The [runtime inputs](power/README.md#conditional-replacement-intervals) vary standby leakage and usable charge. A host requiring 7.5 ms or a failed startup can make useful life zero.

## What the editable KiCad projects establish

Three isolated **single-cell ISP1907-HT** projects reuse [saved placements and copper](../placements/README.md). Their circuits retain the same supply failure. No new dual-cell board was routed. The HT module shares all 22 connected pads. The isolated lands change from 65–78 to 49–62. The LL variant would ground USB signals and VBUS. The ISP2053 requires a different land pattern.

| Project | Layers | Vias | Outline segments | Area, mm² | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| Gate | 2 | 57 | 112 | 1,002.24 | The possible extra switch slot touches C9. Verify the exact Whale drawing |
| Tapered | 2 | 59 | 20 | 988.55 | Simplest outline. Narrow USB ends exceed the impedance target |
| Fallback | 4 | 54 | 20 | 988.55 | Preferred starting stack for further USB work |

[Board evidence](boards.json) covers ERC, refilled DRC and parity, 45 BOM placements, 154 pin identities, library geometry, fitting, exported copper, mask, paste, drill and IPC checks and both USB orientations. Each project rejected four seeded faults. See [validation limits](../../validation/README.md). The separate revision C rerun recorded **95 passes, 1 failure, 4 incomplete checks and 5 hardware checks pending**.

On the two-layer boards the nominal 0.20 mm ends give 125.94–143.41 Ω against the project's 76.5–103.5 Ω target. The 0.96 mm middle alone is misleading. See the [54 atlc cross sections](usb.csv). On four layers the [2 µm grid](fine.csv) gives 89.03–93.47 Ω nominal and 81.70–101.84 Ω at the tighter combined ±5% corners. Both −10% width corners miss at 104.29 and 107.85 Ω. Width and dielectric thickness vary oppositely, with fixed pitch, ±5 µm copper and mask changes, ±0.2 relative permittivity and different adjacent ground assumptions. Four 1 µm repeats differed by up to 0.488 Ω. Only the low-impedance corners were repeated at 1 µm due to solver runtime. These 2D sections omit bends, transitions and connectors. Obtain actual material and etch limits, model the discontinuities and measure USB before release.

## Cost and next decision

For ten units including hand labor, the four-layer control is **$64.27 each**. The closest compatible ISP1907-HT trial is **$61.30** on four layers or **$59.30** on two. It saves no placements. At 50, the ST estimate is four cents below the HT trial, with unknown redesign cost and no stock at the reviewed listing. The deeper nRF5340 pair on four layers is **$76.19 each** at ten. The [3, 10 and 50 unit budgets](costs.md) include hand-soldered switches, optional hand-soldered shield tabs, cells and printed hardware. No qualified lowest-cost build exists.

Before committing to a route, measure complete event charge on emulated supplies through advertising, pairing, both processors, retries, scanning, page turns, USB transitions, standby and shutdown. Replay the traces over source resistance, startup and leakage corners. Require sustained operation above warning and independently verify isolation and reverse faults. Then check the antenna on the intended stack, loaded insertion, cell retention, key return, host reports, saved settings and power loss. No physical tests, flashing, supplier contact or orders were performed.

## Reproduce

From the checkout root use the [validation environment and tools](../../validation/README.md), including KiCad 10 and atlc. The saved results and a host C compiler support an offline comparison without rebuilding boards, firmware, renders or simulations.

```sh
PY=validation/.venv/bin/python
$PY pcb/architecture/compare.py
$PY pcb/architecture/check.py
```

Open `var/architecture/comparison.html` locally. Its first section shows the 24 burst histories. The five-radio comparison below it retains the original controls. It embeds the diagrams and the comparison data. The layer and batch controls select planning costs. The USB notes describe the three test boards only. See [power](power/README.md#reproduce-the-results), [radio](radio/README.md#rerun) and [shape](shape/README.md#reproduce) to regenerate the independent inputs. For the follow-up, regenerate [dual firmware](dual/README.md#reproduce), [battery experiments](supply/README.md#reproduce) and [wired power](wired/README.md) as well. Then run the following sequence. For existing projects add `--check-only` to the first command.

```sh
PY=validation/.venv/bin/python
$PY pcb/architecture/boards.py
$PY pcb/architecture/space.py
$PY pcb/architecture/packing.py
$PY pcb/architecture/setback.py
$PY pcb/architecture/tray/study.py --board
$PY pcb/architecture/tray/active.py
OPENBLAS_NUM_THREADS=1 $PY pcb/architecture/usb/study.py
$PY pcb/architecture/link.py
$PY pcb/architecture/fine.py
$PY pcb/architecture/cutaway.py
$PY pcb/architecture/cost.py
$PY pcb/architecture/compare.py
$PY pcb/architecture/check.py --package
```

The generated KiCad projects and their parts lists are under `var/architecture/boards/`. Compare `checked.json` to the reviewed [snapshot](boards.json). Board identifiers can differ on regeneration. Packaging verifies each board against its own inspection and writes `var/architecture/Page-Turner-review-only.zip`. This includes review sources and evidence only. Full reruns require the project checkout.

### Optional offline browser test

The [browser check](browser-check.cjs) compares the displayed minima and warnings to the burst CSV, tests all 66 combinations of shell, resistance, layers and quantity, and checks the diagrams and 375 px layout. Use Node.js with Playwright and Chromium. To keep the dependencies under the ignored work directory, run the following from the checkout root. The first two commands install the test tools. The test itself disables network access in the page.

```sh
npm install --prefix var/architecture --no-save playwright
var/architecture/node_modules/.bin/playwright install chromium
NODE_PATH="$PWD/var/architecture/node_modules" node pcb/architecture/browser-check.cjs
```

With an existing Chrome installation, skip the browser download and set `BROWSER_CHANNEL=chrome` for the test. To check the unpacked review archive, pass the path to its `comparison.html` as the last argument.
