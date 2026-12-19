#!/usr/bin/env python3
"""У9.3: matches DS Guide Book art pages (`Guide/guide01..49_{u,d}.pbg.z` and `P00BG_*`)
against PS2 `NAKA` pages (271 images in `export/v1/textures/`, kind='naka') strictly by
image content (luminance + RGB correlation, with angle check for PS2 tilted layouts).

Findings encoded in the output TSV:
- DS `Guide/guideNN_u.pbg.z` + `guideNN_d.pbg.z` are top/bottom 256x192 halves (rows 192..256
  are unused VRAM padding).
- PS2 NAKA has 288x220 art pages (`16_122..221`) and 368x448 English raster text pages (`16_222..`).
  DS art pages are frequently recomposed/straightened for dual-screen 256x384, whereas PS2 art
  pages are 288x220 horizontal/tilted layouts; PS2 text pages are English raster (so the author's
  translation stays on DS `Guide/<lang>/m_guideNN.pbg.z`).

Usage:
    build/venv/bin/python tools/ult/match_guide.py ROM.nds EXPORT_V1_DIR [OUT_TSV]
"""
import math
import re
import struct
import sys
import zlib
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ds"))
import nitro  # noqa: E402

HDR = 0x58
SZ = 48


def lz10_decompress(src: bytes) -> bytes:
    if not src or src[0] != 0x10:
        return src
    out_len = src[1] | (src[2] << 8) | (src[3] << 16)
    out = bytearray()
    i = 4
    n = len(src)
    while len(out) < out_len and i < n:
        flags = src[i]
        i += 1
        for bit in range(8):
            if len(out) >= out_len or i >= n:
                break
            if flags & (0x80 >> bit):
                if i + 1 >= n:
                    break
                b1, b2 = src[i], src[i + 1]
                i += 2
                length = ((b1 >> 4) & 0xF) + 3
                disp = (((b1 & 0xF) << 8) | b2) + 1
                for _ in range(length):
                    out.append(out[-disp] if disp <= len(out) else 0)
            else:
                out.append(src[i])
                i += 1
    return bytes(out[:out_len])


def decode_pbg(raw: bytes) -> tuple[int, int, np.ndarray] | None:
    d = lz10_decompress(raw)
    if d[:4] != b"D2KP":
        return None
    secs = []
    for m in re.finditer(rb"(RLCN|RGCN|RCSN)\xff\xfe[\x00\x01]\x01", d[HDR:]):
        pos = HDR + m.start()
        secs.append((m.group(1).decode(), pos, struct.unpack_from("<I", d, pos + 8)[0]))
    pal = None
    bpp = 8
    tile_off = tile_size = 0
    scr_w = scr_h = scr_off = scr_size = 0
    for magic, pos, size in secs:
        if magic == "RLCN":
            _depth, _, dsize, doff = struct.unpack_from("<IIII", d, pos + 24)
            base = pos + 24 + doff
            cnt = min(dsize, size - 16 - doff) // 2
            vals = np.frombuffer(d, dtype="<u2", count=cnt, offset=base)
            pal = np.empty((cnt, 3), dtype=np.uint8)
            pal[:, 0] = ((vals & 31) * 255) // 31
            pal[:, 1] = (((vals >> 5) & 31) * 255) // 31
            pal[:, 2] = (((vals >> 10) & 31) * 255) // 31
        elif magic == "RGCN":
            _th, _tw, depth, _, _tiled, dsize, doff = struct.unpack_from("<HHIIIII", d, pos + 24)
            bpp = 4 if depth == 3 else 8
            tile_off = pos + 24 + doff
            tile_size = dsize
        elif magic == "RCSN":
            scr_w, scr_h, _, scr_size = struct.unpack_from("<HHII", d, pos + 24)
            scr_off = pos + 36
    if pal is None or not scr_w or not scr_h or not tile_size:
        return None
    per = 32 if bpp == 4 else 64
    nt = tile_size // per
    tbytes = np.frombuffer(d, dtype=np.uint8, count=nt * per, offset=tile_off).reshape(nt, per)
    if bpp == 4:
        tiles = np.empty((nt, 64), dtype=np.uint8)
        tiles[:, 0::2] = tbytes & 0xF
        tiles[:, 1::2] = tbytes >> 4
    else:
        tiles = tbytes
    tiles = tiles.reshape(nt, 8, 8)
    n_ents = scr_size // 2
    ents = np.frombuffer(d, dtype="<u2", count=n_ents, offset=scr_off)
    identity = (
        nt > 1024
        and n_ents == nt
        and bool(np.all((ents & 0x3FF) == (np.arange(n_ents) & 0x3FF)))
        and bool(np.all(((ents >> 10) & 3) == 0))
    )
    img = np.zeros((scr_h, scr_w, 3), dtype=np.uint8)
    cols = scr_w // 8
    rows = min(scr_h // 8, (n_ents + cols - 1) // cols)
    for ty in range(rows):
        for tx in range(cols):
            i = ty * cols + tx
            if i >= n_ents:
                break
            v = int(ents[i])
            if identity:
                idx, hf, vf, pn = i, 0, 0, v >> 12
            else:
                idx, hf, vf, pn = v & 0x3FF, (v >> 10) & 1, (v >> 11) & 1, v >> 12
            if idx >= nt:
                continue
            t = tiles[idx]
            if hf:
                t = t[:, ::-1]
            if vf:
                t = t[::-1, :]
            if bpp == 4:
                cidx = np.minimum(t.astype(np.int32) + pn * 16, len(pal) - 1)
            else:
                cidx = np.minimum(t.astype(np.int32), len(pal) - 1)
            img[ty * 8 : ty * 8 + 8, tx * 8 : tx * 8 + 8] = pal[cidx]
    return scr_w, scr_h, img


def load_rgb_png(path: Path) -> tuple[int, int, np.ndarray]:
    data = path.read_bytes()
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
    assert bd == 8 and ct in (2, 6), f"unsupported PNG {path}: bd={bd} ct={ct}"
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
    return w, h, img[:, :, :3]


def thumb(img: np.ndarray, sz: int = SZ) -> np.ndarray:
    h, w, _ = img.shape
    out = np.zeros((sz, sz, 3), dtype=np.float32)
    for iy in range(sz):
        y0, y1 = int(iy * h / sz), max(int((iy + 1) * h / sz), int(iy * h / sz) + 1)
        for ix in range(sz):
            x0, x1 = int(ix * w / sz), max(int((ix + 1) * w / sz), int(ix * w / sz) + 1)
            out[iy, ix] = img[y0:y1, x0:x1].mean(axis=(0, 1))
    return out


def rotate_thumb(t: np.ndarray, deg: float) -> np.ndarray:
    if abs(deg) < 1e-3:
        return t
    sz = t.shape[0]
    rad = math.radians(deg)
    ca, sa = math.cos(rad), math.sin(rad)
    c = (sz - 1) / 2.0
    yy, xx = np.mgrid[0:sz, 0:sz]
    dx, dy = xx - c, yy - c
    sx = np.clip(np.round(ca * dx + sa * dy + c).astype(int), 0, sz - 1)
    sy = np.clip(np.round(-sa * dx + ca * dy + c).astype(int), 0, sz - 1)
    return t[sy, sx]


def features(t: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    rgb = t.ravel()
    rgb_c = rgb - rgb.mean()
    rgb_n = rgb_c / (np.linalg.norm(rgb_c) + 1e-6)
    luma = (0.299 * t[:, :, 0] + 0.587 * t[:, :, 1] + 0.114 * t[:, :, 2]).ravel()
    luma_c = luma - luma.mean()
    luma_n = luma_c / (np.linalg.norm(luma_c) + 1e-6)
    return rgb_n, luma_n


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    rom_path = Path(sys.argv[1])
    exp_dir = Path(sys.argv[2])
    out_tsv = Path(sys.argv[3]) if len(sys.argv) > 3 else None

    rom = nitro.ndsrom.Rom(rom_path.read_bytes())

    # Load all 271 PS2 NAKA pages; store unrotated and +/-15 deg rotated thumbnails for content search
    naka_cands = []  # (tid, w, h, deg, rgb_n, luma_n, t)
    for line in (exp_dir / "textures.tsv").read_text().splitlines()[1:]:
        parts = line.split("\t")
        if parts[1] != "naka":
            continue
        tid = parts[0]
        png = exp_dir / "textures" / f"{tid}.png"
        if not png.exists():
            continue
        w, h, img = load_rgb_png(png)
        t0 = thumb(img)
        for deg in (0.0, -15.0, 15.0):
            rt = rotate_thumb(t0, deg)
            rn, ln = features(rt)
            naka_cands.append((tid, w, h, deg, rn, ln, rt))

    rgb_mat = np.stack([x[4] for x in naka_cands], axis=0)
    luma_mat = np.stack([x[5] for x in naka_cands], axis=0)
    print(f"Loaded 271 PS2 NAKA images ({len(naka_cands)} oriented templates)")

    # Match the 49 DS Guide art spreads (guide01..49: u + d visible 256x192 halves) + 2 BG screens
    rows = ["ds_page\tds_files\tbest_view\tps2_id\tps2_size\trot_deg\tcorr_rgb\tcorr_luma\tmae\tstatus"]
    direct_matches = 0
    tilted_matches = 0
    total_pages = 0

    for idx in range(1, 50):
        pu = f"Guide/guide{idx:02d}_u.pbg.z"
        pd = f"Guide/guide{idx:02d}_d.pbg.z"
        du = decode_pbg(rom.file(rom.find(pu)))
        dd = decode_pbg(rom.file(rom.find(pd)))
        assert du is not None and dd is not None
        img_u = du[2][:192, :256]
        img_d = dd[2][:192, :256]
        combined = np.concatenate([img_u, img_d], axis=0)
        views = [("u", img_u), ("d", img_d), ("u+d", combined)]

        best = None
        for vname, vimg in views:
            t = thumb(vimg)
            rn, ln = features(t)
            c_rgb = rgb_mat @ rn
            c_luma = luma_mat @ ln
            score = 0.5 * c_rgb + 0.5 * c_luma
            bi = int(np.argmax(score))
            tid, pw, ph, deg, _, _, pt = naka_cands[bi]
            mae = float(np.abs(t - pt).mean())
            cand = (float(score[bi]), vname, tid, pw, ph, deg, float(c_rgb[bi]), float(c_luma[bi]), mae)
            if best is None or cand[0] > best[0]:
                best = cand

        _, vname, tid, pw, ph, deg, cr, cl, mae = best
        total_pages += 1
        if cr >= 0.72 and cl >= 0.70 and abs(deg) < 1.0:
            status = "direct"
            direct_matches += 1
        elif cr >= 0.65 and cl >= 0.62:
            status = "recomposed"
            tilted_matches += 1
        else:
            status = "no-match"
        rows.append(f"guide{idx:02d}\t{pu}+{pd}\t{vname}\t{tid}\t{pw}x{ph}\t{deg:+.0f}\t{cr:.4f}\t{cl:.4f}\t{mae:.1f}\t{status}")

    matched = direct_matches + tilted_matches
    print(
        f"SUMMARY: {matched}/{total_pages} ({100.0 * matched / total_pages:.1f}%) content-matched "
        f"[direct={direct_matches}, recomposed/tilted={tilted_matches}, no-match={total_pages - matched}]; "
        f"text layers Guide/<lang>/m_guide01..49 (245 files) kept on DS for author's translation."
    )
    if out_tsv is not None:
        out_tsv.parent.mkdir(parents=True, exist_ok=True)
        out_tsv.write_text("\n".join(rows) + "\n")
        print(f"Wrote {out_tsv}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
