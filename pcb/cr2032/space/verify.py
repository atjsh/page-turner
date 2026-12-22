"""Check completeness, package identity and adverse cases using saved files."""

import csv
import itertools
import json
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f))


def read(name):
    return json.loads((HERE / (name + ".json")).read_text())


def key(row):
    return row["style"], row["arch"], int(row["bank"])


class TestPackages(unittest.TestCase):
    def test_matching_trials(self):
        rows = read("positions")
        keys = set(
            itertools.product(
                "VFH", ("shared", "split", "battery", "common"), (2, 4, 6)
            )
        )
        summaries = {key(row): row for row in table(HERE / "results.csv")}
        anchors = {
            (r["layout"], r["arch"], int(r["storage_count"])): r
            for r in table(HERE.parent / "boards" / "space.csv")
        }
        self.assertEqual({key(r) for r in rows}, keys)
        self.assertEqual(set(summaries), keys)
        self.assertEqual(set(anchors), keys)
        self.assertEqual([key(r) for r in rows if r["missing"]], [("H", "shared", 6)])
        for r in rows:
            self.assertEqual(r["missing"], anchors[key(r)]["unplaced"].split())
            self.assertEqual(len(r["bodies"]), int(summaries[key(r)]["bodies"]))
            self.assertEqual(r["closest_mm"], [0.125, "Q2", "Cell insulation"])
            self.assertEqual(
                [h[:2] for h in r["plus_020_height_hits"]], [["Q2", "Cell insulation"]]
            )

    def test_package_dimensions(self):
        catalog = {}
        for p in table(HERE.parent / "power" / "parts.csv"):
            catalog.setdefault(p["arch"], {})[p["ref"]] = p
        for r in read("positions") + read("relocated"):
            with self.subTest(case=key(r)):
                expected = catalog[r["arch"]].copy()
                expected.pop("SW3")
                for k in ("C3", "C7", "C8", "C9", "C10", "C11"):
                    expected.pop(k, None)
                for k in ("C3", "C7", "C8", "C9", "C10", "C11")[: r["bank"]]:
                    expected[k] = catalog["revC"][k]
                self.assertEqual(set(expected), set(r["bodies"]) | set(r["missing"]))
                for name, b in r["bodies"].items():
                    raw = expected[name]
                    self.assertEqual(float(raw["height_mm"]), b["height"])
                    self.assertEqual(
                        sorted([float(raw["width_mm"]), float(raw["depth_mm"])]),
                        sorted([b["width"], b["depth"]]),
                    )
                self.assertEqual(r["overlap_mm3"], [])
                self.assertEqual(r["expanded_overlap_mm3"], [])
                self.assertGreater(r["cell_or_film_mm"][0], 0)
                if r["bank"] == 4:
                    self.assertEqual(len(r["closure"]), 8)
                    outcomes = {
                        k
                        for k, v in r["closure"].items()
                        if v["overlap_mm3"] or v["outside"]
                    }
                    self.assertEqual(outcomes, {"third"})

    def test_moved(self):
        rows = read("relocated")
        self.assertEqual(len(rows), 12)
        self.assertEqual([key(r) for r in rows if r["missing"]], [("H", "shared", 4)])
        for row in rows:
            self.assertTrue(row["bodies"]["Q2"]["new"])
            self.assertGreaterEqual(row["closest_mm"][0], 0.325)
            self.assertEqual(row["plus_020_height_hits"], [])


if __name__ == "__main__":
    unittest.main()
