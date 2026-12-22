"""Check saved board evidence and hashes using only the standard library."""

import csv
import hashlib
import json
import unittest

import interface as m


class TestBoards(unittest.TestCase):
    def test_identity_and_limits(self):
        report = json.loads((m.HERE / "checks.json").read_text())
        pair_checks = json.loads((m.HERE.parent / "usb.json").read_text())
        self.assertCountEqual(report, m.CASES)
        paths = {}
        for name, data in report.items():
            with self.subTest(name):
                board = m.HERE / f"{name}.kicad_pcb"
                shape = json.loads((m.HERE.parent / f"fit/{name}.json").read_text())
                full = pair_checks[name]
                for artifact in (data, shape, full):
                    self.assertEqual(
                        artifact["board_sha256"],
                        hashlib.sha256(board.read_bytes()).hexdigest(),
                    )
                self.assertEqual(shape["vias"], data["vias"])
                self.assertEqual(shape["interferences"], [])
                self.assertTrue(data["cam"]["ok"])
                self.assertEqual(data["cam"]["errors"], [])
                self.assertEqual(data["schematic"]["bom"], 45)
                self.assertEqual(data["schematic"]["smt"], 43)
                self.assertEqual(data["access"]["errors"], [])
                self.assertGreater(min(data["access"]["clearances_mm"].values()), 0)
                metrics = data["cam"]["metrics"]
                self.assertEqual(metrics["layers"], int(name[-1]))
                self.assertAlmostEqual(metrics["area_mm2"], shape["profile_mm2"])
                self.assertEqual(metrics["drills"], data["vias"] + 12)
                self.assertAlmostEqual(
                    data["length_mm"], sum(data["nets_mm"].values()), delta=0.002
                )
                usb = metrics["usb"]
                self.assertEqual(usb["return_gap_mm2"], {"P": 0, "N": 0})
                self.assertEqual(
                    paths.setdefault(name[-1], usb["lengths_mm"]), usb["lengths_mm"]
                )
                self.assertEqual(full["off_reference_samples"], 0)
                # Preserve known misses while these route snapshots are the control.
                if name.endswith("2"):
                    self.assertGreater(full["sections"]["ends"]["outside_mm"], 0)
                else:
                    self.assertLess(
                        full["sections"]["trunk"]["closest_etch_corner_ohm"], 76.5
                    )

    def test_space_and_cost_records(self):
        with (m.HERE / "space.csv").open() as stream:
            rows = list(csv.DictReader(stream))
        self.assertEqual(len(rows), 36)
        self.assertEqual(
            [
                (r["layout"], r["arch"], r["storage_count"], r["unplaced"])
                for r in rows
                if int(r["required"]) != int(r["placed"])
            ],
            [("H", "shared", "6", "U7")],
        )
        with (m.HERE / "batch.csv").open() as stream:
            costs = list(csv.DictReader(stream))
        self.assertEqual(len(costs), 8)
        for r in costs:
            self.assertEqual(int(r["placements"]), 43)
            self.assertAlmostEqual(
                (float(r["cash_usd"]) + float(r["labor_usd"])) / int(r["qty"]),
                float(r["loaded_unit_usd"]),
                delta=0.01,
            )


if __name__ == "__main__":
    unittest.main()
