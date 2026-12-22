#!/usr/bin/env python3
"""Unit tests for tools/ult/report_areas.py (У4.11)."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report_areas


class ReportAreasTest(unittest.TestCase):
    def test_off_override_and_missing_maps(self):
        with tempfile.TemporaryDirectory() as tmp:
            areas = os.path.join(tmp, "areas.toml")
            extra = os.path.join(tmp, "areas_extra.toml")
            ds_maps = os.path.join(tmp, "ds_maps.tsv")
            rbs = os.path.join(tmp, "room_by_scene.tsv")
            scenario = os.path.join(tmp, "scenario.toml")
            models = os.path.join(tmp, "models")
            os.makedirs(models)

            with open(areas, "w", encoding="utf-8") as f:
                f.write(
                    '[[area]]\nfile = "Model/Area/A01/A01_00.nsbmd.z"\nmodel = "m1"\n'
                    'status = "swap"\nps2 = "aaa"\nshare = 0.8\nloose = 0.9\n\n'
                    '[[area]]\nfile = "Model/Area/A30/A30_00.nsbmd.z"\nmodel = "m30"\n'
                    'status = "swap"\nps2 = "bbb"\nshare = 0.6\nloose = 0.8\n\n'
                    '[[area]]\nfile = "Model/Area/A68/A68_00.nsbmd.z"\nmodel = "m68"\n'
                    'status = "ds-only"\nps2 = "ccc"\nshare = 0.02\nloose = 0.4\n'
                )
            with open(extra, "w", encoding="utf-8") as f:
                f.write('[[off]]\nfile = "Model/Area/A30/A30_00.nsbmd.z"\nreason = "stairs height mismatch"\n')
            with open(ds_maps, "w", encoding="utf-8") as f:
                f.write(
                    "map_id\tn_md\tn_ca\tinit_anim_id\tinit_anim_mode\tzone\tvariants\n"
                    "0\t0\t0\t-1\t0\t0\t-\n"
                    "1\t1\t0\t-1\t0\t3\t-\n"
                    "30\t1\t0\t-1\t0\t0\t-\n"
                    "68\t1\t1\t-1\t0\t4\t-\n"
                )
            with open(rbs, "w", encoding="utf-8") as f:
                f.write(
                    "ds_map\tds_scene\thow\tstart_maps\tchangemap\tps2_scene\troom\trule\tconfidence\tcheck\ttext_rooms\n"
                    "A01\tC01_01\tevn\t1\t\tR01\t2\tr\thigh\tok\t\n"
                )
            with open(scenario, "w", encoding="utf-8") as f:
                f.write('[[scenario]]\nscenario_id = 1\nps2 = "R01"\nds = "C01"\n')
            with open(os.path.join(models, "A01.spm"), "wb") as f:
                f.write(b"SPM2" + b"\x00" * 1020)

            data = report_areas.build_report_data(areas, extra, ds_maps, rbs, scenario, tmp)
            s = data["summary"]
            self.assertEqual(s["ds_maps_total"], 4)
            self.assertEqual(s["areas_toml_total"], 3)
            self.assertEqual(s["toml_swap"], 2)
            self.assertEqual(s["off_override"], 1)
            self.assertEqual(s["effective_swap"], 1)
            self.assertEqual(s["ds_only"], 2)
            self.assertEqual(s["missing"], 1)
            self.assertEqual(s["built_spm"], 1)

            by_id = {r["area_id"]: r for r in data["areas"]}
            self.assertEqual(by_id["A30"]["status"], "ds-only")
            self.assertIn("stairs height mismatch", by_id["A30"]["reason"])
            self.assertEqual(by_id["A68"]["status"], "ds-only")
            self.assertEqual(by_id["A00"]["status"], "missing")

            html_out = report_areas.render_html(data)
            self.assertIn("stairs height mismatch", html_out)
            self.assertIn("R01#2", html_out)


if __name__ == "__main__":
    unittest.main()
