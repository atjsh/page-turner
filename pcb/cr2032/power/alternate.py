"""Lower resistance with two active blockers. This cannot inherit cell approval."""

import hashlib
from concurrent.futures import ThreadPoolExecutor
from itertools import product

from budget import daily, read
from model import DESIGNS, Trial, deck, save
from run import GRID, analyze

PROFILES = ("normal", "fast")


def alternatives():
    for arch in DESIGNS:
        for case, mv in product(PROFILES, GRID):
            yield Trial(arch, case, mv, guard="dual")
        for case in ("cold", "unplug", "bounce", "long-wire"):
            yield Trial(arch, case, guard="dual")
        for case in ("reverse", "protect"):
            yield Trial(
                arch,
                case,
                -3300 if case == "reverse" else 1800,
                20,
                guard="dual",
                fault="block-short",
                high=True,
            )


def review():
    evidence = {}
    for c, row in zip(alternatives(), read("alternate.csv"), strict=True):
        assert hashlib.sha256(deck(c)[0].encode()).hexdigest() == row["sha256"]
        assert float(row["cell_balance_nA"]) < 0.01
        if c.case in PROFILES:
            evidence[Trial(c.arch, c.case, c.mv)] = row
    return daily(evidence, PROFILES)


if __name__ == "__main__":
    with ThreadPoolExecutor(5) as pool:
        save("alternate.csv", list(pool.map(analyze, alternatives())))
    save("alternate-budget.csv", review())
