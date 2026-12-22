#!/usr/bin/env python3
"""Generate area/map rollout report across chapters 0..19 (docs/ULTIMATE-IMPORT.md, У4.11).

    report_areas.py [--areas-dir build/ult/areas_pages] [--out build/ult/areas_pages/report.html]

Combines `data/ult/areas.toml`, `data/ult/areas_extra.toml`, `data/ult/ds_maps.tsv`,
`data/ult/room_by_scene.tsv`, `data/ult/scenario.toml`, and built `SPM2` files in
`--areas-dir/models` into a self-contained HTML report plus `report.json`.
"""
import argparse
import collections
import csv
import html
import json
import os
import re
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def _area_id_from_file(path):
    parts = path.split("/")
    for p in parts:
        if len(p) == 3 and p[0] == "A" and p[1:].isdigit():
            return p
    return os.path.splitext(os.path.basename(path))[0]


def _chapter_from_scene(ds_scene, ps2_scene, ps2_to_ds):
    m = re.match(r"^C(\d{2})_", ds_scene)
    if m:
        return f"C{m.group(1)}"
    if ps2_scene and ps2_scene in ps2_to_ds:
        return ps2_to_ds[ps2_scene]
    m = re.match(r"^A(\d{2})_", ds_scene)
    if m:
        return f"C{m.group(1)}"
    return None


def _built_spm_map(areas_dir):
    """Return {area_id: (count, total_bytes)} for <Ann>.spm and <Ann>_N.spm files."""
    out = {}
    models_dir = os.path.join(areas_dir, "models") if areas_dir else ""
    if not models_dir or not os.path.isdir(models_dir):
        return out
    for fn in sorted(os.listdir(models_dir)):
        if not fn.endswith(".spm"):
            continue
        stem = os.path.splitext(fn)[0]
        aid = stem.split("_")[0]
        sz = os.path.getsize(os.path.join(models_dir, fn))
        cnt, total = out.get(aid, (0, 0))
        out[aid] = (cnt + 1, total + sz)
    return out


def build_report_data(areas_path, extra_path, ds_maps_path, rbs_path, scenario_path, areas_dir):
    with open(areas_path, "rb") as f:
        area_entries = tomllib.load(f).get("area", [])

    off_by_file = {}
    multi_by_file = {}
    if extra_path and os.path.exists(extra_path):
        with open(extra_path, "rb") as f:
            ex = tomllib.load(f)
        for o in ex.get("off", []):
            off_by_file[o["file"]] = o.get("reason", "off in areas_extra.toml")
        for a in ex.get("area", []):
            multi_by_file[a["file"]] = a

    ds_maps = {}
    if ds_maps_path and os.path.exists(ds_maps_path):
        with open(ds_maps_path, encoding="utf-8") as f:
            for r in csv.DictReader(f, delimiter="\t"):
                mid = int(r["map_id"])
                ds_maps[mid] = {
                    "map_id": mid,
                    "n_md": int(r["n_md"]),
                    "n_ca": int(r["n_ca"]),
                    "zone": int(r["zone"]),
                    "variants": r.get("variants", "-"),
                }

    ps2_to_ds = {}
    scenarios = []
    if scenario_path and os.path.exists(scenario_path):
        with open(scenario_path, "rb") as f:
            scenarios = tomllib.load(f).get("scenario", [])
        for sc in scenarios:
            if sc.get("ds"):
                ps2_to_ds[sc["ps2"]] = sc["ds"]

    rbs_by_map = collections.defaultdict(list)
    rbs_rows = []
    if rbs_path and os.path.exists(rbs_path):
        with open(rbs_path, encoding="utf-8") as f:
            for r in csv.DictReader(f, delimiter="\t"):
                rbs_rows.append(r)
                rbs_by_map[r["ds_map"]].append(r)

    built_spm = _built_spm_map(areas_dir)

    areas_by_id = {}
    for a in area_entries:
        aid = _area_id_from_file(a["file"])
        areas_by_id[aid] = a

    # Include every map id from ds_maps.tsv (0..91) as well as any extra entries in areas.toml.
    all_ids = sorted({f"A{mid:02d}" for mid in ds_maps} | set(areas_by_id))

    rows = []
    for aid in all_ids:
        mid = int(aid[1:]) if aid[1:].isdigit() else None
        dm = ds_maps.get(mid)
        a = areas_by_id.get(aid)
        spm_cnt, spm_bytes = built_spm.get(aid, (0, 0))
        rbs = rbs_by_map.get(aid, [])
        ps2_rooms = sorted({f"{r['ps2_scene']}#{r['room']}" for r in rbs if r.get("ps2_scene")})

        if a is None:
            toml_status = "-"
            eff_status = "missing"
            reason = "нет записи в areas.toml" + (" (пустая карта n_md=0)" if dm and dm["n_md"] == 0 else "")
            model = "-"
            ps2 = "-"
            share = None
            loose = None
            vertices = 0
        else:
            fpath = a["file"]
            toml_status = a.get("status", "ds-only")
            model = a.get("model", "-")
            ps2 = a.get("ps2", "-")
            share = a.get("share")
            loose = a.get("loose")
            vertices = int(a.get("vertices", 0))
            if fpath in off_by_file:
                eff_status = "ds-only"
                reason = off_by_file[fpath]
            elif toml_status == "swap" or fpath in multi_by_file:
                eff_status = "swap"
                reason = "multi-model (areas_extra.toml)" if fpath in multi_by_file else ""
            else:
                eff_status = "ds-only"
                sh_s = f"{share:.3f}" if share is not None else "-"
                lo_s = f"{loose:.3f}" if loose is not None else "-"
                reason = f"areas.toml ds-only (share={sh_s}, loose={lo_s})"

        rows.append(
            {
                "area_id": aid,
                "map_id": mid,
                "model": model,
                "vertices": vertices,
                "n_md": dm["n_md"] if dm else 0,
                "n_ca": dm["n_ca"] if dm else 0,
                "zone": dm["zone"] if dm else -1,
                "toml_status": toml_status,
                "status": eff_status,
                "reason": reason,
                "ps2": ps2,
                "share": share,
                "loose": loose,
                "has_spm": spm_cnt > 0,
                "spm_count": spm_cnt,
                "spm_bytes": spm_bytes,
                "rbs_scenes": len(rbs),
                "ps2_rooms": ps2_rooms,
            }
        )

    rows_by_id = {r["area_id"]: r for r in rows}

    # Chapter summary from scenario.toml + room_by_scene.tsv.
    ch_scenes = collections.defaultdict(list)
    for r in rbs_rows:
        ch = _chapter_from_scene(r.get("ds_scene", ""), r.get("ps2_scene", ""), ps2_to_ds)
        if ch:
            ch_scenes[ch].append(r)

    chapter_rows = []
    all_chs = sorted({sc["ds"] for sc in scenarios if sc.get("ds")} | set(ch_scenes))
    ds_to_ps2 = {sc["ds"]: sc["ps2"] for sc in scenarios if sc.get("ds")}
    for ch in all_chs:
        scs = ch_scenes.get(ch, [])
        maps_used = sorted({r["ds_map"] for r in scs if r.get("ds_map")})
        sw = sum(1 for m in maps_used if rows_by_id.get(m, {}).get("status") == "swap")
        dso = sum(1 for m in maps_used if rows_by_id.get(m, {}).get("status") == "ds-only")
        spm = sum(1 for m in maps_used if rows_by_id.get(m, {}).get("has_spm"))
        chapter_rows.append(
            {
                "chapter": ch,
                "ps2_script": ds_to_ps2.get(ch, "-"),
                "rbs_scenes": len(scs),
                "maps_used": len(maps_used),
                "swap": sw,
                "ds_only": dso,
                "built_spm": spm,
                "map_list": maps_used,
            }
        )

    summary = {
        "ds_maps_total": len(ds_maps),
        "areas_toml_total": len(area_entries),
        "toml_swap": sum(1 for r in rows if r["toml_status"] == "swap"),
        "off_override": sum(1 for r in rows if r["toml_status"] == "swap" and r["status"] == "ds-only"),
        "effective_swap": sum(1 for r in rows if r["status"] == "swap"),
        "ds_only": sum(1 for r in rows if r["status"] == "ds-only"),
        "missing": sum(1 for r in rows if r["status"] == "missing"),
        "built_spm": sum(1 for r in rows if r["has_spm"]),
        "built_spm_bytes": sum(r["spm_bytes"] for r in rows),
        "rbs_rows": len(rbs_rows),
        "chapters_covered": len(chapter_rows),
    }
    return {"summary": summary, "chapters": chapter_rows, "areas": rows}


def render_html(data):
    s = data["summary"]
    total_mb = s["built_spm_bytes"] / (1024.0 * 1024.0)
    ch_trs = []
    for c in data["chapters"]:
        ml = ", ".join(c["map_list"]) or "-"
        ch_trs.append(
            f"<tr><td><b>{html.escape(c['chapter'])}</b></td>"
            f"<td><code>{html.escape(c['ps2_script'])}</code></td>"
            f"<td>{c['rbs_scenes']}</td><td>{c['maps_used']}</td>"
            f"<td>{c['swap']}</td><td>{c['ds_only']}</td><td>{c['built_spm']}</td>"
            f"<td class='chs'>{html.escape(ml)}</td></tr>"
        )
    area_trs = []
    for r in data["areas"]:
        if r["status"] == "swap" and r["has_spm"]:
            cls = "ok"
        elif r["status"] == "swap":
            cls = "warn"
        elif r["status"] == "ds-only":
            cls = "dso"
        else:
            cls = "muted"
        sh_s = f"{r['share']:.3f}" if r["share"] is not None else "-"
        lo_s = f"{r['loose']:.3f}" if r["loose"] is not None else "-"
        spm_s = f"{r['spm_count']} ({r['spm_bytes'] // 1024} KiB)" if r["has_spm"] else "-"
        rooms_s = ", ".join(r["ps2_rooms"][:4])
        if len(r["ps2_rooms"]) > 4:
            rooms_s += f" (+{len(r['ps2_rooms']) - 4})"
        if not rooms_s:
            rooms_s = "-"
        area_trs.append(
            f"<tr class='{cls}'><td><code>{html.escape(r['area_id'])}</code></td>"
            f"<td><code>{html.escape(r['model'])}</code></td>"
            f"<td>{html.escape(r['status'])}</td>"
            f"<td><code>{html.escape(r['ps2'])}</code></td>"
            f"<td>{sh_s} / {lo_s}</td>"
            f"<td>{html.escape(spm_s)}</td>"
            f"<td>{r['rbs_scenes']}</td>"
            f"<td class='chs'>{html.escape(rooms_s)}</td>"
            f"<td class='reason'>{html.escape(r['reason'])}</td></tr>"
        )
    return f"""<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<title>Sunpetal — У4.11 Отчёт по картам (главы 0…19)</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, sans-serif; margin: 24px; color: #1f2328; }}
  h1, h2 {{ margin: 0 0 12px; }}
  .cards {{ display: flex; flex-wrap: wrap; gap: 12px; margin: 12px 0 24px; }}
  .card {{ background: #f6f8fa; border: 1px solid #d0d7de; border-radius: 8px; padding: 10px 14px; min-width: 120px; }}
  .card b {{ display: block; font-size: 20px; }}
  table {{ border-collapse: collapse; width: 100%; margin-bottom: 24px; font-size: 13px; }}
  th, td {{ border: 1px solid #d0d7de; padding: 4px 8px; text-align: left; vertical-align: top; }}
  th {{ background: #f6f8fa; position: sticky; top: 0; }}
  tr.ok td {{ background: #eefbf0; }}
  tr.warn td {{ background: #fff8e6; }}
  tr.dso td {{ background: #ffebe9; }}
  tr.muted td {{ background: #f6f8fa; color: #57606a; }}
  td.chs {{ font-size: 11px; color: #57606a; }}
  td.reason {{ font-size: 11px; max-width: 420px; }}
</style>
</head>
<body>
<h1>Sunpetal — У4.11 Раскатка карт по главам</h1>
<div class="cards">
  <div class="card"><span>Карт DS (ds_maps)</span><b>{s['ds_maps_total']}</b></div>
  <div class="card"><span>В areas.toml</span><b>{s['areas_toml_total']}</b></div>
  <div class="card"><span>Swap (итого)</span><b>{s['effective_swap']}</b></div>
  <div class="card"><span>Снято У4.7 (off)</span><b>{s['off_override']}</b></div>
  <div class="card"><span>DS-only</span><b>{s['ds_only']}</b></div>
  <div class="card"><span>Без areas.toml</span><b>{s['missing']}</b></div>
  <div class="card"><span>Собранных SPM2</span><b>{s['built_spm']} ({total_mb:.1f} MiB)</b></div>
  <div class="card"><span>Глав (scenario)</span><b>{s['chapters_covered']}</b></div>
</div>
<h2>По главам (room_by_scene.tsv)</h2>
<table>
<thead><tr><th>Глава</th><th>PS2</th><th>Сцен</th><th>Карт</th><th>Swap</th><th>DS-only</th><th>SPM2</th><th>Карты</th></tr></thead>
<tbody>{''.join(ch_trs)}</tbody>
</table>
<h2>Все карты (A00…A91)</h2>
<table>
<thead><tr><th>Карта</th><th>Модель DS</th><th>Статус</th><th>PS2</th><th>share / loose</th><th>SPM2</th><th>Сцен</th><th>Комнаты PS2</th><th>Причина</th></tr></thead>
<tbody>{''.join(area_trs)}</tbody>
</table>
</body>
</html>
"""


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--areas", default=os.path.join(ROOT, "data", "ult", "areas.toml"))
    ap.add_argument("--extra", default=os.path.join(ROOT, "data", "ult", "areas_extra.toml"))
    ap.add_argument("--ds-maps", default=os.path.join(ROOT, "data", "ult", "ds_maps.tsv"))
    ap.add_argument("--rbs", default=os.path.join(ROOT, "data", "ult", "room_by_scene.tsv"))
    ap.add_argument("--scenario", default=os.path.join(ROOT, "data", "ult", "scenario.toml"))
    ap.add_argument("--areas-dir", default=os.path.join(ROOT, "build", "ult", "areas_pages"))
    ap.add_argument("--out", default=os.path.join(ROOT, "build", "ult", "areas_pages", "report.html"))
    args = ap.parse_args(argv)

    data = build_report_data(args.areas, args.extra, args.ds_maps, args.rbs, args.scenario, args.areas_dir)
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        f.write(render_html(data))
    json_out = os.path.splitext(args.out)[0] + ".json"
    with open(json_out, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=2)
    s = data["summary"]
    print(
        f"У4.11 report: {s['chapters_covered']} chapters, {s['effective_swap']}/{s['areas_toml_total']} swap "
        f"({s['off_override']} off, {s['ds_only']} ds-only, {s['missing']} missing, "
        f"{s['built_spm']} spm) -> {args.out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
