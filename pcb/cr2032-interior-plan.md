# Page Turner CR2032 interior and media

**Approved for software implementation.** See the [results and remaining release checks](cr2032/README.md). H4 is the review model. Fabrication, flashing, ordering and publication remain on hold.

Redesign how Page Turner draws power from one replaceable CR2032 and USB-C. Make the device easy to open and reassemble, organize the PCB by function and show the same assembly in the renders, product photos and film.

## In scope

- **One replaceable CR2032.** Start from the [44 × 37.5 × 20.8 mm trial](single-cell/fit/README.md). Keep the removable base in one piece, with no battery hatch or charging circuit. Prioritize easy replacement.
- **Full power redesign.** Reconsider both inputs, source selection, protection, regulation, energy storage, battery sensing, the slider, sleep and shutdown together. Keep wired operation with the cell removed. The slider must turn the device off even when plugged in.
- **USB removal.** With the slider on and a healthy CR2032 installed, allow one brief automatic restart. Resume Bluetooth operation without a slider cycle or pairing again. Preserve saved settings and prevent unintended page turns.
- **Exterior.** Preserve the blank dished pads, broad moving skirts, narrow seam, rounded base and single recessed band. Keep the mechanical switch type, centered USB-C port and slider on its left when viewed from the port. Allow small dimensional changes. Compare [reference views](architecture-plan.md#keycap-and-shell-references) at rest and with either key pressed.
- **Fasteners and supports.** Explore screw positions, sizes, count and fastening methods freely within that exterior. The shape and position of the pillars and board supports can change too. Check tool access, cell removal, contact pressure and repeated assembly.
- **Three PCB layouts.** Compare visual harmony, functional grouping and a hybrid of both. Start each from the same circuit and mechanical constraints. Prefer two layers, allow four and account for hand assembly in small batches.
- **Validation.** Retain USB data and power, Bluetooth battery reporting, clean shutdown and the six-month target with inactivity sleep. Carry forward the [unresolved reconnect, USB and protection checks](single-cell/README.md). Keep fabrication on hold.
- **Media.** Refresh the renders and product photos from the reviewed assembly. Show the battery access and organized board in the engineering stills. Rerender the [existing film](../cad/film/README.md) with the updated device and preserve its edit.

## Proposed experiment and implementation sequence

Start the power experiments and mechanical fit checks together. Allow room for each candidate power circuit in the three rough layouts. Choose the electrical design before committing to final copper or media.

| Stage | Work | Evidence for the next decision |
| --- | --- | --- |
| 1. Reproduce the controls | Keep the [routed revision C board](README.md) and the [37.5 mm CR2032 fit trial](single-cell/fit/motion.py) separate. Compare the same key, USB, slider, radio and battery measurements in CAD and KiCad. | A dimensioned overlay identifies the moved interfaces and the board area available around the cell. The existing power failures remain reproducible. |
| 2. Test fit and power in parallel | Compare complete power architectures and their firmware behavior. Fit each parts group against the closure options before routing. | A fault and power report, component dimensions, cost and a fit table show which combinations merit further work. |
| 3. Select the common circuit and geometry | Choose the best supported power design and the easiest secure closure that accommodates all three layouts. Update the schematic, parts list, firmware settings and independent electrical checks together. | One drawing records the interfaces, cutouts, supports, antenna exclusion and battery removal path. If an option fails, identify the limiting part or dimension and repeat the affected tests. |
| 4. Route and compare | Test the USB data pair and its return first on each layer count. Then route all three placements on two and four layers where feasible. | Up to six routed boards, a record of blocked attempts, matched views with and without the cell, and the comparison table below. |
| 5. Review the assembled candidate | Check the actual board exports in the shell. Repeat all affected checks after a part, support, circuit or layer change. | A recommendation for the review model, its parts list and assembly steps, plus unresolved limits and the next physical tests. |
| 6. Refresh the media | Use that exact assembly for engineering stills, product portraits, the viewer and a low-resolution proof of the existing film. Render the masters after the proof matches. | The same parts, dimensions, finishes and movement appear throughout. The film retains its original edit and sound. |

Use a separate folder and identifier for each trial. Include the board, schematic, parts list, closure dimensions and layer count in its record. Verify that the [validation snapshot](../validation/run.py), [assembly export](../cad/single.py) and [rendered copper](../cad/detail.py) each use that board. Keep the reference files intact. A review model can illustrate a design with documented electrical limits. Fabrication, flashing, ordering and publication remain on hold.

## Complete power redesign

**Why this comes early.** In the [continuous CR2032 study](single-cell/README.md#why-the-first-seconds-matter), a 2.90 V source with 45 Ω resistance held 2.530 V on a 30 ms reconnect but fell to 2.259 V on a 7.5 ms reconnect. That crosses the 2.300 V warning before slower reading begins. Component alignment alone cannot fix a failing supply model.

The [seven earlier circuits](single-cell/power/README.md#paths-under-test) shared the USB supply, six large capacitors and final power switch. All had the same battery-free USB weakness. Keep revision C as the control. Reopen the choice and location of every power component, including how many capacitors are needed.

### Proposed architecture experiments

| Approach | What changes | Deciding test |
| --- | --- | --- |
| Shared storage with controlled USB startup | Feed one capacitor bank from the protected cell or a USB regulator that limits current during attachment. Compare a controlled ramp with the [earlier switchable resistor](architecture/wired/README.md#sequencing-experiment). | Can USB start safely with the bank empty or already charged, then carry the wired load without excess voltage loss? Test a stuck switch in both states. |
| Separate battery and USB supplies | Place storage for radio pulses on the protected cell branch. Give USB a separate regulator. Try disconnecting USB power before enabling the battery and releasing reset. | Can USB carry the load alone? After unplugging, can the device make one clean start on the cell without repeated resets or unintended current between supplies? |
| Regulated battery supply with USB priority | Test a current-limited converter on the battery branch and an independent wired supply. Reconsider capacitor placement, startup and how to disable the converter on USB. | Does the added usable capacity offset converter losses, standby drain, input surge, inductor space and radio interference risk? Check operation at the converter input even when the output looks healthy. |
| Source selection before a single regulator | Select between the two protected inputs first, then feed a common low-power regulator. Give each input its own current limit. | Can the regulator start on either source and survive a source change without feeding USB power back into the cell? Check source selection while the controller is off. |

**Protection for every candidate.** Trace every route back to the primary cell through power components, sensing pins, test equipment and stored charge. Include reverse insertion, a shorted blocker, open or shorted switches, unpowered pins and loss of control power. Check current in each branch as well as net cell current. Apply [the cell maker’s protection guidance](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604#page=2) to each intended CR2032 and document any [conflicting limits](single-cell/power/README.md#usb-and-cell-protection). An unknown leakage or fault path stays unresolved.

**Source detection and shutdown.** The [current warning handler](../firmware/page.c#L21-L34) skips shutdown when it sees USB voltage. Prove that USB can sustain the load before relying on that signal, or add a separate indication of which supply is ready. Test a cable that remains connected while its voltage collapses. Monitor the raw cell and the device supply separately. A regulated output can hide a depleted cell.

**Storage and standby.** Compare continuous and switched voltage sensing, low-leakage isolation in the slider’s off position, and different amounts of effective storage. Account for startup from an empty bank, voltage under bias, temperature, component variation and discharge after switch-off. Measure or model off, sleep, connected idle, reading and wired use separately. Preserve the [existing startup and recovery behavior](refinement-plan.md#battery-behavior).

### Tests before routing

| Trial | What to vary | What to record |
| --- | --- | --- |
| Wake through first turn | 3.0 V / 20 Ω and 2.90 V / 45 Ω, initial intervals of 7.5, 15, 30 and 50 ms, granted and refused requests, early disconnect and retry | Lowest supply voltage by phase, warning or reset, and delivery of a fresh press and release. Distinguish short startup traffic from the optional sustained 7.5 ms stress case. |
| USB and cell isolation | USB alone at 12 and 16 mA, cable insertion and removal with a cell model present, reversed and weak sources, failed protection and sensing parts | Startup and loaded voltage, attachment current and charge, return current at the cell and component ratings. Retain the [known adverse cases](single-cell/power/README.md#usb-and-cell-protection). |
| Six months and clean shutdown | Two hours and 100 turns per day in one or four sessions. Use the [90–120 ms trial](single-cell/firmware/README.md) with 15-minute sleep and compare with the existing firmware. | Charge needed for 183 days, capacity above the wake limit, Bluetooth battery reports, wake without a page turn and no key wake after low-voltage shutdown. |

**Reference limits.** Test cold start and wake from sleep separately. Follow each reconnect through the [observed negotiation delay](single-cell/firmware/README.md#simulated-bluetooth-results) and the first tap. Use the [existing thresholds](../firmware/README.md#low-power-limits) for comparison, including at least 2.40 V at startup and above 2.30 V during operation. During a planned power interruption, verify that the processor stays off or in reset until the supply is ready. Treat a voltage collapse while running as a failure. Check the raw cell limits independently. Repeat both daily budgets with the [extra 50 mV reserve](single-cell/method.md#estimate-usable-charge).

For USB, use the [project’s wired test conditions](architecture/wired/README.md#passive-tradeoff). Check 4.75 V operation without a cell and 5.25 V attachment against the project’s 50 µC excess-charge screen. Test both cable orientations, enumeration, suspend, resume and wired setup. A load simulation alone cannot establish USB operation.

### What happens when USB is unplugged

**One brief restart is acceptable.** A design that keeps running can also pass. Avoid adding parts solely to keep the processor powered across the transition. Measure the time from unplugging to stable processor operation, then to the first accepted wireless press with the paired reader available. Report both times separately.

| Situation | Expected result |
| --- | --- |
| Slider on, healthy cell | Resume wireless operation automatically. Preserve the bond and key assignments. Count zero or one restart per unplug, including a bouncing connector. |
| Key held or pressed during the transition | Ignore the held key and discard pending input from the old connection. After release, one fresh press on the ready connection produces one tap. Check for stuck keys on the former host. |
| Settings write in progress | Recover valid settings without corruption. Verify that cable removal never triggers bond clearing, Studio or update mode. Test the [bootloader](../firmware/bootloader/entry.h) even when a power interruption looks like a cold start. |
| Weak or missing cell | Shut down and stay off. Contact bounce, voltage recovery or a held key must not create a restart loop. |
| Slider off | Stay off with or without a cable. |

Repeat after a long wired session and during sleep. Check the [15-minute inactivity timer](single-cell/firmware/sleep.inc) across both continuous operation and a restart. Keep the existing wake-only first press after normal deep sleep separate from automatic recovery after USB removal.

### Choosing a circuit for layout

**Selection.** Reproduce the control failures first. Compare candidates under the same loads using part-specific limits and tolerance ranges. Keep voltage simulations, firmware tests and physical measurements distinct. For the leading candidates, document the schematic, exact parts and available sources, power and fault margins, sleep budget, cost, assembly effort, occupied area and maximum height. Recheck that the hardware cutoff and firmware warning still work if a regulated rail falls abruptly.

Only carry a redesigned circuit into the common layout comparison if its operating limits and remaining risks are explicit. If all candidates fail a required case, record the failure and continue mechanical and placement comparisons with a clearly labeled engineering model. Keep the next physical test separate from software results. Do not lower the warning threshold to turn a failure into a pass.

## How the base could open

**A proposed comparison.** Use the [existing two M2 × 6 mm screws](../cad/materials.csv) as the control. Their 7.35 mm pillars fit inside [open PCB cutouts](layout.py). Slimming a pillar only frees board space if the cutout shrinks too. The four smaller posts support the PCB independently of the fasteners.

| Candidate | How the owner opens it | What to check |
| --- | --- | --- |
| Two retained screws, reshaped or relocated pillars | Loosen either screw first, then lift the base straight off | Independent release, room for the driver and even pad pressure |
| One retained perimeter screw and two rigid tabs on the opposite edge | Lift the screw edge clear of the cell guides, then disengage the tabs | Space recovered after adding the tabs, no dragging across solder or the pull strip, no loose corner |
| Other secure closures | Compare the number of actions and loose parts with both options | Accidental release, repeat use, simple assembly and the same clean exterior |

Prefer hardware that stays attached during service. For products covered by the US [coin-cell rule](https://www.govinfo.gov/content/pkg/FR-2023-09-21/html/2023-20333.htm), the captive screw exceptions in section 5.6 concern batteries that consumers are not intended to replace. Use the [CPSC guidance](https://www.cpsc.gov/Business--Manufacturing/Business-Education/Business-Guidance/Button-Cell-and-Coin-Battery) as a design reference. Confirm market requirements and test retention before release.

The [first retainer](single-cell/fit/README.md#two-screw-options) gives only 0.72 mm of travel. The [screw and nut geometry](../cad/assembly.py#L39-L82) needs about 2.52 mm for the tip to clear the nut while the base stays seated. Check a new fastener and its seat together. Test every opening motion with the feet, pressure pad, supports and insulation in place, including the [optional pull strip](single-cell/fit/README.md#keep-the-pull-strip-attached).

**Isolate each mechanical change.** First vary pillar shape and matching cutout at the existing screw positions. Then try relocating the pillars, a smaller catalog fastener with its own head and nut dimensions, and the one-screw design. Check the remaining wall around the nut, thread engagement, captive travel, access for the driver and usable board area. Compare hardware availability and the loose parts left on the table during a swap.

**Check the entire motion.** Start with the [existing motion and tolerance tests](single-cell/fit/README.md#motion-and-tolerance-limits), including 434 key poses and 576 support and contact combinations per assembly. Add the actual tilt and withdrawal path for tabs. Test straight lift and the pull strip with both cell thicknesses and diameters. Keep contact force, retainer strength, wear and drop resistance on the physical test list.

The top row of the [fit study](single-cell/fit/service.pdf) shows the CR2032 baseline. The larger cell in the lower row is outside this redesign.

![Current diagonal fasteners and the battery area with the full base removed](single-cell/fit/replacement.png)

## Three PCB layouts to compare

**Explore all three before choosing one.** Give each circuit group a clear purpose. The examples below use the six capacitors in [revision C](../validation/intent.txt). Apply the same placement ideas to the selected components even if the redesign changes their number.

| Layout | What drives placement | Example to try |
| --- | --- | --- |
| Visual harmony | Align package edges and orientations across the board. Balance the space on either side of the cell. | Place three capacitors on each side at matching intervals. |
| Functional grouping | Keep related parts together and minimize the distance current travels between them. Preserve access for assembly and testing. | Place a compact bank along the supply path, even if one side looks fuller. |
| Hybrid | Align each functional group and give neighboring groups common edges where routing allows. | Use two aligned banks near their electrical connections. Let the banks differ in length or position. |

**Side-by-side review.** Show the three boards as columns with the same orientation, scale and lighting. Use one row with the CR2032 installed and one with it removed. Include a separate annotated view of the functional groups and both copper layouts for each viable placement. Show where a screw, support, antenna clearance or electrical constraint forced a departure from the intended arrangement.

### Shared electrical and mechanical constraints

| Function | Starting point for the layout |
| --- | --- |
| USB data and protection | Keep D3, D4 and the two configuration resistors close to J1. Preserve a direct data pair and its ground return to U1. |
| Wired power | Group the selected regulator, local capacitors, startup controls and source switch. Keep USB sensing distinct from the switched supply. |
| Battery supply | Keep protection near the positive contact. Respect converter current loops and antenna clearance. Compare storage arrangements using the chosen parts list. |
| Battery reporting and shutdown | Keep the filter by the analog input. Group the supervisor and load switch with their timing and bypass parts. |
| Radio, keys and programming | Keep the antenna zone clear. Check access to the hand-soldered key pins and all seven test pads. |

The CR2032 trial is an [unrouted blank](single-cell/fit/README.md#what-changes). Share the screw, contact, support, USB and slider coordinates across CAD and KiCad. Reroute moved parts and make the [assembly export](../cad/single.py#L77-L102) follow the actual board and component rotations.

**Fair comparison.** Use a common outline, closure, parts list and fixed interfaces for the first comparison. If moving a pillar would improve one layout, test that change separately and show what it gains. For each placement, compare two and four layers while holding the part positions fixed. Record why any route fails.

| Placement | Two layers | Four layers | Main comparison |
| --- | --- | --- | --- |
| Visual harmony | V2 | V4 | Matched spacing and orientations, usable clearance around both sides of the cell |
| Functional grouping | F2 | F4 | Power and signal path lengths, reach for tools and probes |
| Hybrid | H2 | H4 | Alignment within functional groups and any extra vias or assembly steps |

Apply every check to all six attempts. Use the same USB path within each layer count where possible. Refill the copper and check its return path on each board. Compare across a row to see the effect of adding layers and down a column to see the effect of moving parts.

**Checks for each candidate.** Run the [validation suite](../validation/README.md) against the candidate board and its exports. Check schematic agreement, routing, board insertion, cell removal, key travel, antenna clearance, access for soldering and probing, and the full USB path. The [earlier trials](architecture/README.md#L88) missed the USB target at the narrow ends. Repeat the single-cell power checks for any circuit changes.

**Decision.** Present alignment and spacing, clearance margins, return paths, vias, route lengths, assembly steps and costs for 3, 10 and 50 units side by side. Keep failed and unverified checks visible. Recommend a layout for review based on the evidence. If none clears the checks, identify the smallest change or test needed before manufacture.

## Renders, photos and film

**One source assembly.** The [current gallery](../cad/README.md) mixes revision C engineering views with earlier product portraits and film. Propose rebuilding the lighting scenes from the selected assembly, checking their parts against its inventory, and clearing stale frame caches. The [film checks](../cad/film/inspect_scenes.py#L48) still expect the earlier 76 parts.

- **Engineering views.** Show both board faces, the closed underside, full base removal, CR2032 contacts, fastening detail and exploded assembly. Check the signature profile from the same corner and side angles throughout key travel.
- **Product photos.** Refresh matching front and rear portraits in beige, white and clear. Check crops at desktop and phone sizes. Use the clear finish to show the arrangement inside.
- **Film.** Rerender the [existing 14 shots](../cad/film/timing.py) and closing poster with the updated device. Preserve the framing, finishes, lighting, shot order, four keypresses and [piano score](../cad/media/theme.wav). Keep the original detail shots at frames 384–447 and the closing hold at 448–479. No new interior sequence. Check all 480 frames at 24 fps, the 20-second duration and audio sync against the original cut.
- **Consistency.** Propose refreshing the 3D viewer, dimensions, part labels and gallery links together. Compare the final film frames and audio with the approved proof and score. Keep publication separate from local review.
