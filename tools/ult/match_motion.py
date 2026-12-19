#!/usr/bin/env python3
"""Сопоставление анимаций DS (`Model/Motion/Mccnn.nsbca*`) ↔ PS2 (`MotionID` / `GIM`, У5.3).

    build/venv/bin/python tools/ult/match_motion.py ROM.nds EXPORT_DIR [--chara data/ult/chara.toml] [--bones data/ult/bones.toml] [--scenario data/ult/scenario.toml] [--out data/ult/motions.toml]

Метод:
  1. Для каждого гуманоидного движения DS (`Mccnn`, 21+ узлов, `cc` = `ds_id` персонажа) считаем
     последовательность из K=16 кадров единичных 3D-векторов 10 анатомических сегментов тела
     (таз->спина, спина->голова, плечи/предплечья, бёдра/голени) через `nsbca.world_matrices`.
  2. Для каждого гуманоидного движения PS2 (`njoints >= 15`, содержит 15 опорных `StandardJointNo`)
     считаем те же 10 векторов сегментов на эталонном скелете (`c067931e66`) через `T·Ry·Rz·Rx`.
  3. Комбинируем:
     - косинусное сходство позы (`cos_pose`),
     - косинусное сходство динамики (`cos_dyn`, центрированной по времени),
     - согласованность длины кадров (60↔30 fps: `p_fr ≈ 2*d_fr - 1` или 1:1),
     - скриптовый бонус: `MotionID` играется на парном персонаже PS2 (`chara.toml`, `scenes/*.json` + `events/*.jsonl` метод `10` = `MotionPlayback`) и в общей главе (`scenario.toml`).

КТ (авто) и ворота У5.3: доля движений главы 1 (`C01`) с уверенной парой >= 70 %.
"""
import argparse
import glob
import json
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
sys.path.insert(0, _HERE)

from ndskit import lz, rom as ndsrom  # noqa: E402
import match_bones as mb  # noqa: E402
import nsbca  # noqa: E402
import nsbmd  # noqa: E402

LIMBS = (
    (0, 1),   # pelvis -> spine
    (1, 2),   # spine -> head
    (7, 8),   # L upper arm -> L forearm
    (8, 9),   # L forearm -> L hand
    (3, 4),   # R upper arm -> R forearm
    (4, 5),   # R forearm -> R hand
    (14, 15), # L thigh -> L calf
    (15, 16), # L calf -> L foot
    (11, 12), # R thigh -> R calf
    (12, 13), # R calf -> R foot
)

SETMOTION_PAT = re.compile(r'<SETMOTION>\s*([^<]+)</SETMOTION>', re.S)
CHAPTER_PAT = re.compile(r'Chapter/Pack/(C\d\d)/')


def score_motion_pair(
    dseq,
    pseq,
    d_fr: int,
    p_fr: int,
    same_chara: bool,
    shared_chapter: bool,
) -> tuple[float, float, float, bool]:
    """Считает (total_score, cos_pose, cos_dyn, len_match) для пары DS↔PS2 движений."""
    cos_pose = float((dseq * pseq).sum(axis=-1).mean())
    dd = dseq - dseq.mean(axis=0, keepdims=True)
    pd = pseq - pseq.mean(axis=0, keepdims=True)
    dn = float(np.linalg.norm(dd))
    pn = float(np.linalg.norm(pd))
    cos_dyn = float((dd * pd).sum() / (dn * pn)) if (dn > 0.10 and pn > 0.10) else 0.0

    r2 = abs(p_fr - (2 * d_fr - 1)) / max(10.0, float(p_fr))
    r1 = abs(p_fr - d_fr) / max(10.0, float(p_fr))
    len_match = min(r1, r2) < 0.10

    score = cos_pose + 0.35 * cos_dyn
    if len_match:
        score += 0.04
    if same_chara:
        score += 0.12
    if shared_chapter:
        score += 0.06
    return score, cos_pose, cos_dyn, len_match


def classify_motion_match(
    cos_pose: float,
    cos_dyn: float,
    same_chara: bool,
    shared_chapter: bool,
    len_match: bool,
    d_fr: int,
) -> tuple[str, str]:
    """Возвращает (status, confidence): ('swap', 'high'|'medium') или ('ds-only', 'none')."""
    # Короткие статичные/стойки (d_fr <= 4 или почти без динамики)
    if cos_pose >= 0.94 and (cos_dyn >= 0.55 or (same_chara and shared_chapter) or (d_fr <= 4 and same_chara)):
        return 'swap', 'high'
    if cos_pose >= 0.82 and cos_dyn >= 0.65:
        return 'swap', 'high'
    if cos_pose >= 0.88 and (cos_dyn >= 0.35 or same_chara or (shared_chapter and len_match)):
        return 'swap', 'medium'
    if cos_pose >= 0.80 and cos_dyn >= 0.45 and (same_chara or shared_chapter or len_match):
        return 'swap', 'medium'
    return 'ds-only', 'none'


def ds_limb_seq(model, raw: bytes, anim: dict, std_to_ds: dict[int, int], K: int = 16):
    nfr = max(1, anim['frames'])
    seq = np.zeros((K, len(LIMBS), 3), dtype=np.float32)
    for k in range(K):
        fr = (k * (nfr - 1)) / max(1, K - 1) if nfr > 1 else 0.0
        wm = nsbca.world_matrices(model, raw, anim, fr, lerp=True)
        for li, (s0, s1) in enumerate(LIMBS):
            p0 = np.array(wm[std_to_ds[s0]][3], dtype=np.float32)
            p1 = np.array(wm[std_to_ds[s1]][3], dtype=np.float32)
            v = p1 - p0
            n = float(np.linalg.norm(v))
            if n > 1e-5:
                seq[k, li] = v / n
    return seq


def _sample_gim_key(keys, fr: float):
    if not keys:
        return None, None
    if len(keys) == 1 or fr <= keys[0]['frame']:
        return keys[0].get('pos'), keys[0].get('rot')
    if fr >= keys[-1]['frame']:
        return keys[-1].get('pos'), keys[-1].get('rot')
    lo, hi = 0, len(keys) - 1
    while lo + 1 < hi:
        mid = (lo + hi) // 2
        if keys[mid]['frame'] <= fr:
            lo = mid
        else:
            hi = mid
    k0, k1 = keys[lo], keys[hi]
    a = (fr - k0['frame']) / max(1e-6, k1['frame'] - k0['frame'])
    p0, p1 = k0.get('pos'), k1.get('pos')
    pos = [p0[i] + a * (p1[i] - p0[i]) for i in range(3)] if (p0 and p1) else p0
    r0, r1 = k0.get('rot'), k1.get('rot')
    rot = [r0[i] + a * (r1[i] - r0[i]) for i in range(3)] if (r0 and r1) else r0
    return pos, rot


def ps2_limb_seq(gig_joints: list[dict], mot_json: dict, par: dict[int, int], std_to_gj: dict[int, int], K: int = 16):
    stp = mot_json['stp_table']
    mjoints = mot_json['joints']
    nfr = max(1, mot_json['range'])
    gj_keys = {}
    for gi, j in enumerate(gig_joints):
        std = int(j['std'])
        if std < len(stp) and stp[std] < len(mjoints):
            gj_keys[gi] = mjoints[stp[std]]['keys']

    seq = np.zeros((K, len(LIMBS), 3), dtype=np.float32)
    for k in range(K):
        fr = (k * (nfr - 1)) / max(1, K - 1) if nfr > 1 else 0.0
        wmat = {}

        def get_w(i: int):
            if i in wmat:
                return wmat[i]
            ik = gig_joints[i]['init_key']
            pos, rot = _sample_gim_key(gj_keys.get(i), fr)
            tx, ty, tz = pos if pos is not None else ik[:3]
            rx, ry, rz = rot if rot is not None else ik[3:]
            M = np.eye(4)
            M[:3, :3] = mb.rot_ry_rz_rx(rx, ry, rz)
            M[:3, 3] = [tx, ty, tz]
            p = par.get(i, -1)
            if p >= 0:
                M = get_w(p) @ M
            wmat[i] = M
            return M

        for li, (s0, s1) in enumerate(LIMBS):
            if s0 not in std_to_gj or s1 not in std_to_gj:
                continue
            p0 = get_w(std_to_gj[s0])[:3, 3]
            p1 = get_w(std_to_gj[s1])[:3, 3]
            v = p1 - p0
            n = float(np.linalg.norm(v))
            if n > 1e-5:
                seq[k, li] = v / n
    return seq


def scan_ds_script_motions(rom: ndsrom.Rom) -> tuple[dict[str, set[str]], dict[str, set[int]]]:
    """Сканирует <SETMOTION> в скриптах DS -> (motion_code -> chapters, motion_code -> ds_char_ids)."""
    mot_chapters: dict[str, set[str]] = defaultdict(set)
    mot_cids: dict[str, set[int]] = defaultdict(set)
    for fid, path in sorted(rom.names.items()):
        if not path.endswith('.txt.z'):
            continue
        m_ch = CHAPTER_PAT.search(path)
        if not m_ch:
            continue
        ch = m_ch.group(1)
        text = lz.decompress(rom.file(fid)).decode('utf-16le', errors='ignore')
        clean = '\n'.join(line.split('//', 1)[0] for line in text.splitlines())
        for m in SETMOTION_PAT.finditer(clean):
            parts = m.group(1).split()
            if len(parts) >= 2 and parts[0].lstrip('-').isdigit() and parts[1].isdigit():
                cid = int(parts[0])
                if cid == 0:
                    cid = 1
                code = 'M' + parts[1].zfill(4)
                mot_chapters[code].add(ch)
                if cid > 0:
                    mot_cids[code].add(cid)
    # Базовые ходьба/стойка героя используются в C01 (и всех главах) движком без SETMOTION
    mot_chapters['M0101'].add('C01')
    mot_chapters['M0102'].add('C01')
    mot_cids['M0101'].add(1)
    mot_cids['M0102'].add(1)
    return mot_chapters, mot_cids


def scan_ps2_motion_usage(export_dir: str, ps2_to_ds_ch: dict[str, str]):
    """Возвращает:
    - mid_to_gigs: MotionID -> set[ps2_gig] (из chara.{idle,walk,...} и events/*.jsonl метод 10)
    - hash_to_chapters: motion_hash -> set[ds_chapter] (из scenes/*.json motion_pack)
    - hash_to_mids: motion_hash -> sorted list[MotionID]
    - gig_idle_walk: ps2_gig -> {'idle': set[mid], 'walk': set[mid]}
    """
    mid_to_gigs: dict[int, set[str]] = defaultdict(set)
    hash_to_chapters: dict[str, set[str]] = defaultdict(set)
    hash_to_mids: dict[str, set[int]] = defaultdict(set)
    mid_to_hash: dict[int, str] = {}
    gig_idle_walk: dict[str, dict[str, set[int]]] = defaultdict(lambda: {'idle': set(), 'walk': set()})

    for p in sorted(glob.glob(os.path.join(export_dir, 'scenes', '*.json'))):
        with open(p) as f:
            sc = json.load(f)
        sname = sc['scene']
        ds_ch = ps2_to_ds_ch.get(sname)
        idx_to_gig = {}
        for ch in sc.get('chara', []):
            gig = ch.get('models', {}).get('GIG', '')
            if not gig:
                continue
            idx_to_gig[ch['index']] = gig
            for k in ('idle', 'walk', 'run', 'quickwalk', 'fastrun'):
                v = ch.get(k, 65535)
                if v != 65535:
                    mid_to_gigs[int(v)].add(gig)
                    if k in ('idle', 'walk'):
                        gig_idle_walk[gig][k].add(int(v))

        for mp in sc.get('motion_pack', []):
            mh = mp['motion']
            mid = int(mp['motion_id'])
            hash_to_mids[mh].add(mid)
            mid_to_hash[mid] = mh
            if ds_ch:
                hash_to_chapters[mh].add(ds_ch)

        ev_path = os.path.join(export_dir, 'events', sname + '.jsonl')
        if os.path.exists(ev_path):
            with open(ev_path) as f:
                for line in f:
                    obj = json.loads(line)
                    if obj.get('class') == 'Chara' and obj.get('method') == '10':
                        args = obj.get('args') or []
                        if len(args) >= 2 and isinstance(args[1], int):
                            gig = idx_to_gig.get(obj.get('x'))
                            if gig:
                                mid_to_gigs[int(args[1])].add(gig)

    hash_to_gigs: dict[str, set[str]] = defaultdict(set)
    for mh, mids in hash_to_mids.items():
        for mid in mids:
            hash_to_gigs[mh].update(mid_to_gigs.get(mid, set()))

    return hash_to_gigs, hash_to_chapters, {k: sorted(v) for k, v in hash_to_mids.items()}, gig_idle_walk


def _toml_str(s: str) -> str:
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'


def _toml_list(xs) -> str:
    return '[' + ', '.join(_toml_str(x) if isinstance(x, str) else str(x) for x in xs) + ']'


def render_toml(rows: list[dict]) -> str:
    swap = [r for r in rows if r['status'] == 'swap']
    high = [r for r in swap if r['confidence'] == 'high']
    med = [r for r in swap if r['confidence'] == 'medium']
    c01 = [r for r in rows if r['in_c01']]
    c01_swap = [r for r in c01 if r['status'] == 'swap']
    c01_share = round(len(c01_swap) / len(c01), 4) if c01 else 0.0
    gate_pass = c01_share >= 0.70

    lines = [
        '# Пары анимаций DS <-> PS2 (У5.3, tools/ult/match_motion.py; руками не править).',
        '# Ворота У5.3: доля движений главы 1 с уверенной парой >= 70 %.',
        'version = 1',
        '',
        '[summary]',
        f'ds_humanoid_total = {len(rows)}',
        f'swap_total = {len(swap)}',
        f'swap_high = {len(high)}',
        f'swap_medium = {len(med)}',
        f'ds_only = {len(rows) - len(swap)}',
        f'c01_total = {len(c01)}',
        f'c01_paired = {len(c01_swap)}',
        f'c01_share = {c01_share}',
        f'gate_70_pass = {"true" if gate_pass else "false"}',
        '',
    ]
    for r in rows:
        lines.append('[[motion]]')
        lines.append(f'ds_code = {_toml_str(r["ds_code"])}')
        lines.append(f'ds_file = {_toml_str(r["ds_file"])}')
        lines.append(f'ds_chara_id = {r["ds_chara_id"]}')
        lines.append(f'ds_frames = {r["ds_frames"]}')
        lines.append(f'ds_chapters = {_toml_list(r["ds_chapters"])}')
        lines.append(f'status = {_toml_str(r["status"])}')
        lines.append(f'confidence = {_toml_str(r["confidence"])}')
        if r['status'] == 'swap':
            lines.append(f'ps2_motion = {_toml_str(r["ps2_motion"])}')
            lines.append(f'ps2_motion_id = {r["ps2_motion_id"]}')
            lines.append(f'ps2_motion_ids = {_toml_list(r["ps2_motion_ids"])}')
            lines.append(f'ps2_frames = {r["ps2_frames"]}')
        else:
            lines.append(f'best_candidate = {_toml_str(r["ps2_motion"])}')
            lines.append(f'best_motion_id = {r["ps2_motion_id"]}')
        lines.append(f'cos_pose = {r["cos_pose"]}')
        lines.append(f'cos_dyn = {r["cos_dyn"]}')
        lines.append(f'same_chara = {"true" if r["same_chara"] else "false"}')
        lines.append(f'shared_chapter = {"true" if r["shared_chapter"] else "false"}')
        lines.append(f'len_match = {"true" if r["len_match"] else "false"}')
        lines.append('')
    return '\n'.join(lines)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description='Match DS Mccnn.nsbca motions against PS2 GIM MotionIDs (У5.3).')
    ap.add_argument('rom', help='Path to DS ROM (.nds)')
    ap.add_argument('export_dir', help='Path to sunpetal-ee out/export/v1')
    ap.add_argument('--chara', default='data/ult/chara.toml')
    ap.add_argument('--bones', default='data/ult/bones.toml')
    ap.add_argument('--scenario', default='data/ult/scenario.toml')
    ap.add_argument('--out', default='data/ult/motions.toml')
    args = ap.parse_args(argv)

    if np is None:
        raise SystemExit('numpy is required (run via build/venv/bin/python)')

    with open(args.scenario, 'rb') as f:
        scen = tomllib.load(f)
    ps2_to_ds_ch = {s['ps2']: s['ds'] for s in scen.get('scenario', []) if 'ps2' in s and 'ds' in s}

    with open(args.chara, 'rb') as f:
        chara = tomllib.load(f)
    ds_to_ps2_gig = {r['ds_id']: r['ps2_gig'] for r in chara['chara'] if r['status'] == 'swap'}
    humanoid_ds_ids = {r['ds_id'] for r in chara['chara'] if r['ds_kind'] == 'humanoid'}

    with open(args.bones, 'rb') as f:
        bones = tomllib.load(f)
    std_to_ds = {b['ps2_std']: b['ds_index'] for b in bones['bone'] if b['ps2_std'] >= 0 and b['match_kind'] == 'direct'}

    rom = ndsrom.Rom(open(args.rom, 'rb').read())
    c001_b = next(b for p, b in nsbmd.rom_models(rom) if p == 'Model/Chara/C001.nsbmd.z')
    c001_m = nsbmd.parse(c001_b)[0]

    hero_ps2 = json.load(open(os.path.join(args.export_dir, 'models', 'c067931e66.json')))['objects'][0]['joints']
    hero_par, _, _ = mb.ps2_joint_tree(hero_ps2)
    hero_std_to_gj = {int(j['std']): i for i, j in enumerate(hero_ps2)}

    hash_to_gigs, hash_to_chapters, hash_to_mids, gig_idle_walk = scan_ps2_motion_usage(
        args.export_dir, ps2_to_ds_ch
    )

    ps2_mots = {}
    for p in sorted(glob.glob(os.path.join(args.export_dir, 'motions', '*.json'))):
        with open(p) as f:
            mj = json.load(f)
        if mj['njoints'] < 15:
            continue
        stp = mj['stp_table']
        if any(s >= len(stp) or stp[s] >= mj['njoints'] for s in mb.CORE_PS2_STDS):
            continue
        mh = mj['id']
        mids = hash_to_mids.get(mh) or sorted({int(o['motion_id']) for o in mj.get('occurrences', [])})
        ps2_mots[mh] = {
            'hash': mh,
            'mids': mids,
            'range': int(mj['range']),
            'gigs': hash_to_gigs.get(mh, set()),
            'chapters': hash_to_chapters.get(mh, set()),
            'seq': ps2_limb_seq(hero_ps2, mj, hero_par, hero_std_to_gj),
        }

    mot_chapters, mot_cids = scan_ds_script_motions(rom)

    rows = []
    for fid, path in sorted(rom.names.items()):
        if not path.startswith('Model/Motion/') or 'nsbca' not in path.lower():
            continue
        base = os.path.basename(path).split('.')[0]
        if not (base.startswith('M') and len(base) == 5 and base[1:].isdigit()):
            continue
        cid = int(base[1:3])
        if cid not in humanoid_ds_ids:
            continue
        raw = rom.file(fid)
        if path.endswith('.z'):
            raw = lz.decompress(raw)
        anm = nsbca.parse(raw)[0]
        if len(anm['nodes']) < 20:
            continue
        dseq = ds_limb_seq(c001_m, raw, anm, std_to_ds)
        d_fr = int(anm['frames'])
        d_chs = mot_chapters.get(base, set())
        ps2_gig = ds_to_ps2_gig.get(cid, '')

        scored = []
        for mh, pm in ps2_mots.items():
            same_ch = bool(ps2_gig and ps2_gig in pm['gigs'])
            shared_chap = bool(d_chs and (d_chs & pm['chapters']))
            sc, cp, cd, lm = score_motion_pair(dseq, pm['seq'], d_fr, pm['range'], same_ch, shared_chap)
            # Небольшой приоритет на точный idle/walk для Mcc01/Mcc02
            if ps2_gig and base.endswith('01') and (set(pm['mids']) & gig_idle_walk[ps2_gig]['idle']):
                sc += 0.05
            if ps2_gig and base.endswith('02') and (set(pm['mids']) & gig_idle_walk[ps2_gig]['walk']):
                sc += 0.05
            scored.append((sc, cp, cd, lm, same_ch, shared_chap, mh))
        scored.sort(key=lambda x: (-x[0], x[6]))
        sc, cp, cd, lm, same_ch, shared_chap, best_mh = scored[0]
        pm = ps2_mots[best_mh]
        status, conf = classify_motion_match(cp, cd, same_ch, shared_chap, lm, d_fr)

        # Выбираем предпочтительный MotionID (если у этого хэша их несколько — тот, что относится к персонажу)
        pref_mid = pm['mids'][0] if pm['mids'] else -1
        if ps2_gig:
            if base.endswith('01'):
                inter = sorted(set(pm['mids']) & gig_idle_walk[ps2_gig]['idle'])
                if inter:
                    pref_mid = inter[0]
            elif base.endswith('02'):
                inter = sorted(set(pm['mids']) & gig_idle_walk[ps2_gig]['walk'])
                if inter:
                    pref_mid = inter[0]

        rows.append(
            {
                'ds_code': base,
                'ds_file': path,
                'ds_chara_id': cid,
                'ds_frames': d_fr,
                'ds_chapters': sorted(d_chs),
                'in_c01': 'C01' in d_chs,
                'status': status,
                'confidence': conf,
                'ps2_motion': best_mh,
                'ps2_motion_id': pref_mid,
                'ps2_motion_ids': pm['mids'],
                'ps2_frames': pm['range'],
                'cos_pose': round(cp, 4),
                'cos_dyn': round(cd, 4),
                'same_chara': same_ch,
                'shared_chapter': shared_chap,
                'len_match': lm,
            }
        )

    rows.sort(key=lambda r: r['ds_code'])
    toml_text = render_toml(rows)
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, 'w', encoding='utf-8') as f:
        f.write(toml_text)

    swap = [r for r in rows if r['status'] == 'swap']
    c01 = [r for r in rows if r['in_c01']]
    c01_swap = [r for r in c01 if r['status'] == 'swap']
    share = (len(c01_swap) / len(c01) * 100.0) if c01 else 0.0
    print(
        f'wrote {args.out}: ds_humanoid={len(rows)} swap={len(swap)} '
        f'(high={sum(1 for r in swap if r["confidence"]=="high")}, '
        f'med={sum(1 for r in swap if r["confidence"]=="medium")}) '
        f'| C01={len(c01_swap)}/{len(c01)} ({share:.1f}%, gate>=70%: {"PASS" if share >= 70.0 else "FAIL"})'
    )
    for r in c01:
        print(
            f'  C01 {r["ds_code"]} (C{r["ds_chara_id"]:03d}, fr={r["ds_frames"]:3d}) -> '
            f'{r["status"]:7s} ({r["confidence"]:6s}) mid={r["ps2_motion_id"]:3d} {r["ps2_motion"]} '
            f'(fr={r["ps2_frames"]:3d}) pose={r["cos_pose"]:.3f} dyn={r["cos_dyn"]:+.3f} '
            f'ch={int(r["same_chara"])} chap={int(r["shared_chapter"])}'
        )
    return 0


if __name__ == '__main__':
    sys.exit(main())
