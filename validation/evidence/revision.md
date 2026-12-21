# Page Turner · revision · HOLD

Generated 2026-12-21T11:33:03.427577+00:00 from `4d186f38a4d27742a1d77809fd2ebe7ee146d9bb + working tree`. Source fingerprint `661329b975b0f382`.

**95** pass · **1** fail · **4** incomplete · **5** needs hardware

A pass applies to one stated screen. Review unresolved items before ordering. No actual cell, PCB, print or host was tested.

## Fail

| Area | Check | Evidence |
| --- | --- | --- |
| Simulation | Power / radio | 1 cutoff, 6 inhibited, 7 operated, 4 warning. 032-radio crossed 2.3 V firmware warning (min 2.064 V) / 032-radio-fine crossed 2.3 V firmware warning (min 2.064 V) |

## Incomplete

| Area | Check | Evidence |
| --- | --- | --- |
| Electrical | Leakage sensitivity | At 3 V, OFF supervisor and ADC resistor estimate 5.13 µA plus devices and leakage. A 50 Ω·F constant-resistance sensitivity adds 79.2 µA across six caps. A failed high AIN3 at 3.393 V could source 402 nA to a 1.8 V cell. Bound actual leakage and verify pin states. |
| Electrical | Battery safety evidence | Require whole-circuit worst-case leakage over temperature and life, fault review including probe injection and reversed cells, capacitor bias/aging/leakage, regulator stability and actual current profiles. |
| Simulation | USB source envelope | Nominal 100 µs attach, 1.5/5.17 µF C2 and 200/600 µs startup. Peak 0.840 A, integrated excess over 100 mA ≤12.57 µC. Need measured inrush, sub-1.8 V reverse leakage, C2 bias and ESR, line transients and host tests. |
| mechanical | Mechanical qualification | Confirm Whale -03 third stake and slot need, package heights, board registration, finished case and shim tolerances, both contact preloads and pressure-pad compression curves. |

## Needs Hardware

| Area | Check | Evidence |
| --- | --- | --- |
| Electrical | Instrumented verification | Scope U1 VDD, VBUS, cell current, GPIO protection and inrush with a cell simulator. Confirm isolation before fitting a CR2032. Use a high-impedance SWD voltage reference. |
| Simulation | Shutdown timing budget | With 330 µF, no recharge and 16 mA total load, ideal time from 2.3 V to estimated supervisor cutoff is 5.23 ms. Measure actual warning latency, load reduction and storage completion. |
| mechanical | Fit samples | Check both detents, socket grip, key return/noise, cable insertion, solder heat, screw retention and inert-cell continuity through servicing. |
| factory | Production process and prototype | Confirm stack, etch tolerances and impedance coupon, mask coverage, component rings, soldered USB stakes, drawing in lieu of legend and feeder rotations with supplier. Test assembled USB and radio. |
| firmware | Physical firmware checks | Cell calibration, shutdown margin, flash integrity, wake, USB enumeration and actual BLE hosts |

## Pass

| Area | Check | Evidence |
| --- | --- | --- |
| KiCad | ERC | 0 violations, warnings or exclusions. Ignored categories include single_global_label, four_way_junction, simulation_model_issue, footprint_filter. |
| KiCad | DRC | 0 violations, warnings or exclusions. Ignored categories include track_not_centered_on_via, tuning_profile_track_geometries, footprint_filters_mismatch, footprint_type_mismatch. |
| Electrical | Pin groups | 154 unique pins including shield, no-connects, TP1–7, BAT, VBUS, RF and both keys. |
| Electrical | Assembly clearances | 52 board and matching library clearances, including reverse-side key housings. |
| Electrical | Model linkage | 30 passive values and endpoints, device identities, source paths and input assignments. |
| Electrical | Component limits | Shorted D1 ≤8.788 mA at 3.393 V into 0 V. R6 ≤247.4 mW. ADC ≤0.249 V at 3.5 V including one divider fault. Estimated start 2.328–2.643 V, cutoff 1.879–2.046 V. D1-only five-year allowance 154.1 nA. |
| Electrical | Source fault injection | Rejected a USB A-row swap and a deleted courtyard on separate in-memory copies. |
| Simulation | Power / bounce | 1 operated. Longest driven rise 0.040 ms.  |
| Simulation | Power / burst | 1 cutoff, 8 inhibited, 17 operated, 6 warning. Longest driven rise 0.047 ms.  |
| Simulation | Power / cell-out | 1 cutoff.  |
| Simulation | Power / cold | 6 inhibited, 5 operated, 1 warning. Longest driven rise 0.046 ms.  |
| Simulation | Power / corner | 4 inhibited, 6 operated, 2 warning.  |
| Simulation | Power / d1-open | 1 fault. Longest driven rise 0.047 ms.  |
| Simulation | Power / d1-short | 1 fault. Longest driven rise 0.046 ms.  |
| Simulation | Power / d2-open | 1 fault.  |
| Simulation | Power / d2-short | 1 fault.  |
| Simulation | Power / handover | 16 operated. Longest driven rise 0.046 ms.  |
| Simulation | Power / inrush | 4 operated. Longest driven rise 0.040 ms.  |
| Simulation | Power / insert | 2 inhibited, 2 operated. Longest driven rise 0.046 ms.  |
| Simulation | Power / interaction | 1 cutoff, 20 operated, 3 warning.  |
| Simulation | Power / lost-usb | 1 fault.  |
| Simulation | Power / off | 4 off.  |
| Simulation | Power / off-capacitors | 1 off.  |
| Simulation | Power / off-leakage | 1 off.  |
| Simulation | Power / r12-short | 1 fault. Longest driven rise 0.047 ms.  |
| Simulation | Power / r14-short | 1 fault. Longest driven rise 0.047 ms.  |
| Simulation | Power / r15-open | 1 fault. Longest driven rise 0.047 ms.  |
| Simulation | Power / r3-open | 1 fault. Longest driven rise 0.047 ms.  |
| Simulation | Power / r3-short | 1 fault. Longest driven rise 0.043 ms.  |
| Simulation | Power / reversed | 1 fault. Longest driven rise 0.046 ms.  |
| Simulation | Power / sensor-open | 1 fault. Longest driven rise 0.047 ms.  |
| Simulation | Power / supervisor-low | 1 fault.  |
| Simulation | Power / supervisor-open | 1 fault.  |
| Simulation | Power / usb-start | 3 operated. Longest driven rise 0.046 ms.  |
| Simulation | Power / weak | 1 cutoff.  |
| Simulation | Time step refinement | 19 repeats at quarter step. See power.csv for minima, start counts and shutdown timing. |
| Simulation | Independent radio model | 10 distinct 3 V cases, 11 waveform summaries. Maximum floor/end difference 0.156 mV, integration change 2.58e-06 mV. Intervals below 2.3 V [7.5] ms. Tests model agreement only. |
| mechanical | Board STEP and CAD | 2.400 mm incl. 0.090 mm skins. 12 holes/slots. Maximum profile difference 0.000007 mm. |
| mechanical | Component coverage | 45 placements matched, including hand-fitted keys. Body and spring shapes are estimates. |
| mechanical | Enclosure envelope | 78 solids. All three profiles clear. Body 44 × 36.5 × 20.8 mm, 38.15 mm with slider. |
| mechanical | PCM12 reference model | SW3 STEP peg radial margin 0.050 mm, lever width 1.30 mm and centre -0.58 mm in the swept range. |
| mechanical | CAD previews | Matched exterior and three sections in fit/sections.svg. |
| mechanical | Fit samples and STL integrity | 14 watertight mm STLs. Sampled minima 0.835 mm sleeve, 0.8494 mm skirts. See fit/wall-rays.csv. |
| mechanical | Slider sweep coverage | 0/24 stops outside ±1.35 mm. Largest required stroke ±1.25 mm. |
| mechanical | Slider regression control | Reduced travel to ±1.10 mm on a copy. Detected 8/24 missed stops. |
| mechanical | Full slider travel | 24 paths, 147 slider positions with cable. Minimum gap 0.1549 mm at 1.350 mm. 0/72 detent fits blocked or missed at board thickness extremes and nominal. |
| mechanical | Key travel | 434 paired poses including simultaneous, single and opposing 3° tilt. Minimum 0.0930 mm at depth 2.750 mm, angle 2.0°. Minimum projected opposing gap 0.682 mm. |
| mechanical | Cable insertion | 12 × 6.5 mm cable gauge and J1 shell. Minimum clearance 0.1400 mm at board shift -0.24 mm, position shield. |
| mechanical | Tool access | Clear paths for 7 Ø0.65 probes, 2 Ø3 driver shafts and 4 Ø0.8 iron tips. See fit/tools.csv. |
| mechanical | Battery contact lands and lateral restraint | BT1 radius 12.932 mm, BT2 land 1.90 × 3.10 mm. Nominal fore/aft stops leave 0.250 mm to antenna keepout and 0.130 mm to USB at x = 0. Contacts and fasteners clear antenna by ≥1.991 mm (M2 nut 1). |
| mechanical | Cell and support tolerance stack | 64 corners + 512 Latin hypercube samples (seed 4215). 0 outside limits. Support gap 0.060 to 0.990 mm, BT2 1.330 to 1.535 mm, post to film ≥0.075 mm. Screen only, see fit/stack.csv. |
| mechanical | Assembly and battery access | Switch internals, complete axial insertion in 0.1 mm steps and cell service path checked. |
| factory | Factory archive | 17 files reopened from review-only.zip with CRC and SHA-256 manifest. |
| factory | CAM layer registration | 8 Gerbers, 4 copper layers with X2 attributes, mm and original origin. |
| factory | Placement reconciliation | 45 BOM, 43 top placements including BT1 at −30°, SW1/SW2 hand-fitted. |
| factory | Placement fault injections | Rejected a 180° BT1 error, duplicated BOM row and missing placement. |
| factory | Purchasing reconciliation | 45 designators match the purchasing register, BOM and order quantities. 16 separate lines. |
| factory | Assembly drawing | 52 located labels. Matched 45 MPNs, coordinates, rotations and placement processes. |
| factory | CAM profile | One 37.60 × 30.92 mm closed path. Source, CAD and job including 0.05 mm stroke agree. |
| factory | Drill registration | 77 drills and routes at 1 µm precision, 4 plated slots and 4 unplated holes. |
| factory | CAD cutout alignment | 12 component cutouts match CAD positions, dimensions and orientation. |
| factory | IPC-D-356 probe registration | 230 mapped records, 226 electrical probes. |
| factory | F.Cu artwork | 226 lands, 284 segments, 9 filled contours. Residual 7.7e-13 mm². |
| factory | In1.Cu artwork | 73 lands, 0 segments, 1 filled contours. Residual 0 mm². |
| factory | In2.Cu artwork | 73 lands, 9 segments, 1 filled contours. Residual 0 mm². |
| factory | B.Cu artwork | 73 lands, 51 segments, 1 filled contours. Residual 1e-15 mm². |
| factory | Mask and stencil apertures | F.Mask 165, B.Mask 12, F.Paste 146. Minimum mask web 0.1654 mm and via drill to opening 0.2066 mm. |
| factory | Reduced ISP1807 pattern | 36 U1 pads match the detailed drawing, including all 14 antenna-side mechanical lands. |
| factory | U1 via openings | 8 vias at U1. Minimum drill to top/bottom mask aperture 0.2066/2.9654 mm. Physical coverage needs process confirmation. |
| factory | Drills and rings | Nominal minimum rings via 0.175, component 0.200 mm. Drill gap 0.400, NPTH to metal 0.250 mm, maximum aspect 8.00. |
| factory | Antenna exclusion | 18 mm copper exclusion checked through edge on 4 layers, 14 U1 mechanical exceptions. Centered 20 mm cell clears by 0.350 mm before tolerances. |
| factory | Layout fault injections | Rejected swapped USB A6/A7, buried metal under U1 and missing mask and paste apertures. |
| factory | Independent CAM connectivity | 175 copper islands, 51 IPC net groups after plated-barrel joins. No shorts, opens or orphan islands. |
| factory | Copper geometry | Minimum trace 0.160 mm, spacing 0.1578, 0.1733, 0.1733, 0.1607 mm, edge 0.2505 mm. Inner copper retained 81.4%, 80.9%. |
| factory | Factory fault injections | Re-read edited routed drill, bridged Gerber and clear-polarity cut Gerber. Plated and nearby unplated fixture stayed distinct. |
| factory | USB rule fault injections | Disposable 0.24 mm trunks and 0.26 mm gap triggered KiCad width and differential-gap errors for both USB nets. |
| factory | USB plug orientations | A D+/D− 21.39/24.32 B D+/D− 22.30/21.32 mm. Width/gap 0.200/0.300 mm, minimum gap 0.300, max skew 2.93, longest unused branch 3.00, outside nominal spacing +50 µm 3.57/4.11 mm. |
| factory | USB return plane | Layer 2 ground covers both trace widths. Minimum D+/D− edge margins 0.1000/0.1000 mm before registration error. |
| factory | Registered CAM overlay | factory-overlay.svg renders 4 copper layers plus both masks, top paste and 77 holes. |
| factory | USB impedance estimate | 0.200/0.300 mm, dielectric 0.120 mm Dk 4.45. KiCad/atlc bare 100.9/91.5 Ω. atlc masked near 0.181 mm side ground 87.0 Ω, finer grid 88.5 Ω. Masked sensitivity 75.6–101.3 Ω. Uniform sections only. |
| firmware | Firmware input policy | 16 boot states, 48 key cases, held and disconnected keys, confirmation, 4096 ADC codes, weak, absent, replaced, rail and sensor failure |
| firmware | PCB and firmware pin agreement | U1 and switches agree with board definition, VSENSE pad 36, 4 MΩ over 150 kΩ and 10 nF verified |
| firmware | Battery conversion mutation | Rejected 1.50 V in place of 3.00 V using the original C test |
| firmware | Generated firmware events | 500 traces / 4632 events, 200 startup sequences |
| firmware | Bounded C verification | CBMC version 6.11.0 (cbmc-6.11.0) 64-bit arm64 macos, four arbitrary steps, unwind 5. 0 of 179 failed (1 iterations) |
| firmware | Pinned sources | ZMK 603bc3c7, UF2 9f86eeda, Zephyr 10ba6d0c, sources 6bec69b2a4ea11f0 |
| firmware | USB callback sequence | ZMK callback, nine USB events including configuration, suspend, resume, reset and removal |
| firmware | ARM application and bootloader | zmkfirmware/zmk-dev-arm:4.1-branch sha256:77b62cbc6c62, arm-zephyr-eabi-gcc (Zephyr SDK 0.16.9) 12.2.0 |
| firmware | ARM image bounds | Application 0x26000 to 0x5b5a7, 218520 bytes, HEX/UF2 and reserved regions verified |
| firmware | Generated pins and USB descriptors | P0.26/P0.08 low-active pull-ups, flash, keyboard 1D50:615E, boot FFFF:5054 and BLE interval |
| firmware | Battery reporting and shutdown | AIN3 gain 2, VDD gain 1/6, 40 µs, coin gauge, BAS and power-off interrupt linked |
| firmware | ARM GCC analysis | GCC -fanalyzer on 9 ARM translation units, Nordic SVC declarations |
| firmware | Native arrow reports | Native left and right reports matched the snapshot |
| firmware | Linux simulator builds | zmkfirmware/zmk-dev-arm:4.1-branch sha256:77b62cbc6c62, gcc (Ubuntu 13.3.0-6ubuntu2~24.04.2) 13.3.0 |
| firmware | BabbleSim scenarios | BLE reconnect, delayed stale press, paired HID and BAS read/notify |

[Manifest and results](revision.json) · [Comparison and reproduction](../README.md)
