#!/usr/bin/env python3
"""КТ У6.2: сравнение среднего цвета областей кадра подмены против эталона PCSX2/GS (CIE76 ΔE).

Использование:
  python3 tools/ult/check_vcol_delta_e.py --self-test
  python3 tools/ult/check_vcol_delta_e.py OURS.png REF.png [--grid 8x6] [--max-de 10.0] [--crop X,Y,W,H]
"""

from __future__ import annotations

import argparse
import math
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools", "ps2"))
from lf import read_png  # type: ignore


def srgb_to_linear(c: float) -> float:
    v = c / 255.0
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def rgb_to_lab(r: float, g: float, b: float) -> tuple[float, float, float]:
    rl, gl, bl = srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b)
    # sRGB D65 -> XYZ
    x = (0.4124564 * rl + 0.3575761 * gl + 0.1804375 * bl) / 0.95047
    y = (0.2126729 * rl + 0.7151522 * gl + 0.0721750 * bl) / 1.00000
    z = (0.0193339 * rl + 0.1191920 * gl + 0.9503041 * bl) / 1.08883

    def f(t: float) -> float:
        return t ** (1.0 / 3.0) if t > 0.008856 else 7.787 * t + 16.0 / 116.0

    fx, fy, fz = f(x), f(y), f(z)
    return (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))


def delta_e76(rgb1: tuple[float, float, float], rgb2: tuple[float, float, float]) -> float:
    l1, a1, b1 = rgb_to_lab(*rgb1)
    l2, a2, b2 = rgb_to_lab(*rgb2)
    return math.sqrt((l1 - l2) ** 2 + (a1 - a2) ** 2 + (b1 - b2) ** 2)


def region_means(
    rgba: bytes,
    w: int,
    h: int,
    cols: int,
    rows: int,
    crop: tuple[int, int, int, int] | None = None,
) -> list[tuple[float, float, float]]:
    cx, cy, cw, ch = crop if crop else (0, 0, w, h)
    out: list[tuple[float, float, float]] = []
    for ry in range(rows):
        y0 = cy + (ry * ch) // rows
        y1 = cy + ((ry + 1) * ch) // rows
        for rx in range(cols):
            x0 = cx + (rx * cw) // cols
            x1 = cx + ((rx + 1) * cw) // cols
            sr = sg = sb = 0.0
            n = 0
            for y in range(y0, max(y0 + 1, y1)):
                base = y * w * 4
                for x in range(x0, max(x0 + 1, x1)):
                    off = base + x * 4
                    sr += rgba[off]
                    sg += rgba[off + 1]
                    sb += rgba[off + 2]
                    n += 1
            out.append((sr / n, sg / n, sb / n))
    return out


def compare_buffers(
    rgba_a: bytes,
    wa: int,
    ha: int,
    rgba_b: bytes,
    wb: int,
    hb: int,
    cols: int = 8,
    rows: int = 6,
    crop_a: tuple[int, int, int, int] | None = None,
    crop_b: tuple[int, int, int, int] | None = None,
) -> dict[str, float]:
    ma = region_means(rgba_a, wa, ha, cols, rows, crop_a)
    mb = region_means(rgba_b, wb, hb, cols, rows, crop_b)
    des = [delta_e76(a, b) for a, b in zip(ma, mb)]
    des_sorted = sorted(des)
    mean_de = sum(des) / len(des)
    med_de = des_sorted[len(des_sorted) // 2]
    max_de = des_sorted[-1]
    return {"mean_de": mean_de, "median_de": med_de, "max_de": max_de, "regions": float(len(des))}


def self_test() -> int:
    # Synthetic 16x12 gradient (mid-grey texture modulated by PS2 vcol 64..255)
    w, h = 16, 12
    ref = bytearray(w * h * 4)
    exact = bytearray(w * h * 4)
    legacy = bytearray(w * h * 4)
    for y in range(h):
        for x in range(w):
            tex = 128
            vcol_ps2 = 64 + (x * 191) // (w - 1)  # 64..255 (includes >128 overbright)
            r_ref = min(255, (tex * vcol_ps2) // 128)
            # Exact 6-bit RGB666 path (У6.2)
            r_ex = min(63, ((tex >> 2) + 1) * min(127, round(vcol_ps2 * 63 / 128)) // 64) << 2
            # Legacy clamped at 128
            r_leg = min(63, ((tex >> 2) + 1) * min(63, round(min(128, vcol_ps2) * 63 / 128)) // 64) << 2
            off = (y * w + x) * 4
            for buf, val in ((ref, r_ref), (exact, r_ex), (legacy, r_leg)):
                buf[off] = buf[off + 1] = buf[off + 2] = val
                buf[off + 3] = 255
    s_ex = compare_buffers(bytes(exact), w, h, bytes(ref), w, h, cols=4, rows=3)
    s_leg = compare_buffers(bytes(legacy), w, h, bytes(ref), w, h, cols=4, rows=3)
    assert s_ex["mean_de"] < 2.0, f"exact PS2 vcol ΔE too high: {s_ex}"
    assert s_leg["mean_de"] > s_ex["mean_de"] + 5.0, f"legacy clamped should diverge on overbright: {s_leg} vs {s_ex}"
    print(f"self-test ok: exact mean ΔE={s_ex['mean_de']:.2f} (max {s_ex['max_de']:.2f}) vs legacy mean ΔE={s_leg['mean_de']:.2f}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="КТ У6.2: CIE76 ΔE по областям кадра против эталона PCSX2")
    ap.add_argument("ours", nargs="?", help="PNG кадра подмены")
    ap.add_argument("ref", nargs="?", help="PNG эталона PCSX2/GS")
    ap.add_argument("--grid", default="8x6", help="сетка областей WxH (по умолчанию 8x6)")
    ap.add_argument("--max-de", type=float, default=10.0, help="порог среднего ΔE (по умолчанию 10.0)")
    ap.add_argument("--crop", help="обрезка X,Y,W,H для обоих кадров (если нужно убрать рамку)")
    ap.add_argument("--self-test", action="store_true", help="самотест без ROM/ISO")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    if not args.ours or not args.ref:
        ap.error("нужны пути OURS.png и REF.png (или --self-test)")
    cols, rows = (int(v) for v in args.grid.lower().split("x"))
    crop = tuple(int(v) for v in args.crop.split(",")) if args.crop else None
    wa, ha, rgba_a = read_png(args.ours)
    wb, hb, rgba_b = read_png(args.ref)
    st = compare_buffers(rgba_a, wa, ha, rgba_b, wb, hb, cols=cols, rows=rows, crop_a=crop, crop_b=crop)
    ok = st["mean_de"] <= args.max_de
    print(f"У6.2 ΔE ({cols}x{rows}): mean={st['mean_de']:.2f}, median={st['median_de']:.2f}, max={st['max_de']:.2f} (limit {args.max_de:.1f}) -> {'OK' if ok else 'FAIL'}")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
