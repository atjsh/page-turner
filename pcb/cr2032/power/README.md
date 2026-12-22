# CR2032 supply experiments

**Keep fabrication on hold.** All four arrangements improve battery-free USB voltage in simulation. None meets the reconnect, service life and primary-cell isolation requirements together. The [routed board comparisons](../boards) retain the revision C circuit as an engineering reference. These power sheets have no associated routed board. Keep actual cells disconnected from experimental circuits.

[Comparison](comparison.csv) · [822 transients](traces.csv) · [Recovery](handover.csv) · [Daily budgets](budget.csv) · [Parts](parts.csv) · [Cost and space](cost.csv) · [Fault bounds](limits.csv)

## Choosing a supply

The [control rerun](control.csv) reproduced 2.259 V on fast reconnect and 2.530 V with a 30 ms initial link. The adverse 16 mA battery-free USB minimum was 2.072 V. The [earlier seven paths](../../single-cell/power/README.md) all retained that USB branch.

Each row below uses 2.90 V and 45 Ω, a 750 Ω upstream resistor, one active blocker and four reservoirs at 100 µF effective each. The radio columns show the lowest VDD through wake, connection and page requests. The last voltage column uses 4.75 V USB alone, 16 mA wired demand and the adverse component assumptions.

| KiCad power sheet | ngspice deck | 7.5 ms reconnect | 15 ms pairing | 30 ms reconnect | USB | Limiting behavior |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| [Shared storage](shared.kicad_sch) | [Ramp](shared.cir) | 2.274 V | 2.280 V | 2.666 V | 3.067 V | The bank bridges unplugging. A blocked refill path starves it on fast links. |
| [Separate supplies](split.kicad_sch) | [Selector](split.cir) | 2.272 V | 2.279 V | 2.665 V | 3.069 V | Smallest new package envelope. Fails both short initial links. |
| [Regulated battery](battery.kicad_sch) | [1 mA](battery.cir) | 2.314 V | 2.325 V | 2.745 V | 3.069 V | Only 14 mV above warning. The empty output bank slows recovery. |
| [Select then regulate](common.kicad_sch) | [25 mA](common.cir) | 2.475 V | 2.672 V | 2.751 V | 2.708 V | Converter input reaches 1.731 V, below 1.8 V. Cold start cycles repeatedly. |

**Prioritize the split supply for a bench test with emulators.** Its radio bank stays off the USB branch. A faster host still requires a different safe cell path or lower measured radio demand. At 100 µF effective each, going from two to six capacitors raises split fast-link VDD from 2.255 to just 2.278 V. The regulated battery improves from 2.286 to 2.350 V but increases startup time and input charge. The full sweep includes 55, 100 and 220 µF per part. Validate DC bias, leakage and temperature on real components.

### What the sheets represent

J2 and J3 mark the existing inputs and module boundary. X1 represents **unimplemented hardware** for source qualification, delayed release, inhibition on loss of control power, isolation and reset. The sheets describe candidate pin connections. All symbols are passive for connectivity review and excluded from board transfer. The behavioral decks approximate the functions below, without semiconductor startup or fault guarantees.

- **Cell.** R3 precedes the first bypass capacitor. The [MAX40203AUK+T](https://www.analog.com/media/en/technical-documentation/data-sheets/max40203.pdf) model uses 35 mV offset, 10 Ω slope, 650 nA operating current and a 200 nA reverse sensitivity. Check EN after input power is valid. The part cannot be assumed to tolerate a reversed cell. Mechanically exclude reversal or qualify a separate protection stage.
- **USB.** SW3 and Q2 gate VBUS to the PHY and power branch. R6 moves upstream of the regulator, outside the PHY branch. The [62 Ω, 660 mW part](https://www.newark.com/panasonic/erj-p08f62r0v/chip-res-smd-62r-1-660mw/dp/57AK1474) has a 493 mW bound at 5.5 V and −1%. Test pulse energy and derating. Shared storage adds a [TPS22917](https://www.ti.com/lit/ds/symlink/tps22917.pdf) ramp after the [TPS70933](https://www.ti.com/lit/ds/symlink/tps709.pdf). The 20 ms model time constant is a target. Verify the CT value, reverse turnoff and prebiased behavior.
- **Selection.** The [TPS2116](https://www.ti.com/lit/ds/symlink/tps2116.pdf) is a candidate for prioritizing wired power. X1 must coordinate the reset and ensure the desired disconnect interval. The deck models ideal reverse blocking, a 0.25 Ω forward path and 500 MΩ leakage. Do not infer that the bare selector guarantees those waveforms. The shared bank connects directly through the active blocker and pass resistance.
- **Conversion.** The [TPS63900](https://www.ti.com/lit/ds/symlink/tps63900.pdf) trial uses SEL high, CFG1 at 13.3 kΩ, CFG3 grounded and CFG2 at 6.49 kΩ or 1.87 kΩ for 2.8 V with 1 or 25 mA average input limit. The first stores energy at the output and disables conversion on USB. The second stores it at the protected battery input. The averaged model assumes 80% conversion, 70% adverse, 8 and 12 µF local effective capacitance, 100 nA quiescent current and a 1.73–1.75 V dropout approximation. Reject operation below 1.8 V. Verify startup, inductor saturation, reverse paths, switching noise and thermal behavior.
- **Sensing.** Keep CELL distinct from VDD. A [TMUX1101](https://www.ti.com/lit/ds/symlink/tmux1101.pdf) midway along the 4 MΩ divider is a trial. An ideal series switch is equivalent for the DC ratio. Its real clamps, PRE supply, negative input and unpowered behavior remain unresolved. Gating the divider for 19 ms cuts sleep current by about 0.70 µA in this model. The post-USB tests leave sensing enabled on battery. Verify sample settling against the 10 nF filter.
- **Shutdown.** X1 must read SW3 independently of the CPU and keep RUN low on OFF. The modeled [supervisor](https://www.ti.com/lit/ds/symlink/tps3899-q1.pdf) qualifies SRC near 2.48 V rising and 2.24 V falling with delayed release. The [firmware warning](../../../firmware/README.md#low-power-limits) stays at 2.30 V. Check resistor and supervisor tolerances, drive during startup, actual discharge, CPU reset and the time left for shutdown. OFF still draws roughly 0.45–2.03 µA after a wired session. Opening a hypothetical extra input isolator reduces the model to its leakage floor. That isolator has no selected part.

## Cable removal and first turn

[Handover probes](handover.csv) start with a healthy cell, run wired, then open the cable, bounce it, hold it at 3.1 V, remove it at idle, start with empty battery storage or insert the cell 300 ms before unplugging. Each event gets an unloaded readiness probe and two continuous loaded replays. A reset count here is a falling model enable edge. It says nothing about bootloader execution or retention.

| Condition | Shared | Split | Battery converter | Common converter |
| --- | ---: | ---: | ---: | ---: |
| Stable VDD after unplug | Maintained | 35.2 ms | 35.2 ms | 35.1 ms |
| With bounce | Maintained | 40.7 ms | 40.7 ms | 40.7 ms |
| Attached cable collapses | Maintained | 43.8 ms | 43.8 ms | 43.7 ms |
| Empty bank after extended USB | Maintained | 35.2 ms | 1,208 ms | 35.2 ms |

The split path needs about 406 ms when the cell is replaced shortly before unplugging. The first tap **demand** follows at 6.110 or 6.208 s after a normal unplug, allowing 50 ms to settle, then boot, advertising and negotiation. A discharged converter bank can extend that to 7.367 s. This timing is a stimulus. Measure actual reader acceptance separately. The short 800 ms post-removal windows in traces.csv retain the missed starts.

An input indication can lead usable VDD by more than 10 ms. USB_OK qualifies the input. WIRED_OK must also require stable loaded VDD and selected source. Prove the [firmware behavior](../firmware) for key release, one fresh tap, no duplicate events, bond and settings retention, sleep and inhibited wake on depletion. No command here flashes a device. Verify both USB orientations, enumeration, suspend, setup and host handoff physically.

## Six months and protection

The [budget](budget.csv) uses [the same discharge curves](../../single-cell/cells.csv) and [pulse accounting](../../single-cell/runtime.py) as the prior study. Require 2.40 V at startup, above 2.30 V in operation, a reconstructed cell of at least 2.65 V at startup and raw voltage above 2.50 V throughout. Descend from 3.10 V at 45 Ω to the first failure. Only the contiguous passing region earns charge. Add 50 mV to that limit for the reserve case. These are conditional wake budgets. Cold start, endurance after storage and isolation are separate tests.

| Panasonic CR2032, four sessions | 30 ms start, required / available with reserve | 7.5 ms start, required / available with reserve |
| --- | ---: | ---: |
| Shared | 94.7 / 194.0 mAh | 95.2 / 0 mAh |
| Split | 94.7 / 164.1 mAh | 95.2 / 0 mAh |
| Regulated battery | 152.9 / 194.0 mAh | 140.6 / 59.3 mAh |
| Common converter | 129.1 / 194.0 mAh | 151.8 / 0 mAh |

Zero means the starting point on the continuous discharge plot is below the reserved threshold. The regulated battery needs less modeled charge in the fast column because the passing range ends sooner and the conversion penalty uses the minimum input in that range. All four reference circuits miss the fast target on both cell curves with reserve.

Each case includes 100 successful page turns over two hours in one or four sessions, then 15 minutes of waiting per session before deep sleep. The 45 ms baseline stays connected. Other profiles include 15 ms pairing, retry, refusal and an optimistic 50 → 120 ms grant using nine idle skips. All other relaxed readings use 90 ms and no skips. The 7 mA demand lasts 0.753 ms for short packets and 1.503 ms for busy ones. The first tap follows more than five seconds on the initial link. The burst adds three 16 mA, 5.003 ms pulses on top of normal traffic. It is diagnostic. DC, logic, ADC, radio and converter losses are separate. X1 current is unknown. The model allocates 2.4 µA on SRC and 300 nA on the protected arm in addition to the module, blockers and storage losses.

**A low-loss alternative merits a separate safety review.** [128 further trials](alternate.csv) put two independent active blocker models behind 100 Ω. Split fast-link VDD rises to 2.692 V, and the [alternate budget](alternate-budget.csv) needs 97.9 mAh against 194 mAh on the same Panasonic curve. This adds another blocker and local capacitor. There is no evidence of sufficient independence, low reverse leakage or safe negative-input behavior. With both barriers bypassed, 3.5 V across the minimum resistance permits 35.35 mA. This experiment has no approval for a real cell. The main sweep also checks a passive BAS70 and a stricter 1.2 kΩ active path. Both lose the fast-link margin.

### Independent fault screens

- [Panasonic North America](https://api.pim.na.industrial.panasonic.com/file_stream/main/fileversion/3604#page=2) gives 5 mA under abnormal conditions. [Panasonic Europe](https://energy.panasonic.com/dam/master/pdf/eu/material/Panasonic_Lithium_Handbook.pdf#page=16) gives 10 mA. Compare a shorted barrier against the stricter value. The [resistor bounds](limits.csv) for 750 Ω are 4.71 mA at 3.5 V and 7.41 mA at 5.5 V bypass. They deliberately ignore other isolation elements. A reversed cell is a different fault. No normal charging is intended. Do not transfer guidance across brands. Energizer data here support runtime estimates only.
- The shared path returns 2.086 mA peak to the weak-cell model with the blocker shorted. A forced-high ADC can inject 0.398 µA through the divider. For comparison, 3% of 225 mAh over five years averages 154 nA. Count power, ADC and external test paths separately. The CSV gives positive net cell charge, gross return at the three terminal probes, and reverse selector current. Terminal measurements can still hide reverse current consumed inside a blocker. Measure both sides of each device, including when unpowered, with stored charge, a stuck switch or a powered fixture. Never drive CELL or VDD during programming with a cell installed.
- At 5.25 V the standard fast-attachment trials integrate about 10.10 µC above 100 mA over the first 100 ms, below the project's 50 µC screen. The ideal switch and 0.5 µs source edge produce an unrealistic 11 A peak into the 2 µF PHY bypass. Test actual gate slew, cable inductance and clamps. R6 shorted with four fully effective 220 µF parts gives 212.8 µC for shared storage. A stuck-open USB switch loses wired power. Compare [the earlier staged resistor](../../architecture/wired/README.md#sequencing-experiment), which reached 255.1 µC stuck on. Neither exercise establishes USB compliance.
- `screen=within` means the particular waveform passed its local checks. Reverse-current qualification, negative clamping, controller realization, shutdown writes and reset assertion remain open even there. The common converter cold-start model cycles hundreds of times. A first crossing of 2.40 V is insufficient. Reducing maximum step from 350 to 45 µs moved its fast-link floor by 31 mV and changed the final state of its oscillating cold trial. Both fail. Treat the apparent precision as a numerical diagnostic.

## Space, cost and verification

[parts.csv](parts.csv) lists candidate order codes, vendor links, heights and provisional space including 0.6 mm around the lead envelope. The [placement check](../boards/space.csv) covers new and resized groups. The known parts require 1.9 mm maximum height before solder and tolerances. Relative to 35 control power placements, split adds six and 29.93 mm². Battery regulation adds twelve and 82.34 mm² including the switching loop parts. X1 has no allocated cost, package or placement. Keep its always-on supply, supervisor drive and reset behavior open.

[cost.csv](cost.csv) covers only the identified power components and $0.035 per placement for 3, 10 and 50 assemblies. It excludes common interfaces, keys, PCB, cells, enclosure and setup. Use the [previous tiers](../../architecture/cost.py) for existing parts and the [active blocker allowance](../../single-cell/costs.md) for U6. The additional [selector](https://www.digikey.com/en/products/detail/texas-instruments/TPS2116DRLR/15205200), [converter](https://www.digikey.com/en/products/detail/texas-instruments/TPS63900DSKR/13535540) and [inductor](https://www.digikey.com/en/products/detail/murata-electronics/DFE252010F-2R2M-P2/5812578) use example cut-tape prices at ten pieces. Small-quantity allowances and passive prices are estimates. Verify active status, exact resistor codes, price, selected capacitance under bias and stocking before procurement. WSON exposed pads need reflow and inspection.

Run from the repository root with the [validation environment](../../../validation/README.md), ngspice and KiCad CLI. Set `KICAD_CLI` if needed.

```sh
PY=validation/.venv/bin/python
P=pcb/cr2032/power
$PY -B "$P/run.py"
$PY -B "$P/handover.py"
$PY -B "$P/budget.py"
$PY -B "$P/alternate.py"
$PY -B "$P/schematic.py"
$PY -B "$P/check.py"
```

The last command checks existing evidence without resimulating. It verifies hashes, terminal current balance, source power, warning and fault controls, refinement and budgets. It also exports KiCad PDF and XML, compares the pin connections, and runs error-level ERC. Passive symbols limit ERC to connectivity. The checks cannot verify an IC model or substitute for schematic review. Find decks and logs in `var/cr2032/power/<first 16 SHA-256 characters>/` and exports under `sheets/`. To recover a waveform run `ngspice -b -r trace.raw model.cir` in its directory. The saved time axis excludes the five-second precharge where used. Apply the deck's transient start time when comparing with CSV timestamps.
