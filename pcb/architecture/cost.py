"""Parametric US-dollar comparisons. Assumptions and source links in costs.md."""

import csv
import math
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Each price applies at or above its quantity. Use cut tape, no reel discount.
RADIOS = {
    "ISP1807-LR": {1: 13.65},
    "ISP1907-HT": {1: 10.68},
    "ISP2053-AX": {1: 15.25},
    "STM32WB5MMG": {1: 12.91, 10: 11.222, 25: 10.636},
    "DA14695MOD": {1: 20.49, 10: 17.86, 25: 16.9456},
}
PRICES = {
    "C3": {1: 1.14, 10: 0.735, 50: 0.5734, 100: 0.5237},
    "BT1": {1: 0.42, 10: 0.348, 25: 0.3236, 100: 0.2892},
    "BT2": {1: 0.36, 10: 0.31, 25: 0.2912, 100: 0.2663},
    "SW3": {1: 1.28, 10: 1.087, 25: 1.0104},
    "U2": {1: 1.51, 10: 1.102, 25: 0.9996},
    "U3": {1: 1.71, 10: 1.251, 25: 1.1372},
    "U4": {1: 0.58, 10: 0.407, 25: 0.364},
}
# Cell type, number, tray materials per unit, manual minutes, shell cost factor,
# board price factor. Single uses the existing pair of discrete contacts.
CARRIERS = {
    "compact": ("CR2032", 1, 0, 0, 1, 1),
    "tall": ("CR1632", 2, 2.5, 5, 1.08, 1),
    "high": ("CR2025", 2, 3, 6, 1.14, 1),
    "stacked": ("CR2032", 2, 3, 6, 1.19, 1),
    "long-stack": ("CR2032", 2, 3, 6, 1.19 * 38.5 / 36.5, 32.92 / 30.92),
    "wide-tall": ("CR2032", 2, 2.5, 5, 1.38, 47.6 / 37.6),
}
# Additional protection, sensing and selection parts per populated board.
# Placeholder costs only. These are not designed circuits.
ARCH = {
    "single": (0, 0),
    "required": (7, 0.75),
    "either": (9, 1.50),
    "reserve": (11, 2.30),
    "series": (15, 4.25),
}
LABOR = 20


def price(tiers, n):
    return tiers[max(q for q in tiers if q <= n)]


def bom():
    with (HERE.parent / "parts.csv").open() as f:
        groups = {
            key: row["MPN"]
            for row in csv.DictReader(f)
            for key in row["References"].split()
        }
    assert len(groups) == 45 and Counter(groups.values())[groups["C3"]] == 6
    return groups


def cost(groups, qty, pop, layers, radio, carrier, mode, hand):
    cell, n, tray, extra, scale, board_scale = CARRIERS[carrier]
    added, add_price = ARCH[mode]
    assert (mode == "single") == (n == 1)
    per_board = 0
    refs = 0
    for ref, mpn in groups.items():
        if ref in ("SW1", "SW2") or (n == 2 and ref in ("BT1", "BT2")):
            continue
        refs += 1
        if ref == "U1":
            value = price(RADIOS[radio], pop)
        elif mpn == groups["C3"]:
            value = price(PRICES["C3"], pop * 6)
        elif ref in PRICES:
            value = price(PRICES[ref], pop)
        else:
            value = {"J": 0.85, "D": 0.22, "Q": 0.29, "R": 0.035, "C": 0.09}[ref[0]]
        per_board += value
    pcba = refs + added
    parts = pop * (per_board + add_price)
    bare = max(pop, 5)
    boards = bare * {2: 1.5, 4: 3.5}[layers] * board_scale
    setup = 40
    assembly = pop * (0.035 * pcba + (0 if hand else 1.5))
    switches = math.ceil(qty * 2 / 5) * 3.40
    cells = (
        n
        * qty
        * (
            price({1: 1.26, 20: 0.992, 40: 0.9385, 100: 0.8722}, qty * n)
            if cell == "CR1632"
            else 1
        )
    )
    shells = qty * (15 * scale + 2.50 + tray)
    shipping = 30
    manual = qty * (0.25 + (0.20 if hand else 0))
    hours = (20 + qty * (16 + extra + (3 if hand else 0))) / 60
    cash = (
        boards
        + setup
        + assembly
        + parts
        + switches
        + cells
        + shells
        + shipping
        + manual
    )
    loaded = cash + hours * LABOR
    uncertain = boards + setup + assembly + shells + shipping + manual + pop * add_price
    return {
        "qty": qty,
        "bare": bare,
        "populated": pop,
        "layers": layers,
        "radio": radio,
        "carrier": carrier,
        "cell": cell,
        "mode": mode,
        "usb_tabs": "manual" if hand else "factory",
        "placements": pcba,
        "hand_joints": qty * (8 if hand else 4),
        "boards": boards,
        "pcba_setup": setup,
        "factory_labor": assembly,
        "parts": parts,
        "switches": switches,
        "cells": cells,
        "shell_hardware_tray": shells,
        "shipping": shipping,
        "supplies_rework": manual,
        "hours": hours,
        "cash": cash,
        "cash_each": cash / qty,
        "with_labor": loaded,
        "each": loaded / qty,
        "sensitivity_each": 0.30 * uncertain / qty,
    }


def run():
    groups = bom()
    for qty, pop in ((3, 3), (3, 5), (10, 10), (50, 50)):
        for layers in (2, 4):
            for radio in RADIOS:
                for shell in CARRIERS:
                    for mode in ARCH:
                        if (mode == "single") != (shell == "compact"):
                            continue
                        for hand in (False, True):
                            yield cost(
                                groups, qty, pop, layers, radio, shell, mode, hand
                            )


if __name__ == "__main__":
    rows = list(run())
    with (HERE / "costs.csv").open("w", newline="") as f:
        out = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        out.writeheader()
        for r in rows:
            out.writerow(
                {k: round(v, 4) if isinstance(v, float) else v for k, v in r.items()}
            )
            if (
                r["usb_tabs"] == "manual"
                and r["mode"] in ("single", "required")
                and (
                    (
                        r["radio"] in ("ISP1907-HT", "ISP1807-LR")
                        and r["carrier"] == "compact"
                    )
                    or (r["radio"] == "ISP2053-AX" and r["layers"] == 4)
                )
            ):
                print(
                    *(r[k] for k in ("qty", "populated", "layers", "radio", "carrier")),
                    *(round(r[k], 2) for k in ("cash", "each", "sensitivity_each")),
                )
