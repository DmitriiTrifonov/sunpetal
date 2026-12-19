#!/usr/bin/env python3
"""Unit tests for tools/ult/match_bones.py and data/ult/bones.toml (У5.2)."""
import os
import sys
import tomllib
import unittest

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _HERE)
import match_bones as mb  # noqa: E402


class TestMatchBones(unittest.TestCase):
    def test_bones_toml_valid_and_hero_complete(self):
        path = os.path.join(_HERE, '..', '..', 'data', 'ult', 'bones.toml')
        with open(path, 'rb') as f:
            data = tomllib.load(f)
        self.assertEqual(data['version'], 1)
        s = data['summary']
        self.assertEqual(s['hero_ds_nodes'], 21)
        self.assertEqual(s['hero_ds_mapped'], 19)
        self.assertEqual(s['hero_ds_structural'], 2)
        self.assertEqual(s['hero_ps2_joints'], 57)
        self.assertEqual(s['hero_ps2_core_mapped'], 15)
        self.assertEqual(s['hero_ps2_unpaired'], 42)
        self.assertEqual(s['hero_ps2_fingers_l'], 14)
        self.assertEqual(s['hero_ps2_fingers_r'], 14)
        self.assertEqual(s['hero_ps2_cloth'], 14)
        self.assertEqual(s['humanoid_ps2_core_ok'], s['humanoid_pairs_total'])

        bones = data['bone']
        self.assertEqual(len(bones), 21)
        mapped_stds = {b['ps2_std'] for b in bones if b['ps2_std'] >= 0}
        self.assertEqual(mapped_stds, set(mb.CORE_PS2_STDS))

        unpaired = data['ps2_unpaired']
        self.assertEqual(len(unpaired), 42)
        unpaired_stds = {u['ps2_std'] for u in unpaired}
        self.assertTrue(mapped_stds.isdisjoint(unpaired_stds))
        self.assertEqual(len(mapped_stds | unpaired_stds), 57)


if __name__ == '__main__':
    unittest.main()
