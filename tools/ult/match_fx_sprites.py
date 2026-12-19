#!/usr/bin/env python3
"""У9.1: matches DS effect sprite sheets (`Model/*.nsbtx`) against PS2 export textures
(including `naka_e17.png` 4x6 explosion sheet cells) by content (MAE + RGB correlation).

Usage:
    build/venv/bin/python tools/ult/match_fx_sprites.py ROM.nds EXPORT_V1_DIR [OUT_TSV]
"""
import struct
import subprocess
import sys
import zlib
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ds"))
import nitro  # noqa: E402

FX_FILES = [
    "Model/NRing.nsbtx",
    "Model/deathball.nsbtx",
    "Model/explode.nsbtx",
    "Model/explode2.nsbtx",
    "Model/explode4.nsbtx",
    "Model/eyebeam.nsbtx",
    "Model/fire.nsbtx",
    "Model/sky_sprite.nsbtx",
    "Model/sky_sprite_2.nsbtx",
]

SZ = 32


def load_rgba_png(path: Path) -> tuple[int, int, np.ndarray]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"not PNG: {path}")
    i = 8
    w = h = bd = ct = 0
    idat = bytearray()
    while i < len(data):
        ln, tag = struct.unpack_from(">I4s", data, i)
        chunk = data[i + 8 : i + 8 + ln]
        i += 12 + ln
        if tag == b"IHDR":
            w, h, bd, ct = struct.unpack_from(">IIBB", chunk, 0)
        elif tag == b"IDAT":
            idat.extend(chunk)
        elif tag == b"IEND":
            break
    if bd == 8 and ct in (2, 6):
        bpp = 4 if ct == 6 else 3
        stride = w * bpp
        raw = zlib.decompress(bytes(idat))
        out = np.empty((h, stride), dtype=np.uint8)
        prev = np.zeros(stride, dtype=np.uint8)
        pos = 0
        for y in range(h):
            flt = raw[pos]
            row = np.frombuffer(raw, dtype=np.uint8, count=stride, offset=pos + 1).copy()
            pos += 1 + stride
            if flt == 1:
                for x in range(bpp, stride):
                    row[x] = (int(row[x]) + int(row[x - bpp])) & 0xFF
            elif flt == 2:
                row = ((row.astype(np.uint16) + prev) & 0xFF).astype(np.uint8)
            elif flt == 3:
                for x in range(stride):
                    left = int(row[x - bpp]) if x >= bpp else 0
                    row[x] = (int(row[x]) + ((left + int(prev[x])) >> 1)) & 0xFF
            elif flt == 4:
                for x in range(stride):
                    a = int(row[x - bpp]) if x >= bpp else 0
                    b = int(prev[x])
                    c = int(prev[x - bpp]) if x >= bpp else 0
                    p = a + b - c
                    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                    pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                    row[x] = (int(row[x]) + pr) & 0xFF
            out[y] = row
            prev = row
        img = out.reshape(h, w, bpp)
        if bpp == 3:
            rgba = np.empty((h, w, 4), dtype=np.uint8)
            rgba[:, :, :3] = img
            rgba[:, :, 3] = 255
            return w, h, rgba
        return w, h, img
    raw = subprocess.check_output([
        "ffmpeg", "-v", "error", "-i", str(path),
        "-f", "rawvideo", "-pix_fmt", "rgba", "-",
    ])
    return w, h, np.frombuffer(raw, dtype=np.uint8).reshape(h, w, 4)


def resize_rgba(img: np.ndarray, out_w: int = SZ, out_h: int = SZ) -> np.ndarray:
    h, w, _ = img.shape
    ys = (np.arange(out_h) * h / out_h).astype(int)
    xs = (np.arange(out_w) * w / out_w).astype(int)
    # Box/area-like averaging for downscale, nearest for upscale
    if h >= out_h and w >= out_w:
        out = np.zeros((out_h, out_w, 4), dtype=np.float32)
        for iy in range(out_h):
            y0, y1 = int(iy * h / out_h), max(int((iy + 1) * h / out_h), int(iy * h / out_h) + 1)
            for ix in range(out_w):
                x0, x1 = int(ix * w / out_w), max(int((ix + 1) * w / out_w), int(ix * w / out_w) + 1)
                out[iy, ix] = img[y0:y1, x0:x1].mean(axis=(0, 1))
        return out
    return img[np.ix_(ys, xs)].astype(np.float32)


def pearson_rgb(a: np.ndarray, b: np.ndarray) -> float:
    af = a[:, :, :3].ravel()
    bf = b[:, :, :3].ravel()
    ac = af - af.mean()
    bc = bf - bf.mean()
    denom = float(np.linalg.norm(ac) * np.linalg.norm(bc))
    return float(np.dot(ac, bc) / denom) if denom > 1e-6 else 0.0


def mae_rgb(a: np.ndarray, b: np.ndarray) -> float:
    return float(np.abs(a[:, :, :3] - b[:, :, :3]).mean())


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    rom_path = Path(sys.argv[1])
    exp_dir = Path(sys.argv[2])
    out_tsv = Path(sys.argv[3]) if len(sys.argv) > 3 else None

    raw = rom_path.read_bytes()
    rom = nitro.ndsrom.Rom(raw)

    allow_path = Path(__file__).resolve().parent.parent / "ps2" / "allow.txt"
    allow = set()
    if allow_path.exists():
        for line in allow_path.read_text().splitlines():
            s = line.split("#", 1)[0].strip()
            if s:
                allow.add(s)

    # Decode DS effect sprites
    ds_items = []
    for p in FX_FILES:
        data = rom.file(rom.find(p))
        for t0 in nitro.tex0_of(data):
            pals = {name: pal for name, pal in t0.palettes}
            for t in t0.textures:
                pal = pals.get(t.name) or pals.get(t.name + "_pl") or (t0.palettes[0][1] if t0.palettes else None)
                k = nitro.key(t, pal)
                key_name = f"{k[3]}x{k[4]}_{k[2]}_{k[0]:016x}_{k[1]:016x}.png"
                rgba = np.frombuffer(nitro.decode(t, pal), dtype=np.uint8).reshape(t.h, t.w, 4)
                ds_items.append((p, t.name, t.w, t.h, key_name, key_name in allow, resize_rgba(rgba)))

    # Load PS2 candidate textures from export/v1/textures.tsv (tblock, page, model_window, naka17)
    tex_tsv = exp_dir / "textures.tsv"
    tex_dir = exp_dir / "textures"
    ps2_cands = []  # (id, kind, w, h, thumb_32x32)
    for line in tex_tsv.read_text().splitlines()[1:]:
        parts = line.split("\t")
        tid, kind, sw, sh = parts[0], parts[1], int(parts[2]), int(parts[3])
        if kind == "naka":
            continue  # 368x448 guide book pages are handled in У9.3
        png = tex_dir / f"{tid}.png"
        if not png.exists():
            continue
        w, h, img = load_rgba_png(png)
        ps2_cands.append((tid, kind, w, h, resize_rgba(img)))
        if kind == "naka17" and w == 256 and h == 384:
            # 4x6 grid of 64x64 explosion frames
            for r in range(6):
                for c in range(4):
                    cell = img[r * 64 : (r + 1) * 64, c * 64 : (c + 1) * 64]
                    ps2_cands.append((f"{tid}:cell_{r}_{c}", "naka17_cell", 64, 64, resize_rgba(cell)))

    print(f"Loaded {len(ds_items)} DS effect sprites, {len(ps2_cands)} PS2 candidate textures")

    lines = ["ds_file\tds_name\tds_size\tds_key\tin_allow\tps2_id\tps2_kind\tps2_size\tmae\tcorr\tstatus"]
    for p, name, dw, dh, key_name, in_allow, d_thumb in ds_items:
        best = None
        for tid, kind, pw, ph, p_thumb in ps2_cands:
            c = pearson_rgb(d_thumb, p_thumb)
            m = mae_rgb(d_thumb, p_thumb)
            score = c - m / 255.0
            if best is None or score > best[0]:
                best = (score, tid, kind, pw, ph, m, c)
        _, tid, kind, pw, ph, m, c = best
        status = "match" if (c >= 0.80 and m <= 30.0) else "no-match"
        row = f"{p}\t{name}\t{dw}x{dh}\t{key_name}\t{int(in_allow)}\t{tid}\t{kind}\t{pw}x{ph}\t{m:.1f}\t{c:.4f}\t{status}"
        lines.append(row)
        print(f"  {p:26s} {name:14s} ({dw:3d}x{dh:<3d}) -> {tid:24s} ({kind:11s} {pw:3d}x{ph:<3d}) mae={m:5.1f} corr={c:+.4f} [{status}]")

    if out_tsv is not None:
        out_tsv.parent.mkdir(parents=True, exist_ok=True)
        out_tsv.write_text("\n".join(lines) + "\n")
        print(f"Wrote {out_tsv}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
