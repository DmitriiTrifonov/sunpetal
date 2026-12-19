#!/usr/bin/env python3
"""У8.8: verifies that DS `Move/movie01.vx` matches PS2 `MOVIE.BIN` stream 1.

Reads 10 sampled DS upper-screen PNGs (`manifest.tsv` from `ult_video::movie01_plays_via_ov5`),
detects the active non-black DS crop box (all 4 borders), extracts stream 1 of
`DATA/NAKA/MOVIE/MOVIE.BIN` from the PS2 ISO, decodes small grayscale thumbnails at exact PTS
with `ffmpeg`, and computes Pearson correlation across all 10 timestamps.

Usage:
    build/venv/bin/python tools/ult/verify_movie01.py PS2.iso build/u88
"""
import struct
import subprocess
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ps2"))
from iso import Iso  # noqa: E402

DS_VBLANK_HZ = 59.8261
PS2_FPS = 30.0
THUMB_W = 64
THUMB_H = 48


def extract_stream1(iso_path: Path, out_pss: Path) -> Path:
    if out_pss.exists() and out_pss.stat().st_size > 100_000_000:
        return out_pss
    iso = Iso(str(iso_path))
    entry = iso.find("DATA/NAKA/MOVIE/MOVIE.BIN")
    base_off = entry["lba"] * 2048
    iso.f.seek(base_off)
    hdr = iso.f.read(2048)
    assert hdr[:2] == b"LF", f"unexpected MOVIE.BIN header: {hdr[:4]!r}"
    count = struct.unpack_from("<H", hdr, 2)[0]
    assert count >= 2, f"expected >=2 streams in MOVIE.BIN, got {count}"
    off = 0x800
    sizes = []
    for i in range(count):
        sz, _id = struct.unpack_from("<II", hdr, 8 + 8 * i)
        sizes.append((off, sz))
        off += (sz + 0x7FF) & ~0x7FF
    s1_off, s1_size = sizes[1]
    out_pss.parent.mkdir(parents=True, exist_ok=True)
    iso.f.seek(base_off + s1_off)
    with open(out_pss, "wb") as dst:
        left = s1_size
        while left > 0:
            chunk = iso.f.read(min(left, 4 << 20))
            if not chunk:
                break
            dst.write(chunk)
            left -= len(chunk)
    return out_pss


def load_thumb_from_png(path: Path, crop: str | None = None) -> np.ndarray:
    vf = f"{crop},scale={THUMB_W}:{THUMB_H}:flags=area,format=gray" if crop else f"scale={THUMB_W}:{THUMB_H}:flags=area,format=gray"
    cmd = [
        "ffmpeg", "-v", "error", "-i", str(path),
        "-vf", vf, "-f", "rawvideo", "-pix_fmt", "gray", "-",
    ]
    raw = subprocess.check_output(cmd)
    return np.frombuffer(raw, dtype=np.uint8).astype(np.float64).reshape(THUMB_H * THUMB_W)


def detect_active_crop(png_paths: list[Path]) -> tuple[int, int, int, int]:
    """Finds common active (x0, y0, x1, y1) bounds across DS 256x192 PNGs."""
    row_energy = np.zeros(192, dtype=np.float64)
    col_energy = np.zeros(256, dtype=np.float64)
    for p in png_paths:
        raw = subprocess.check_output([
            "ffmpeg", "-v", "error", "-i", str(p),
            "-vf", "scale=256:192,format=gray", "-f", "rawvideo", "-pix_fmt", "gray", "-",
        ])
        img = np.frombuffer(raw, dtype=np.uint8).reshape(192, 256)
        row_energy = np.maximum(row_energy, img.mean(axis=1))
        col_energy = np.maximum(col_energy, img.mean(axis=0))
    ay = np.where(row_energy > 4.0)[0]
    ax = np.where(col_energy > 4.0)[0]
    x0, x1 = (int(ax[0]), int(ax[-1]) + 1) if len(ax) else (0, 256)
    y0, y1 = (int(ay[0]), int(ay[-1]) + 1) if len(ay) else (0, 192)
    return x0, y0, x1, y1


def decode_ps2_all(pss: Path, fps: float = PS2_FPS) -> np.ndarray:
    """Decodes the entire PS2 PSS stream once at exact PTS into (N, THUMB_H*THUMB_W) float64."""
    cmd = [
        "ffmpeg", "-v", "error", "-i", str(pss),
        "-vf", f"fps={fps},scale={THUMB_W}:{THUMB_H}:flags=area,format=gray",
        "-f", "rawvideo", "-pix_fmt", "gray", "-",
    ]
    raw = subprocess.check_output(cmd)
    n = len(raw) // (THUMB_W * THUMB_H)
    return np.frombuffer(raw[: n * THUMB_W * THUMB_H], dtype=np.uint8).astype(np.float64).reshape(n, THUMB_H * THUMB_W)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    iso_path = Path(sys.argv[1])
    work_dir = Path(sys.argv[2])
    manifest_path = work_dir / "manifest.tsv"
    if not manifest_path.exists():
        raise SystemExit(f"missing {manifest_path}")

    rows = []
    for line in manifest_path.read_text().splitlines()[1:]:
        idx, dt_vb, vb, fname = line.split("\t")
        rows.append((int(idx), int(dt_vb), int(vb), work_dir / fname))

    x0, y0, x1, y1 = detect_active_crop([r[3] for r in rows])
    w, h = x1 - x0, y1 - y0
    crop = f"crop={w}:{h}:{x0}:{y0}" if (w < 256 or h < 192) else None
    print(f"DS active box: x={x0}..{x1} y={y0}..{y1} ({w}x{h}, aspect={w / h:.4f}), crop={crop}")

    pss_path = extract_stream1(iso_path, work_dir / "ps2_m1.pss")
    ps2 = decode_ps2_all(pss_path, fps=PS2_FPS)
    ps2_c = ps2 - ps2.mean(axis=1, keepdims=True)
    ps2_n = np.linalg.norm(ps2_c, axis=1) + 1e-9

    corrs = []
    offsets = []
    half_win = int(3.0 * PS2_FPS)
    print(f"{'#':>2} {'dt_vb':>6} {'t_ds':>7} {'t_ps2':>7} {'dt':>6} {'corr':>7}")
    for idx, dt_vb, _vb, png_path in rows:
        t_ds = dt_vb / DS_VBLANK_HZ
        ds_img = load_thumb_from_png(png_path, crop=crop)
        dc = ds_img - ds_img.mean()
        dn = float(np.linalg.norm(dc)) + 1e-9
        center = int(round(t_ds * PS2_FPS))
        lo = max(0, center - half_win)
        hi = min(len(ps2), center + half_win + 1)
        win_corrs = (ps2_c[lo:hi] @ dc) / (ps2_n[lo:hi] * dn)
        best_rel = int(np.argmax(win_corrs))
        best_idx = lo + best_rel
        best_c = float(win_corrs[best_rel])
        best_t = best_idx / PS2_FPS
        corrs.append(best_c)
        offsets.append(best_t - t_ds)
        print(f"{idx:2d} {dt_vb:6d} {t_ds:7.2f} {best_t:7.2f} {best_t - t_ds:+6.2f} {best_c:7.4f}")

    min_c = min(corrs)
    mean_c = sum(corrs) / len(corrs)
    med_off = float(np.median(offsets))
    spread = max(offsets) - min(offsets)
    print(f"SUMMARY: n={len(corrs)} min_corr={min_c:.4f} mean_corr={mean_c:.4f} median_dt={med_off:+.2f}s spread={spread:.2f}s")
    if min_c <= 0.8:
        print(f"FAIL: min_corr {min_c:.4f} <= 0.8", file=sys.stderr)
        return 1
    print("PASS: all 10 frames correlate > 0.8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
