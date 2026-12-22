# Page Turner radio, proportions and battery options

Find a Page Turner that works reliably over Bluetooth and is simpler to build in small batches. Preserve the Cassie-inspired profile by resizing the keycaps and shell together. Compare radios, proportions and replaceable coin cells against [revision C](README.md) and the [tapered two-layer layout](placements/README.md).

[Experiment results and rerun instructions](architecture/README.md) · [Comparison table](architecture/comparison.csv) · [Revised stacked enclosure](architecture/shape/long.png)

## In scope

- Compare other BLE chipsets with the current nRF52840. Preserve wired USB-C keyboard operation, Bluetooth battery reporting and clean shutdown. Check compatibility with [wired configuration, USB firmware updates and saved settings](../firmware/README.md).
- **Explore dimensions freely.** Vary width, depth, height and PCB outline together. Judge each size against the reference profile, grip, battery accommodation and PCB simplicity. The previous 4 mm allowance is only a comparison point.
- Try the golden ratio, 3:4 and nearby proportions. Keep the low-profile tactile switches, 19.9 mm switch spacing, USB-C edge and slider order.
- **Preserve the [signature design](#keycap-and-shell-references) at every size.** The moving keycaps follow the outer contour of the base. Keep the shoulders on the keys and the shell recessed beneath them.
- Evaluate two replaceable primary coin cells in three modes. Compare a required pair, operation from either slot and one active cell with a reserve. Preserve USB operation with the cells removed and prevent charging from USB or between cells.
- Prefer two PCB layers and allow four for reliability or cost. Compare complete builds at 3, 10 and 50 units, including hand work.
- Retain the [software validation requirements](../validation/README.md), including the unresolved 7.5 ms Bluetooth load. Keep fabrication on hold.

## Keycap and shell references

The local Cassie photos in `var/references/` show how the keys meet the body. The corner views (`2_0.jpg`, `3_0.jpg` and `keys-306_0.jpg`) show raised finger pads on wider shoulders. The side views (`4.jpg`, `5_0.jpg` and `side-311_0.jpg`) show a single recessed band between the key skirts and the rounded base.

![Current Page Turner with raised pads, wraparound keycaps and a recessed band above the base](views/assembled.png)

In the [current keycaps](views/keycaps.png), the finger pad, flat shoulder and lower skirt move together. The [section through the assembly](views/section.png) shows the skirt overlapping the inset sleeve. The sleeve hides the switches while the keys move.

### What stays fixed as dimensions change

**Resize the keycaps and shell together.** Keep two blank, gently dished finger pads, flat shoulders, broad skirts aligned with the base, a narrow center seam and one continuous inset above the rounded underside. Keep the upper perimeter free of a fixed rim. Preserve the centered USB-C port and the slider to its left when viewed from the port side.

When the body grows wider or deeper, extend the moving skirts to follow the new outline. Test three sizes for the raised finger pads within those skirts. Start with the current pad size, then give the pad half or all of the increase in its cap dimensions. Retain a visible shoulder in every case. When varying height, keep the switches concealed and preserve the single inset.

Compare matching corner and side views with revision C at rest and with either key pressed. Check the skirt alignment, center seam and switch concealment. If a battery layout or target ratio requires a fixed ledge, exposed switch or extra step in the sidewall, try a different internal layout or size. Exclude any remaining mismatch from routing and record why.

## First round in parallel

**Run the electrical and enclosure studies in parallel before routing new boards.** Both start from the current design. The electrical study asks whether a lower-power radio or a second cell can prevent early shutdown. The enclosure study asks what each cell arrangement costs in width, depth and height.

### Radio and power

| Comparison | One CR2032 | Two protected CR2032 cells |
| --- | --- | --- |
| Current nRF52840 | Reproduce the existing failure | Isolate the effect of changing the supply |
| Each alternative BLE chipset | Isolate the effect of changing the radio and its required circuitry | Check whether both changes are needed |

Use the [recorded simulation](../validation/evidence/power.csv) as the control. At 3 V and 20 Ω, the 7.5 ms case reached 2.064 V against a 2.3 V warning. Compare the minimum voltage with each design's warning and operating limits under the same host activity. Record assumptions about pulse duration, cell resistance, leakage and load. Mark missing current data as unknown.

Estimate time between replacements for the same reading and standby schedules. Show a range and the assumed number of page turns per day. Include standby drain and early cutoff. Recheck the smaller cells with their own electrical data before recommending a layout.

### Enclosure and PCB fit

Show top, front, side and corner views at a common scale for each proportion. Use a separate cutaway for the cell holders, screw towers, antenna clearance and cable opening. Label width, height with feet and depth with and without the slider. Start from 44 × 36.5 × 20.8 mm and 38.15 mm depth with the slider.

### Combining the results

Match each electrical option to the shells that can fit its cells, contacts, protection parts and radio. Check board space, component heights, antenna clearance and the path for replacing the cells. Keep the physical arrangement and wiring separate so a stacked holder does not imply a series circuit.

Compare the viable combinations by supply margin, estimated runtime, body size, PCB complexity and total cost. Show why any option falls short and which assumptions still need testing before selecting layouts to route.

## Size comparison

The [current keycaps](dimensions.csv) span 44 × 36.5 mm. This example varies width alone, uses depth to width as the ratio and excludes the projecting slider. Each row is a starting point. Also compare changes to depth and height, including a deeper body for staggered cells and a taller base for stacked cells.

| Proportion | Body width × depth | Added width per moving cap if the seam stays fixed |
| --- | ---: | ---: |
| Current | 44.0 × 36.5 mm | 0 mm |
| 4:5 | 45.6 × 36.5 mm | 0.8 mm |
| 3:4 | 48.7 × 36.5 mm | 2.3 mm |
| 1:√2 | 51.6 × 36.5 mm | 3.8 mm |
| Golden ratio | 59.1 × 36.5 mm | 7.5 mm |

At the golden ratio, the outer edge of each cap would sit about 7.5 mm farther from its switch. Keep the 1.2 mm seam and 19.9 mm switch spacing for the comparison. Check the [existing key motions](../cad/verification.md) for rubbing, clearance under tilt and simultaneous presses. Flag corner feel and reliable return for physical confirmation.

## Battery comparisons

**Explore all three ways to use two cells.** Keep the original single-cell model as a control. Compare each mode with the same Bluetooth activity and check what the host reports after a cell is depleted or removed.

| Mode | One healthy cell installed | What to establish |
| --- | --- | --- |
| Matched pair required | Leave Bluetooth off or shut down cleanly | Compare a regulated series pair with separately protected paths. Verify that a weak cell is detected. |
| One or two cells supported | Operate on either slot alone | Check the full radio load on each protected path and how much each cell contributes with both present. |
| One active cell and one reserve | Use the available healthy cell if the circuit supports it | Check switching between cells, isolation and the cost of the selector. The active cell still carries the full load. |

Record the extra parts, board space, firmware work and cost of each mode. Reject combinations that cannot meet the protection requirements. Keep unsupported cases visible in the comparison.

Compare reliable page turns under load and time between replacements separately. Use the same host and keypress scenarios for each radio with one and two cells. Include these starting geometries before adding holders, insulation, fasteners or tolerances.

| Arrangement | Bare dimensions | Main fit question |
| --- | --- | --- |
| Two [CR2032s](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2032_Datasheet_EN.pdf) in a row | 40 × 20 × 3.2 mm | Can a wider or staggered layout clear the screw towers and tall capacitors? |
| Two [CR1632s](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR1632_Datasheet_EN.pdf) in a row | 32 × 16 × 3.2 mm | Can smaller cells preserve the silhouette and still support the radio load? |
| Two [CR2025s](https://energy.panasonic.com/dam/master/pdf/en/datasheet/lithium/CR2025_Datasheet_EN.pdf) stacked | Ø20 × 5 mm | How much thickness do isolated contacts and safe retention add? |
| Two CR2032s stacked | Ø20 × 6.4 mm | How do added height and weight affect grip and key reach? |

| Two-cell model | Behavior to check |
| --- | --- |
| Two healthy cells | Check reliable page turns and Bluetooth battery reporting under the same host activity as the control. |
| One healthy cell and one empty slot | Test both slots separately at startup and after USB removal against the behavior for that mode. |
| One weak or reversed cell | Check isolation, battery reporting where possible and clean shutdown if the supply cannot sustain operation. Rule out repeated restarts. |
| USB-C connected with either or both cells absent | Check wired startup and page turns. Test plugging and unplugging USB without charging any installed cell. |

Follow [Panasonic's multicell guidance](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604) on protection, consultation and joint replacement. Resolve the applicable fault-current limit before selecting protection values. That sheet lists 5 mA for CR2032 and the [European handbook](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) lists 10 mA. Keep supplier contact and hardware orders outside this planning work.

## Proposed radio comparisons

- Compare [nRF52833 in ISP1907-HT](https://insightsip.com/bluetooth-modules/isp1907/) for firmware reuse and [nRF5340 in ISP2053-AX](https://insightsip.com/bluetooth-modules/isp2053/) for lower radio current. Both offer USB in an 8 × 8 mm module. Verify the land pattern, bootloader, firmware size and saved settings independently.
- Assess [STM32WB5MMG](https://docs.zephyrproject.org/latest/boards/st/stm32wb5mm_dk/doc/stm32wb5mm_dk.html) for USB and BLE support in Zephyr. Check the USB supply, radio firmware, update process and changes to battery sensing.
- Screen [Renesas DA14695MOD](https://www.renesas.com/en/products/da14695mod) for [USB data support](https://www.renesas.com/en/document/apn/b-066-hardware-design-guidelines?r=1606281#page=30), firmware effort and whether its charger can be physically isolated from primary cells in all states. Reject any option that allows charging.
- Compare complete device current during advertising, pairing, page turns, idle and shutdown. Repeat the [7.5 ms supply case](../validation/README.md#remaining-electrical-failure) using credible load bounds for each candidate. A lower radio current alone cannot establish battery life.

## Proposed routing and validation

**Select distinct finalists.** Carry forward the strongest compact single-cell design and the strongest two-cell design that pass the profile, power and fit checks. Add another if it offers a clear cost or runtime advantage. When only the finger pads differ, reuse the board and check each cap separately. If a category has no viable design, explain which constraint ruled it out.

**Route the finalists in separate projects.** Try several placements and outlines on two layers first. Compare four layers where USB routing, ground continuity or build cost warrants it. Keep revision C intact as a regression case.

**Validate each exact combination.** Adapt the [software suite](../validation/README.md#checks-and-limitations) to each design's intended pins, power circuit, layer stack, geometry and firmware. Keep the independent checks and deliberately faulty test cases. Prefer open-source tools and allow freeware where it adds coverage.

| Area | Evidence needed for a recommendation |
| --- | --- |
| Supply | Reproduce the baseline failure. Demonstrate margin above warning at a sustained 7.5 ms interval with credible full-device loads and healthy cells. Verify startup, cutoff, reverse current and USB transitions. A clean stop under normal demand still fails the page-turn test. |
| Board | Check schematic rules, layout rules, connectivity and exported copper, holes and mask. Inspect antenna clearance and both USB orientations. Check trace ends and transitions as well as the wide section against the [USB criteria](placements/README.md#electrical-results-and-limits). |
| Mechanical | Verify the shared outline and recessed band in the comparison views. Check tolerances, assembly and removal, key travel, slider operation, cable access, battery retention, insulation, tool access and replacement. |
| Firmware | Build for the target and test Bluetooth and wired page turns, pairing, configuration, updates, battery readings, shutdown and recovery. Check that stored bonds and assignments survive power loss. Mark unsupported tests as incomplete. |
| Small batches | Compare parts, placements, board area, layers, printed parts, fittings and hand operations. Report [cash and labor costs](simplification-plan.md#how-to-compare-costs) per batch and device at 3, 10 and 50 units. Label estimates and missing prices. |

## Deliverables and stopping point

Provide the comparison table, same-scale views, candidate files, parts lists, simulation inputs, validation results and rerun instructions. Identify the smallest viable design, lowest-cost build and longest estimated runtime where the evidence supports them. Recommend a design for the next prototype or describe the blocker and the test needed to resolve it.

Separate software results from physical checks for radio range, battery behavior, USB signal quality, key feel and retention. Keep fabrication, orders and supplier contact on hold.
