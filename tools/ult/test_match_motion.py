#!/usr/bin/env python3
"""Unit tests for tools/ult/match_motion.py and data/ult/motions.toml (У5.3)."""
import os
import sys
import tomllib
import unittest

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _HERE)
import match_motion as mm  # noqa: E402


class TestMatchMotion(unittest.TestCase):
    def test_classify_motion_match(self):
        self.assertEqual(mm.classify_motion_match(0.984, 0.889, True, True, True, 30), ('swap', 'high'))
        self.assertEqual(mm.classify_motion_match(0.993, 0.0, True, True, False, 2), ('swap', 'high'))
        self.assertEqual(mm.classify_motion_match(0.832, 0.764, True, True, False, 201), ('swap', 'high'))
        self.assertEqual(mm.classify_motion_match(0.918, 0.070, True, True, False, 95), ('swap', 'medium'))
        self.assertEqual(mm.classify_motion_match(0.70, 0.10, False, False, False, 30), ('ds-only', 'none'))

    def test_motions_toml_valid_and_gate_passes(self):
        path = os.path.join(_HERE, '..', '..', 'data', 'ult', 'motions.toml')
        with open(path, 'rb') as f:
            data = tomllib.load(f)
        self.assertEqual(data['version'], 1)
        s = data['summary']
        rows = data['motion']
        self.assertEqual(len(rows), s['ds_humanoid_total'])
        self.assertGreaterEqual(s['ds_humanoid_total'], 250)
        self.assertEqual(s['c01_total'], 21)
        self.assertGreaterEqual(s['c01_share'], 0.70)
        self.assertTrue(s['gate_70_pass'])

        by_code = {r['ds_code']: r for r in rows}
        self.assertEqual(by_code['M0101']['ps2_motion_id'], 380)
        self.assertEqual(by_code['M0102']['ps2_motion_id'], 382)
        self.assertEqual(by_code['M0201']['ps2_motion_id'], 438)
        self.assertEqual(by_code['M0701']['ps2_motion_id'], 180)
        for r in rows:
            self.assertIn(r['status'], ('swap', 'ds-only'))
            if r['status'] == 'swap':
                self.assertEqual(len(r['ps2_motion']), 10)
                self.assertGreaterEqual(r['ps2_motion_id'], 0)


if __name__ == '__main__':
    unittest.main()
