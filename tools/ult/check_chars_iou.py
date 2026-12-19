#!/usr/bin/env python3
"""КТ У5.4: screen-space bbox IoU of PS2 characters (InitKey) against DS characters under SUNPETAL_ULT_CHARS.

    check_chars_iou.py ROM.nds SAVE.sav CHARS_DIR [OUT_DIR]

For each test scene, renders three frames via `sunpetal-debug`:
  1. DS original (no SUNPETAL_ULT_CHARS)
  2. PS2 character replacement (SUNPETAL_ULT_CHARS=CHARS_DIR/models)
  3. Character hidden (0-triangle SPM2 bound to the same DS model, to isolate exact character pixels)

Computes exact screen-space bounding boxes of DS (`ds != blank`) and PS2 (`ps2 != blank`) on the top 3D
screen and checks `bbox_iou > 0.7`. Exits 0 if all scenes pass, 1 otherwise.
"""
import os
import struct
import subprocess
import sys
import tempfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")

SCENES = [
    {
        "id": "c02_hero",
        "desc": "C02_01 room 402 standing hero (C001, world_root)",
        "char_spm": "C001.spm",
        "args": ["--goto", "C02_01", "--autoplay"],
        "repl": "skip 100\nadvance 20\n",
    },
    {
        "id": "c08_edo",
        "desc": "C08_02 lobby cutscene (C005, Bip01_Pelvis root motion, pos_scale=4)",
        "char_spm": "C005.spm",
        "args": ["--goto", "C08_02"],
        "repl": "skip 200\n",
    },
]


def read_png_top(path):
    """Decode top half (3D screen) of an RGB/RGBA 8-bit PNG using stdlib only."""
    d = open(path, "rb").read()
    pos, idat = 8, b""
    w = h = bpp = 0
    while pos < len(d):
        n, t = struct.unpack(">I4s", d[pos : pos + 8])
        body = d[pos + 8 : pos + 8 + n]
        pos += 12 + n
        if t == b"IHDR":
            w, h, _bd, ct = struct.unpack(">IIBB", body[:10])
            bpp = 4 if ct == 6 else 3
        elif t == b"IDAT":
            idat += body
    raw = zlib.decompress(idat)
    st, prev, rows, o = w * bpp, bytearray(w * bpp), [], 0
    top_h = h // 2
    for _ in range(top_h):
        ft = raw[o]
        line = bytearray(raw[o + 1 : o + 1 + st])
        o += 1 + st
        for i in range(st):
            x = line[i - bpp] if i >= bpp else 0
            y = prev[i]
            z = prev[i - bpp] if i >= bpp else 0
            if ft == 1:
                line[i] = (line[i] + x) & 255
            elif ft == 2:
                line[i] = (line[i] + y) & 255
            elif ft == 3:
                line[i] = (line[i] + (x + y) // 2) & 255
            elif ft == 4:
                pa, pb, pc = abs(y - z), abs(x - z), abs(x + y - 2 * z)
                line[i] = (line[i] + (x if pa <= pb and pa <= pc else y if pb <= pc else z)) & 255
        prev = line
        rows.append(bytes(line))
    return w, top_h, bpp, rows


def make_blank_spm(src_spm, dst_spm):
    """Copy header + bind from `src_spm` with 0 bones, 0 materials, 0 vertices, 0 parts, 0 indices."""
    d = open(src_spm, "rb").read()
    assert d[:4] == b"SPM2" and d[4] == 1
    nlen = struct.unpack_from("<H", d, 9)[0]
    bind_end = 11 + nlen + 6 + 48
    out = d[:bind_end] + struct.pack("<HHIII", 0, 0, 0, 0, 0)
    open(dst_spm, "wb").write(out)


def diff_bbox(img_a, img_b):
    w, h, bpp, ra = img_a
    _, _, _, rb = img_b
    x0, y0, x1, y1, count = w, h, -1, -1, 0
    for y in range(h):
        la, lb = ra[y], rb[y]
        if la == lb:
            continue
        for x in range(w):
            if la[x * bpp : (x + 1) * bpp] != lb[x * bpp : (x + 1) * bpp]:
                count += 1
                if x < x0:
                    x0 = x
                if x > x1:
                    x1 = x
                if y < y0:
                    y0 = y
                if y > y1:
                    y1 = y
    return (x0, y0, x1, y1) if count else None, count


def bbox_iou(a, b):
    if not a or not b:
        return 0.0
    ix0, iy0 = max(a[0], b[0]), max(a[1], b[1])
    ix1, iy1 = min(a[2], b[2]), min(a[3], b[3])
    inter = max(0, ix1 - ix0 + 1) * max(0, iy1 - iy0 + 1)
    aa = (a[2] - a[0] + 1) * (a[3] - a[1] + 1)
    ab = (b[2] - b[0] + 1) * (b[3] - b[1] + 1)
    union = aa + ab - inter
    return inter / union if union > 0 else 0.0


def shoot(rom, save, extra_args, repl_prefix, shot_path, env_extra=None):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_CHARS", None)
    env.pop("SUNPETAL_ULT_MODELS", None)
    env.pop("SUNPETAL_TEXTURE_PACK", None)
    if env_extra:
        env.update(env_extra)
    cmd = [DEBUG_BIN, rom, "--save", save, *extra_args, "--scale", "2", "--repl"]
    inp = f"{repl_prefix}shot {shot_path}\nquit\n"
    r = subprocess.run(cmd, input=inp, text=True, capture_output=True, env=env)
    if r.returncode != 0 or not os.path.exists(shot_path):
        raise RuntimeError(f"sunpetal-debug failed ({r.returncode}): {r.stderr[-400:]}")


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    out_dir = argv[3] if len(argv) > 3 else os.path.join(ROOT, "artifacts", "ult", "u54_iou")
    os.makedirs(out_dir, exist_ok=True)
    models_dir = os.path.join(chars_dir, "models")
    pack_dir = os.path.join(chars_dir, "pack")

    ok_all = True
    with tempfile.TemporaryDirectory() as tmp:
        for sc in SCENES:
            p_ds = os.path.join(out_dir, f"{sc['id']}_ds.png")
            p_ps2 = os.path.join(out_dir, f"{sc['id']}_ps2.png")
            p_blank = os.path.join(out_dir, f"{sc['id']}_blank.png")
            blank_dir = os.path.join(tmp, sc["id"])
            os.makedirs(blank_dir, exist_ok=True)
            make_blank_spm(os.path.join(models_dir, sc["char_spm"]), os.path.join(blank_dir, sc["char_spm"]))

            shoot(rom, save, sc["args"], sc["repl"], p_ds)
            shoot(rom, save, sc["args"], sc["repl"], p_ps2, {"SUNPETAL_ULT_CHARS": models_dir, "SUNPETAL_TEXTURE_PACK": pack_dir})
            shoot(rom, save, sc["args"], sc["repl"], p_blank, {"SUNPETAL_ULT_CHARS": blank_dir})

            img_ds, img_ps2, img_blank = read_png_top(p_ds), read_png_top(p_ps2), read_png_top(p_blank)
            box_ds, px_ds = diff_bbox(img_ds, img_blank)
            box_ps2, px_ps2 = diff_bbox(img_ps2, img_blank)
            iou = bbox_iou(box_ds, box_ps2)
            passed = iou > 0.7
            ok_all = ok_all and passed
            status = "PASS" if passed else "FAIL"
            print(f"[{status}] {sc['id']} ({sc['desc']}): bbox_iou={iou:.3f} (threshold > 0.700)")
            print(f"       DS  bbox={box_ds} ({px_ds} px)")
            print(f"       PS2 bbox={box_ps2} ({px_ps2} px)")

    return 0 if ok_all else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
