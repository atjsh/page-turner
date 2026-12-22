# Battery-only radio cross-check

[radio.py](radio.py) checks whether a separate charge-balance calculation reproduces the high and low margins of the sustained 3.0 V tests in [power.py](../pcb/power.py). It takes no waveform samples, initial voltage, or fitted constants from ngspice. It uses SciPy for scalar root finding and the real Wright omega function. The diode parameters and demand envelope are common assumptions across both models.

Call `radio.compare(review, report)` with the directory containing `power.csv`. The routine compares six periods from 7.5 to 100 ms and four combinations of lossy or light loading with 55 or 120 µF per reservoir capacitor. It includes any finer ngspice repeats in `radio-check.csv`. Missing base cases, unexpected starts or cutoffs, different answers about crossing 2.3 V, or differences over 5 mV in the minimum or final rail voltage fail the comparison. The 5 mV tolerance is a numerical regression limit. Agreement can still confirm an inadequate rail.

## Independent integration

The continuous ADC divider and series battery resistance form a Thévenin source. Let `E` be its open voltage, `R` its resistance plus R3 and diode resistance, `V` the stored voltage and `a = n k T/q` at 300.15 K. The forward current obeys

```text
E − V = I R + a ln(1 + I/Is)
I = (a/R) Ω(ln(R Is/a) + (E − V + R Is)/a) − Is
```

The second expression uses the Wright omega function. The solver subtracts radio demand, static rail load, supervisor current, feedback-divider current and 100 nA estimated D2 leakage. It lumps six effective bulk capacitors and 1.2 µF bypass into one storage node, including a resistive switch drop at VDD. It starts from the enabled DC solution and integrates charge over two seconds by explicit fourth-order Runge–Kutta with 2 ms and 1 ms maximum steps. Refinement must change the floor and final voltage by at most 0.1 mV. Steps end at pulse edges. The 7 mA rectangle spans 1.503 ms to preserve the charge and centroid of a 1.5 ms pulse with two 3 µs ramps.

The first 2.3 V crossing is estimated within the triggering pulse. The simulation continues the demand to match the unguarded ngspice test. It assumes U4 stays enabled and does not simulate energy returned from the LDO output capacitor, switch edge dynamics, USB handover, contact bounce, end-of-life chemistry, DC bias loss, firmware timing or actual radio current. Use the full circuit and bench tests for those cases.

## Time after a warning

`radio-guard.csv` estimates time after 2.3 V if the cell contributes no further charge. The estimate uses the larger falling-threshold corner of the supervisor divider, with 1% resistors, +2.5% threshold error, 100 nA sense current and VDD tracking SOURCE. This gives about 2.046 V. For each total load, `time = C × (2.3 V − threshold) / current`. The 0.1 mA case illustrates immediate load reduction. Sustained 7, 12 and 16 mA demands illustrate delayed or failed reduction.

For 330 µF at 16 mA the [ideal time to the supervisor threshold](evidence/radio-guard.csv) is about **5.23 ms**. The 11.34 ms estimate to 1.75 V assumes the supervisor is absent. It cannot be counted as available firmware time. Measure actual warning latency, rail drop, capacitor tolerance, switch behavior and storage completion. These estimates cannot certify a clean shutdown.
