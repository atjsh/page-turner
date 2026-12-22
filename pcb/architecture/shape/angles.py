"""Additional corner sight lines on selected bodies, including a revised shield."""

import csv
import math

import study as t
from visibility import visibility

# Unnormalized camera vectors. Repeat all three key poses for each combination.
ANGLES = [
    ((x, 1, z), (-1, x, 0)) for x in (0.4, 0.63, 0.85, 1.0) for z in (0.55, 0.73, 0.95)
]


def extended(parts):
    # A stepped rib clears the cap pocket and blocks shallower sight lines.
    pieces = parts.copy()
    frame = parts["Plate"][0]
    for sign in (-1, 1):
        for y in (-8.06, 8.06):
            frame += t.box(6, 0.85, 0.75, 3.04, sign * 5, y, r=0.10)
            frame += t.box(9, 0.85, 0.75, 3.36, sign * 7.5, y, r=0.10)
            frame += t.box(7.2, 0.85, 0.75, 4.1, sign * 8.4, y, r=0.10)
    pieces["Plate"] = (frame, "ivory")
    cap = parts["Cap 0"][0] + t.box(0.9, 24.3, 5.5, 7, -1.05, r=0.12)
    pieces["Cap 0"] = (cap, "ivory")
    pieces["Cap 1"] = (cap.mirror([1, 0, 0]), "ivory")
    return pieces


def main():
    cases = {c.id: c for c in t.variants()}
    with (t.HERE / "angles.csv").open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            [
                "case",
                "shield",
                "x",
                "y",
                "z",
                "elevation_deg",
                "rest_mm2",
                "left_mm2",
                "right_mm2",
                "motion_min_mm",
            ]
        )
        for ident in [
            "rev-c-original",
            "compact-original",
            "tall-original",
            "high-original",
            "three-four-half",
            "deep-full",
            "wide-tall-half",
            "stacked-original",
        ]:
            case = cases[ident]
            original = t.model(case)
            for treatment in (
                ["none"] if case.body == "rev-c" else ["first", "extended"]
            ):
                pieces = extended(original) if treatment == "extended" else original
                counts = visibility(pieces, ANGLES)
                nearest = ""
                if treatment == "extended":
                    assert len(pieces["Plate"][0].decompose()) == 1
                    for feature in (
                        "Clear lid 0",
                        "Blue base 0",
                        "Clear lid 1",
                        "Blue base 1",
                        "Body",
                    ):
                        assert (
                            pieces["Plate"][0] ^ pieces[feature][0]
                        ).volume() < 0.0001
                    nearest = round(min(row[2] for row in t.poses(case, pieces)), 6)
                    assert max(visibility(pieces)) == max(counts) == 0
                    assert nearest > 0.09
                print(ident, treatment, max(counts) / 400, nearest, flush=True)
                for i, ((x, y, z), _) in enumerate(ANGLES):
                    elev = round(math.degrees(math.atan2(z, math.hypot(x, y))), 2)
                    writer.writerow(
                        [
                            ident,
                            treatment,
                            x,
                            y,
                            z,
                            elev,
                            *[n / 400 for n in counts[i * 3 : i * 3 + 3]],
                            nearest,
                        ]
                    )


if __name__ == "__main__":
    main()
