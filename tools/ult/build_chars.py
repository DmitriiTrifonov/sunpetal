#!/usr/bin/env python3
"""The PS2 character models of `data/ult/chara.toml` as `SPM2` files and one texture pack (docs/ULTIMATE-IMPORT.md, У5.4).

    build_chars.py ROM.nds EXPORT_DIR OUT_DIR [--table FILE] [--only C001,C004...]

For every character marked `swap`: OUT_DIR/models/<Cnnn>.spm (bound to the DS model by its MDL0 name and its
file's size, placed at `1 / scene_scale` so PS2 `InitKey` coordinates match DS `world_root` 1:1) and the
pictures of its materials in OUT_DIR/pack. Run the game with
`SUNPETAL_ULT_CHARS=OUT_DIR/models SUNPETAL_TEXTURE_PACK=OUT_DIR/pack`.

Reads the ROM (for the DS files' MDL0 names and sizes) and the export; writes OUT_DIR only (game data: not for git).
"""
import json
import os
import struct
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "ds"))
sys.path.insert(0, os.path.join(HERE, ".."))
import nsbmd
from ndskit import rom as ndsrom


def ds_chara_info(rom_path):
    """Map DS file path (`Model/Chara/C001.nsbmd.z`) -> (mdl0_name, file_size, pos_scale)."""
    rom = ndsrom.Rom(open(rom_path, "rb").read())
    info = {}
    for path, raw in nsbmd.rom_models(rom):
        if "/Chara/" not in path:
            continue
        models = nsbmd.parse(raw)
        if not models:
            continue
        size = struct.unpack_from("<I", raw, 8)[0]
        info[path] = (models[0].name, size, models[0].pos_scale)
    return info


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom_path, export, out = argv[0], argv[1], argv[2]
    table = argv[argv.index("--table") + 1] if "--table" in argv else os.path.join(HERE, "..", "..", "data", "ult", "chara.toml")
    only = set(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    include_props = "--include-props" in argv

    with open(table, "rb") as f:
        chars = [
            c
            for c in tomllib.load(f)["chara"]
            if c.get("status") == "swap" and (include_props or c.get("ds_kind") != "prop")
        ]

    info = ds_chara_info(rom_path)
    models_dir = os.path.join(out, "models")
    pack_dir = os.path.join(out, "pack")
    os.makedirs(models_dir, exist_ok=True)

    done = 0
    for c in chars:
        ds_file = c["ds_file"]
        cid = os.path.basename(ds_file).split(".")[0]  # e.g. C001
        if only and cid not in only:
            continue
        if ds_file not in info:
            print("SKIP (not in ROM)", cid, ds_file)
            continue
        mdl_name, size, _pos_scale = info[ds_file]
        ps2_id = c["ps2_gig"]
        ps2_json = os.path.join(export, "models", ps2_id + ".json")
        if not os.path.exists(ps2_json):
            print("SKIP (no PS2 json)", cid, ps2_id)
            continue
        scene_scale = float(json.load(open(ps2_json)).get("scene_scale") or 1.0)
        # In gx.rs Ult::new: p = place * (p_initkey * scene_scale). Setting place = diag(1 / scene_scale)
        # leaves p in PS2 InitKey units, which match DS world_root 1:1 (stk_pos[0] already carries 0.1).
        s = 1.0 / scene_scale if scene_scale != 0.0 else 1.0
        place = [s, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0, s, 0.0, 0.0, 0.0]

        cmd = [
            sys.executable,
            os.path.join(HERE, "ee2spm.py"),
            os.path.join(export, "models"),
            ps2_id,
            os.path.join(models_dir, cid + ".spm"),
            "--bind",
            mdl_name,
            "--size",
            str(size),
            "--place",
            *(repr(x) for x in place),
            "--pack",
            pack_dir,
        ]
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode != 0:
            err = r.stderr.strip().splitlines()[-1] if r.stderr.strip() else ""
            print("FAILED", cid, ps2_id, err)
            continue
        done += 1

    pics = len(os.listdir(pack_dir)) if os.path.isdir(pack_dir) else 0
    print(f"{done} characters -> {models_dir}, {pics} pictures -> {pack_dir}")

    motions_table = os.path.join(HERE, "..", "..", "data", "ult", "motions.toml")
    motions_dir = os.path.join(export, "motions")
    if os.path.exists(motions_table) and os.path.isdir(motions_dir):
        out_mot = os.path.join(out, "char_motions.bin")
        n_mot = build_char_motions(motions_table, motions_dir, out_mot)
        print(f"{n_mot} motions -> {out_mot} ({os.path.getsize(out_mot)} bytes)")
    return 0


def encode_gim0100(mj):
    """Encode an exported `motions/<sha>.json` dict into a binary `GIM0100` (ps2::gim::parse)."""
    stp = bytes(int(x) & 0xFF for x in mj.get("stp_table", []))
    n_std = len(stp)
    ph = (0x10 + n_std + 15) & ~15
    joints = mj.get("joints", [])
    nj = len(joints)
    out = bytearray(ph + 0x10 + 4 * nj)
    out[0:8] = b"GIM0100\x00"
    struct.pack_into("<HHI", out, 8, int(mj.get("bone_type", 1)), n_std, ph)
    out[0x10 : 0x10 + n_std] = stp
    struct.pack_into("<HHI", out, ph, nj, int(mj.get("flags", 0)), int(mj.get("range", 0)))
    for j, jt in enumerate(joints):
        if jt is None:
            continue
        while len(out) % 16:
            out.append(0)
        o = len(out)
        struct.pack_into("<I", out, ph + 0x10 + 4 * j, o)
        flag = int(jt.get("flag", 0))
        child = int(jt.get("child", 255)) & 0xFF
        nxt = int(jt.get("next", 255)) & 0xFF
        keys = jt.get("keys", [])
        out.extend(struct.pack("<iBBH8x", flag, child, nxt, len(keys)))
        rot_only = flag == 1
        for k in keys:
            fr = int(k.get("frame", 0)) & 0xFFFF
            kf = int(k.get("flag", 0))
            rot = k.get("rot") or [0.0, 0.0, 0.0]
            if rot_only:
                out.extend(struct.pack("<Hh3f", fr, kf, float(rot[0]), float(rot[1]), float(rot[2])))
            else:
                pos = k.get("pos") or [0.0, 0.0, 0.0]
                out.extend(
                    struct.pack(
                        "<Hh4x3f3f",
                        fr,
                        kf,
                        float(pos[0]),
                        float(pos[1]),
                        float(pos[2]),
                        float(rot[0]),
                        float(rot[1]),
                        float(rot[2]),
                    )
                )
    return bytes(out)


def build_char_motions(table_path, motions_dir, out_path):
    """Pack paired `swap` character motions from `data/ult/motions.toml` into an `SPCM` binary."""
    with open(table_path, "rb") as f:
        rows = [m for m in tomllib.load(f)["motion"] if m.get("status") == "swap"]
    entries = []
    for m in sorted(rows, key=lambda r: r["ds_code"]):
        sha = m["ps2_motion"]
        mp = os.path.join(motions_dir, sha + ".json")
        if not os.path.exists(mp):
            continue
        gim = encode_gim0100(json.load(open(mp)))
        entries.append((m["ds_code"].encode("utf-8"), int(m["ds_frames"]), gim))
    buf = bytearray(b"SPCM")
    buf.extend(struct.pack("<I", len(entries)))
    for code, ds_frames, gim in entries:
        buf.extend(struct.pack("<H", len(code)))
        buf.extend(code)
        buf.extend(struct.pack("<HI", ds_frames, len(gim)))
        buf.extend(gim)
    open(out_path, "wb").write(buf)
    return len(entries)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
