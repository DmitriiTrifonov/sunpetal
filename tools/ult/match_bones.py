#!/usr/bin/env python3
"""Сопоставление костей DS (`MDL0`) ↔ стандартных костей PS2 (`StandardJointNo`) по дереву и позе покоя (У5.2).

    build/venv/bin/python tools/ult/match_bones.py ROM.nds EXPORT_DIR [--chara data/ult/chara.toml] [--out data/ult/bones.toml]

Строит карту костей главного героя (`C001` ↔ `c067931e66`) по топологии дерева и координатам позы покоя
(`world` у DS, цепочка `InitKey` `T·Ry·Rz·Rx` у PS2), перечисляет непарные кости PS2 (пальцы, полы одежды)
и проверяет покрытие 15 опорных стандартных костей по всем гуманоидным парам из `data/ult/chara.toml`.
"""
import argparse
import json
import math
import os
import sys
import tomllib

try:
    import numpy as np
except ImportError:  # pragma: no cover
    np = None

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(_HERE, '..'))
sys.path.insert(0, os.path.join(_HERE, '..', 'ds'))

from ndskit import rom as ndsrom  # noqa: E402
import nsbmd  # noqa: E402

CORE_PS2_STDS = (0, 1, 2, 3, 4, 5, 7, 8, 9, 11, 12, 13, 14, 15, 16)


def rot_ry_rz_rx(rx: float, ry: float, rz: float):
    cx, sx = math.cos(rx), math.sin(rx)
    cy, sy = math.cos(ry), math.sin(ry)
    cz, sz = math.cos(rz), math.sin(rz)
    Rx = np.array([[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]])
    Ry = np.array([[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]])
    Rz = np.array([[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]])
    return Ry @ Rz @ Rx


def ps2_joint_tree(joints: list[dict]) -> tuple[dict[int, int], dict[int, list[int]], dict[int, list[float]]]:
    """Возвращает (parent_map, children_map, world_pos_map) для массива joints объекта PS2."""
    parent: dict[int, int] = {}
    children: dict[int, list[int]] = {i: [] for i in range(len(joints))}

    def walk(idx: int, par: int):
        while idx is not None and 0 <= idx < len(joints) and idx not in parent:
            parent[idx] = par
            if par >= 0:
                children[par].append(idx)
            c = joints[idx].get('child', -1)
            if c is not None and 0 <= c < len(joints):
                walk(c, idx)
            idx = joints[idx].get('next', -1)

    if joints:
        walk(0, -1)

    world_mat: dict[int, np.ndarray] = {}

    def get_world(i: int) -> np.ndarray:
        if i in world_mat:
            return world_mat[i]
        tx, ty, tz, rx, ry, rz = joints[i]['init_key']
        M = np.eye(4)
        M[:3, :3] = rot_ry_rz_rx(rx, ry, rz)
        M[:3, 3] = [tx, ty, tz]
        par = parent.get(i, -1)
        if par >= 0:
            M = get_world(par) @ M
        world_mat[i] = M
        return M

    world_pos = {i: [round(float(v), 4) for v in get_world(i)[:3, 3]] for i in range(len(joints))}
    return parent, children, world_pos


def _descendants(root: int, children: dict[int, list[int]]) -> set[int]:
    out = set()
    stack = list(children.get(root, []))
    while stack:
        u = stack.pop()
        if u not in out:
            out.add(u)
            stack.extend(children.get(u, []))
    return out


def _chain3(start: int, children: dict[int, list[int]]) -> list[int]:
    """Извлекает 3-звенную цепочку (бедро-голень-стопа или плечо-предплечье-кисть)."""
    chain = [start]
    cur = start
    for _ in range(2):
        ch = children.get(cur, [])
        if not ch:
            break
        cur = ch[0]
        chain.append(cur)
    return chain


def match_humanoid_bones(ds_nodes: list[dict], ps2_joints: list[dict]) -> dict:
    """Сопоставляет кости DS-гуманоида (`Bip01*`) и PS2-скелета по дереву и позе покоя."""
    ps2_par, ps2_ch, ps2_pos = ps2_joint_tree(ps2_joints)
    ps2_std = {i: int(j['std']) for i, j in enumerate(ps2_joints)}

    # 1. Находим опорные цепочки в PS2 чисто по дереву и координатам покоя:
    # Корень = joint 0 (pelvis, y ~ 9). Его дети: 1 позвоночник (y > pelvis_y) и 2 ноги (descendants идут вниз к y ~ 1.5).
    root = 0
    root_y = ps2_pos[root][1]
    spine = None
    legs = []
    for c in ps2_ch[root]:
        ch3 = _chain3(c, ps2_ch)
        if len(ch3) == 3 and ps2_pos[ch3[-1]][1] < root_y * 0.4:
            legs.append(ch3)
        elif ps2_pos[c][1] > root_y:
            spine = c
    if spine is None or len(legs) != 2:
        raise ValueError(f'unexpected PS2 pelvis children: spine={spine}, legs={legs}')

    # Левая (+X) и правая (-X) ноги
    legs.sort(key=lambda ch3: ps2_pos[ch3[0]][0], reverse=True)
    ps2_l_leg, ps2_r_leg = legs[0], legs[1]

    # Дети позвоночника: голова (x ~ 0, самый высокий y), 2 руки (высокий y ~ 14, |x| > 0.8), и возможные полы одежды (y ниже, без пальцев)
    spine_children = ps2_ch[spine]
    head = max(spine_children, key=lambda c: ps2_pos[c][1] - 2.0 * abs(ps2_pos[c][0]))
    arm_cands = [
        c
        for c in spine_children
        if c != head and ps2_pos[c][1] > ps2_pos[spine][1] + 2.5 and abs(ps2_pos[c][0]) > 0.5
    ]
    arm_cands.sort(key=lambda c: ps2_pos[c][0], reverse=True)
    if len(arm_cands) != 2:
        raise ValueError(f'unexpected PS2 arms: {arm_cands}')
    ps2_l_arm = _chain3(arm_cands[0], ps2_ch)
    ps2_r_arm = _chain3(arm_cands[1], ps2_ch)

    ps2_roles: dict[str, int] = {
        'pelvis': root,
        'spine': spine,
        'head': head,
        'l_thigh': ps2_l_leg[0],
        'l_calf': ps2_l_leg[1],
        'l_foot': ps2_l_leg[2],
        'r_thigh': ps2_r_leg[0],
        'r_calf': ps2_r_leg[1],
        'r_foot': ps2_r_leg[2],
        'l_upper_arm': ps2_l_arm[0],
        'l_forearm': ps2_l_arm[1],
        'l_hand': ps2_l_arm[2],
        'r_upper_arm': ps2_r_arm[0],
        'r_forearm': ps2_r_arm[1],
        'r_hand': ps2_r_arm[2],
    }

    # 2. Сопоставляем узлы DS по дереву и позе покоя (с опорой на структуру Bip01)
    ds_ch: dict[int, list[int]] = {i: [] for i in range(len(ds_nodes))}
    for i, n in enumerate(ds_nodes):
        p = n.get('parent')
        if p is not None and p != i and 0 <= p < len(ds_nodes):
            ds_ch[p].append(i)
    ds_pos = {
        i: [round(float(v), 4) for v in (n['world'][3] if n.get('world') else [0.0, 0.0, 0.0])]
        for i, n in enumerate(ds_nodes)
    }

    # Находим Bip01_Spine (узел с 3+ детьми: 2 ноги + шея), Bip01_Neck (узел с головой и 2 ключицами)
    ds_spine = max(range(len(ds_nodes)), key=lambda i: len(ds_ch[i]) if ds_pos[i][1] > 5.0 else -1)
    ds_pelvis = ds_nodes[ds_spine]['parent']
    ds_bip = ds_nodes[ds_pelvis]['parent']

    ds_legs = []
    ds_neck = None
    for c in ds_ch[ds_spine]:
        ch3 = _chain3(c, ds_ch)
        if len(ch3) == 3 and ds_pos[ch3[-1]][1] < ds_pos[ds_pelvis][1] * 0.4:
            ds_legs.append(ch3)
        elif ds_pos[c][1] > ds_pos[ds_spine][1] + 2.0:
            ds_neck = c
    ds_legs.sort(key=lambda ch3: ds_pos[ch3[0]][0], reverse=True)
    ds_l_leg, ds_r_leg = ds_legs[0], ds_legs[1]

    ds_head = None
    ds_clavicles = []
    for c in ds_ch[ds_neck]:
        if abs(ds_pos[c][0]) < 0.2 and ds_pos[c][1] >= ds_pos[ds_neck][1]:
            ds_head = c
        else:
            ds_clavicles.append(c)
    ds_clavicles.sort(key=lambda c: ds_pos[c][0], reverse=True)
    ds_l_clav, ds_r_clav = ds_clavicles[0], ds_clavicles[1]
    ds_l_arm = _chain3(ds_ch[ds_l_clav][0], ds_ch)
    ds_r_arm = _chain3(ds_ch[ds_r_clav][0], ds_ch)

    ds_to_role: dict[int, tuple[str, str]] = {
        ds_bip: ('pelvis', 'direct'),
        ds_pelvis: ('pelvis', 'alias'),
        ds_spine: ('spine', 'direct'),
        ds_neck: ('head', 'neck_merged'),
        ds_head: ('head', 'direct'),
        ds_l_clav: ('spine', 'clavicle_parent'),
        ds_r_clav: ('spine', 'clavicle_parent'),
        ds_l_leg[0]: ('l_thigh', 'direct'),
        ds_l_leg[1]: ('l_calf', 'direct'),
        ds_l_leg[2]: ('l_foot', 'direct'),
        ds_r_leg[0]: ('r_thigh', 'direct'),
        ds_r_leg[1]: ('r_calf', 'direct'),
        ds_r_leg[2]: ('r_foot', 'direct'),
        ds_l_arm[0]: ('l_upper_arm', 'direct'),
        ds_l_arm[1]: ('l_forearm', 'direct'),
        ds_l_arm[2]: ('l_hand', 'direct'),
        ds_r_arm[0]: ('r_upper_arm', 'direct'),
        ds_r_arm[1]: ('r_forearm', 'direct'),
        ds_r_arm[2]: ('r_hand', 'direct'),
    }

    mappings = []
    mapped_ps2 = set()
    for i, n in enumerate(ds_nodes):
        dp = ds_pos[i]
        if i in ds_to_role:
            role, kind = ds_to_role[i]
            pj = ps2_roles[role]
            pstd = ps2_std[pj]
            pp = ps2_pos[pj]
            dist = math.sqrt(sum((a - b) ** 2 for a, b in zip(dp, pp)))
            mapped_ps2.add(pj)
            mappings.append(
                {
                    'ds_index': i,
                    'ds_name': n['name'],
                    'ds_parent': n.get('parent', -1),
                    'role': role,
                    'match_kind': kind,
                    'ps2_joint': pj,
                    'ps2_std': pstd,
                    'ds_pos': dp,
                    'ps2_pos': pp,
                    'rest_dist': round(dist, 3),
                }
            )
        else:
            role = 'origin' if i == 0 else 'mesh_holder'
            mappings.append(
                {
                    'ds_index': i,
                    'ds_name': n['name'],
                    'ds_parent': n.get('parent', -1),
                    'role': role,
                    'match_kind': 'structural',
                    'ps2_joint': -1,
                    'ps2_std': -1,
                    'ds_pos': dp,
                }
            )

    # 3. Непарные кости PS2 (пальцы, полы одежды, прочие)
    l_hand_desc = _descendants(ps2_roles['l_hand'], ps2_ch)
    r_hand_desc = _descendants(ps2_roles['r_hand'], ps2_ch)
    unpaired_ps2 = []
    for i in range(len(ps2_joints)):
        if i in mapped_ps2:
            continue
        if i in l_hand_desc:
            group = 'fingers_l'
            attach_std = ps2_std[ps2_roles['l_hand']]
        elif i in r_hand_desc:
            group = 'fingers_r'
            attach_std = ps2_std[ps2_roles['r_hand']]
        else:
            group = 'cloth'
            attach_std = ps2_std[ps2_roles['spine']]
        unpaired_ps2.append(
            {
                'ps2_joint': i,
                'ps2_std': ps2_std[i],
                'ps2_parent': ps2_par.get(i, -1),
                'group': group,
                'attach_std': attach_std,
                'ps2_pos': ps2_pos[i],
            }
        )

    return {
        'mappings': mappings,
        'unpaired_ps2': unpaired_ps2,
        'ds_total': len(ds_nodes),
        'ds_bone_mapped': sum(1 for m in mappings if m['ps2_std'] >= 0),
        'ds_structural': sum(1 for m in mappings if m['ps2_std'] < 0),
        'ps2_total': len(ps2_joints),
        'ps2_mapped': len(mapped_ps2),
        'ps2_unpaired': len(unpaired_ps2),
    }


def _toml_str(s: str) -> str:
    return '"' + s.replace('\\', '\\\\').replace('"', '\\"') + '"'


def _toml_list(xs) -> str:
    return '[' + ', '.join(_toml_str(x) if isinstance(x, str) else str(x) for x in xs) + ']'


def render_toml(hero_res: dict, coverage: dict) -> str:
    by_group: dict[str, list[int]] = {}
    for u in hero_res['unpaired_ps2']:
        by_group.setdefault(u['group'], []).append(u['ps2_std'])

    lines = [
        '# Карта костей DS <-> стандартные кости PS2 (У5.2, tools/ult/match_bones.py; руками не править).',
        '# Эталон: главный герой (C001, 21 узел DS <-> c067931e66, 57 костей PS2).',
        'version = 1',
        '',
        '[summary]',
        f'hero_ds_nodes = {hero_res["ds_total"]}',
        f'hero_ds_mapped = {hero_res["ds_bone_mapped"]}',
        f'hero_ds_structural = {hero_res["ds_structural"]}',
        f'hero_ps2_joints = {hero_res["ps2_total"]}',
        f'hero_ps2_core_mapped = {hero_res["ps2_mapped"]}',
        f'hero_ps2_unpaired = {hero_res["ps2_unpaired"]}',
        f'hero_ps2_fingers_l = {len(by_group.get("fingers_l", []))}',
        f'hero_ps2_fingers_r = {len(by_group.get("fingers_r", []))}',
        f'hero_ps2_cloth = {len(by_group.get("cloth", []))}',
        f'humanoid_pairs_total = {coverage["total"]}',
        f'humanoid_ps2_core_ok = {coverage["ps2_core_ok"]}',
        f'humanoid_ds_core_ok = {coverage["ds_core_ok"]}',
        '',
    ]
    for m in hero_res['mappings']:
        lines.append('[[bone]]')
        lines.append(f'ds_index = {m["ds_index"]}')
        lines.append(f'ds_name = {_toml_str(m["ds_name"])}')
        lines.append(f'ds_parent = {m["ds_parent"]}')
        lines.append(f'role = {_toml_str(m["role"])}')
        lines.append(f'match_kind = {_toml_str(m["match_kind"])}')
        lines.append(f'ps2_std = {m["ps2_std"]}')
        lines.append(f'ps2_joint = {m["ps2_joint"]}')
        lines.append(f'ds_pos = {_toml_list(m["ds_pos"])}')
        if 'ps2_pos' in m:
            lines.append(f'ps2_pos = {_toml_list(m["ps2_pos"])}')
            lines.append(f'rest_dist = {m["rest_dist"]}')
        lines.append('')

    for u in hero_res['unpaired_ps2']:
        lines.append('[[ps2_unpaired]]')
        lines.append(f'ps2_joint = {u["ps2_joint"]}')
        lines.append(f'ps2_std = {u["ps2_std"]}')
        lines.append(f'ps2_parent = {u["ps2_parent"]}')
        lines.append(f'group = {_toml_str(u["group"])}')
        lines.append(f'attach_std = {u["attach_std"]}')
        lines.append(f'ps2_pos = {_toml_list(u["ps2_pos"])}')
        lines.append('')

    return '\n'.join(lines)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description='Match DS humanoid bones against PS2 StandardJointNo (У5.2).')
    ap.add_argument('rom', help='Path to DS ROM (.nds)')
    ap.add_argument('export_dir', help='Path to sunpetal-ee out/export/v1')
    ap.add_argument('--chara', default='data/ult/chara.toml', help='Path to chara.toml')
    ap.add_argument('--out', default='data/ult/bones.toml', help='Output TOML path')
    args = ap.parse_args(argv)

    if np is None:
        raise SystemExit('numpy is required (run via build/venv/bin/python)')

    rom = ndsrom.Rom(open(args.rom, 'rb').read())
    ds_models = {p: nsbmd.parse(b)[0] for p, b in nsbmd.rom_models(rom) if p.startswith('Model/Chara/')}

    with open(args.chara, 'rb') as f:
        chara = tomllib.load(f)
    hero_row = next(r for r in chara['chara'] if r['ds_id'] == 1)
    hero_ds = ds_models[hero_row['ds_file']]
    with open(os.path.join(args.export_dir, 'models', hero_row['ps2_gig'] + '.json')) as f:
        hero_ps2 = json.load(f)

    hero_res = match_humanoid_bones(hero_ds.nodes, hero_ps2['objects'][0]['joints'])

    # Проверка покрытия по всем гуманоидным парам
    core_ps2_set = set(CORE_PS2_STDS)
    core_ds_names = {m['ds_name'] for m in hero_res['mappings'] if m['ps2_std'] >= 0}
    tot = ps2_ok = ds_ok = 0
    for r in chara['chara']:
        if r['status'] != 'swap' or r['ds_kind'] != 'humanoid' or r['ps2_kind'] != 'humanoid':
            continue
        tot += 1
        with open(os.path.join(args.export_dir, 'models', r['ps2_gig'] + '.json')) as f:
            mj = json.load(f)
        stds = {int(j['std']) for o in mj['objects'] for j in o['joints']}
        if core_ps2_set.issubset(stds):
            ps2_ok += 1
        dnames = {n['name'] for n in ds_models[r['ds_file']].nodes}
        if core_ds_names.issubset(dnames):
            ds_ok += 1

    coverage = {'total': tot, 'ps2_core_ok': ps2_ok, 'ds_core_ok': ds_ok}
    toml_text = render_toml(hero_res, coverage)
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, 'w', encoding='utf-8') as f:
        f.write(toml_text)

    print(
        f'wrote {args.out}: hero DS {hero_res["ds_bone_mapped"]}+{hero_res["ds_structural"]}={hero_res["ds_total"]} nodes -> '
        f'PS2 {hero_res["ps2_mapped"]}/{hero_res["ps2_total"]} core + {hero_res["ps2_unpaired"]} unpaired '
        f'| humanoids: ps2_core={ps2_ok}/{tot}, ds_core={ds_ok}/{tot}'
    )
    return 0


if __name__ == '__main__':
    sys.exit(main())
