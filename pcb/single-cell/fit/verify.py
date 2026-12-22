"""Fast consistency checks for saved CAD results without CAD or rendering software."""

import json
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent


def read(name):
    return json.loads((HERE / f"{name}.json").read_text())


class Fit(unittest.TestCase):
    def stack(self, data):
        self.assertEqual((data["samples"], data["rejects"]), (576, 0))
        self.assertGreaterEqual(data["spring"][0], 1.2)
        self.assertLess(data["spring"][1], 1.7)
        self.assertGreaterEqual(data["support_shim"][0], 0)
        for key in ("film_min", "stop_engagement_min"):
            self.assertGreater(data[key], 0)

    def test_exteriors(self):
        rows = read("motion")
        self.assertEqual(len(rows), 5)
        self.assertGreater(rows[0]["extra_view_switch_mm2"], 0)
        for i, r in enumerate(rows):
            with self.subTest(case=r["case"]):
                self.assertEqual(r["poses"], 434)
                self.assertEqual(r["width_mm"], 44)
                self.assertEqual(r["pad_fraction"], 0)
                self.assertEqual(r["supported_posts"], 4)
                for k in (
                    "fixed_mm",
                    "opposing_mm",
                    "single_mm",
                    "usb_mm",
                    "slider_mm",
                    "insertion_mm",
                    "tower_mm",
                ):
                    self.assertGreater(r[k], 0)
                if i:
                    self.assertEqual(r["extra_view_switch_mm2"], 0)
                    self.assertEqual(r["status"], "clear")

    def test_service(self):
        report = read("service")
        cases = report["cases"]
        motion = {r["case"]: r for r in read("motion")}
        self.assertEqual(
            set(cases),
            {
                "Reference",
                "CR1632",
                "CR2025",
                "CR2032",
                "CR2032R",
                "CR2050B2",
                "CR2430",
                "CR2450",
                "CR2450R",
                "CR2477",
            },
        )
        for name in ("CR2032", "CR2450"):
            self.assertEqual(cases[name], cases[name + "R"])
        self.assertGreater(report["2025_short_stop"]["rejects"], 0)
        for name in ("CR2430", "CR2450", "CR2477"):
            self.assertTrue(any("BT1" in hit for hit in report["before_move"][name]))
        for name, r in cases.items():
            with self.subTest(cell=name):
                self.assertEqual(r["nominal_checks"], 3003)
                self.assertGreaterEqual(r["clip_edge_square_extra_capped_1_5"], 0.30)
                self.assertGreater(r["clip_rf"], 0)
                self.assertGreater(r["driver_gap"], 0.10)
                self.assertEqual(
                    r["insertion_with_bridges"], motion[r["case"]]["insertion_mm"]
                )
                self.assertEqual(r["contact"], 122 if r["cell_height"] > 3.2 else 110)
                self.stack(r["stack"])
                self.assertEqual([g["diameter"] for g in r["grip"]], [4, 6, 9, 12])
                if name == "Reference":
                    self.assertEqual(r["cell_shift"]["0.3"]["usb_shield"], 0)
                else:
                    for gap in r["cell_shift"]["0.5"].values():
                        self.assertGreater(gap, 0)
                if name in ("CR2032", "CR2450"):
                    self.assertGreater(r["grip"][2]["valid_pairs"], 0)
                    self.assertEqual(r["grip"][3]["valid_pairs"], 0)

    def test_catalog_controls(self):
        rows = read("holders")
        self.assertEqual({r["file_id"] for r in rows}, {1060, 3034, 3008, 3009})
        for r in rows:
            with self.subTest(holder=r["file_id"]):
                self.assertEqual(
                    [p["angle_deg"] for p in r["angles"]], list(range(0, 360, 15))
                )
                self.assertEqual(r["fits"], 0)
                for pose in r["angles"]:
                    self.assertTrue(set(pose["intersections_mm3"]) - {"Board"})

    def test_radial(self):
        rows = read("radial")
        self.assertEqual(
            set(rows),
            {"CR1632", "CR2025", "CR2032", "CR2050B2", "CR2430", "CR2450", "CR2477"},
        )
        for name, poses in rows.items():
            with self.subTest(cell=name):
                self.assertEqual(len(poses), 4)
                for pose in poses:
                    self.assertEqual(pose["rays"], 72)
                    self.assertGreater(pose["antenna_y_gap_mm"], 0)
                    self.assertGreater(pose["shield_y_gap_mm"], 0)
                    self.assertGreater(pose["spring_follow_mm"], 0)
                    self.assertGreater(pose["spring_pushback_mm"], 0)

    def test_lift(self):
        result = read("lift")
        self.assertEqual(set(result), {"CR2032", "CR2450"})
        self.assertGreater(result["CR2032"]["unrelieved_pad"]["rejects"], 0)
        for row in result.values():
            self.stack(row["grooved_pad"])
            for key in (
                "contact_clearance_mm",
                "plastic_guide_clearance_mm",
                "end_past_collar_mm",
            ):
                self.assertGreater(row[key], 0)

    def test_sheets(self):
        for filename in (
            "service.pdf",
            "views.pdf",
            "replacement.png",
            "lift.png",
            "sizes.png",
        ):
            header = b"%PDF" if filename.endswith(".pdf") else b"\x89PNG"
            with (HERE / filename).open("rb") as stream:
                self.assertEqual(stream.read(4), header)


if __name__ == "__main__":
    unittest.main()
