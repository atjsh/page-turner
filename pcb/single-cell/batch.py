"""Extend the architecture BOM with candidate-specific mechanical and power costs."""

import json
import runpy
from itertools import product

from runtime import HERE, read, save

BASE = runpy.run_path(str(HERE.parent / "architecture/cost.py"))
# Replacement for R3 and D1 in the baseline BOM. USD per populated board.
PROTECTION = {
    "revC": (0, 0),
    "strict": (0, 0),
    "wide": (0, 0.10),  # resistor with higher rating assumed
    "active": (2, None),  # priced at quantity
    "twin": (0, 0.22 - 0.035),
    "boost": (7, 4.50 + 0.22 - 0.035),
    "boost2450": (7, 4.50 + 0.10),
}
EXAMPLES = {
    "1060": {1: 1.22, 10: 1.12},
    "3034": {1: 0.48, 10: 0.396, 25: 0.368},
    "3008": {1: 0.72, 10: 0.601, 25: 0.5576},
    "3009": {1: 0.75, 10: 0.626, 25: 0.5812},
}
CLIP = {1: 0.45, 10: 0.375, 25: 0.3484}
ACTIVE = {1: 1.20, 10: 0.869, 25: 0.7864}
LOTS = [(3, 3), (3, 5), (10, 10), (50, 50)]


def calculate():
    service = json.loads((HERE / "fit/service.json").read_text())["cases"]
    sizes = {r["case"]: r for r in json.loads((HERE / "fit/motion.json").read_text())}
    groups = BASE["bom"]()
    price = BASE["price"]
    rows = []
    for (qty, pop), layers in product(LOTS, (2, 4)):
        b = BASE["cost"](
            groups, qty, pop, layers, "ISP1807-LR", "compact", "single", True
        )
        for cell in read("prices.csv"):
            name = cell["cell"]
            access = service[name]
            body = sizes[access["case"]]
            metal = (
                price(CLIP, pop) - price(BASE["PRICES"]["BT1"], pop)
                if int(access["contact"]) == 122
                else 0
            )
            # The area and external volume ratios are unquoted scale factors.
            board = b["boards"] * (
                body["blank_area_mm2"] / sizes["rev-c-original"]["blank_area_mm2"] - 1
            )
            shell = (
                qty * 15 * (body["depth_mm"] * body["height_mm"] / (36.5 * 20.8) - 1)
            )
            loose = cell[f"price_{qty}"]
            for option, captive in product(PROTECTION, (False, True)):
                count, add = PROTECTION[option]
                if add is None:
                    add = price(ACTIVE, pop) + 2 * 0.09 - 0.22
                assembly = pop * count * 0.035
                fastening = qty * 2 if captive else 0
                hours = b["hours"] + (qty * 2 / 60 if captive else 0)
                parts = pop * (metal + add)
                subtotal = (
                    b["cash"]
                    - b["cells"]
                    + shell
                    + board
                    + parts
                    + assembly
                    + fastening
                )
                cash = subtotal + qty * float(loose) if loose else None
                labor = hours * BASE["LABOR"]
                rows.append(
                    {
                        "cell": name,
                        "option": option,
                        "screws": "captive" if captive else "current",
                        "layers": layers,
                        "qty": qty,
                        "populated": pop,
                        "bare": b["bare"],
                        "placements": b["placements"] + count,
                        "area_mm2": body["blank_area_mm2"],
                        "baseline_ex_cells": b["cash"] - b["cells"],
                        "board_delta": board,
                        "shell_delta": shell,
                        "electronics_delta": parts,
                        "assembly_delta": assembly,
                        "captive_delta": fastening,
                        "cash_ex_cells": subtotal,
                        "batteries": qty * float(loose) if loose else None,
                        "cash": cash,
                        "hours": hours,
                        "labor": labor,
                        "loaded_each": (cash + labor) / qty
                        if cash is not None
                        else None,
                    }
                )
    holders = []
    for (_, n), holder in product(LOTS, EXAMPLES):
        ref = price(
            BASE["PRICES"]["BT1"] if holder in ("1060", "3034") else CLIP, n
        ) + price(BASE["PRICES"]["BT2"], n)
        holders.append(
            {
                "holder": holder,
                "populated": n,
                "contacts_each": ref,
                "holder_each": price(EXAMPLES[holder], n),
                "part_delta_each": price(EXAMPLES[holder], n) - ref,
                "status": "interference, exclude from totals",
            }
        )
    return rows, holders


if __name__ == "__main__":
    rows, holders = calculate()
    save("batch.csv", rows)
    save("holders.csv", holders)
    print(len(rows), "cost cases,", len(holders), "holder comparisons")
