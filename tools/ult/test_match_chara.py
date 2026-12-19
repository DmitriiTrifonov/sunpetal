#!/usr/bin/env python3
"""Unit tests for tools/ult/match_chara.py and data/ult/chara.toml (У5.1)."""
import os
import sys
import tomllib
import unittest

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _HERE)
import match_chara as mc  # noqa: E402


class TestMatchChara(unittest.TestCase):
    def test_classify_kind(self):
        self.assertEqual(mc.classify_kind(21, 15.4), 'humanoid')
        self.assertEqual(mc.classify_kind(57, 17.4), 'humanoid')
        self.assertEqual(mc.classify_kind(25, 1.7), 'quadruped')
        self.assertEqual(mc.classify_kind(19, 2.2), 'quadruped')
        self.assertEqual(mc.classify_kind(1, 16.0), 'prop')
        self.assertEqual(mc.classify_kind(4, 16.0), 'prop')

    def test_score_candidate_prefers_same_kind_and_chapters(self):
        # Humanoid with matching chapter beats prop with lower MAE
        c_hum, j_hum, _ = mc.score_candidate(
            'humanoid', 14.1, {'C16', 'C17'}, 'humanoid', 16.5, {'C16', 'C17'}, 25.0
        )
        c_prop, j_prop, _ = mc.score_candidate(
            'humanoid', 14.1, {'C16', 'C17'}, 'prop', 10.4, {'C17'}, 3.7
        )
        self.assertEqual(j_hum, 1.0)
        self.assertLess(c_hum, c_prop)

    def test_classify_match_rules(self):
        self.assertEqual(
            mc.classify_match({'C01'}, 'humanoid', 'humanoid', 26.5, 1.0, 1, 20.0),
            ('swap', 'high'),
        )
        self.assertEqual(
            mc.classify_match(set(), 'humanoid', 'humanoid', 32.0, 0.0, 0, 10.0),
            ('ds-only', 'none'),
        )
        self.assertEqual(
            mc.classify_match({'C04'}, 'prop', 'humanoid', 74.8, 1.0, 1, 1.0),
            ('ds-only', 'none'),
        )

    def test_chara_toml_valid_and_c01_complete(self):
        path = os.path.join(_HERE, '..', '..', 'data', 'ult', 'chara.toml')
        with open(path, 'rb') as f:
            data = tomllib.load(f)
        self.assertEqual(data['version'], 1)
        summary = data['summary']
        rows = data['chara']
        self.assertEqual(len(rows), summary['ds_total'])
        self.assertEqual(summary['ds_total'], 85)
        self.assertEqual(summary['c01_total'], 8)
        self.assertEqual(summary['c01_paired'], 8)
        self.assertEqual(summary['c01_unique_ps2'], 8)

        c01_rows = [r for r in rows if 'C01' in r['ds_chapters']]
        self.assertEqual(len(c01_rows), 8)
        r01_indices = sorted(r['r01_index'] for r in c01_rows)
        self.assertEqual(r01_indices, list(range(8)))
        for r in rows:
            self.assertIn(r['status'], ('swap', 'ds-only'))
            if r['status'] == 'swap':
                self.assertEqual(len(r['ps2_gig']), 10)


if __name__ == '__main__':
    unittest.main()
