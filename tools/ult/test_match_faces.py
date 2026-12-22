#!/usr/bin/env python3
"""Unit checks for `data/ult/faces.toml` and `tools/ult/report_chars.py` (У5.9, У5.15)."""
import os
import sys
import tomllib
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import report_chars


class FacesAndReportTest(unittest.TestCase):
    def test_faces_toml_schema_and_hero(self):
        p = os.path.join(ROOT, "data", "ult", "faces.toml")
        with open(p, "rb") as f:
            data = tomllib.load(f)
        entries = data["face"]
        self.assertEqual(len(entries), data["summary"]["total"])
        self.assertEqual(len(entries), 41)
        by_id = {e["ds_id"]: e for e in entries}
        hero = by_id[1]
        self.assertEqual(hero["ps2_name_id"], 0)
        self.assertEqual(hero["expr0_dir"], "left")
        self.assertEqual(hero["expr1_dir"], "right")
        self.assertTrue(hero["expr0_sha"].startswith("64eaa7f4"))
        self.assertTrue(hero["expr1_sha"].startswith("d02fc918"))
        self.assertTrue(hero["blink_half_sha"])
        self.assertTrue(hero["blink_full_sha"])

    def test_report_data_covers_all_chapters(self):
        d = report_chars.build_report_data(
            os.path.join(ROOT, "data", "ult", "chara.toml"),
            os.path.join(ROOT, "data", "ult", "faces.toml"),
            os.path.join(ROOT, "data", "ult", "motions.toml"),
            os.path.join(ROOT, "build", "ult", "chars"),
        )
        self.assertEqual(d["summary"]["ds_total"], 85)
        self.assertEqual(d["summary"]["swap_total"], 68)
        self.assertGreaterEqual(d["summary"]["chapters_covered"], 18)


if __name__ == "__main__":
    unittest.main()
