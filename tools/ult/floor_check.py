#!/usr/bin/env python3
"""Visual against collision (docs/ULTIMATE-IMPORT.md, У4.7): the floor of the PS2 model under the DS hero's feet.

    floor_check.py EXPORT_DIR ROUTE.tsv [--out REPORT.tsv] [--limit 0.3]

ROUTE.tsv: `map  x  y  z` (the hero's place in 1/4096, as `where` gives it; the DS game put him there by its own
collision). The PS2 scene model of the map (`data/ult/areas.toml`: `ps2`, `shift`) is taken at rest in scene units
and moved by `shift` into the DS area's space (= the DS world: the walk's `nativecam::shift` is the same number).
Under each point the PS2 triangles that hold it seen from above and face up (|normal y| > 0.5) give heights; the
one nearest the hero's y is the floor he stands on in the PS2 picture. The gap is |that - y| in DS units (a tenth of
a PS2 scene unit ×10: 1 DS unit = 10 PS2 zone units, 0.3 DS = 3 cm if a zone unit is a centimetre). A point with
no PS2 floor under it is counted apart (`none`). Per map: points, share within `--limit`, the 95th percentile,
the verdict (`ok` when 95 % are within the limit). Reads only.
"""
import argparse
import json
import math
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(__file__))
from align_area import rot  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def areas():
    """map -> (ps2 id, shift, status) from data/ult/areas.toml."""
    s = open(os.path.join(ROOT, 'data/ult/areas.toml')).read()
    out = {}
    for b in s.split('[[area]]')[1:]:
        f = re.search(r'file = "Model/Area/A(\d+)/', b)
        p = re.search(r'ps2 = "(\w+)"', b)
        sh = re.search(r'shift = \[([^\]]*)\]', b)
        st = re.search(r'status = "([\w-]+)"', b)
        if f and p and sh:
            out[int(f.group(1))] = (p.group(1), [float(x) for x in sh.group(1).split(',')], st.group(1) if st else '-')
    return out


def triangles(export, mid):
    """The PS2 model's triangles at rest, in scene units."""
    j = json.load(open(f'{export}/models/{mid}.json'))
    raw = open(f'{export}/models/{mid}.vtx.bin', 'rb').read()
    worlds = []
    for o in j['objects']:
        ws = {}

        def world(i, joints=o['joints'], ws=ws):
            if i in ws:
                return ws[i]
            k = joints[i]['init_key']
            r, t = rot(k[3:6]), k[0:3]
            p = joints[i]['parent']
            if p is not None and p >= 0:
                pr, pt = world(p)
                r2 = [[sum(pr[a][c] * r[c][b] for c in range(3)) for b in range(3)] for a in range(3)]
                t = [sum(pr[a][c] * t[c] for c in range(3)) + pt[a] for a in range(3)]
                r = r2
            ws[i] = (r, t)
            return ws[i]
        worlds.append([world(i) for i in range(len(o['joints']))])
    k = j['scene_scale']
    tris = []
    for s in j['series']:
        ws = worlds[s['object']]
        pts = []
        for i in range(s['first_vertex'], s['first_vertex'] + s['count']):
            x, y, z = struct.unpack_from('<3f', raw, 40 * i)
            slot = raw[40 * i + 36]
            bone = s['bones'][slot] if slot < len(s['bones']) else s['bones'][0]
            r, t = ws[bone] if bone < len(ws) else ws[0]
            pts.append(tuple((r[a][0] * x + r[a][1] * y + r[a][2] * z + t[a]) * k for a in range(3)))
        n = len(pts)
        if s['prim_type'] == 'strip':
            idx = [(i, i + 1, i + 2) for i in range(n - 2)]
        elif s['prim_type'] == 'list':
            idx = [(i, i + 1, i + 2) for i in range(0, n - 2, 3)]
        else:
            idx = []
        for a, b, c in idx:
            tris.append((pts[a], pts[b], pts[c]))
    return tris


class Floor:
    """The up-facing triangles in a grid of cells over x, z."""

    def __init__(self, tris, shift, cell=2.0):
        self.cell, self.grid = cell, {}
        for t in tris:
            p = [tuple(v[i] + shift[i] for i in range(3)) for v in t]
            e1 = [p[1][i] - p[0][i] for i in range(3)]
            e2 = [p[2][i] - p[0][i] for i in range(3)]
            nx, ny, nz = e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]
            ln = math.sqrt(nx * nx + ny * ny + nz * nz)
            if ln == 0 or abs(ny) / ln < 0.5:
                continue
            xs, zs = [v[0] for v in p], [v[2] for v in p]
            for gx in range(int(math.floor(min(xs) / cell)), int(math.floor(max(xs) / cell)) + 1):
                for gz in range(int(math.floor(min(zs) / cell)), int(math.floor(max(zs) / cell)) + 1):
                    self.grid.setdefault((gx, gz), []).append(p)

    def heights(self, x, z):
        out = []
        for p in self.grid.get((int(math.floor(x / self.cell)), int(math.floor(z / self.cell))), ()):
            (x0, y0, z0), (x1, y1, z1), (x2, y2, z2) = p
            d = (z1 - z2) * (x0 - x2) + (x2 - x1) * (z0 - z2)
            if d == 0:
                continue
            a = ((z1 - z2) * (x - x2) + (x2 - x1) * (z - z2)) / d
            b = ((z2 - z0) * (x - x2) + (x0 - x2) * (z - z2)) / d
            c = 1 - a - b
            if min(a, b, c) < -1e-6:
                continue
            out.append(a * y0 + b * y1 + c * y2)
        return out


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument('export')
    ap.add_argument('route')
    ap.add_argument('--out')
    ap.add_argument('--limit', type=float, default=0.3)
    ap.add_argument('--starts', metavar='ROM', help='ROUTE is not read: print `map x y z` (1/4096) per swap map, the middle of the biggest floor triangle of the DS area model at its commonest floor height')
    a = ap.parse_args(argv)
    known = areas()
    if a.starts:
        sys.path.insert(0, os.path.join(ROOT, 'tools', 'ds'))
        sys.path.insert(0, os.path.join(ROOT, 'tools'))
        from ndskit import rom as ndsrom
        import nsbmd
        rom = ndsrom.Rom(open(a.starts, 'rb').read())
        want = {m for m, v in known.items() if v[2] == 'swap'}
        for path, b in nsbmd.rom_models(rom):
            hit = re.search(r'Area/A(\d+)/A\1_00\.nsbmd', path)
            m = int(hit.group(1)) if hit and int(hit.group(1)) in want else None
            if m is None:
                continue
            md = nsbmd.parse(b)[0]
            tris = []
            for d in md.draws:
                w = md.nodes[d['node']]['world']
                sh = md.shapes[d['shape']]
                for _, t in nsbmd.triangles(b, sh['dl'][0], sh['dl'][1], md.pos_scale):
                    tris.append([nsbmd.apply(w, v) for v in t])
            fl = Floor(tris, [0, 0, 0])
            ups = {id(p): p for ps in fl.grid.values() for p in ps}.values()
            area = lambda p: abs((p[1][0] - p[0][0]) * (p[2][2] - p[0][2]) - (p[2][0] - p[0][0]) * (p[1][2] - p[0][2])) / 2
            band = {}
            for p in ups:
                k = round(sum(v[1] for v in p) / 3)
                band[k] = band.get(k, 0) + area(p)
            if not band:
                continue
            y0 = max(band, key=band.get)
            best = max((p for p in ups if round(sum(v[1] for v in p) / 3) == y0), key=area)
            c = [sum(v[i] for v in best) / 3 for i in range(3)]
            print(m, *(round(v * 4096) for v in c), flush=True)
        return
    by_map = {}
    for line in open(a.route):
        w = line.split()
        # 0 0 0 is a script's 'stay where he is', not a place
        if len(w) == 4 and w[0].isdigit() and w[1:] != ['0', '0', '0']:
            by_map.setdefault(int(w[0]), []).append(tuple(int(v) / 4096 for v in w[1:]))
    rows = ['map\tps2\tstatus\tpoints\tnone\twithin\tp95\tmax\tverdict']
    for m in sorted(by_map):
        if m not in known:
            rows.append(f'{m}\t-\t-\t{len(by_map[m])}\t-\t-\t-\t-\tno-ps2')
            continue
        mid, shift, status = known[m]
        fl = Floor(triangles(a.export, mid), shift)
        gaps, none = [], 0
        for x, y, z in sorted(set(by_map[m])):
            hs = fl.heights(x, z)
            if not hs:
                none += 1
                continue
            gaps.append(min(abs(h - y) for h in hs))
        gaps.sort()
        if not gaps:
            rows.append(f'{m}\t{mid}\t{status}\t{len(set(by_map[m]))}\t{none}\t-\t-\t-\tno-floor')
            continue
        within = sum(g <= a.limit for g in gaps) / len(gaps)
        p95 = gaps[min(len(gaps) - 1, int(0.95 * len(gaps)))]
        rows.append(f'{m}\t{mid}\t{status}\t{len(gaps) + none}\t{none}\t{within:.3f}\t{p95:.3f}\t{gaps[-1]:.3f}\t'
                    + ('ok' if within >= 0.95 else 'gap'))
    text = '\n'.join(rows) + '\n'
    if a.out:
        open(a.out, 'w').write(text)
    print(text, end='')


if __name__ == '__main__':
    main(sys.argv[1:])
