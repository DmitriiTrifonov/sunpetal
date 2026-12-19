#!/usr/bin/env python3
"""Индекс каталога ресурсов (K-141 К1–К2, docs/ASSET-CATALOG.md): одна таблица поверх существующих форматов.

    build.py [--pack PACK.toml]... [--export DIR] [--extra models_extra.tsv] [--ui ui_8e1.tsv] [--rom ROM.nds] [--out catalog.tsv]

Источники (нет файла — источник пропускается с предупреждением):
  pack.toml (K-092)        pic2d / label: id пакета, ключи 2D, варианты @группа.вариант; картинка в пакете — status redrawn
  export/maps.tsv          model: map.<область DS>, ключ BMD0:<каталог>:<модель>, источник ps2:<id модели>
  models_extra.tsv         model: ps2.<id> — модели PS2 без пары DS (эффекты и пр.)
  data/catalog/ui_8e1.tsv  pic2d: строки таблицы 8е.1 с осмысленным id и статусом (К2); префиксы ключей ищутся в пакетах
  --rom ROM.nds            tex3d: tex.<файл>.<имя текстуры TEX0> (К4.6), ключи пакета текстур; общий ключ — у первого id

Колонки: id kind keys source variants status note (keys и variants через ;). Индекс генерируется, руками не правится;
рантайм его пока не читает (К4). Проверки КТ: id уникальны, число записей = сумме источников, каждая строка 8е.1 на месте.
"""
import argparse
import csv
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, 'tools', 'ps2'))
from packid import read_manifest  # noqa: E402

COLUMNS = ['id', 'kind', 'keys', 'source', 'variants', 'status', 'note']
UI_ROWS = 19  # строк в таблице 8е.1


def split_variant(key):
    base, _, var = key.partition('@')
    return base, var


def from_pack(path):
    """pic2d/label из манифеста 2D-пакета."""
    out = []
    for pid, keys in sorted(read_manifest(open(path, encoding='utf-8').read()).items()):
        variants = sorted({v for _, v in map(split_variant, keys) if v})
        kind = 'label' if any(v.startswith('labels.') for v in variants) else 'pic2d'
        out.append({'id': pid, 'kind': kind, 'keys': ';'.join(sorted(keys)), 'source': 'pack2d',
                    'variants': ';'.join(variants), 'status': 'redrawn', 'note': ''})
    return out


def read_tsv(path):
    with open(path, encoding='utf-8', newline='') as f:
        return list(csv.DictReader((l for l in f if not l.startswith('#')), delimiter='\t'))


def from_maps(path):
    """Модели областей DS с парой PS2."""
    return [{'id': 'map.' + r['ds_area'], 'kind': 'model', 'keys': 'BMD0:%s:%s' % (r['ds_catalog'], r['ds_model']),
             'source': 'ps2:' + r['ps2_model'] if r['ps2_model'] else 'ds', 'variants': '',
             'status': r['status'], 'note': 'rooms ' + r['ps2_rooms'] if r.get('ps2_rooms') else ''}
            for r in read_tsv(path)]


def from_extra(path):
    """Модели PS2 без пары DS."""
    return [{'id': 'ps2.' + r['id'], 'kind': 'model', 'keys': '', 'source': 'ps2:' + r['id'], 'variants': '',
             'status': 'ps2', 'note': r.get('first', '')} for r in read_tsv(path)]


def from_ui(path, pack_keys):
    """Строки 8е.1: ключи — все ключи пакетов с этим префиксом хеша данных."""
    out = []
    for r in read_tsv(path):
        prefixes = [p for p in r['key_prefixes'].split(';') if p]
        keys = sorted(k for k in pack_keys for p in prefixes if '_' + p in split_variant(k)[0])
        missing = [p for p in prefixes if not any('_' + p in k for k in keys)]
        note = r['note'] + (' | 8е.1 #%s' % r['row'])
        if missing:
            note += ' | нет в пакете: ' + ';'.join(missing)
        ps2_src = (r.get('ps2_source') or '').strip()
        source = 'ps2:' + ps2_src if ps2_src else 'ds'
        out.append({'id': r['id'], 'kind': 'pic2d', 'keys': ';'.join(keys), 'source': source, 'variants': '',
                    'status': r['status'], 'note': note, 'row': int(r['row'])})
    return out


def tex_key(k):
    """Ключ `nitro.key` → имя картинки пакета текстур без .png (`texpack.rs` file_name)."""
    data, pal, fmt, w, h = k
    return '%dx%d_%d_%016x_%016x' % (w, h, fmt, data, pal)


def stem(path):
    base = path.rsplit('/', 1)[-1]
    return base.split('.', 1)[0]


def from_textures(items):
    """tex3d из (ключ, путь файла, имя текстуры): id tex.<файл>.<имя>; ключ принадлежит первому (файл, имя),
    остальные имена с этим ключом — в note; id без своих ключей не заводится."""
    names = {}
    for k, path, name in items:
        names.setdefault((stem(path), name), set()).add(tex_key(k))
    owner, also = {}, {}
    for sn in sorted(names):
        for k in sorted(names[sn]):
            if k in owner:
                also.setdefault(owner[k], set()).add('%s.%s' % sn)
            else:
                owner[k] = sn
    keys = {}
    for k, sn in owner.items():
        keys.setdefault(sn, []).append(k)
    out = []
    for sn in sorted(keys):
        a = sorted(also.get(sn, ()))
        note = ('также ' + ', '.join(a[:3]) + (' и ещё %d' % (len(a) - 3) if len(a) > 3 else '')) if a else ''
        out.append({'id': 'tex.%s.%s' % sn, 'kind': 'tex3d', 'keys': ';'.join(sorted(keys[sn])), 'source': 'ds',
                    'variants': '', 'status': 'original', 'note': note})
    return out


def from_rom(path):
    sys.path[:0] = [os.path.join(ROOT, 'tools', 'ds'), os.path.join(ROOT, 'tools')]
    import nitro
    from ndskit import rom as ndsrom
    rom = ndsrom.Rom(open(path, 'rb').read())
    return from_textures((k, p, t.name) for k, p, t, _ in nitro.catalog(rom))


def check(rows, expected, ui):
    ids = [r['id'] for r in rows]
    seen = set()
    dup = sorted({i for i in ids if i in seen or seen.add(i)})
    if dup:
        raise SystemExit('id повторяются: %s' % ', '.join(dup))
    if len(rows) != expected:
        raise SystemExit('записей %d, а в источниках %d' % (len(rows), expected))
    tex = [k for r in rows if r['kind'] == 'tex3d' for k in r['keys'].split(';')]
    if len(tex) != len(set(tex)):
        raise SystemExit('ключ текстуры в нескольких id')
    if ui is not None:
        have = {r['row'] for r in ui}
        lost = [n for n in range(1, UI_ROWS + 1) if n not in have]
        if lost:
            raise SystemExit('строк 8е.1 нет в каталоге: %s' % lost)


def build(packs, export, extra, ui_path, rom=None):
    rows, counts, pack_keys = [], {}, set()
    for p in packs:
        if not os.path.exists(p):
            print('нет пакета %s — пропущен' % p, file=sys.stderr)
            continue
        got = from_pack(p)
        pack_keys |= {k for r in got for k in r['keys'].split(';')}
        rows += got
        counts[p] = len(got)
    for path, fn in ((os.path.join(export, 'maps.tsv') if export else None, from_maps), (extra, from_extra)):
        if path and os.path.exists(path):
            got = fn(path)
            rows += got
            counts[path] = len(got)
        elif path:
            print('нет %s — пропущен' % path, file=sys.stderr)
    ui = None
    if ui_path and os.path.exists(ui_path):
        ui = from_ui(ui_path, pack_keys)
        rows += ui
        counts[ui_path] = len(ui)
    if rom and os.path.exists(rom):
        got = from_rom(rom)
        rows += got
        counts[rom] = len(got)
    elif rom:
        print('нет %s — пропущен' % rom, file=sys.stderr)
    check(rows, sum(counts.values()), ui)
    return rows, counts


def write(rows, out):
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, 'w', encoding='utf-8', newline='') as f:
        f.write('# генерируется tools/catalog/build.py (K-141), руками не править\n')
        w = csv.DictWriter(f, COLUMNS, delimiter='\t', extrasaction='ignore', lineterminator='\n', quoting=csv.QUOTE_NONE, escapechar='\\')
        w.writeheader()
        for r in sorted(rows, key=lambda r: (r['kind'], r['id'])):
            w.writerow(r)


def main():
    ee = os.path.join(os.path.dirname(ROOT), 'sunpetal-ee', 'out')
    a = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    a.add_argument('--pack', action='append', help='pack.toml 2D-пакета (можно несколько)')
    a.add_argument('--export', default=os.environ.get('SUNPETAL_EE_EXPORT', os.path.join(ee, 'export', 'v1')))
    a.add_argument('--extra', default=os.path.join(ee, 'assets', 'models_extra.tsv'))
    a.add_argument('--ui', default=os.path.join(ROOT, 'data', 'catalog', 'ui_8e1.tsv'))
    a.add_argument('--rom', help='ROM DS: id 3D-текстур (tex3d) по именам TEX0')
    a.add_argument('--out', default=os.path.join(ROOT, 'build', 'catalog', 'catalog.tsv'))
    o = a.parse_args()
    packs = o.pack or [os.path.join(ROOT, 'build', 'k092', 'fold', 'pack.toml')]
    rows, counts = build(packs, o.export, o.extra, o.ui, o.rom)
    write(rows, o.out)
    for src, n in counts.items():
        print('%5d  %s' % (n, src if src == o.rom else os.path.relpath(src, ROOT)))
    kinds = {}
    for r in rows:
        kinds[r['kind']] = kinds.get(r['kind'], 0) + 1
    print('%5d  записей → %s (%s)' % (len(rows), os.path.relpath(o.out, ROOT),
                                      ', '.join('%s %d' % kv for kv in sorted(kinds.items()))))


if __name__ == '__main__':
    main()
