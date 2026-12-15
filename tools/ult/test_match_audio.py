#!/usr/bin/env python3
"""Тесты match_audio.py на синтетических данных (У7.6): python3 tools/ult/test_match_audio.py"""
import json
import math
import os
import shutil
import struct
import sys
import tempfile
import tomllib
import unittest
import wave

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import match_audio as ma


def put(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def put_wav(path, samples, rate=48000, channels=1):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with wave.open(path, "wb") as w:
        w.setnchannels(channels)
        w.setsampwidth(2)
        w.setframerate(rate)
        if channels == 2:
            data = b"".join(struct.pack("<hh", s, s) for s in samples)
        else:
            data = b"".join(struct.pack("<h", s) for s in samples)
        w.writeframes(data)


class T(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        ee = self.ee = os.path.join(self.d, "ee")
        ex = os.path.join(ee, "out/export/v1")
        put(os.path.join(ee, "out/y84/bgm_resolved.tsv"),
            "ds_bgm\tsource\tps2_kind\tps2_id\tconfidence\trule\n"
            "5\ty82\tPCM\tPCM0.BIN#21\thigh\tconflict_resolved(x)\n"
            "7\ty82\tPCM\tPCM1.BIN#2\tmedium\tkeep(y)\n"
            "26\ty82\tPCM\tPCM2.BIN#3|PCM1.BIN#21\tper_chapter\tsplit(z)\n"
            "48\ty82\t-\t-\tds-only\tonly\n"
            "200\ty82\tcontrol\tinvalid_ds_id\thigh\tout_of_range(w)\n"
            "ambient_se:60\tds_bgm\tPCM\tPCM0.BIN#19\thigh\tamb(v)\n")
        put(os.path.join(ee, "out/y84/conflicts.tsv"),
            "ds_bgm\treason\tper_chapter_map\n"
            "26\tx\tC11:PCM2.BIN#3(R11#52,25.6s);C15:PCM1.BIN#21(R16#50,99.2s)\n")
        put(os.path.join(ee, "out/y82/se_pairs.tsv"),
            "ds_se\tps2_se\tvab_bank\tprog\tnote\tscenes_agree\tconfidence\trule\n"
            "61\t135\t0\t1\t60\t1\thigh\tr1\n"
            "65\t278\t0\t0\t60\t1\tmedium\tr2\n"
            "68\t248\t0\t0\t60\t1\thigh\tr3\n"
            "99\t?287\t-\t-\t-\t1\tunknown\tr4\n")
        pcm = ("file\tindex\tfile_offset\tlba\tsize\tid\tseconds\trate\tchannels\tdirect_start\n"
               "PCM0.BIN\t19\t0\t0\t384000\t1\t2.0\t48000\t2\t0\n"
               "PCM0.BIN\t21\t0\t0\t384000\t1\t2.0\t48000\t2\t0\n"
               "PCM1.BIN\t2\t0\t0\t384000\t1\t2.0\t48000\t2\t0\n"
               "PCM1.BIN\t21\t0\t0\t384000\t1\t2.0\t48000\t2\t0\n"
               "PCM2.BIN\t3\t0\t0\t384000\t1\t2.0\t48000\t2\t0\n")
        put(os.path.join(ex, "audio/pcm.tsv"), pcm)
        # two tiny VAB programs: program 1 owns tone slot 16; program 0 owns slot 0
        vab = {"tones": [
            {"index": 0, "vag": 1, "min": 0, "max": 120},
            {"index": 16, "vag": 2, "min": 0, "max": 120},
        ]}
        put(os.path.join(ex, "audio/vab/0/vab.json"), json.dumps(vab))
        put_wav(os.path.join(ex, "audio/vab/0/tone_016.wav"), [int(8000 * math.sin(i * 0.1)) for i in range(4000)])
        put_wav(os.path.join(ex, "audio/vab/0/tone_000.wav"), [1000] * 1000)

    def tearDown(self):
        shutil.rmtree(self.d)

    def test_envelope_and_corr(self):
        self.assertEqual(ma.envelope([]), [0.0] * ma.ENVELOPE_BINS)
        quiet = [0] * 50 + [1000] * 50
        e = ma.envelope(quiet)
        self.assertTrue(all(v == 0.0 for v in e[:8]))
        self.assertTrue(all(v == 1.0 for v in e[8:]))
        self.assertEqual(ma.envelope_corr(e, e), 1.0)
        self.assertLess(ma.envelope_corr(e, list(reversed(e))), 0.0)

    def test_chroma_sees_a_tone(self):
        if ma.np is None:
            self.skipTest("numpy is not installed")
        rate = 8000
        a = [int(5000 * math.sin(2 * math.pi * 440 * i / rate)) for i in range(rate)]
        ch = ma.chroma(a, rate)
        self.assertEqual(len(ch), 12)
        # A4 = pitch class 9
        self.assertEqual(max(range(12), key=lambda i: ch[i]), 9)
        self.assertGreater(ma.chroma_corr(ch, ch), 0.99)

    def test_build_writes_stable_toml_and_disputed(self):
        model, disputed = ma.build(self.ee)
        s = model["summary"]
        self.assertEqual((s["bgm_total"], s["bgm_paired"], s["ambient_paired"], s["se_paired"], s["controls"]), (4, 3, 1, 3, 1))
        self.assertEqual(s["se_unknown"], 1)
        self.assertEqual(s["disputed_rows"], len(disputed))
        bgm26 = [e for e in model["bgm"] if e["ds_id"] == 26][0]
        self.assertEqual(bgm26["tracks"], ["pcm2:3", "pcm1:21"])
        self.assertEqual(bgm26["per_chapter"], {"C11": "pcm2:3", "C15": "pcm1:21"})
        self.assertTrue(all(e["duration_ok"] for e in model["bgm"] if e["tracks"]))
        se61 = [e for e in model["se"] if e["ds_id"] == 61][0]
        self.assertEqual((se61["ps2_se"], se61["vab_bank"], se61["prog"], se61["tone_index"], se61["duration_ms"]), (135, 0, 1, 16, 83.3))
        self.assertTrue(se61["audio_check"].startswith("ps2_envelope"))
        text = ma.dump_toml(model)
        parsed = tomllib.loads(text)
        self.assertEqual(parsed["version"], 1)
        self.assertEqual(len(parsed["bgm"]), 4)
        self.assertEqual(len(parsed["se"]), 3)
        self.assertEqual([x["ds_id"] for x in parsed["se"]], [61, 65, 68])
        self.assertEqual(parsed["bgm"][2]["per_chapter"]["C15"], "pcm1:21")
        self.assertEqual(text, ma.dump_toml(ma.build(self.ee)[0]))
        self.assertTrue(any(r[0] == "bgm" and r[1] == "7" for r in disputed))
        self.assertTrue(any(r[0] == "se" and r[1] == "68" for r in disputed))
        self.assertEqual(ma.dump_disputed(disputed), ma.dump_disputed(list(disputed)))

    def test_optional_ds_wav_chroma_check(self):
        if ma.np is None:
            self.skipTest("numpy is not installed")
        ds = os.path.join(self.d, "ds")
        rate = 8000
        tone = [int(5000 * math.sin(2 * math.pi * 440 * i / rate)) for i in range(rate)]
        put_wav(os.path.join(ds, "bgm_5.wav"), tone, rate)
        put_wav(os.path.join(self.ee, "out/pcm/pcm0_21.wav"), tone, rate)
        model, _ = ma.build(self.ee, ds_wav_dir=ds)
        b5 = [e for e in model["bgm"] if e["ds_id"] == 5][0]
        self.assertEqual(b5["audio_check"], "chroma_cmp")
        self.assertGreater(b5["chroma_corr"], 0.99)
        self.assertEqual(model["summary"]["ds_wav_used"], 1)


if __name__ == "__main__":
    unittest.main()
