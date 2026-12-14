#!/usr/bin/env python3
"""Unit tests for tools/ds/sdat.py (У7.1)."""
import struct
import unittest

import sdat


def _build_minimal_sdat() -> bytes:
    # Build a synthetic SDAT with 1 SEQ, 1 SEQARC (2 SSAR entries), 1 BANK, 1 WAVEARC, 1 STRM.
    # FILE blobs:
    #   fid 0: SSEQ dummy (16B)
    #   fid 1: SSAR with 2 entries
    ssar_body = b"SSAR" + struct.pack("<HHIHH", 0xFEFF, 0x0100, 16 + 16 + 24, 16, 1)
    ssar_body += b"DATA" + struct.pack("<III", 16 + 24, 0x28, 2)
    ssar_body += struct.pack("<IHBBBBH", 0, 0, 100, 64, 64, 0, 0)
    ssar_body += struct.pack("<IHBBBBH", 8, 0, 110, 64, 64, 0, 0)
    #   fid 2: STRM header (64B) — IMA-ADPCM, 1ch, 16000Hz, 32000 samples (2.0s)
    strm_body = b"STRM" + struct.pack("<HHIHH", 0xFEFF, 0x0100, 64, 16, 1)
    strm_body += b"HEAD" + struct.pack("<IBBBBHHII", 48, 2, 1, 1, 0, 16000, 0, 0, 32000)
    strm_body = strm_body.ljust(64, b"\x00")
    blobs = [b"SSEQ" + b"\x00" * 12, ssar_body, strm_body]

    # SYMB block
    symb = bytearray(b"SYMB" + b"\x00" * 4 + b"\x00" * 32 + b"\x00" * 24)
    # Put strings after lists
    def add_str(s: str) -> int:
        off = len(symb)
        symb.extend(s.encode("latin1") + b"\x00")
        return off

    s_seq0 = add_str("BGM_TEST")
    s_arc0 = add_str("SE_ARC")
    s_se0 = add_str("SE_STEP")
    s_se1 = add_str("SE_DOOR")
    s_strm0 = add_str("STRM_VOICE")

    seq_list_off = len(symb)
    symb.extend(struct.pack("<II", 1, s_seq0))
    se_sub_off = len(symb)
    symb.extend(struct.pack("<III", 2, s_se0, s_se1))
    arc_list_off = len(symb)
    symb.extend(struct.pack("<III", 1, s_arc0, se_sub_off))
    strm_list_off = len(symb)
    symb.extend(struct.pack("<II", 1, s_strm0))
    struct.pack_into("<I", symb, 4, len(symb))
    struct.pack_into("<8I", symb, 8, seq_list_off, arc_list_off, 0, 0, 0, 0, 0, strm_list_off)

    # INFO block
    info = bytearray(b"INFO" + b"\x00" * 4 + b"\x00" * 32 + b"\x00" * 24)
    e_seq0 = len(info)
    info.extend(struct.pack("<HHHBBBBH", 0, 0, 0, 127, 64, 64, 0, 0))
    e_arc0 = len(info)
    info.extend(struct.pack("<HH", 1, 0))
    e_strm0 = len(info)
    info.extend(struct.pack("<HHBBBB", 2, 0, 127, 64, 0, 0))

    i_seq = len(info)
    info.extend(struct.pack("<II", 1, e_seq0))
    i_arc = len(info)
    info.extend(struct.pack("<II", 1, e_arc0))
    i_strm = len(info)
    info.extend(struct.pack("<II", 1, e_strm0))
    struct.pack_into("<I", info, 4, len(info))
    struct.pack_into("<8I", info, 8, i_seq, i_arc, 0, 0, 0, 0, 0, i_strm)

    # Offsets
    hdr_sz = 64
    symb_off = hdr_sz
    info_off = symb_off + len(symb)
    fat_off = info_off + len(info)
    fat_sz = 12 + len(blobs) * 16
    file_off = fat_off + fat_sz

    file_blk = bytearray(b"FILE" + b"\x00" * 4 + struct.pack("<I", len(blobs)) + b"\x00" * 4)
    fat = bytearray(b"FAT " + struct.pack("<II", fat_sz, len(blobs)))
    for b in blobs:
        abs_off = file_off + len(file_blk)
        fat.extend(struct.pack("<IIII", abs_off, len(b), 0, 0))
        file_blk.extend(b)
    struct.pack_into("<I", file_blk, 4, len(file_blk))

    total_sz = file_off + len(file_blk)
    hdr = bytearray(64)
    struct.pack_into("<4sHHIHH", hdr, 0, b"SDAT", 0xFEFF, 0x0100, total_sz, 64, 4)
    struct.pack_into("<8I", hdr, 16, symb_off, len(symb), info_off, len(info), fat_off, len(fat), file_off, len(file_blk))
    return bytes(hdr + symb + info + fat + file_blk)


class SdatTests(unittest.TestCase):
    def test_parse_and_resolve(self):
        sd = sdat.Sdat.parse(_build_minimal_sdat())
        self.assertEqual(len(sd.seqs), 1)
        self.assertEqual(sd.seqs[0].name, "BGM_TEST")
        self.assertEqual(len(sd.seqarcs[0].entries), 2)
        self.assertEqual(sd.seqarcs[0].entries[1].name, "SE_DOOR")
        self.assertEqual(len(sd.strms), 1)
        self.assertEqual(sd.strms[0].codec, "IMA-ADPCM")
        self.assertAlmostEqual(sd.strms[0].duration_sec, 2.0, places=5)

        sm = sdat.SoundMap(
            bgm_table=[(0, 58), (0, -2)],
            se_table=[0, 1, 0x805, -1],
            voice_pools={-9999: (0, 2)},
        )
        self.assertEqual(sm.resolve_bgm(0, sd), ("SSEQ", 0, "BGM_TEST"))
        self.assertEqual(sm.resolve_bgm(1, sd), ("STRM", 0, "STRM_VOICE"))
        self.assertEqual(sm.resolve_bgm(-1, sd)[0], "CONTROL")
        self.assertEqual(sm.resolve_bgm(-52, sd)[0], "NOOP")
        self.assertEqual(sm.resolve_bgm(200, sd)[0], "NOOP")

        self.assertEqual(sm.resolve_se(0, sd), ("SSAR", 0, "SE_STEP"))
        self.assertEqual(sm.resolve_se(1, sd), ("SSAR", 1, "SE_DOOR"))
        self.assertEqual(sm.resolve_se(2, sd), ("STRM", 0, "STRM_VOICE"))
        self.assertEqual(sm.resolve_se(3, sd)[0], "NOOP")
        self.assertEqual(sm.resolve_se(-9999, sd), ("VOICE_POOL", 0, "SE_STEP+2"))


if __name__ == "__main__":
    unittest.main()
