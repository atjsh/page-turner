# Wired supply with no cells

**None of the fixed resistances tested cleared both the 16 mA voltage and attachment screens.** Charging through 47 Ω first and enabling a second 39 Ω branch after startup is worth a bench experiment. It adds a switch and control circuitry. These simulations do not select a component or approve a design.

Run from the checkout root with the [validation environment](../../../validation/) and ngspice on PATH.

```sh
validation/.venv/bin/python -B pcb/architecture/wired/study.py
validation/.venv/bin/python -B pcb/architecture/wired/staged.py
```

[study.py](study.py) writes [81 cases](wired.csv), including four unmodified [inrush controls](../../power.py) checked against the original deck hashes and charge to 0.05 µC. [staged.py](staged.py) adds [25 switch cases](staged.csv). The temporary decks and logs are in `var/architecture/wired`, indexed from zero in each table. All changes are between the regulator and D2. No cell path is changed.

## Passive tradeoff

Use the [no-cell handover fixture](../power/transient.py) at 4.75 V host, 3.207 V regulator target, 600 µs start, +1% resistance, 0.5 Ω pass and six 100 µF effective reservoirs. Apply 12 or 16 mA at VDD for 699 ms before unplug. The table stresses D2 at 0.50 V using a one-way element with 0.01 Ω slope. [BAT54H data](https://assets.nexperia.com/documents/data-sheet/BAT54H.pdf#page=3) list a 500 mV maximum at 30 mA under short pulses at 25 °C. This sensitivity is no DC or temperature guarantee.

| USB resistor | VDD at 12 / 16 mA | Maximum excess, normal D2 | Maximum excess, low-drop D2 | Per-part hard bound |
|---|---:|---:|---:|---:|
| 47 Ω | 2.119 V / cutoff | 13.0 µC | 13.4 µC | 247 mW |
| Two 43 Ω parallel | 2.428 / 2.335 V | 71.1 µC | 250.4 µC | 270 mW |
| 22 Ω | 2.422 / 2.327 V | 63.5 µC | 226.8 µC | 529 mW |
| 24 Ω | 2.398 / 2.295 V | 39.2 µC | 146.2 µC | 485 mW |
| Two 51 Ω parallel | 2.380 / 2.271 V | 26.9 µC | 99.5 µC | 228 mW |
| Two 56 Ω parallel | 2.349 / 2.230 V | 17.1 µC | 45.8 µC | 208 mW |
| Two 62 Ω parallel | 2.313 / 2.182 V | 15.2 µC | 18.0 µC | 188 mW |

Cold attachment uses 5.25 V, 3.393 V target and −1% resistance. Normal D2 uses the inherited behavioral diode, C2 of 1.5 / 5.17 µF, 200 / 600 µs startup and six 100 µF reservoirs. Low-drop stress assumes 0.20 V, 5.17 µF, 200 µs and six 55 / 120 / 220 µF reservoirs. The [USB-IF method](https://compliance.usb.org/index.asp?Format=Standard&UpdateFile=Electrical) separates bursts with at least 100 µs below 100 mA. The table retains the project's conservative 50 µC screen summing all positive excess above 100 mA during the first 100 ms. The CSV also estimates the largest region. Evaluate the fast 5.25 V attachment separately from the slower 4.75 V handover. Neither replaces a compliance test.

The bound uses 3.393² divided by each minimum resistance. Check pulse energy, thermal coupling and board derating against [CRCW-HP](https://www.vishay.com/docs/20115/crcwhp.pdf) data. One 330 mW part cannot cover the 22 or 24 Ω bound. A two-43 Ω model peaks at 216 mW per part and 142.5 mA through the pair. The [TPS709](https://www.ti.com/product/TPS709) is a 150 mA regulator. Verify C2 current, actual limiting, dropout, stability, reverse behavior and temperature. The fixture's 200 mA limiting approximation does not guarantee that transient output.

## Sequencing experiment

Keep R6 and D2. Switch a second 39 Ω resistor across R6 with an idealized 0.30 Ω contact closing at 1.7 V VDD and opening at 1.3 V. The 0.50 V diode cases reach 2.429 / 2.337 V, only 37 mV above warning at 16 mA. Wired host draw reaches about 16.63 mA in that window. Early 16 mA demand is gated by VDD during startup. Check real boot current and delay before expecting enumeration.

Fast attachment with the staged model reaches 13.45 µC maximum integrated excess and about 836 mA peak host current. The peak includes the input network. The 39 Ω resistor has a 298 mW hard bound. Stuck on gives up to 255.1 µC excess, while stuck open restores the original voltage failure. A production implementation needs a defined unpowered default, fault isolation, USB and cell hot-plug checks, independent reverse-current tests and verification that pre-existing battery VDD cannot bypass controlled attachment.

The 100 mA attachment reference is separate from a 100 mA sustained load on VDD. Even 21.5 Ω at 100 mA loses 2.15 V before diode and switch losses. None supports that rail demand. Measure the actual wired keyboard, update and configuration currents.
