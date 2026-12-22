#!/usr/bin/env python3
"""Extract PS2 ghm face/blink textures from Chara records into PNGs (docs/ULTIMATE-IMPORT.md, У5.9).

    build_faces_pack.py EE_ROOT [--faces data/ult/faces.toml] [--out-dir build/ult/chars/faces_pack]

Decodes the `ghm` image packet (`0x10` GhmDmaTag + GIFtag `BITBLTBUF`/`TRXPOS`/`TRXREG`/`TRXDIR`
+ PSMT8/PSMT4/PSMCT32 pixels + CLUT body in CSM1 swizzle) directly to PNG without external deps.
"""
import argparse
import hashlib
import os
import struct
import tomllib
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def write_png_rgba(path, w, h, rgba):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = bytearray()
    row = w * 4
    for y in range(h):
        raw.append(0)
        raw.extend(rgba[y * row : (y + 1) * row])
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 6))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def csm1_unswizzle_clut(clut_bytes, n=256):
    # PS2 PSMT8 256-entry CLUT uses CSM1 block ordering: within every 32 entries, blocks 1 and 2 swap.
    out = [None] * n
    for i in range(n):
        src = i
        if n == 256:
            blk = (i >> 3) & 3
            if blk == 1:
                src = i + 8
            elif blk == 2:
                src = i - 8
        o = src * 4
        r, g, b, a = clut_bytes[o : o + 4]
        a = min(a * 2, 255)
        out[i] = (r, g, b, a)
    return out


def parse_gif_image(buf, pos):
    """Parse one `BITBLTBUF/TRXPOS/TRXREG/TRXDIR + IMAGE` block starting at GIFtag `pos`."""
    if pos + 0x60 > len(buf):
        return None
    nloop = struct.unpack_from("<Q", buf, pos)[0] & 0x7FFF
    cur = pos + 0x10
    dpsm = 0
    w = h = 0
    for _ in range(nloop):
        if cur + 16 > len(buf):
            return None
        val, reg = struct.unpack_from("<QQ", buf, cur)
        cur += 16
        reg &= 0xFF
        if reg == 0x50:  # BITBLTBUF
            dpsm = (val >> 56) & 0x3F
        elif reg == 0x52:  # TRXREG
            w = val & 0xFFF
            h = (val >> 32) & 0xFFF
    if cur + 16 > len(buf):
        return None
    img_qwc = struct.unpack_from("<Q", buf, cur)[0] & 0x7FFF
    cur += 16
    nbytes = img_qwc * 16
    if cur + nbytes > len(buf):
        return None
    return dpsm, w, h, buf[cur : cur + nbytes], cur + nbytes


def decode_ghm(blob):
    """Decode one `ghm` face/blink image (header + pixel block + optional CLUT block) -> (w, h, rgba)."""
    if len(blob) < 0x80:
        return None
    pix = parse_gif_image(blob, 0x10)
    if pix is None:
        return None
    dpsm, w, h, pdata, nxt = pix
    if w == 0 or h == 0:
        return None
    if dpsm == 0x13:  # PSMT8
        clut = parse_gif_image(blob, nxt)
        if clut is None:
            return None
        _cdpsm, cw, ch, cdata, _end = clut
        if len(cdata) < 256 * 4:
            return None
        pal = csm1_unswizzle_clut(cdata, 256)
        rgba = bytearray(w * h * 4)
        for i in range(min(w * h, len(pdata))):
            r, g, b, a = pal[pdata[i]]
            rgba[i * 4 : i * 4 + 4] = bytes((r, g, b, a))
        return w, h, bytes(rgba)
    if dpsm == 0x14:  # PSMT4
        clut = parse_gif_image(blob, nxt)
        if clut is None or len(clut[3]) < 16 * 4:
            return None
        pal = csm1_unswizzle_clut(clut[3], 16)
        rgba = bytearray(w * h * 4)
        for i in range(w * h):
            bval = pdata[i >> 1] if (i >> 1) < len(pdata) else 0
            idx = (bval & 0xF) if (i & 1) == 0 else (bval >> 4)
            r, g, b, a = pal[idx]
            rgba[i * 4 : i * 4 + 4] = bytes((r, g, b, a))
        return w, h, bytes(rgba)
    if dpsm == 0x00:  # PSMCT32
        rgba = bytearray(w * h * 4)
        for i in range(min(w * h, len(pdata) // 4)):
            r, g, b, a = pdata[i * 4 : i * 4 + 4]
            rgba[i * 4 : i * 4 + 4] = bytes((r, g, b, min(a * 2, 255)))
        return w, h, bytes(rgba)
    return None


def ghm_blob(rec, base, rel):
    if not rel:
        return None
    a = base + rel
    if a < 0 or a + 2 > len(rec):
        return None
    qwc = struct.unpack_from("<H", rec, a)[0]
    sz = 0x10 + qwc * 16
    if a + sz > len(rec):
        return None
    return rec[a : a + sz]


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("ee_root")
    ap.add_argument("--faces", default=os.path.join(ROOT, "data", "ult", "faces.toml"))
    ap.add_argument("--out-dir", default=os.path.join(ROOT, "build", "ult", "chars", "faces_pack"))
    args = ap.parse_args(argv)

    want = set()
    with open(args.faces, "rb") as f:
        for e in tomllib.load(f).get("face", []):
            for k in ("expr0_sha", "expr1_sha", "blink_half_sha", "blink_full_sha"):
                s = e.get(k) or ""
                if s:
                    want.add(s)

    roles_path = os.path.join(args.ee_root, "out", "assets", "roles.tsv")
    os.makedirs(args.out_dir, exist_ok=True)
    cache = {}
    extracted = {}
    failed = 0

    with open(roles_path, encoding="utf-8") as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            if len(p) < 5 or p[0] == "file" or p[4] != "Chara":
                continue
            fn, _idx, off, sz = p[0], int(p[1]), int(p[2]), int(p[3])
            if fn not in cache:
                ep = os.path.join(args.ee_root, "extract", "event", fn)
                if not os.path.exists(ep):
                    ep = os.path.join(args.ee_root, "extract", "data", fn)
                cache[fn] = open(ep, "rb").read()
            rec = cache[fn][off : off + sz]
            if len(rec) < 0x30:
                continue
            h = struct.unpack_from("<12I", rec, 0)
            cands = []
            fd, bt = h[2], h[7]
            if fd and fd + 0x10 <= len(rec):
                num, _attr, pl, pc, pr = struct.unpack_from("<HHIII", rec, fd)
                if 0 < num < 64:
                    cands.extend([("face", fd, pl), ("face", fd, pc), ("face", fd, pr)])
            if bt and bt + 0x0C <= len(rec):
                n, half, full = struct.unpack_from("<III", rec, bt)
                if n == 2:
                    cands.extend([("blink", bt, half), ("blink", bt, full)])
            for kind, base, rel in cands:
                blob = ghm_blob(rec, base, rel)
                if blob is None:
                    continue
                sha = hashlib.sha1(blob).hexdigest()
                if sha not in want or sha in extracted:
                    continue
                dec = decode_ghm(blob)
                if dec is None:
                    failed += 1
                    continue
                w, hh, rgba = dec
                out = os.path.join(args.out_dir, f"{sha[:16]}.png")
                write_png_rgba(out, w, hh, rgba)
                extracted[sha] = (kind, w, hh)

    print(
        f"У5.9 faces_pack: {len(extracted)}/{len(want)} unique PNGs extracted "
        f"(failed={failed}) -> {args.out_dir}"
    )
    return 0 if extracted else 1


if __name__ == "__main__":
    raise SystemExit(main())
