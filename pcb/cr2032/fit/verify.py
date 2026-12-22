"""Offline regression and source identity checks. No CAD libraries required."""

import hashlib
import itertools
import json
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
BOARDS = ("H4", "H2", "V4", "V2", "F4", "F2")


def read(name):
    return json.loads((HERE / (name + ".json")).read_text())


class TestAssembly(unittest.TestCase):
    def test_registration(self):
        for name in BOARDS:
            with self.subTest(board=name):
                r = read(name)
                board = HERE.parent / "boards" / (name + ".kicad_pcb")
                self.assertEqual(
                    hashlib.sha256(board.read_bytes()).hexdigest(), r["board_sha256"]
                )
                self.assertEqual(
                    (r["outline_segments"], r["component_holes"], r["reference_count"]),
                    (20, 12, 52),
                )
                self.assertEqual(
                    (r["solid_count"], r["pairs"], r["interferences"]), (80, 3160, [])
                )
                self.assertGreater(min(r["bearing_area_pct"]), 96)
                self.assertLess(r["nearest_via_to_support_mm"], 0)
                for k in (
                    "insertion_mm",
                    "tower_mm",
                    "slider_fixed_mm",
                    "cell_usb_mm",
                    "cell_to_antenna_zone_mm",
                    "clip_to_antenna_zone_mm",
                ):
                    self.assertGreater(r[k], 0)

    def test_motion(self):
        r = read("keys")
        self.assertEqual(
            (r["poses"], r["status"], r["extra_views_mm2"]), (434, "clear", 0)
        )
        for k in ("slider_mm", "usb_mm", "fixed_mm", "opposing_mm", "single_mm"):
            self.assertGreater(r[k], 0)

    def test_gauges(self):
        for name in (*BOARDS, "tabs"):
            with self.subTest(board=name):
                r = read(name + "-access")
                for k in ("plain", "groove"):
                    st = r[k]
                    self.assertEqual((st["samples"], st["rejects"]), (576, 0))
                    self.assertGreaterEqual(st["spring"][0], 1.20)
                    self.assertLess(st["spring"][1], 1.70)
                    self.assertGreater(st["film_min"], 0)
                    self.assertGreater(st["stop_engagement_min"], 0)
                cases = {
                    (row["height"], row["diameter"], row["strip"])
                    for row in r["gauges"]
                }
                self.assertEqual(
                    cases, set(itertools.product((2.9, 3.2), (19.7, 20), (False, True)))
                )
                for row in r["gauges"]:
                    if name == "tabs":
                        self.assertEqual(row["tilt"]["poses"], 141)
                        self.assertGreater(row["tilt"]["blocked"], 0)
                        continue
                    self.assertEqual(
                        (row["base_poses"], row["axial_clear_mm"]), (81, 16)
                    )
                    self.assertEqual(
                        row["clip_gap_before_flex_mm"],
                        0.15 if row["diameter"] == 19.7 else 0,
                    )
                    if row["strip"]:
                        self.assertGreater(row["strap_guide_gap"], 0)
                        self.assertGreater(row["strap_contact_gap"], 0)
                        self.assertEqual(row["unfold_steps"], 19)
                if name != "tabs":
                    self.assertEqual(r["grip"][-1]["valid_pairs"], 0)

    def test_closures(self):
        data = read("closures")
        for name in ("control", "slim", "thin", "small", "shift", "retained"):
            row = data[name]
            self.assertEqual(row["overlaps"], [])
            self.assertEqual(row["motion"]["blocked"], 0)
            self.assertGreater(row["driver_gap"], 0)
            self.assertGreater(row["tower_gap"], 0)
        self.assertTrue(data["third"]["overlaps"])
        self.assertTrue(data["tabs"]["motion"]["peak_hits"])
        self.assertEqual(data["retained"]["area_mm2"], read("H4")["profile_mm2"])
        release = data["withdrawal"]
        self.assertGreater(release["corners"]["ranges"]["reserve"][0], 0)
        for i in (0, 1):
            screw = release[f"screw_{i}"]
            self.assertGreater(screw["final_tip_gap"], 0)
            self.assertGreater(screw["positive_capture_interference_at_2_30"], 0)

    def test_drawing(self):
        for name, magic in [
            ("interfaces.png", b"\x89PNG"),
            ("interfaces.pdf", b"%PDF"),
        ]:
            self.assertEqual((HERE / name).read_bytes()[:4], magic)


if __name__ == "__main__":
    unittest.main()
