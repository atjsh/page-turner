# Page Turner software checks before fabrication

The agreed scope is a **full software validation suite**. Prefer open-source tools and include proprietary freeware where it improves coverage. Use one repeatable workflow to decide whether a specific revision is ready for prototype review. Keep static checks on design and factory files separate from circuit simulations and firmware tests.

**Pre-implementation study.** The table below describes revision B at `4d186f3`. It includes historical results without source hashes. See the [two fresh runs](../validation/) for reproducible evidence, the implemented toolchain and its limits. The [hardware brief](refinement-plan.md) records the approved scope.

[Tools](#recommended-tools) · [Circuit and layout](#1-static-checks-on-source-files) · [Factory files](#2-independent-check-of-the-manufacturing-package) · [Power](#3-power-simulation-and-component-stress) · [Fit](#4-enclosure-and-part-tolerances) · [Firmware](#5-firmware-verification-without-a-board) · [Automation and release](#6-what-to-automate-and-what-to-leave-optional)

## What can still go wrong after a clean KiCad check?

| Evidence in this project | What the next check must catch |
| --- | --- |
| Saved electrical and board rule reports show zero errors. All 16 [local footprint definitions](PageTurner.pretty/) omit courtyard drawings. The board report ignores missing courtyards. | Two packages can crowd each other without triggering a courtyard violation. Require a clearance outline or a documented exception for each part. |
| The [board](page-turner.kicad_pcb) names the USB pair `DP` and `DM`. Power traces cross under both data traces in three places. | A differential rule can match zero pairs. Check the named pair, the paths for both plug orientations and the ground beneath them. |
| The saved [power results](README.md#electrical-limits) include 11 failures. One passing burst case shows only 1.658 V of gate drive at Q1. | Test transistor drive as well as the supply voltage. A passing rail result can depend on an optimistic model. |
| The [slider checks](../cad/fit_check.py) record 24 cases, but only assert the travel and clearance limits when the placement error is zero. | Eight positions fall outside the existing motion sweep. Check each complete path through its actual stop, including offsets. |
| The [firmware hooks](../firmware/prepare.py) depend on the Page Turner board identifier. [ZMK’s test targets](https://zmk.dev/docs/development/local-toolchain/tests) use mock boards. | A generic reconnect test can pass without running the custom key or startup code. Require proof that each production path ran. |
| The [exporter](verify.py) compares sets of reference names. It does not compare quantities, manufacturer codes, package dimensions or assembly rotation. | Duplicate rows, rotated contacts and unsuitable substitute parts can escape the current check. |

## Recommended tools

Start on the existing Apple silicon Mac. Use Linux for firmware simulation. Pin the validators and install missing dependencies in isolated environments during implementation. Keep a local path that requires no paid license, hosted service or design upload. Record the tools, versions, licenses and installation checks alongside the test results.

| Priority | Software and location | Why use it |
| --- | --- | --- |
| Use now | [KiCad 10 CLI](https://docs.kicad.org/10.0/en/cli/cli.html), PCB Editor, PCB Calculator and [GerbView](https://docs.kicad.org/10.0/en/gerbview/gerbview.html) | KiCad 10.0.9 is installed. Run rule checks, export design intent, inspect layers and compare manufacturing files. |
| Use now | [ngspice 47](https://ngspice.sourceforge.io/docs.html), Python 3.12.12, [uv](https://docs.astral.sh/uv/concepts/projects/layout/) and Clang | Already available. Extend the existing circuit tests, data checks and C policy tests. |
| Prepare first | NumPy, [Manifold 4](https://pypi.org/project/manifold3d/4.0.0/), [Gerbonara](https://gerbolyze.gitlab.io/gerbonara/), [Shapely](https://shapely.readthedocs.io/en/stable/manual.html) and [Hypothesis](https://hypothesis.readthedocs.io/en/latest/stateful.html) | Lock these in an isolated Python environment. Use them for motion, independent manufacturing-file parsing, planar geometry and generated event sequences. |
| Add for independent checks | [CadQuery](https://cadquery.readthedocs.io/en/latest/classreference.html) with Open CASCADE, [SciPy](https://docs.scipy.org/doc/scipy/reference/stats.qmc.html) | Compare the STEP board with the mechanical model and explore combinations of tolerances. Isolate the CAD dependencies if they conflict with the mesh tools. |
| Reuse Linux tools | [Existing firmware workflow](../.github/workflows/firmware.yml), Zephyr, ZMK, native simulation and BabbleSim | Match the project’s pinned sources. Support a [native Linux setup](https://zmk.dev/docs/development/local-toolchain/setup/native) for reproducibility. The Linux amd64 ZMK 4.1 image is already on this Mac. Verify compatibility before relying on emulation. |
| Targeted additions | [atlc](https://packages.debian.org/trixie/electronics/atlc) for Linux, [CBMC](https://www.cprover.org/cbmc/) for C | Cross-check the USB cross section and inspect short sequences of firmware events exhaustively under stated bounds. |
| Optional freeware | [LTspice for macOS](https://www.analog.com/en/resources/design-tools-and-calculators/ltspice-simulator.html) | Cross-check borderline ngspice results locally, especially startup with the slider on, low-cell shutdown and USB handover. Save the inputs and waveforms for review. |

The Mac’s CLI is at `/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli` and is outside the current shell search path. The default `python3` is 3.9.6. Use the Python 3.12 environment managed by uv and set the KiCad path for the validation process. The bare 3.12 interpreter did not list the CAD packages. Blender 5.3.1 and KiCad’s model libraries are installed. Leave photo and movie rendering out of routine checks.

Use the CLI and versioned exports for unattended KiCad 10 jobs. [KiCad’s API guide](https://dev-docs.kicad.org/en/apis-and-binding/ipc-api/for-addon-developers/index.html) places headless IPC API support in version 11. Check the installed CLI flags before changing versions.

**Separate the tools from the product under test.** The [existing bootloader image](../firmware/README.md) includes Nordic’s [precompiled S140 SoftDevice](https://docs.nordicsemi.com/r/bundle/ug_gsg_ses/page/ug/gsg/softdevices.html). Use open-source tools to inspect the supplied image and check its boundaries. Keep the firmware architecture unchanged for this decision. Run behavioral tests from source with open simulation targets. Record any missing production artifact as an incomplete image check.

## 1. Static checks on source files

### Electrical intent and component limits

1. Run [schematic ERC](https://docs.kicad.org/10.0/en/eeschema/eeschema.html) and [board DRC](https://docs.kicad.org/10.0/en/pcbnew/pcbnew.html) in a clean working copy. Request JSON, all severities, exclusions, all track errors, zone refill, schematic parity and a failing exit status on violations. Audit ignored rule categories separately. Refill and export from the same disposable board copy.
2. Compare the schematic XML, PCB pads, firmware pins and simulation against a reviewed table taken from the actual part drawings. Include U1 power, reset and radio pads, USB D+/D− on both rows, both CC resistors, protection devices, shield, battery polarity, SW3 states and TP1–TP7. Cross-check SW1 at P0.26 and SW2 at P0.08 with USB facing the reader. Include the proposed battery input and its enable pin if used.
3. For each slider position and USB/cell combination, trace possible current paths. Include the sensing circuit, MOSFET body diodes, debug probe and unpowered inputs. Check for charging paths, unintended power while off, floating controls and inputs driven above an unpowered rail. Use worst-case arithmetic for resistor tolerances, leakage over life, fault current, dissipation and input limits. Treat uncertain semiconductor conduction as a simulation or measurement question.
4. Check the selected cell’s [protection requirements](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) separately for normal leakage and a single failed component. Include open and short faults, a reversed or missing cell and unequal cells if multiple cells are considered. A resistor calculation alone cannot establish safe isolation.
5. Check the exact switch contact rating, regulator stability range, capacitor voltage and effective capacitance, power resistor pulse limits and MOSFET drive at the lowest supported rail. Flag missing supplier data. The [DMP2035U listing](https://www.diodes.com/part/view/DMP2035U) specifies on-resistance at 1.8 V drive. The saved 2.7 V, 45 Ω, 100 µF per capacitor, 16 mA for 5 ms case falls below that drive. Obtain a supported bound or change the part or drive.

**Pass when** every critical pin and power state has an expected result, all differences are explained, and a documented margin exists for every limit needed for the prototype. Record which assumptions still need bench evidence.

### Layout, USB and antenna

- Build a [PCBWay fabrication profile](https://www.pcbway.com/capabilities.html) for the chosen process. Check minimum conductor and spacing, copper to edge, pad and hole clearance, drill aspect ratio, annular ring, slot width and length, solder mask webs, paste openings and via tenting. The [project settings](page-turner.kicad_pro) currently contain only a small set of global rules. Confirm the actual supplier stackup and finished tolerances.
- Add maximum package courtyards on the correct side and explicitly account for overhang, hand soldering, USB shell stakes and probe access. Verify pad numbers, offsets, pin 1, drill sizes and paste against supplier drawings. Include the reduced U1 pad pattern and the vias underneath it.
- Use [KiCad’s supported pair naming](https://docs.kicad.org/10.0/en/pcbnew/pcbnew.html#routing-differential-pairs), such as `USB_P` and `USB_N`, and update the [pin checks](power.py) together. Assert that the rules recognize the intended pair. Check gap, widths, branching, uncoupled length and skew to the connector in each orientation.
- Overlay the data paths on the filled ground plane. Investigate the reverse-side SOURCE, VBUS and VDD crossings at board Y coordinates 109.85, 91.55 and 90.15 mm. Restore a continuous return path where possible. Compare KiCad’s calculation with [atlc](https://atlc.sourceforge.net/transmission_line.html) across realistic copper, dielectric, etch, solder mask and side-pour tolerances. Use [USB routing guidance](https://www.ti.com/lit/an/swca124/swca124.pdf#page=2) as a starting point. A uniform 2D calculation misses launches and plane breaks.
- Enforce the [ISP1807 antenna and footprint rules](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=14) on every layer. Verify a metal exclusion area at least 18 mm wide from the specified module boundary to the edge, except the permitted mechanical pads. The present 18.2 mm ground openings alone cannot prevent future routing there. Also project the cell, contacts, screw heads and nuts at tolerance extremes. The centered cell clears the boundary by about 0.35 mm in plan.

**Pass when** the intended traces and components actually match the rules, with no unresolved clearance or return-path issues. Record USB impedance as a calculated range. Keep radio range and USB interoperability open for physical confirmation.

## 2. Independent check of the manufacturing package

Reopen the exact candidate archive in a clean directory. Treat the factory’s inputs as a second representation of the board.

| Check | Required evidence |
| --- | --- |
| Layers and registration | Parse the Gerbers, drill files and job metadata with Gerbonara. Confirm units, polarity, origin, front/back orientation, a single closed outer profile, both copper layers, masks, paste by populated side and the intended legend. Overlay them in GerbView. Reject missing or stale files. |
| Board dimensions | Compare profile centerlines with KiCad and [CAD datums](layout.py). The saved Gerber job says 37.65 × 30.97 mm, while the centerline span is 37.60 × 30.92 mm. The 0.05 mm stroke accounts for that difference. Compare cut paths rather than rendered extents. |
| Holes and slots | Check finished size, plating, endpoints and angles. The current board has two 5.1 mm switch post holes, two 0.9 mm slider holes, four 1.3 mm switch terminal holes and four plated USB slots. The slots are 0.6 × 1.4 or 1.8 mm. Parse routed slot commands as well as round hits. |
| Connectivity | Export IPC-D-356 as intended connectivity. Independently reconstruct connected copper from filled polygons, clear regions, plated holes and slots, then compare pad groups for opens and shorts. Normalize intentional no-connects, repeated lands and coordinate precision. Gerbonara reads files. A separate extraction algorithm or CAM tool must establish connectivity. |
| Assembly and parts | Compare BOM, board, centroid file and assembly drawing per reference, including duplicate counts, manufacturer part number, tolerance, package, polarity, height, X/Y, rotation and side. Verify BT1 at −30° and pin 1 with the assembler’s convention. Separate the 34 current factory placements from SW1/SW2 fitted by hand. Recompute counts after design changes. |
| Factory instructions | The current export omits silk. [PCBWay lists a legend among assembly inputs](https://www.pcbway.com/assembly-file-requirements.html). Include an internal board legend or confirm an assembly drawing is sufficient. Specify how the four USB shield slots will be soldered. Keep the case unmarked. |

Use Gerbonara to read the archive and Shapely to construct copper regions. Link regions across layers only at plated holes and slots. Probe copper around drilled pads and compare pad groups against IPC-D-356. [KLayout’s connectivity extraction](https://www.klayout.de/doc/code/class_LayoutToNetlist.html) can operate on converted polygon layers with [explicit connection rules](https://www.klayout.de/doc/manual/lvs_connect.html). Include examples with a broken trace, an unintended bridge, a missing plated slot and a nearby unplated hole. Flag unsupported features as incomplete. Comparing two netlists exported directly from KiCad would miss plotting errors.

## 3. Power simulation and component stress

Preserve the original 11 failing cases as regressions. Separate the operating range from the depleted-cell range before evaluating a new design. Inside the operating range, a shutdown counts as a failure. Beyond it, require controlled refusal to start or one clean shutdown with no repeated resets. Keep both the original measurements and the new outcome visible.

| Scenario | Add to [power.py](power.py) and [power.cir](power.cir) | What to record |
| --- | --- | --- |
| Insertion and startup | Start with empty and partly charged capacitors. Insert the cell with the slider on and off. Vary precharge time, bounce and real boot current. Include the missing 2.5 V, 60 Ω cold start. The current cold test inherits 45 Ω. | Separate waiting time from the actual supply rise. Measure voltage at U1 through reset, boot and first radio traffic. |
| Sustained wireless use | Preserve 7.5–100 ms host intervals, initial pairing and burst tests. Extend until minimum voltage stabilizes or fails. Add sleep, wake, key holds, sensing and flash activity. | Minimum rail voltage, average current, pulse charge and recovery time. Estimate life for two hours of reading, 100 presses and 22 hours of standby per day as a comparison workload. |
| USB transition | Separate an open cable from an unpowered host. The current 0 V source through 0.15 Ω represents a low-impedance connection. Unplug under load, vary supply ramps and cable resistance, and move radio and storage events across both edges. | Check the full transition for rail dips, reverse current, inrush, unintended power, missed shutdown and recovery. The existing fixed windows omit parts of the edges. |
| Weak battery and recovery | Sweep the battery through cutoff in both directions. Include rebound, short interruptions, rapid power cycles, a missing cell and USB recovery. | Supply and time available to release keys and complete storage writes, shutdown count, retry count, off leakage and restored operation. |
| Protection and stress | Explore credible open or short failures of isolation, switches, regulator and sense components. Sweep temperature, part limits and battery impedance. | Worst reverse current and cumulative charge, gate drive, peak resistor power and pulse energy, regulator load, and input limits while VDD is off. |

Apply [Nordic’s limits](https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/recommended_op_conditions.html) at the module. Check a rise from 0 to 1.7 V within 60 ms, at least 1.75 V during power-on reset and 1.7–3.6 V while running. Use stricter limits where another selected part needs them. A reading on the capacitor bank cannot establish the voltage at U1.

**Model quality matters.** Build reviewable, parameterized ngspice models from published ratings and curves. Reproduce published startup and load points. Bound omitted effects separately. Keep the core suite independent of restricted vendor files. Flag missing evidence wherever a validated model or conservative bound is unavailable.

**Compare simulators when the result could change the design.** Replay the same case in LTspice on the Mac or Xyce on Linux. Match initial capacitor charge, switch timing, source impedance, device models and load waveforms. Compare rise time, minimum module voltage, reverse current and time available to shut down. Investigate differences that change a pass or fail decision. Agreement cannot compensate for an unrealistic load model.

Where permitted, compare the open models with the original board’s [TI TLV75533P model SBVM831](https://www.ti.com/product/TLV755P) and the [DMP2035U model](https://www.diodes.com/part/view/DMP2035U) locally. Confirm pin order, usage terms and [ngspice compatibility](https://ngspice.sourceforge.io/modelparams.html). An unencrypted download alone establishes no redistribution rights.

For C3 and C7–C11 use the chosen part’s [DC-bias data](https://www.murata.com/en-us/support/faqs/capacitor/ceramiccapacitor/char/0005), temperature, tolerance, aging and series resistance. Include cell recovery between pulses using supplier curves. Use published [module current data](https://www.insightsip.com/fichiers_insightsip/pdf/ble/ISP1807/isp_ble_DS1807.pdf#page=6) to bound initial radio loads. Account separately for the rest of the board and actual firmware.

**Search for failures deliberately.** Sweep specified extremes first, including coupled limits. Add [Latin hypercube sampling](https://docs.scipy.org/doc/scipy/reference/generated/scipy.stats.qmc.LatinHypercube.html) for interaction searches. Save seeds, models, parameters and worst waveforms. Rerun borderline cases with smaller time steps and longer windows. Reject missing measurements, nonconvergence and inconsistent results. A sample pass rate cannot establish production yield without credible distributions.

## 4. Enclosure and part tolerances

1. **Compare two board representations.** Import a board-only STEP from KiCad and compare thickness, notches, edges, holes and slots to [layout.py](layout.py). Compare placement coordinates and rotations separately with the position export. The [drill check](../cad/detail.py) currently tests the switch centers. Check the rest, including the USB routed slots and slider holes. Use supplier solids or conservative package envelopes for every fitted part. KiCad’s STEP substitution needs matching models. Several custom parts have only WRL files.
2. **Vary dimensions from the surfaces that locate the parts.** [PCBWay’s published tolerance](https://www.pcbway.com/pcb_prototype/PCB_Manufacturing_tolerances.html) gives 2.16–2.64 mm for the nominal 2.4 mm board. Model where the PCB seats before assigning that variation to a gap. Include cell thickness, solder, spring compression, pressure pad, switch projections, print shrinkage and finish. The 1.425 mm contact gap has only 0.225 mm to [Harwin’s minimum height](https://www.harwin.com/products/S7121-42R). Check loss of contact at the other extreme too.
3. **Exercise the full assembly.** Extend [motion](../cad/single.py), [insertion](../cad/insertion.py) and [wall checks](../cad/fit_check.py) using [Manifold distance and intersection operations](https://manifoldcad.org/docs/html/classmanifold_1_1_manifold.html). Test simultaneous presses, opposing tilt, cap-to-cap clearance, both slider directions through ±1.25 mm or the actual worst stop, and a plugged-in cable. Check iron, probe and screwdriver access plus cell removal. Refine the sampling around small gaps. A sampled sweep is not a continuous proof.
4. **Assess the seven printable parts.** Check units, number of solids, watertightness, minimum walls, socket shape, fastener recesses and contact surfaces in the exported files. The 0.835 mm sleeve has only 0.035 mm above the [published SLA minimum](https://www.pcbway.com/rapid-prototyping/3D-Printing/3D-Printing-SLA.html). The stated ±0.2 mm accuracy for small parts warrants a tolerance study. It is not a per-wall error distribution.

**Pass when** each allowed combination clears its full travel, required contacts stay within their specified range, and every near miss has a recorded position and margin. Mark unverified dimensions explicitly, especially the exact Whale Mini underside. Keep physical tests for grip, force, noise, wear and finish.

## 5. Firmware verification without a board

| Method | Page Turner test |
| --- | --- |
| Static build review | Build the pinned application and bootloader in clean worktrees. Compare generated device tree, configuration, USB descriptors and linker map with PCB pin names and polarity. Retain [HEX and UF2 checks](../firmware/check_images.py) for the 0x26000 application start and 0xEC000 storage boundary. Add [Zephyr GCC static analysis](https://docs.zephyrproject.org/latest/develop/sca/gcc.html) in a separate job. |
| Exhaustive small cases | Extend [the C tests](../firmware/tests/keys.c) from 16 startup combinations to cover reset cause, weak-cell recovery and held keys. Use [CBMC bounds](https://model-checking.github.io/cbmc-training/faq/loop-unwinding.html) for selected state sequences. Document depth and assumptions and require unwinding assertions. |
| Generated sequences | Drive the actual input and shutdown logic through a small host test adapter. Use Hypothesis to generate presses, bounce, delayed queue processing, link loss, USB handover and battery changes. Keep each minimized failing example. Require one press/release pair per accepted action, no replay and no unintended bond clear. |
| Battery and GPIO emulation | Use Zephyr’s [ADC emulator](https://github.com/zmkfirmware/zephyr/blob/v4.1.0%2Bzmk-fixes/include/zephyr/drivers/adc/adc_emul.h) or an injected sensor. Replay cell-side waveforms, conversion error, missing samples and USB transitions. Verify fresh, weak, absent and replaced cells. A fresh 3 V cell must not read as empty, and USB alone must not imply 100%. |
| Bluetooth integration | Extend the [test central](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/tests/ble/central/src/main.c) to read and subscribe to the Battery Service and inspect HID reports across disconnects and reconnects. Test a press before the connection is ready that gets processed afterward. Check changes against the [Bluetooth Battery Service](https://www.bluetooth.com/wp-content/uploads/Files/Specification/HTML/BAS_v1.1/out/en/index-en.html). |
| USB integration | Test simulated USB power, configuration, suspend and removal callbacks. If the composite configuration works in a Linux VM, try [Zephyr’s virtual USB/IP controller](https://github.com/zmkfirmware/zephyr/blob/v4.1.0%2Bzmk-fixes/doc/connectivity/usb/device/usb_device.rst#L469-L512) for keyboard reports and Studio. Keep physical enumeration and bootloader recovery as bench checks. |

Ensure the simulator exercises the **same logic as the device**. The [pinned BabbleSim board](https://github.com/zmkfirmware/zephyr/blob/v4.1.0%2Bzmk-fixes/boards/native/nrf_bsim/nrf52_bsim.dts) models an nRF52833 and removes ADC and USB. Record executed cases and coverage of the custom paths. Fail if the entire suite or a required path was skipped. Check the [100 ms soft-off delay](https://github.com/zmkfirmware/zmk/blob/603bc3c75759ae59ead26d7e772f91157833a2e8/app/src/pm.c#L83-L100) against available power and time at cutoff.

## 6. What to automate and what to leave optional

**Approved workflow.** One command should run the complete suite and generate a Markdown summary and machine-readable JSON. Allow a quicker check during editing. Only the complete run can mark a revision ready for prototype review. Where a Linux job runs separately, verify that its result covers the same inputs before merging reports.

**First milestone.** Reproduce the present design’s failures before changing the hardware. Expect one slow rise, one boot failure, five burst failures, four sustained-load failures and eight slider cases beyond the sampled travel. Explain any difference from the saved results. A working validator can correctly report a failing design.

| When | Proposed checks and output |
| --- | --- |
| Every relevant change | Run static board, parts, pin and file checks, C tests, nominal fit, known power failures and the changed subsystem’s regressions. Save a compact list of new failures. |
| Before choosing a revision | Run full power, fault, firmware and mechanical sweeps. Compare worst cases and margins with the previous candidate. Align the Gerber plots and review changed areas using the [Shapely symmetric difference](https://shapely.readthedocs.io/en/stable/manual.html#object.symmetric_difference). |
| Before a prototype order | Regenerate in a clean directory, verify the exact archive and produce a human-readable report plus machine-readable results. Record revision, file hashes, tool and model versions, thresholds, cases run, exclusions and outstanding physical tests. |

Use **pass**, **fail**, **incomplete** and **needs hardware** for individual results. A missing executable, unknown critical limit, unmatched rule, skipped case or parser warning affecting geometry cannot count as a pass. Use explicit failures in release checks. The current Python assertions can disappear under optimization. Keep `python pcb/verify.py --strict` as an input to the broader review.

Test the checks on disposable copies. Swap the two USB nets at one end, remove a courtyard, rotate BT1, delete a plated slot, bridge a trace, force the wrong battery conversion and reduce slider travel. Confirm each defect fails the intended check and that the original case still runs.

**Additional open-source analyses** depend on the input data. For each, record the question, the available model inputs and the decision the result would change.

- [Sandia Xyce](https://xyce.sandia.gov/downloads/) can cross-check a disputed transient on Linux. Verify device models and source timing after translation. Agreement between solvers still depends on the assumptions they share.
- [openEMS](https://docs.openems.de/en/stable/intro.html) can compare connector transitions or the effect of nearby metal when geometry, materials and ports are credible. Use Linux or a manual build given the [macOS packaging caveat](https://docs.openems.de/en/stable/install/package.html#macos). Check mesh convergence. Without a validated antenna model, do not predict absolute BLE range.
- [FreeCAD FEM and CalculiX](https://www.freecad.org/news/what-is-new-in-fem-for-freecad-1-1/) can compare service-plate flex and screw loads after material and contact data are known.

**Release boundary.** Keep fabrication on hold while any safety-critical issue, known design failure or required software check is unresolved. Passing the suite qualifies a revision for prototype review. Include remaining physical checks, limits and required equipment in the report. Choose the testing provider after reviewing those results. On the prototype, verify actual supply transients and reverse current, battery reporting and shutdown, assembled Bluetooth and USB behavior, switch feel and cell retention.
