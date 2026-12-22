# Page Turner validation

[H4 and the other CR2032 trials](../pcb/cr2032/README.md) have their own board-specific snapshots, switch and closure checks, power experiments and isolated firmware. The historical counts below apply to the control files only.

**Fabrication is on hold.** Revision C passed 95 checks. One supply check failed, four checks have incomplete evidence and five require hardware. No board, print, real cell or physical host was used. The design and the generated archive are for engineering review.

[Revision C report](evidence/revision.md) · [Baseline report](evidence/baseline.md) · [Schematic](evidence/schematic.pdf) · [Assembly map](evidence/assembly.pdf) · [Purchase quantities](evidence/purchasing.csv) · [Reproduce](#run-locally)

## What changed

The two complete runs on 21 December 2026 used the same validator files. The baseline comes from `4d186f3`. Revision C includes the working tree. Both [baseline](evidence/baseline.json) and [revision](evidence/revision.json) manifests contain source hashes, tool versions, configuration, results and checksums of the review files. The input fingerprints begin with `9f604e72545608db` and `661329b975b0f382` respectively.

| Evidence | Original board | Revision C |
| --- | --- | --- |
| KiCad and population | ERC and DRC clear with missing courtyards ignored. 34 factory placements and 2 hand switches | ERC, refilled DRC and schematic parity clear. 43 factory placements, 2 hand switches, 154 unique pins checked against independent intent |
| Exported copper | 2 layers. Three power crossings below USB. 0.100 mm mask web | 4 layers. Ground below both USB traces. 0.165 mm mask web. 226 electrical probes across 51 joined net groups |
| USB differential impedance | 131.1 Ω atlc estimate with mask | 88.5 Ω estimate. Geometry and material sensitivity spans 75.6–101.3 Ω |
| Battery insertion at 2.7 V | 502.5 ms rise to 1.7 V | Inhibited for the 1.8 s window. At 3 V, about 657 ms precharge including startup, followed by a driven rise of about 0.046 ms within that time |
| Power regressions | 11 failures reproduced. One slow rise, one boot, five bursts and four sustained loads | 148 primary cases plus 19 finer runs. One sustained load failed at both time steps. Low-cell cases include deliberate inhibition and cutoff |
| Slider and cable | 8/24 stops beyond the travel tested. 24/72 detent misses. Zero plug clearance at one shift | 0/24 stops beyond ±1.35 mm. 0/72 detent misses. Minimum plug clearance 0.140 mm |
| Keys and supports | 0.0049 mm tilt clearance. 447/576 support and contact cases outside limits | 0.0930 mm minimum in 434 key poses. 0/576 outside the fitted shim and pressure-pad model |
| Firmware | No cell sensor, shutdown guard or confirmation after a power interruption | Battery Service, supply checks, System OFF and confirmed cold-start gestures. All 15 software checks passed |

Counts are per check. The baseline has 42 passes, 17 failures, two incomplete checks and four hardware checks. The original 11 supply failures form one grouped result. Some baseline failures flag differences from the new requirements, such as absent ADC pins and old USB net names. The baseline analyzer also treats the original ZMK battery warning as an error. The revised run tests additional features and reports each power scenario family separately.

## Remaining electrical failure

![Simulated minimum supply at the module against Bluetooth connection interval](evidence/radio.svg)

The [original sweep](evidence/sustained-baseline.csv) and [revision C results](evidence/power.csv) use the same pulse demand. With a 3.0 V, 20 Ω source, the 7.5 ms interval crosses the 2.3 V warning after about 314 ms and reaches **2.064 V** if demand continues. The request for 45–60 ms does not constrain the host. At 2.7 V and 45 Ω even 45 ms reaches 2.293 V. This can shorten usable battery life. The [independent solver](radio.md) agreed with ngspice within 0.156 mV across the ten 3 V cases and a repeat. Both share an assumed load and diode model.

An additional [eight-second sweep](evidence/margin.csv) kept 3 V and 20 Ω fixed. Increasing each reservoir from 55 to 120 µF improved the 7.5 ms minimum by only 6.9 mV. With 100 µF per reservoir the warning boundary lies between **4.25 and 4.50 mA** for a 1.5 ms pulse every 7.5 ms. With a 7 mA pulse, the boundary lies between **11.25 and 12.5 ms**. This points to sustained current demand as the first measurement to make. The 12.5 ms result has only 10 mV of nominal margin. Do not treat these model boundaries as operating specifications.

The screening rule requires the 3 V battery cases to sustain the load above the warning and USB cases to stay above the operating floor. For lower voltages the report distinguishes warning, inhibited startup and hardware cutoff. The 32 burst cases produced 17 operating runs, six warnings, eight inhibited starts and one cutoff. The six 2.5 V radio cases never started. Calling the protection screen a pass gives no assurance of useful operation at those voltages.

The model does not credit firmware with reducing demand. In the [ideal shutdown estimate](evidence/radio-guard.csv), 330 µF at 16 mA with no further charge gives only **5.23 ms** from warning to the high supervisor cutoff estimate. ADC polling alone cannot protect that interval. The firmware takes an interrupt path without waiting for a final report or starting a save. An already active write or key release might be interrupted.

## Checks and limitations

- **Electrical.** [Pin groups](intent.txt) are checked against the schematic netlist and board. [Electrical checks](electrical.py) also compare passive values and endpoints to [the model](../pcb/power.cir). KiCad categories ignored by the project are listed in the reports. Simulation covers precharge, bounce, bursts, long loads, cable removal and collapse, absent and reversed cells, sensing faults and 24 seeded combinations. The stimulus sweeps are sensitivity tests. Device models have no bench calibration.
- **Design corrections.** A release delay removed a repeated bounce start. Splitting both divider arms limits ADC exposure when a resistor opens or shorts. Replacing an open-drain supervisor and pull-up with push-pull drive and a pull-down removed the simulated 77 ms ramp on loss of supervisor drive. It also reduced estimated OFF resistor demand from 14.23 to 5.13 µA. Switching to a reverse-protected USB regulator addresses a charged output when VBUS collapses. See [ratings and assumptions](../pcb/README.md#electrical-limits).
- **Manufacturing data.** The [registered overlay](evidence/factory-overlay.svg) shows the exported layers. The [film comparison](evidence/film-delta.csv) found the same outline and rear mask. The [drill comparison](evidence/drill-delta.csv) shows seven removed and fifteen added vias, with no changes to component holes. The [factory checker](factory.md) reopens the exact review ZIP, parses Gerbers and drills, compares copper polygons and IPC-D-356 connectivity, checks mask, paste, antenna clearance, orientation and sourcing, and solves two uniform USB cross sections. This cannot establish a cable eye diagram or RF range.
- **Mechanical.** Compare [earlier sections](evidence/sections-baseline.svg) with [revised sections](evidence/sections.svg). The [fit study](../cad/verification.md) checks three bodies, the board STEP, the slider STEP, 14 watertight prints and coupons, movement, insertion, tools and access to a replaceable cell. Print finish, stem behavior and compression curves remain estimates.
- **Firmware.** [Tests and build instructions](../firmware/README.md#build-and-validate) cover a 218,520-byte application, bootloader, flash boundaries, ARM analysis, 179 bounded CBMC checks, 4,632 events in 500 traces, 200 startup sequences, nine mocked USB events, native arrows and BabbleSim. The simulated central read 50% after reconnect and received 0% then 100% after simulated cell removal and replacement. The USB/IP virtual host controller was unavailable. USB tests cover descriptors and callbacks. The battery values are injected in radio tests.
- **Regression controls.** Deliberately faulty copies include a USB pin swap, a missing courtyard, reversed BT1, a duplicated BOM entry, missing placement, missing mask and paste, changed drill, bridged and severed copper, metal under the antenna, incorrect USB width and gap, insufficient slider travel and an erroneous battery conversion. The revision detected these changes.

## Before placing an order

1. Resolve the 7.5 ms supply failure. Obtain a defensible upper bound on the module load during initial connection, repeated requests and pairing. Re-run the waveform with that bound. If the deficit remains, revise the supply or limit radio demand and verify behavior on hosts that decline the preferred interval. Keep both the 2.3 V guard and primary-cell protection in the regression.
2. Bound reverse current, including a driven ADC pin, diode leakage over temperature, external probe power and capacitor aging. Obtain effective capacitance and ESR for both C2 and the six reservoirs. OFF still consumes current. The illustrative 50 Ω·F sensitivity alone adds 79.2 µA at 3 V. It cannot be used to predict runtime.
3. Confirm the exact Whale Mini -03 post and terminal drawing, installed heights, spring loads, foam curve, fastener retention and finished tolerances. The current drill pattern has no slot for the related -01 third stake. Check [coin-cell access and retention](../cad/verification.md#fitting-and-servicing-the-battery) with inert gauges.
4. Confirm the custom stack, coupon, plating, 0.20 mm minimum component ring, 8:1 vias, U1 tenting, stencil, assembler drawing and connector joint process. Regenerate and verify the archive after every change.

**First hardware evaluation.** Use an equipped engineering bench for the first board. Reserve repetitive factory tests for a later stage with known limits. Start with a current-limited cell emulator and isolated measurement, then capture U1 VDD, switched VBUS, current direction, power warning latency and activity during flash writes. Verify both plug orientations, absent cell operation, loss of USB under load, battery calibration, host key release, restart, retained settings and BLE range with the case closed. The simulated 100 µs USB edge reached 0.840 A with up to 12.57 µC above 100 mA. Apply the [USB-IF inrush procedure](https://compliance.usb.org/index.asp?UpdateFile=Electrical) and [USBET20](https://www.usb.org/document-library/usbet20) to real captures. Use a real cell only after verifying isolation. No test provider has been contacted or booked.

## Run locally

Use Python 3.12 with [uv](https://docs.astral.sh/uv/), KiCad 10 CLI and its 3D library, ngspice, Poppler, Git, curl, make and C/C++20 compilers. This run used KiCad 10.0.9, ngspice 47 and [CBMC 6.11.0](https://github.com/diffblue/cbmc/releases/tag/cbmc-6.11.0). Set `KICAD_CLI`, `KICAD10_3DMODEL_DIR` or `CBMC` if needed. Use the [firmware setup](../firmware/README.md#build-and-validate) for the pinned sources, Linux containers and simulator cache. Setup downloads tools and dependencies. The checks run locally. The existing S140 image is vendor-licensed. The suite uses open-source analysis tools. The [methods study](../pcb/software-validation.md) also lists optional freeware and further analyses that require better physical data.

From the repository root, prepare the environment and two [impedance tools](factory.md#setup) once.

```sh
uv sync --project validation --locked
VALIDATION_TOOLS="$PWD/var/validation" validation/.venv/bin/python validation/fab_tools.py
```

Run the complete check with one command.

```sh
uv run --project validation --locked python validation/run.py
```

Use `--baseline` to archive and run the original commit with its original power model. A full Git history containing that commit is required. Use `--quick` for current KiCad, parts and factory checks during editing. It always records skipped stages as incomplete.

**Exit 1 means HOLD** when a report was produced. Inspect `var/validation/latest-revision/report.md` and `results.json` or their `latest-baseline` counterparts. Each run has its own directory with the logs, simulator decks, reduced waveforms, images, print samples and `review-only.zip`. An execution failure or changing inputs produce an incomplete result. Even a clean software run can only advance to prototype review.

After both full runs, `uv run --project validation --locked python validation/evidence/refresh.py` verifies checksums and refreshes the portable reports, plots, tables and drawings in this directory. The separate eight-second sensitivity study can be repeated with `uv run --project validation --locked python validation/evidence/margin.py`. It preserves its decks under `var/validation/radio-margin/` and writes `margin.csv`. The extra 12 probes and four quarter-step runs are outside the 105 reported checks. Review this comparison for changes to the conclusions when refreshing the evidence.
