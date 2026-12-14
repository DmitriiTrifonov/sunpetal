#!/usr/bin/env python3
"""SDAT parser and PLAYBGM/PLAYSE resolver for the DS ROM (У7.1, docs/ULTIMATE-IMPORT.md).

Reads `/sound/MR_Sound_YM.sdat` (SYMB, INFO, FAT, FILE, SSAR, STRM headers) and the game's
ARM9 sound tables (`0x02060C00` BGM, `0x02060D1C` SE, `0x02060B68..0x02060BF0` voice pools),
then resolves every `<PLAYBGM>`, `<PLAYSE>`, and `<CHAPTER_BGM>` call in the ROM's scripts.

    python3 tools/ds/sdat.py ROM.nds [--tsv OUT.tsv] [--verbose]
"""
import argparse
import os
import re
import struct
import sys
from dataclasses import dataclass

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from ndskit import lz, rom as ndsrom

BGM_ID_TABLE = 0x0206_0C00
BGM_ID_COUNT = 0x47
SE_ID_TABLE = 0x0206_0D1C
SE_ID_COUNT = 0x464

# 35 RODATA voice-blip pools for negative SE IDs -9999..=-9965 (0x020564C8).
SE_VOICE_POOLS = [
    0x0206_0B68, 0x0206_0B98, 0x0206_0B88, 0x0206_0BE8, 0x0206_0BA0,
    0x0206_0BB8, 0x0206_0BEC, 0x0206_0BBC, 0x0206_0BB4, 0x0206_0BA4,
    0x0206_0BF0, 0x0206_0BCC, 0x0206_0B84, 0x0206_0B80, 0x0206_0BD0,
    0x0206_0BD8, 0x0206_0BE0, 0x0206_0BB0, 0x0206_0BC8, 0x0206_0B70,
    0x0206_0BC4, 0x0206_0B7C, 0x0206_0BC0, 0x0206_0B8C, 0x0206_0BDC,
    0x0206_0B9C, 0x0206_0BD4, 0x0206_0BA8, 0x0206_0BE4, 0x0206_0B94,
    0x0206_0B90, 0x0206_0B78, 0x0206_0B74, 0x0206_0BAC, 0x0206_0B6C,
]

SE_SPECIAL_SSEQ = {
    0x800: 0x24,
    0x801: 0x0E,
    0x802: 0x19,
    0x803: 0x1A,
    0x804: 0x18,
}

GROUP_TYPES = {
    0x0700: "SEQ",
    0x0803: "SEQARC",
    0x0601: "BANK",
    0x0402: "WAVEARC",
}

STRM_CODECS = {0: "PCM8", 1: "PCM16", 2: "IMA-ADPCM"}


@dataclass
class SeqInfo:
    index: int
    name: str
    file_id: int
    bank_id: int
    vol: int
    cpr: int
    ppr: int
    ply: int
    size: int


@dataclass
class SsarEntry:
    index: int
    name: str
    offset: int
    bank_id: int
    vol: int
    cpr: int
    ppr: int
    ply: int


@dataclass
class SeqArcInfo:
    index: int
    name: str
    file_id: int
    size: int
    entries: list[SsarEntry]


@dataclass
class BankInfo:
    index: int
    name: str
    file_id: int
    wavearcs: tuple[int, int, int, int]
    size: int


@dataclass
class WaveArcInfo:
    index: int
    name: str
    file_id: int
    size: int


@dataclass
class PlayerInfo:
    index: int
    name: str
    max_seq: int
    channel_mask: int
    heap_size: int


@dataclass
class GroupInfo:
    index: int
    name: str
    items: list[tuple[str, int]]


@dataclass
class Player2Info:
    index: int
    name: str
    count: int
    volumes: tuple[int, ...]


@dataclass
class StrmInfo:
    index: int
    name: str
    file_id: int
    vol: int
    pri: int
    ply: int
    flags: int
    size: int
    codec: str
    loop: bool
    channels: int
    sample_rate: int
    loop_point: int
    num_samples: int

    @property
    def duration_sec(self) -> float:
        return self.num_samples / self.sample_rate if self.sample_rate else 0.0


def _cstr(data: bytes, off: int) -> str:
    if off == 0 or off >= len(data):
        return ""
    end = data.find(b"\x00", off)
    if end < 0:
        end = len(data)
    return data[off:end].decode("latin1")


def _parse_symb_list(data: bytes, symb_off: int, list_rel: int) -> list[str]:
    if not list_rel:
        return []
    base = symb_off + list_rel
    count = struct.unpack_from("<I", data, base)[0]
    out = []
    for i in range(count):
        rel = struct.unpack_from("<I", data, base + 4 + i * 4)[0]
        out.append(_cstr(data, symb_off + rel) if rel else "")
    return out


def _parse_symb_seqarc(data: bytes, symb_off: int, list_rel: int) -> list[tuple[str, list[str]]]:
    if not list_rel:
        return []
    base = symb_off + list_rel
    count = struct.unpack_from("<I", data, base)[0]
    out = []
    for i in range(count):
        name_rel, sub_rel = struct.unpack_from("<II", data, base + 4 + i * 8)
        name = _cstr(data, symb_off + name_rel) if name_rel else ""
        sub = _parse_symb_list(data, symb_off, sub_rel) if sub_rel else []
        out.append((name, sub))
    return out


def _parse_ssar(blob: bytes, names: list[str]) -> list[SsarEntry]:
    if len(blob) < 0x20 or blob[:4] != b"SSAR":
        return []
    # Header (16B) + DATA chunk header (8B) + data_offset (4B) + count (4B)
    data_off = 0x10
    if blob[data_off:data_off + 4] != b"DATA":
        return []
    _seq_data_off, count = struct.unpack_from("<II", blob, data_off + 8)
    entries = []
    pos = data_off + 16
    for i in range(count):
        if pos + 12 > len(blob):
            break
        off, bank_id, vol, cpr, ppr, ply = struct.unpack_from("<IHBBBB", blob, pos)
        pos += 12
        nm = names[i] if i < len(names) else ""
        entries.append(SsarEntry(i, nm, off, bank_id, vol, cpr, ppr, ply))
    return entries


def _parse_strm_head(blob: bytes) -> tuple[str, bool, int, int, int, int]:
    if len(blob) < 0x40 or blob[:4] != b"STRM" or blob[0x10:0x14] != b"HEAD":
        return ("?", False, 0, 0, 0, 0)
    # HEAD chunk starts at 0x10: magic(4), size(4), type(1), loop(1), channels(1), pad(1),
    # sample_rate(2), time(2), loop_point(4), num_samples(4), ...
    codec_id, loop, channels, _pad, rate, _time, loop_pt, num_samples = struct.unpack_from(
        "<BBBBHHII", blob, 0x18
    )
    return (STRM_CODECS.get(codec_id, str(codec_id)), bool(loop), channels, rate, loop_pt, num_samples)


class Sdat:
    def __init__(self) -> None:
        self.fat: list[tuple[int, int]] = []
        self.seqs: list[SeqInfo | None] = []
        self.seqarcs: list[SeqArcInfo | None] = []
        self.banks: list[BankInfo | None] = []
        self.wavearcs: list[WaveArcInfo | None] = []
        self.players: list[PlayerInfo | None] = []
        self.groups: list[GroupInfo | None] = []
        self.players2: list[Player2Info | None] = []
        self.strms: list[StrmInfo | None] = []

    @classmethod
    def parse(cls, data: bytes) -> "Sdat":
        if len(data) < 0x40 or data[:4] != b"SDAT":
            raise ValueError("Not an SDAT archive")
        _magic, _bom, _ver, _fsize, _hsize, nblk = struct.unpack_from("<4sHHIHH", data, 0)
        blocks = [struct.unpack_from("<II", data, 16 + i * 8) for i in range(nblk)]
        symb_off = blocks[0][0] if nblk > 0 else 0
        info_off = blocks[1][0] if nblk > 1 else 0
        fat_off = blocks[2][0] if nblk > 2 else 0

        s = cls()
        # FAT
        if fat_off:
            fat_count = struct.unpack_from("<I", data, fat_off + 8)[0]
            for i in range(fat_count):
                off, sz, _, _ = struct.unpack_from("<IIII", data, fat_off + 12 + i * 16)
                s.fat.append((off, sz))

        def file_blob(fid: int) -> bytes:
            if 0 <= fid < len(s.fat):
                off, sz = s.fat[fid]
                return data[off:off + sz]
            return b""

        def file_size(fid: int) -> int:
            return s.fat[fid][1] if 0 <= fid < len(s.fat) else 0

        # SYMB
        symb_seq: list[str] = []
        symb_seqarc: list[tuple[str, list[str]]] = []
        symb_bank: list[str] = []
        symb_war: list[str] = []
        symb_ply: list[str] = []
        symb_grp: list[str] = []
        symb_ply2: list[str] = []
        symb_strm: list[str] = []
        if symb_off and data[symb_off:symb_off + 4] == b"SYMB":
            rels = struct.unpack_from("<8I", data, symb_off + 8)
            symb_seq = _parse_symb_list(data, symb_off, rels[0])
            symb_seqarc = _parse_symb_seqarc(data, symb_off, rels[1])
            symb_bank = _parse_symb_list(data, symb_off, rels[2])
            symb_war = _parse_symb_list(data, symb_off, rels[3])
            symb_ply = _parse_symb_list(data, symb_off, rels[4])
            symb_grp = _parse_symb_list(data, symb_off, rels[5])
            symb_ply2 = _parse_symb_list(data, symb_off, rels[6])
            symb_strm = _parse_symb_list(data, symb_off, rels[7])

        # INFO
        if not info_off or data[info_off:info_off + 4] != b"INFO":
            raise ValueError("Missing INFO block in SDAT")
        irels = struct.unpack_from("<8I", data, info_off + 8)

        def iter_info(rel: int):
            if not rel:
                return
            base = info_off + rel
            cnt = struct.unpack_from("<I", data, base)[0]
            for i in range(cnt):
                erel = struct.unpack_from("<I", data, base + 4 + i * 4)[0]
                yield i, (info_off + erel if erel else 0)

        for i, pos in iter_info(irels[0]):
            if not pos:
                s.seqs.append(None)
                continue
            fid, _unk, bank_id, vol, cpr, ppr, ply = struct.unpack_from("<HHHBBBB", data, pos)
            nm = symb_seq[i] if i < len(symb_seq) else ""
            s.seqs.append(SeqInfo(i, nm, fid, bank_id, vol, cpr, ppr, ply, file_size(fid)))

        for i, pos in iter_info(irels[1]):
            if not pos:
                s.seqarcs.append(None)
                continue
            fid = struct.unpack_from("<H", data, pos)[0]
            nm, sub = symb_seqarc[i] if i < len(symb_seqarc) else ("", [])
            entries = _parse_ssar(file_blob(fid), sub)
            s.seqarcs.append(SeqArcInfo(i, nm, fid, file_size(fid), entries))

        for i, pos in iter_info(irels[2]):
            if not pos:
                s.banks.append(None)
                continue
            fid, _unk, w0, w1, w2, w3 = struct.unpack_from("<HHHHHH", data, pos)
            nm = symb_bank[i] if i < len(symb_bank) else ""
            s.banks.append(BankInfo(i, nm, fid, (w0, w1, w2, w3), file_size(fid)))

        for i, pos in iter_info(irels[3]):
            if not pos:
                s.wavearcs.append(None)
                continue
            fid = struct.unpack_from("<H", data, pos)[0]
            nm = symb_war[i] if i < len(symb_war) else ""
            s.wavearcs.append(WaveArcInfo(i, nm, fid, file_size(fid)))

        for i, pos in iter_info(irels[4]):
            if not pos:
                s.players.append(None)
                continue
            max_seq, _pad, ch_mask, heap_sz = struct.unpack_from("<BBHI", data, pos)
            nm = symb_ply[i] if i < len(symb_ply) else ""
            s.players.append(PlayerInfo(i, nm, max_seq, ch_mask, heap_sz))

        for i, pos in iter_info(irels[5]):
            if not pos:
                s.groups.append(None)
                continue
            gcnt = struct.unpack_from("<I", data, pos)[0]
            items = []
            for j in range(gcnt):
                gtype, gidx = struct.unpack_from("<II", data, pos + 4 + j * 8)
                items.append((GROUP_TYPES.get(gtype, f"0x{gtype:x}"), gidx))
            nm = symb_grp[i] if i < len(symb_grp) else ""
            s.groups.append(GroupInfo(i, nm, items))

        for i, pos in iter_info(irels[6]):
            if not pos:
                s.players2.append(None)
                continue
            cnt = data[pos]
            vols = tuple(data[pos + 1:pos + 17])
            nm = symb_ply2[i] if i < len(symb_ply2) else ""
            s.players2.append(Player2Info(i, nm, cnt, vols))

        for i, pos in iter_info(irels[7]):
            if not pos:
                s.strms.append(None)
                continue
            fid, _unk, vol, pri, ply, flags = struct.unpack_from("<HHBBBB", data, pos)
            nm = symb_strm[i] if i < len(symb_strm) else ""
            codec, loop, ch, rate, lpt, nsamp = _parse_strm_head(file_blob(fid))
            s.strms.append(
                StrmInfo(i, nm, fid, vol, pri, ply, flags, file_size(fid), codec, loop, ch, rate, lpt, nsamp)
            )

        return s


class SoundMap:
    """Game sound ID tables from ARM9 RODATA (`0x02060B68..0x020615E4`)."""

    def __init__(
        self,
        bgm_table: list[tuple[int, int]],
        se_table: list[int],
        voice_pools: dict[int, tuple[int, int]],
    ) -> None:
        self.bgm_table = bgm_table
        self.se_table = se_table
        self.voice_pools = voice_pools

    @classmethod
    def from_arm9(cls, arm9_data: bytes, ram_addr: int = 0x0200_0000) -> "SoundMap":
        bgm_off = BGM_ID_TABLE - ram_addr
        bgm = [struct.unpack_from("<hh", arm9_data, bgm_off + i * 4) for i in range(BGM_ID_COUNT)]
        se_off = SE_ID_TABLE - ram_addr
        se = [struct.unpack_from("<h", arm9_data, se_off + i * 2)[0] for i in range(SE_ID_COUNT)]
        pools: dict[int, tuple[int, int]] = {}
        for idx, addr in enumerate(SE_VOICE_POOLS):
            se_id = -9999 + idx
            base, count = struct.unpack_from("<hH", arm9_data, addr - ram_addr)
            pools[se_id] = (base, count)
        return cls(bgm, se, pools)

    def resolve_bgm(self, bgm_id: int, sdat: Sdat) -> tuple[str, int, str] | None:
        """Returns (kind, sdat_index, name), ('NOOP', bgm_id, reason) for game no-ops, or None if broken."""
        if bgm_id == -1:
            return ("CONTROL", -1, "STOP_FADE")
        if bgm_id == -2:
            return ("CONTROL", -2, "RESTORE_MAP_BGM")
        if bgm_id == -3:
            return ("CONTROL", -3, "STOP_RESET_HEAP")
        if bgm_id < -3:
            return ("NOOP", bgm_id, "NEG_UNUSED")
        if bgm_id >= len(self.bgm_table):
            return ("NOOP", bgm_id, "OUT_OF_TABLE")
        sdat_id, bank_id = self.bgm_table[bgm_id]
        if sdat_id < 0:
            return ("NOOP", bgm_id, "EMPTY_SLOT")
        if bank_id == -2:
            if 0 <= sdat_id < len(sdat.strms) and sdat.strms[sdat_id] is not None:
                return ("STRM", sdat_id, sdat.strms[sdat_id].name)
            return None
        if 0 <= sdat_id < len(sdat.seqs) and sdat.seqs[sdat_id] is not None:
            return ("SSEQ", sdat_id, sdat.seqs[sdat_id].name)
        return None

    def resolve_se(self, se_id: int, sdat: Sdat) -> tuple[str, int, str] | None:
        """Returns (kind, sdat_index, name), ('NOOP', se_id, reason) for game no-ops, or None if broken."""
        ssar0 = sdat.seqarcs[0].entries if sdat.seqarcs and sdat.seqarcs[0] else []
        if se_id in self.voice_pools:
            base, count = self.voice_pools[se_id]
            if 0 <= base and base + count <= len(ssar0):
                nm = ssar0[base].name if count > 0 else ""
                return ("VOICE_POOL", base, f"{nm}+{count}")
            return None
        if not (0 <= se_id < len(self.se_table)):
            return ("NOOP", se_id, "OUT_OF_TABLE")
        sdat_id = self.se_table[se_id]
        if sdat_id < 0:
            return ("NOOP", se_id, "EMPTY_SLOT")
        if sdat_id in SE_SPECIAL_SSEQ:
            seq_id = SE_SPECIAL_SSEQ[sdat_id]
            if 0 <= seq_id < len(sdat.seqs) and sdat.seqs[seq_id] is not None:
                return ("SSEQ", seq_id, sdat.seqs[seq_id].name)
            return None
        if 0x805 <= sdat_id <= 0x80C:
            strm_id = sdat_id - 0x805
            if 0 <= strm_id < len(sdat.strms) and sdat.strms[strm_id] is not None:
                return ("STRM", strm_id, sdat.strms[strm_id].name)
            return None
        if 0x80E <= sdat_id <= 0x81C:
            strm_id = sdat_id - 0x806
            if 0 <= strm_id < len(sdat.strms) and sdat.strms[strm_id] is not None:
                return ("STRM", strm_id, sdat.strms[strm_id].name)
            return None
        if 0 <= sdat_id < len(ssar0):
            return ("SSAR", sdat_id, ssar0[sdat_id].name)
        return None


def scan_script_calls(rom: ndsrom.Rom) -> tuple[list[tuple[str, int]], list[tuple[str, int]], list[tuple[str, list[int]]]]:
    """Extracts all <PLAYBGM>, <PLAYSE>, and <CHAPTER_BGM> calls from `.txt.z` scripts in NitroFS."""
    bgm_calls: list[tuple[str, int]] = []
    se_calls: list[tuple[str, int]] = []
    ch_calls: list[tuple[str, list[int]]] = []
    pat = re.compile(r"<(PLAYBGM|PLAYSE|CHAPTER_BGM)>(.*?)</\1>", re.S)
    for fid, path in sorted(rom.names.items()):
        if not path.endswith(".txt.z"):
            continue
        text = lz.decompress(rom.file(fid)).decode("utf-16le", errors="ignore")
        # Strip // line comments before parsing tags
        clean = "\n".join(line.split("//", 1)[0] for line in text.splitlines())
        for m in pat.finditer(clean):
            tag, body = m.group(1), m.group(2)
            nums = [int(x) for x in re.findall(r"-?\d+", body)]
            if not nums:
                continue
            if tag == "PLAYBGM":
                bgm_calls.append((path, nums[0]))
            elif tag == "PLAYSE":
                se_calls.append((path, nums[0]))
            elif tag == "CHAPTER_BGM":
                # Pairs of (max_chapter, bgm_id)
                ch_calls.append((path, nums))
    return bgm_calls, se_calls, ch_calls


def load_from_rom(rom_path: str) -> tuple[ndsrom.Rom, Sdat, SoundMap]:
    raw = open(rom_path, "rb").read()
    r = ndsrom.Rom(raw)
    sdat_fid = next(fid for fid, n in r.names.items() if n.lower().endswith(".sdat"))
    sdat = Sdat.parse(r.file(sdat_fid))
    smap = SoundMap.from_arm9(r.arm9.data, r.arm9.ram)
    return r, sdat, smap


def write_tsv(path: str, sdat: Sdat, smap: SoundMap) -> None:
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write("table\tid\tkind\tsdat_idx\tbank_or_group\tname\tsize\textra\n")
        for i in range(len(smap.bgm_table)):
            res = smap.resolve_bgm(i, sdat)
            sdat_id, bank_id = smap.bgm_table[i]
            if res:
                kind, idx, name = res
                if kind == "STRM":
                    st = sdat.strms[idx]
                    extra = f"{st.codec},{st.channels}ch,{st.sample_rate}Hz,{st.duration_sec:.2f}s,loop={int(st.loop)}"
                    sz = st.size
                else:
                    sq = sdat.seqs[idx]
                    extra = f"bank={sq.bank_id},vol={sq.vol},ply={sq.ply}"
                    sz = sq.size
                f.write(f"BGM\t{i}\t{kind}\t{idx}\t{bank_id}\t{name}\t{sz}\t{extra}\n")
        for i, seq in enumerate(sdat.seqs):
            if seq:
                f.write(f"SSEQ\t{i}\tSSEQ\t{i}\t{seq.bank_id}\t{seq.name}\t{seq.size}\tvol={seq.vol},ply={seq.ply}\n")
        for i, st in enumerate(sdat.strms):
            if st:
                extra = f"{st.codec},{st.channels}ch,{st.sample_rate}Hz,{st.duration_sec:.2f}s,loop={int(st.loop)}"
                f.write(f"STRM\t{i}\tSTRM\t{i}\t-2\t{st.name}\t{st.size}\t{extra}\n")
        for i in range(len(smap.se_table)):
            res = smap.resolve_se(i, sdat)
            if res:
                kind, idx, name = res
                f.write(f"SE\t{i}\t{kind}\t{idx}\t0\t{name}\t0\tsdat_raw={smap.se_table[i]}\n")


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="SDAT inventory & PLAYBGM/PLAYSE resolver (У7.1)")
    ap.add_argument("rom", help="Path to DS ROM (.nds)")
    ap.add_argument("--tsv", help="Write full inventory TSV to this path")
    ap.add_argument("--verbose", action="store_true", help="List all BGM and STRM entries")
    args = ap.parse_args(argv)

    r, sdat, smap = load_from_rom(args.rom)
    ssar0_n = len(sdat.seqarcs[0].entries) if sdat.seqarcs and sdat.seqarcs[0] else 0
    print(
        f"SDAT: {len(sdat.seqs)} SSEQ, {len(sdat.seqarcs)} SEQARC ({ssar0_n} entries), "
        f"{len(sdat.banks)} SBNK, {len(sdat.wavearcs)} SWAR, {len(sdat.strms)} STRM, "
        f"{len(sdat.groups)} GROUP, {len(sdat.players)} PLAYER, {len(sdat.players2)} PLAYER2"
    )

    bgm_calls, se_calls, ch_calls = scan_script_calls(r)
    bgm_res = [(p, i, smap.resolve_bgm(i, sdat)) for p, i in bgm_calls]
    se_res = [(p, i, smap.resolve_se(i, sdat)) for p, i in se_calls]
    bad_bgm = [(p, i) for p, i, res in bgm_res if res is None]
    bad_se = [(p, i) for p, i, res in se_res if res is None]
    noop_bgm = sum(1 for _, _, res in bgm_res if res and res[0] == "NOOP")
    noop_se = sum(1 for _, _, res in se_res if res and res[0] == "NOOP")
    ch_bgm_ids = []
    for p, nums in ch_calls:
        for k in range(1, len(nums), 2):
            ch_bgm_ids.append((p, nums[k]))
    bad_ch = [(p, i) for p, i in ch_bgm_ids if smap.resolve_bgm(i, sdat) is None]

    total = len(bgm_calls) + len(se_calls) + len(ch_bgm_ids)
    print(
        f"Scripts: {len(bgm_calls)} PLAYBGM ({len(set(i for _, i in bgm_calls))} unique, {noop_bgm} game-noop, {len(bad_bgm)} broken), "
        f"{len(se_calls)} PLAYSE ({len(set(i for _, i in se_calls))} unique, {noop_se} game-noop, {len(bad_se)} broken), "
        f"{len(ch_bgm_ids)} CHAPTER_BGM ({len(bad_ch)} broken); total={total}"
    )
    if bad_bgm:
        print("Unresolved PLAYBGM:", bad_bgm[:10])
    if bad_se:
        print("Unresolved PLAYSE:", bad_se[:10])
    if bad_ch:
        print("Unresolved CHAPTER_BGM:", bad_ch[:10])

    if args.verbose:
        print("\n--- BGM table (0..0x46) ---")
        for i in range(len(smap.bgm_table)):
            res = smap.resolve_bgm(i, sdat)
            if res:
                print(f"  BGM {i:2d} -> {res[0]:4s}[{res[1]:2d}] {res[2]}")
        print("\n--- STRM (23) ---")
        for st in sdat.strms:
            if st:
                print(f"  STRM {st.index:2d} {st.name:28s} {st.codec:9s} {st.channels}ch {st.sample_rate}Hz {st.duration_sec:6.2f}s loop={st.loop}")

    if args.tsv:
        write_tsv(args.tsv, sdat, smap)
        print(f"Wrote {args.tsv}")

    return 1 if (bad_bgm or bad_se or bad_ch) else 0


if __name__ == "__main__":
    raise SystemExit(main())
