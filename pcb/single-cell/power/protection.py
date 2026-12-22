"""Screen primary-cell fault bounds and separate USB reverse leakage from net current."""

import hashlib
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from trials import OPTIONS, Case, deck, replace, solve, write

# Abnormal charge numbers only. No rechargeable chemistry here.
# Relevant tables, conditions and gaps are documented in README.md.
CELLS = {
    "Panasonic CR2032 (NA 2005)": (225, 5, 0.03, "conditional"),
    "Panasonic CR2032 (EU)": (225, 10, 0.03, "check"),
    "Panasonic CR2050B2 (EU)": (345, 10, 0.03, "check"),
    "Panasonic CR2450 (NA 2005)": (620, 30, 0.03, "conditional"),
    "Panasonic CR2477 (NA 2005)": (1000, 10, 0.03, "technician"),
    "Renata CR2032 MFR": (225, 10, 0.01, "conditional"),
    "Renata CR2450N": (540, 25, 0.01, "conditional"),
    "Renata CR2477N": (950, 25, 0.01, "technician"),
}


def limits():
    for name, (capacity, limit, budget, access) in CELLS.items():
        for option, r in OPTIONS.items():
            for scenario, dv in [
                ("supply", 3.393),
                ("charged_cap", 3.5),
                ("bypass", 5.5),
                ("reverse", 7.0),
            ]:
                # Assume zero ESR, a shorted blocker and -1% resistor tolerance.
                ma = 1000 * dv / (r * 0.99) if r else None
                yield {
                    "cell": name,
                    "access": access,
                    "option": option,
                    "scenario": scenario,
                    "delta_V": dv,
                    "R_nom_ohm": r,
                    "current_mA": ma,
                    "R_mW": ma * dv if r else None,
                    "abnormal_limit_mA": limit if scenario != "reverse" else None,
                    "path_result": "remaining diode unqualified"
                    if not r
                    else "reverse discharge only"
                    if scenario == "reverse"
                    else "below"
                    if ma < limit
                    else "over",
                    "leak_183d_nA": capacity * budget * 1e6 / (183 * 24),
                    "leak_5y_nA": capacity * budget * 1e6 / (365 * 5 * 24),
                    "leak_5y_exceeded_at_100nA": capacity
                    * budget
                    * 1e6
                    / (365 * 5 * 24)
                    < 100,
                }


def cases():
    for option, r in OPTIONS.items():
        for state in ("fresh", "weak", "reverse", "absent"):
            yield option, state, "intact"
        for fault in (
            "D1-short",
            "D1-open",
            "R3-short" if r else "D0-short",
            "sense-high",
            "replacement",
        ):
            yield option, "weak", fault
        yield option, "reverse", "D1-short"
        if option.startswith("boost"):
            yield option, "weak", "output-short"


def stress(option, state, fault):
    c = Case(option, state, "nom", "wired")
    d = deck(c)
    # Use a high VBUS, high regulated output and a fast regulator for these trials.
    d = replace(d, "21m 4.75 1500m 4.75", "21m 5.25 1500m 5.25")
    d = replace(d, ".options", ".param vreg=3.393\n.options")
    # Probe the battery side of the entire branch separately from ADC drain.
    if OPTIONS[option]:
        d = replace(
            d,
            f"R3 terminal pre {OPTIONS[option]}",
            f"R3 terminal pre {0.001 if fault == 'R3-short' else OPTIONS[option] * 0.99}",
        )
    elif fault == "D0-short":
        d = replace(d, "D0 terminal pre protect", "Rfault terminal pre .001")
    if fault in ("D1-short", "D1-open"):
        start = (
            d.index("Cpre pre 0 1u")
            if option == "active"
            else d.index("D1 pre supply protect")
        )
        end = d.index(
            "Cin supply 0" if option.startswith("boost") else "Vlocal supply out", start
        )
        bypass = ".001" if fault == "D1-short" else "1e12"
        # Keep the local bypass capacitors when removing the active blocker.
        caps = "Cpre pre 0 1u\nCpost supply 0 1u\n" if option == "active" else ""
        d = d[:start] + caps + f"Rfault pre supply {bypass}\n" + d[end:]
    if fault == "output-short":
        d = replace(d, "Dout regulated out protect", "Rfault regulated out .001")
    if fault == "sense-high":
        d = replace(d, "C13 0 vsense 10n", "C13 0 vsense 10n\nRpin vdd vsense 10")
    if fault == "replacement":
        # After precharging the bank on USB, close the contact to a 1.8 V cell
        # while the USB supply remains on. Applies no new load during exchange.
        d = replace(
            d,
            "Rcell cell terminal {cell_r}",
            """Rcell cell detached {cell_r}
Vswap seat 0 PWL(0 0 .6 0 .60001 3)
Sseat detached terminal seat 0 mech""",
        )
    return c, d


def run(job):
    k, (option, state, fault) = job
    c, d = stress(option, state, fault)
    ix = 3000 + k
    a = solve(ix, c, d)
    t = a["time"]
    i = a["i(vcell)"]
    # The raw cell terminal joins the ADC and power branch only, so KCL
    # recovers battery-side current even if it is a buck-boost circuit.
    sense = (a["v(terminal)"] - a["v(vsense)"]) / 4e6
    into = i + sense
    during = (t >= 0.801) & (t <= 1.499)

    def charge(x):
        return 1e6 * np.trapezoid(np.maximum(0, x), t)

    return {
        "id": ix,
        "option": option,
        "state": state,
        "fault": fault,
        "wired_min_V": min(a["v(vdd)"][during]),
        "sense_min_V": min(a["v(vsense)"]),
        "peak_into_cell_mA": 1e3 * max(0, max(i)),
        "peak_discharge_mA": -1e3 * min(0, min(i)),
        "peak_reverse_branch_mA": 1e3 * max(0, max(into)),
        "wired_reverse_branch_nA": 1e9 * max(0, max(into[during])),
        "wired_net_charge_nA": 1e9 * max(0, max(i[during])),
        "gross_branch_return_uC": charge(into),
        "gross_sense_return_uC": charge(-sense),
        "net_into_cell_uC": charge(i),
        "deck_sha256": hashlib.sha256(d.encode()).hexdigest(),
    }


if __name__ == "__main__":
    write("limits.csv", list(limits()))
    with ThreadPoolExecutor(max_workers=2) as pool:
        write("faults.csv", list(pool.map(run, enumerate(cases()))))
