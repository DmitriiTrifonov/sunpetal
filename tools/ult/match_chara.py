#!/usr/bin/env python3
"""Сопоставление персонажей DS (`Model/Chara/Cnnn.nsbmd.z`) ↔ PS2 (`scenes/*.json` `chara`, У5.1).

    build/venv/bin/python tools/ult/match_chara.py ROM.nds EXPORT_DIR [--scenario data/ult/scenario.toml] [--out data/ult/chara.toml]

Источники сигналов:
  1. Совместная встречаемость по главам (`scenario.toml`: DS `Cnn` ↔ PS2 `OP`/`R01..R19`),
     по тегам `SETCHARPOS*`, `SETMOTION`, `SETDIRECTION`, `WALKTO`, `SETFACE2`, `ROTHEAD`, `WINK`, `SETEQUIP`.
  2. Сходство текстур `TEX0` (DS) ↔ `materials[].texture` (PS2), включая вертикальный переворот V.
  3. Пропорции скелета: класс (`humanoid` / `quadruped` / `prop`), число костей и высота позы покоя.

Выход — TOML только с id, путями файлов, числами и хэшами (без имён персонажей и текстов).
"""
import argparse
import glob
import json
import math
import os
import re
import sys
import tomllib
from collections import defaultdict

try:
    import numpy as np
except ImportError:  # pragma: no cover
    np = None

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, '..'))
sys.path.insert(0, os.path.join(_HERE, '..', 'ds'))
sys.path.insert(0, os.path.join(_HERE, '..', 'ps2'))

from ndskit import lz, rom as ndsrom  # noqa: E402
import lf  # noqa: E402
import nitro  # noqa: E402
import nsbmd  # noqa: E402

SCRIPT_CHAR_PAT = re.compile(
    r'<(SETCHARPOS[23]?|SETMOTION|SETDIRECTION|WALKTO|SETFACE2|ROTHEAD|WINK|SETEQUIP)>\s*([^<]+)</',
    re.S,
)
CHAPTER_PAT = re.compile(r'Chapter/Pack/(C\d\d)/')


def classify_kind(bones: int, height: float) -> str:
    """Грубый класс скелета по числу костей и высоте в единицах мира (DS и PS2 в масштабе 1:1)."""
    if bones >= 10:
        return 'humanoid' if height >= 10.0 else 'quadruped'
    return 'prop'


def resize64(arr):
    """Приводит RGBA-массив (H, W, 4) float32 к 64×64 для сравнения текстур."""
    h, w, _ = arr.shape
    if (h, w) == (64, 64):
        return arr
    if h % 64 == 0 and w % 64 == 0:
        return arr.reshape(64, h // 64, 64, w // 64, 4).mean(axis=(1, 3))
    yi = (np.arange(64) * h) // 64
    xi = (np.arange(64) * w) // 64
    return arr[np.ix_(yi, xi)]


def tex_mae_pair(ds_texs, ps2_texs) -> float:
    """Минимальная MAE по RGB (0..255) среди всех пар текстур DS×PS2 (прямо и с переворотом по V)."""
    if not ds_texs or not ps2_texs:
        return 255.0
    best = 255.0
    for da in ds_texs:
        mask = da[:, :, 3] > 128
        if int(mask.sum()) < 16:
            mask = np.ones((64, 64), dtype=bool)
        d_rgb = da[mask, :3]
        for pa in ps2_texs:
            e1 = float(np.abs(d_rgb - pa[mask, :3]).mean())
            e2 = float(np.abs(d_rgb - pa[::-1][mask, :3]).mean())
            e = e1 if e1 < e2 else e2
            if e < best:
                best = e
    return best


def score_candidate(
    ds_kind: str,
    ds_height: float,
    ds_chapters: set[str],
    ps2_kind: str,
    ps2_height: float,
    ps2_chapters: set[str],
    tex_mae: float,
) -> tuple[float, float, int]:
    """Считает (cost, jaccard, overlap): меньше cost — лучше пара."""
    inter = len(ds_chapters & ps2_chapters)
    union = len(ds_chapters | ps2_chapters)
    jacc = (inter / union) if union else 0.0

    # Штраф за несовпадение типа скелета (гуманоид <-> проп / четвероногий)
    kind_pen = 0.0
    if ds_kind != ps2_kind:
        if {ds_kind, ps2_kind} == {'humanoid', 'quadruped'}:
            kind_pen = 50.0
        elif ds_kind == 'humanoid' and ps2_kind == 'prop':
            kind_pen = 40.0
        else:
            # DS-модель без костей (напр. C016 nobone) может соответствовать гуманоиду PS2
            kind_pen = 12.0

    # Штраф за сильное расхождение высоты (в норме у гуманоидов skel_h ~ 0.88 * mesh_h)
    h_pen = 0.0
    if ds_height > 0.5 and ps2_height > 0.5:
        ratio = max(ds_height, ps2_height) / min(ds_height, ps2_height)
        if ratio > 2.5:
            h_pen = min(40.0, 15.0 * math.log2(ratio / 2.0))

    cost = tex_mae - 35.0 * jacc + kind_pen + h_pen
    return cost, jacc, inter


def classify_match(
    ds_chapters: set[str],
    ds_kind: str,
    ps2_kind: str,
    tex_mae: float,
    jacc: float,
    overlap: int,
    margin: float,
) -> tuple[str, str]:
    """Возвращает (status, confidence): ('swap', 'high'|'medium') или ('ds-only', 'none')."""
    if not ds_chapters:
        # Не используется в скриптах (напр. C093..C099 сменные скины DS или C072..C074)
        if tex_mae <= 18.0 and ds_kind == ps2_kind and margin >= 5.0:
            return 'swap', 'medium'
        return 'ds-only', 'none'

    if overlap == 0:
        # Нет общих глав — допускаем только почти точное совпадение текстуры и типа (напр. варианты C075/C076/C068)
        if tex_mae <= 12.0 and ds_kind == ps2_kind:
            return 'swap', 'medium'
        return 'ds-only', 'none'

    # Есть общие главы
    if ds_kind == ps2_kind:
        if (tex_mae <= 38.0 and jacc >= 0.50) or (tex_mae <= 18.0 and overlap >= 1) or (jacc >= 0.85 and margin >= 8.0):
            return 'swap', 'high'
        if (tex_mae <= 55.0 and jacc >= 0.50) or (jacc >= 0.75 and tex_mae <= 75.0):
            return 'swap', 'medium'
    else:
        # Разные классы (напр. C016 nobone в DS vs гуманоид в PS2, или проп-версия)
        if tex_mae <= 12.0 and jacc >= 0.50:
            return 'swap', 'medium'
        if jacc >= 0.99 and tex_mae <= 50.0 and margin >= 5.0:
            return 'swap', 'medium'

    return 'ds-only', 'none'


def load_scenario_map(path: str) -> dict[str, str]:
    """Читает `data/ult/scenario.toml` -> {ps2_scene: ds_chapter}."""
    with open(path, 'rb') as f:
        data = tomllib.load(f)
    return {s['ps2']: s['ds'] for s in data.get('scenario', []) if 'ps2' in s and 'ds' in s}


def scan_ds_chapters(rom: ndsrom.Rom) -> dict[int, set[str]]:
    """Сканирует скрипты `Chapter/Pack/Cnn/*.txt.z` и собирает главы по `ds_id` персонажа."""
    chapters: dict[int, set[str]] = defaultdict(set)
    for fid, path in sorted(rom.names.items()):
        if not path.endswith('.txt.z'):
            continue
        m_ch = CHAPTER_PAT.search(path)
        if not m_ch:
            continue
        ch = m_ch.group(1)
        text = lz.decompress(rom.file(fid)).decode('utf-16le', errors='ignore')
        clean = '\n'.join(line.split('//', 1)[0] for line in text.splitlines())
        for m in SCRIPT_CHAR_PAT.finditer(clean):
            parts = m.group(2).split()
            if parts and parts[0].lstrip('-').isdigit():
                cid = int(parts[0])
                if cid == 0:
                    cid = 1
                if cid > 0:
                    chapters[cid].add(ch)
    return chapters


def decode_ds_textures(b: bytes):
    pos = b.find(b'TEX0')
    if pos < 0:
        return []
    t0 = nitro.parse_tex0(b, pos)
    pals = {name: p for name, p in t0.palettes}
    out = []
    for t in t0.textures:
        pal = pals.get(t.name) or pals.get(t.name + '_pl') or (t0.palettes[0][1] if t0.palettes else b'')
        rgba = nitro.decode(t, pal)
        arr = np.frombuffer(rgba, dtype=np.uint8).reshape(t.h, t.w, 4).astype(np.float32)
        out.append(resize64(arr))
    return out


def load_ds_charas(rom: ndsrom.Rom, ds_chapters: dict[int, set[str]]) -> list[dict]:
    out = []
    for path, b in sorted(nsbmd.rom_models(rom)):
        if not path.startswith('Model/Chara/'):
            continue
        base = os.path.basename(path).split('.')[0]
        if not (base.startswith('C') and base[1:].isdigit()):
            continue
        cid = int(base[1:])
        m = nsbmd.parse(b)[0]
        ys = [n['world'][3][1] for n in m.nodes if n.get('world')]
        skel_h = (max(ys) - min(ys)) if ys else 0.0
        out.append(
            {
                'ds_id': cid,
                'ds_file': path,
                'ds_size': len(b),
                'ds_nodes': len(m.nodes),
                'ds_skel_height': round(skel_h, 3),
                'ds_kind': classify_kind(len(m.nodes), skel_h),
                'ds_chapters': ds_chapters.get(cid, set()),
                'textures': decode_ds_textures(b),
            }
        )
    out.sort(key=lambda r: r['ds_id'])
    return out


def load_ps2_charas(export_dir: str, ps2_to_ds_ch: dict[str, str]) -> dict[str, dict]:
    by_gig: dict[str, dict] = {}
    for p in sorted(glob.glob(os.path.join(export_dir, 'scenes', '*.json'))):
        with open(p) as f:
            sc = json.load(f)
        sname = sc['scene']
        for ch in sc.get('chara', []):
            gig = ch.get('models', {}).get('GIG', '')
            if not gig:
                continue
            ent = by_gig.setdefault(
                gig,
                {
                    'gig': gig,
                    'ps2_scenes': set(),
                    'ds_chapters': set(),
                    'name_ids': set(),
                    'r01_indices': [],
                    'r01_records': [],
                },
            )
            ent['ps2_scenes'].add(sname)
            if sname in ps2_to_ds_ch:
                ent['ds_chapters'].add(ps2_to_ds_ch[sname])
            nid = ch.get('name_id')
            if nid is not None and nid != 65535:
                ent['name_ids'].add(int(nid))
            if sname == 'R01':
                ent['r01_indices'].append(int(ch['index']))
                ent['r01_records'].append(int(ch['record']))

    for gig, ent in sorted(by_gig.items()):
        with open(os.path.join(export_dir, 'models', gig + '.json')) as f:
            mj = json.load(f)
        seen = set()
        texs = []
        for mat in mj.get('materials', []):
            tid = mat.get('texture')
            if not tid or tid in seen:
                continue
            seen.add(tid)
            tp = os.path.join(export_dir, 'textures', tid + '.png')
            if os.path.exists(tp):
                w, h, rgba = lf.read_png(tp)
                arr = np.frombuffer(rgba, dtype=np.uint8).reshape(h, w, 4).astype(np.float32)
                texs.append(resize64(arr))
        joints = sum(len(o.get('joints', [])) for o in mj.get('objects', []))
        bb = mj.get('bbox') or {'min': [0, 0, 0], 'max': [0, 0, 0]}
        height = float(bb['max'][1] - bb['min'][1])
        ent['joints'] = joints
        ent['height'] = round(height, 3)
        ent['kind'] = classify_kind(joints, height)
        ent['textures'] = texs
    return by_gig


def match_all(ds_charas: list[dict], ps2_charas: dict[str, dict]) -> list[dict]:
    results = []
    for ds in ds_charas:
        scored = []
        for gig, ps2 in sorted(ps2_charas.items()):
            mae = tex_mae_pair(ds['textures'], ps2['textures'])
            cost, jacc, overlap = score_candidate(
                ds['ds_kind'],
                ds['ds_skel_height'],
                ds['ds_chapters'],
                ps2['kind'],
                ps2['height'],
                ps2['ds_chapters'],
                mae,
            )
            scored.append((cost, mae, jacc, overlap, gig))
        scored.sort(key=lambda x: (x[0], x[4]))
        best = scored[0]
        second = scored[1] if len(scored) > 1 else (999.0, 255.0, 0.0, 0, '')
        margin = second[0] - best[0]
        ps2_best = ps2_charas[best[4]]
        status, conf = classify_match(
            ds['ds_chapters'],
            ds['ds_kind'],
            ps2_best['kind'],
            best[1],
            best[2],
            best[3],
            margin,
        )
        row = {
            'ds_id': ds['ds_id'],
            'ds_file': ds['ds_file'],
            'ds_size': ds['ds_size'],
            'ds_nodes': ds['ds_nodes'],
            'ds_skel_height': ds['ds_skel_height'],
            'ds_kind': ds['ds_kind'],
            'ds_chapters': sorted(ds['ds_chapters']),
            'in_c01': 'C01' in ds['ds_chapters'],
            'status': status,
            'confidence': conf,
            'tex_mae': round(best[1], 2),
            'chapter_jaccard': round(best[2], 3),
            'chapter_overlap': best[3],
            'margin': round(margin, 2),
        }
        if status == 'swap':
            row['ps2_gig'] = best[4]
            row['ps2_name_ids'] = sorted(ps2_best['name_ids'])
            row['ps2_joints'] = ps2_best['joints']
            row['ps2_height'] = ps2_best['height']
            row['ps2_kind'] = ps2_best['kind']
            row['ps2_scenes'] = sorted(ps2_best['ps2_scenes'])
            if ps2_best['r01_indices']:
                row['r01_index'] = ps2_best['r01_indices'][0]
                row['r01_record'] = ps2_best['r01_records'][0]
        else:
            row['best_candidate'] = best[4]
        results.append(row)
    return results


def _toml_str(s: str) -> str:
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'


def _toml_list(xs) -> str:
    items = [_toml_str(x) if isinstance(x, str) else str(x) for x in xs]
    return '[' + ', '.join(items) + ']'


def render_toml(rows: list[dict]) -> str:
    swap = [r for r in rows if r['status'] == 'swap']
    high = [r for r in swap if r['confidence'] == 'high']
    med = [r for r in swap if r['confidence'] == 'medium']
    ds_only = [r for r in rows if r['status'] == 'ds-only']
    c01 = [r for r in rows if r['in_c01']]
    c01_swap = [r for r in c01 if r['status'] == 'swap']
    c01_gigs = {r['ps2_gig'] for r in c01_swap}

    lines = [
        '# Пары персонажей DS <-> PS2 (У5.1, tools/ult/match_chara.py; руками не править).',
        '# Только id, пути файлов, числа и хэши (без имён персонажей и текстов).',
        'version = 1',
        '',
        '[summary]',
        f'ds_total = {len(rows)}',
        f'swap_total = {len(swap)}',
        f'swap_high = {len(high)}',
        f'swap_medium = {len(med)}',
        f'ds_only = {len(ds_only)}',
        f'c01_total = {len(c01)}',
        f'c01_paired = {len(c01_swap)}',
        f'c01_unique_ps2 = {len(c01_gigs)}',
        '',
    ]
    for r in rows:
        lines.append('[[chara]]')
        lines.append(f'ds_id = {r["ds_id"]}')
        lines.append(f'ds_file = {_toml_str(r["ds_file"])}')
        lines.append(f'ds_size = {r["ds_size"]}')
        lines.append(f'ds_nodes = {r["ds_nodes"]}')
        lines.append(f'ds_skel_height = {r["ds_skel_height"]}')
        lines.append(f'ds_kind = {_toml_str(r["ds_kind"])}')
        lines.append(f'ds_chapters = {_toml_list(r["ds_chapters"])}')
        lines.append(f'status = {_toml_str(r["status"])}')
        lines.append(f'confidence = {_toml_str(r["confidence"])}')
        if r['status'] == 'swap':
            lines.append(f'ps2_gig = {_toml_str(r["ps2_gig"])}')
            lines.append(f'ps2_name_ids = {_toml_list(r["ps2_name_ids"])}')
            lines.append(f'ps2_joints = {r["ps2_joints"]}')
            lines.append(f'ps2_height = {r["ps2_height"]}')
            lines.append(f'ps2_kind = {_toml_str(r["ps2_kind"])}')
            lines.append(f'ps2_scenes = {_toml_list(r["ps2_scenes"])}')
            if 'r01_index' in r:
                lines.append(f'r01_index = {r["r01_index"]}')
                lines.append(f'r01_record = {r["r01_record"]}')
        else:
            lines.append(f'best_candidate = {_toml_str(r["best_candidate"])}')
        lines.append(f'tex_mae = {r["tex_mae"]}')
        lines.append(f'chapter_jaccard = {r["chapter_jaccard"]}')
        lines.append(f'chapter_overlap = {r["chapter_overlap"]}')
        lines.append(f'margin = {r["margin"]}')
        lines.append('')
    return '\n'.join(lines)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description='Match DS Model/Chara models against PS2 Chara GIG models (У5.1).')
    ap.add_argument('rom', help='Path to DS ROM (.nds)')
    ap.add_argument('export_dir', help='Path to sunpetal-ee out/export/v1')
    ap.add_argument('--scenario', default='data/ult/scenario.toml', help='Path to scenario.toml')
    ap.add_argument('--out', default='data/ult/chara.toml', help='Output TOML path')
    args = ap.parse_args(argv)

    if np is None:
        raise SystemExit('numpy is required (run via build/venv/bin/python)')

    ps2_to_ds_ch = load_scenario_map(args.scenario)
    rom = ndsrom.Rom(open(args.rom, 'rb').read())
    ds_chapters = scan_ds_chapters(rom)
    ds_charas = load_ds_charas(rom, ds_chapters)
    ps2_charas = load_ps2_charas(args.export_dir, ps2_to_ds_ch)
    rows = match_all(ds_charas, ps2_charas)
    toml_text = render_toml(rows)

    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, 'w', encoding='utf-8') as f:
        f.write(toml_text)

    swap = [r for r in rows if r['status'] == 'swap']
    high = [r for r in swap if r['confidence'] == 'high']
    med = [r for r in swap if r['confidence'] == 'medium']
    c01 = [r for r in rows if r['in_c01']]
    c01_swap = [r for r in c01 if r['status'] == 'swap']
    print(
        f'wrote {args.out}: ds_total={len(rows)} swap={len(swap)} (high={len(high)}, med={len(med)}) '
        f'ds_only={len(rows) - len(swap)} | C01={len(c01_swap)}/{len(c01)} paired'
    )
    for r in c01:
        print(
            f'  C01 C{r["ds_id"]:03d} ({r["ds_kind"]:9s}, n={r["ds_nodes"]:2d}, h={r["ds_skel_height"]:5.2f}) -> '
            f'{r["status"]:7s} {r.get("ps2_gig", "-"):10s} (r01_idx={r.get("r01_index", "-")}, '
            f'j={r.get("ps2_joints", "-")}, h={r.get("ps2_height", "-")}, MAE={r["tex_mae"]:5.2f}, J={r["chapter_jaccard"]:.2f})'
        )
    return 0


if __name__ == '__main__':
    sys.exit(main())
