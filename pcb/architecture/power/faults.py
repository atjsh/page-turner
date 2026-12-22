"""Conservative externally driven bounds. Assumes the protection diode shorts."""

from sweep import CELLS
from transient import write


def faults():
    for cell, (capacity, _, _, options) in CELLS.items():
        for r in options:
            for topology, n, external in (
                ("direct-regulator", 1, 3.393),
                ("direct-mate-or-reservoir", 1, 3.5),
                ("direct-VBUS-bypass", 1, 5.5),
                ("series-input-bank", 2, 7.0),
            ):
                for battery in (0, 1.8, -3.5 * n):
                    # Use zero cell ESR, -1% resistance, no drop in other semiconductors.
                    differential = external - battery
                    current = differential / (n * r * 0.99)
                    power = current**2 * r * 0.99
                    yield {
                        "cell": cell,
                        "path": topology,
                        "external_V": external,
                        "pack_V": battery,
                        "resistors": n,
                        "each_ohm": r,
                        "absolute_path_mA": round(current * 1000, 4),
                        "each_mW": round(power * 1000, 4),
                        "above_100mW": power > 0.1,
                        "above_NA_reference": current
                        > (0.004 if cell == "CR1632" else 0.005),
                        "above_EU_reference": current
                        > (0.004 if cell == "CR1632" else 0.010),
                        "per_cell_5yr_budget_nA": round(
                            capacity * 0.03 * 1e6 / (5 * 365 * 24), 2
                        ),
                    }


if __name__ == "__main__":
    write("faults.csv", faults())
