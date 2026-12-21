# Page Turner · baseline · HOLD

Generated 2026-12-21T04:20:25.659442+00:00 from `4d186f38a4d27742a1d77809fd2ebe7ee146d9bb`. Source fingerprint `9f604e72545608db`.

**42** pass · **17** fail · **2** incomplete · **4** needs hardware

A pass applies to one stated screen. Review unresolved items before ordering. No actual cell, PCB, print or host was tested.

## Fail

| Area | Check | Evidence |
| --- | --- | --- |
| KiCad | Courtyard rule | Missing-courtyard checks disabled. |
| Electrical | Original sensing and startup | No cell ADC, hardware UVLO or switched-rail delay. Compared against revision C intent. |
| Electrical | Pin groups | KiCad PCB net mismatch at C13.1, C13.2, C14.1, C14.2, C15.1, C15.2, D3.1, D4.1, D5.1, D5.2, D5.3, J1.A6 |
| Electrical | Assembly clearances | D5 missing F.CrtYd |
| Simulation | Original supply regressions | 11 electrical failures. FAIL insert-2.5-55-3.0 boot 1.6831 V < 1.7 V / FAIL 2.7V-45R-55u-16mA-5ms burst 1.5059 V < 1.7 V / FAIL 2.5V-60R-55u-16mA-5ms burst 1.3074 V < 1.7 V / FAIL 2.5V-60R-80u-16mA-5ms burst 1.5141 V < 1.7 V / FAIL 2.5V-60R-100u-16mA-5ms burst 1.6081 V < 1.7 V / FAIL 2.5V-60R-120u-16mA-5ms burst 1.6719 V < 1.7 V / FAIL cell-only rise 502.5 ms > 60 ms / FAIL radio-2.7V-45R-7.5ms sustained 1.3746 V < 1.7 V / FAIL radio-2.5V-60R-7.5ms sustained 1.1530 V < 1.7 V / FAIL radio-2.5V-60R-15ms sustained 1.4954 V < 1.7 V / FAIL radio-2.5V-60R-30ms sustained 1.6793 V < 1.7 V |
| mechanical | Slider sweep coverage | 8/24 stops outside ±1.10 mm. Largest required stroke ±1.25 mm. |
| mechanical | Full slider travel | 24 paths, 195 slider positions with cable. Minimum gap 0.1254 mm at -1.250 mm. 24/72 detent fits blocked or missed at board thickness extremes and nominal. |
| mechanical | Cable insertion | 12 × 6.5 mm cable gauge and J1 shell. Minimum clearance 0.0000 mm at board shift -0.24 mm, position 0.0. |
| mechanical | Battery contact lands and lateral restraint | BT1 radius 12.932 mm, BT2 land 1.90 × 3.10 mm. Nominal fore/aft stops leave -0.112 mm to antenna keepout and -0.305 mm to USB at x = 0. Contacts and fasteners clear antenna by ≥1.991 mm (M2 nut 1). |
| mechanical | Cell and support tolerance stack | 64 corners + 512 Latin hypercube samples (seed 4215). 447 outside limits. Support gap -0.490 to 0.440 mm, BT2 0.855 to 2.165 mm, post to film ≥0.075 mm. Screen only, see fit/stack.csv. |
| factory | Mask and stencil apertures | F.Mask 140, B.Mask 12, F.Paste 121. Minimum mask web 0.1000 mm and via drill to opening 0.2066 mm. Need 4 mil green webs and tented vias or process review. |
| factory | USB rule fault injections | Expected /USB_P and /USB_N for differential routing |
| factory | USB return plane | Ground gaps under traces on layer 2. /DP missing 0.4421 mm², /SOURCE Y=109.85, /VBUS Y=91.55, /VDD Y=90.15 &#124; /DM missing 0.3711 mm², /SOURCE Y=109.85, /VBUS Y=91.55, /VDD Y=90.15 |
| factory | USB impedance estimate | 0.180/0.320 mm, dielectric 2.310 mm Dk 4.2. KiCad/atlc bare 157.0/159.6 Ω. atlc masked near 0.180 mm side ground 133.1 Ω, finer grid 131.1 Ω. Masked sensitivity 125.7–172.8 Ω. Uniform sections only. |
| firmware | Recovery and input guard | No weak-cell guard or edge-time link identity |
| firmware | Battery reporting and shutdown | No cell-specific sensor |
| firmware | ARM GCC analysis | analyze.log exit 1. /work/zmk/app/src/battery.c:32:2: error: #warning "Using a node labeled BATTERY for the battery sensor is deprecated. Set a zmk,battery chosen node instead. (Ignore this if you don't have a battery sensor.)" [-Werror=cpp] |

## Incomplete

| Area | Check | Evidence |
| --- | --- | --- |
| Electrical | Battery safety evidence | Require whole-circuit worst-case leakage over temperature and life, fault review including probe injection and reversed cells, capacitor bias/aging/leakage, regulator stability and actual current profiles. |
| mechanical | Mechanical qualification | Confirm Whale -03 third stake and slot need, package heights, board registration, finished case and shim tolerances, both contact preloads and pressure-pad compression curves. |

## Needs Hardware

| Area | Check | Evidence |
| --- | --- | --- |
| Electrical | Instrumented verification | Scope U1 VDD, VBUS, cell current, GPIO protection and inrush with a cell simulator. Confirm isolation before fitting a CR2032. Use a high-impedance SWD voltage reference. |
| mechanical | Fit samples | Check both detents, socket grip, key return/noise, cable insertion, solder heat, screw retention and inert-cell continuity through servicing. |
| factory | Production process and prototype | Confirm stack, etch tolerances and impedance coupon, mask coverage, component rings, soldered USB stakes, drawing in lieu of legend and feeder rotations with supplier. Test assembled USB and radio. |
| firmware | Physical firmware checks | Cell calibration, shutdown margin, flash integrity, wake, USB enumeration and actual BLE hosts |

## Pass

| Area | Check | Evidence |
| --- | --- | --- |
| KiCad | ERC | 0 violations, warnings or exclusions. Ignored categories include single_global_label, four_way_junction, simulation_model_issue, footprint_filter. |
| KiCad | DRC | 0 violations, warnings or exclusions. Ignored categories include missing_courtyard, track_not_centered_on_via, tuning_profile_track_geometries, footprint_filters_mismatch, footprint_type_mismatch. |
| Simulation | Power baseline reproduced | One slow insertion, one low boot, five burst and four sustained failures. |
| mechanical | Board STEP and CAD | 2.400 mm incl. 0.090 mm skins. 12 holes/slots. Maximum profile difference 0.000007 mm. |
| mechanical | Component coverage | 36 placements matched, including hand-fitted keys. Body and spring shapes are estimates. |
| mechanical | Enclosure envelope | 65 solids. All three profiles clear. Body 44 × 36.5 × 20.8 mm, 38.15 mm with slider. |
| mechanical | PCM12 reference model | SW3 STEP peg radial margin 0.050 mm, lever width 1.30 mm and centre -0.58 mm in the swept range. |
| mechanical | CAD previews | Matched exterior and three sections in fit/sections.svg. |
| mechanical | Fit samples and STL integrity | 14 watertight mm STLs. Sampled minima 0.835 mm sleeve, 0.8494 mm skirts. See fit/wall-rays.csv. |
| mechanical | Slider regression control | Reduced travel to ±1.10 mm on a copy. Detected 8/24 missed stops. |
| mechanical | Key travel | 434 paired poses including simultaneous, single and opposing 3° tilt. Minimum 0.0049 mm at depth 2.750 mm, angle 4.0°. Minimum projected opposing gap 0.682 mm. |
| mechanical | Tool access | Clear paths for 7 Ø0.65 probes, 2 Ø3 driver shafts and 4 Ø0.8 iron tips. See fit/tools.csv. |
| mechanical | Assembly and battery access | Switch internals, complete axial insertion in 0.1 mm steps and cell service path checked. |
| factory | Factory archive | 13 files reopened from review-only.zip with CRC and SHA-256 manifest. |
| factory | CAM layer registration | 6 Gerbers, 2 copper layers with X2 attributes, mm and original origin. |
| factory | Placement reconciliation | 36 BOM, 34 top placements including BT1 at −30°, SW1/SW2 hand-fitted. |
| factory | Placement fault injections | Rejected a 180° BT1 error, duplicated BOM row and missing placement. |
| factory | CAM profile | One 37.60 × 30.92 mm closed path. Source, CAD and job including 0.05 mm stroke agree. |
| factory | Drill registration | 69 drills and routes at 1 µm precision, 4 plated slots and 4 unplated holes. |
| factory | CAD cutout alignment | 12 component cutouts match CAD positions, dimensions and orientation. |
| factory | IPC-D-356 probe registration | 197 mapped records, 193 electrical probes. |
| factory | F.Cu artwork | 193 lands, 223 segments, 6 filled contours. Residual 1e-07 mm². |
| factory | B.Cu artwork | 65 lands, 45 segments, 1 filled contours. Residual 1e-15 mm². |
| factory | Reduced ISP1807 pattern | 35 U1 pads match the detailed drawing, including all 14 antenna-side mechanical lands. |
| factory | U1 via openings | 7 vias at U1. Minimum drill to top/bottom mask aperture 0.2066/2.9654 mm. Physical coverage needs process confirmation. |
| factory | Drills and rings | Nominal minimum rings via 0.175, component 0.200 mm. Drill gap 0.400, NPTH to metal 0.250 mm, maximum aspect 6.86. |
| factory | Antenna exclusion | 18 mm copper exclusion checked through edge on 2 layers, 14 U1 mechanical exceptions. Centered 20 mm cell clears by 0.350 mm before tolerances. |
| factory | Layout fault injections | Rejected swapped USB A6/A7, buried metal under U1 and missing mask and paste apertures. |
| factory | Independent CAM connectivity | 83 copper islands, 46 IPC net groups after plated-barrel joins. No shorts, opens or orphan islands. |
| factory | Copper geometry | Minimum trace 0.160 mm, spacing 0.1654, 0.1710 mm, edge 0.2505 mm. |
| factory | Factory fault injections | Re-read edited routed drill, bridged Gerber and clear-polarity cut Gerber. Plated and nearby unplated fixture stayed distinct. |
| factory | USB plug orientations | A D+/D− 21.39/24.32 B D+/D− 22.30/21.32 mm. Width/gap 0.180/0.320 mm, minimum gap 0.320, max skew 2.93, longest unused branch 3.00, outside nominal spacing +50 µm 3.23/3.77 mm. |
| factory | Registered CAM overlay | factory-overlay.svg renders 2 copper layers plus both masks, top paste and 69 holes. |
| firmware | Firmware input policy | 16 boot states, 48 key cases, held and disconnected keys |
| firmware | PCB and firmware pin agreement | U1 and switches agree with board definition |
| firmware | Pinned sources | ZMK 603bc3c7, UF2 9f86eeda, Zephyr 10ba6d0c, sources b9b47f45b2845d56 |
| firmware | ARM application and bootloader | zmkfirmware/zmk-dev-arm:4.1-branch sha256:77b62cbc6c62, arm-zephyr-eabi-gcc (Zephyr SDK 0.16.9) 12.2.0 |
| firmware | ARM image bounds | Application 0x26000 to 0x5ab4b, 215875 bytes, HEX/UF2 and reserved regions verified |
| firmware | Generated pins and USB descriptors | P0.26/P0.08 low-active pull-ups, flash, keyboard 1D50:615E, boot FFFF:5054 and BLE interval |
| firmware | Native arrow reports | Native left and right reports matched the snapshot |
| firmware | Linux simulator builds | zmkfirmware/zmk-dev-arm:4.1-branch sha256:77b62cbc6c62, gcc (Ubuntu 13.3.0-6ubuntu2~24.04.2) 13.3.0 |
| firmware | BabbleSim scenarios | BLE reconnect |

[Manifest and results](baseline.json) · [Comparison and reproduction](../README.md)
