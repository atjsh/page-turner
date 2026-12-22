"""Vary reservoir count alone on independent protected branches."""

from concurrent.futures import ThreadPoolExecutor

from transient import simulate, write


def cases():
    for state in ("matched", "A-only"):
        for corner in ("nom", "lossy"):
            for r in (390, 750):
                for i in (7, 4.7):
                    yield "radio", state, r, corner, i, 7.5
        yield "keyburst", state, 390, "lossy", 16, 10
        yield "insertion", state, 390, "nom", 0, 0
    yield "USB-4.75", "absent", 390, "nom", 7, 7.5
    yield "USB-4.75-47", "absent", 390, "lowUSB", 12, 0


def run(item):
    index, (case, count) = item
    row = simulate((1000 + index, case), count)
    # Reproduce validation/radio.py guard_table upper trip corner.
    high = 1 / (680e3 * 1.01) + 1 / (3.3e6 * 1.01)
    low = 1 / (2.7e6 * 0.99)
    trip = (1.6 * 1.025 * (high + low) + 100e-9) / high
    return {
        "caps": count,
        "hold_to_upper_cut_ms": round(count * 55 * (2.3 - trip) / 16, 4),
        **row,
    }


if __name__ == "__main__":
    tasks = ((case, count) for case in cases() for count in (6, 4, 3))
    with ThreadPoolExecutor(max_workers=4) as pool:
        write("caps.csv", pool.map(run, enumerate(tasks)))
