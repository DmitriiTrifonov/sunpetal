#!/usr/bin/env python3
"""K-119: the walk's radar map (lower screen, 8е.1 № 3) for the 2D pack, 4x.

    python3 tools/ps2/radar_pack.py --dump DIR --out build/2d-pack-case [--method upscayl]

DIR is a `dump2d` folder of the walk's lower screen (sunpetal-debug REPL, e.g. --goto C02_01 --autoplay, `dump2d DIR`).
The layers' keys are the same on every map and chapter (checked on C02_01 walking and C07_01):
  bg11_5029d7f9eb6d8993  the island map, frame and "The Lospass" -> enlarged (tools/ps2/upscale.py)
  bg10_dc27215579e6a2e5  the ring: a circle at (128, 96), radii 80..84, #FBFBFB -> drawn again as a smooth ring
There is no PS2 counterpart (docs/PS2-RECON.md). The pictures are the game's, so they stay out of git.
"""
import argparse, os, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import upscale

MAP = 'bg11_5029d7f9eb6d8993.png'
RING = 'bg10_dc27215579e6a2e5.png'


def ring(path, k):
    s = 4 * k  # drawn 4x larger again, then reduced: smooth edges
    c, r, w = (128 * s, 96 * s), 82 * s, 4 * s
    subprocess.run(['magick', '-size', f'{256 * s}x{192 * s}', 'xc:none', '-fill', 'none', '-stroke', '#FBFBFB',
                    '-strokewidth', str(w), '-draw', f'circle {c[0]},{c[1]} {c[0]},{c[1] + r}',
                    '-resize', f'{256 * k}x{192 * k}', '-depth', '8', 'PNG32:' + path], check=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--dump', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--method', default='upscayl')
    ap.add_argument('--factor', type=int, default=4)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    png = open(os.path.join(a.dump, MAP), 'rb').read()
    with tempfile.TemporaryDirectory() as tmp:
        open(os.path.join(a.out, MAP), 'wb').write(upscale.enlarge(png, a.method, a.factor, 'magick', tmp, 'never'))
    ring(os.path.join(a.out, RING), a.factor)
    print(MAP, RING)


if __name__ == '__main__':
    main()
