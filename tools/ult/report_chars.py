#!/usr/bin/env python3
"""Generate character rollout report across chapters 2..19 (docs/ULTIMATE-IMPORT.md, У5.15).

    report_chars.py [--chars-dir build/ult/chars] [--out build/ult/chars/report.html]

Combines `data/ult/chara.toml`, `data/ult/faces.toml`, `data/ult/motions.toml` and (if present)
built `SPM2` models in `--chars-dir/models` into a self-contained HTML report plus `report.json`.
"""
import argparse
import html
import json
import os
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def build_report_data(chara_path, faces_path, motions_path, chars_dir):
    with open(chara_path, "rb") as f:
        charas = tomllib.load(f)["chara"]
    faces = {}
    if os.path.exists(faces_path):
        with open(faces_path, "rb") as f:
            for e in tomllib.load(f).get("face", []):
                faces[int(e["ds_id"])] = e
    motions = []
    if os.path.exists(motions_path):
        with open(motions_path, "rb") as f:
            motions = tomllib.load(f).get("motion", [])

    models_dir = os.path.join(chars_dir, "models") if chars_dir else ""
    built_spm = set()
    if models_dir and os.path.isdir(models_dir):
        built_spm = {os.path.splitext(fn)[0] for fn in os.listdir(models_dir) if fn.endswith(".spm")}

    mot_by_ch = {}
    for m in motions:
        code = m.get("ds_code", "")
        if len(code) >= 3 and code[0] == "M" and code[1:3].isdigit():
            ch = f"C{code[1:3]}"
            st = mot_by_ch.setdefault(ch, {"swap": 0, "ds_only": 0})
            if m.get("status") == "swap":
                st["swap"] += 1
            else:
                st["ds_only"] += 1

    rows = []
    all_chapters = set()
    for c in sorted(charas, key=lambda x: int(x["ds_id"])):
        cid = os.path.basename(c["ds_file"]).split(".")[0]
        ds_id = int(c["ds_id"])
        fc = faces.get(ds_id)
        chapters = list(c.get("ds_chapters", []))
        all_chapters.update(chapters)
        rows.append(
            {
                "ds_id": ds_id,
                "cid": cid,
                "kind": c.get("ds_kind", ""),
                "status": c.get("status", "ds-only"),
                "confidence": c.get("confidence", "-"),
                "ps2_gig": c.get("ps2_gig", "-"),
                "ps2_name_ids": c.get("ps2_name_ids", []),
                "has_spm": cid in built_spm,
                "has_face": fc is not None and bool(fc.get("expr0_sha") or fc.get("expr1_sha")),
                "has_blink": fc is not None and bool(fc.get("blink_half_sha") or fc.get("blink_full_sha")),
                "chapters": chapters,
            }
        )

    chapter_rows = []
    for ch in sorted(all_chapters):
        in_ch = [r for r in rows if ch in r["chapters"]]
        sw = sum(1 for r in in_ch if r["status"] == "swap")
        sw_h = sum(1 for r in in_ch if r["status"] == "swap" and r["confidence"] == "high")
        spm = sum(1 for r in in_ch if r["has_spm"])
        fc = sum(1 for r in in_ch if r["has_face"])
        bl = sum(1 for r in in_ch if r["has_blink"])
        ms = mot_by_ch.get(ch, {"swap": 0, "ds_only": 0})
        chapter_rows.append(
            {
                "chapter": ch,
                "ds_total": len(in_ch),
                "swap": sw,
                "swap_high": sw_h,
                "ds_only": len(in_ch) - sw,
                "built_spm": spm,
                "face": fc,
                "blink": bl,
                "motions_swap": ms["swap"],
                "motions_ds_only": ms["ds_only"],
            }
        )

    summary = {
        "ds_total": len(rows),
        "swap_total": sum(1 for r in rows if r["status"] == "swap"),
        "swap_high": sum(1 for r in rows if r["status"] == "swap" and r["confidence"] == "high"),
        "ds_only": sum(1 for r in rows if r["status"] != "swap"),
        "built_spm": sum(1 for r in rows if r["has_spm"]),
        "with_face": sum(1 for r in rows if r["has_face"]),
        "with_blink": sum(1 for r in rows if r["has_blink"]),
        "motions_swap": sum(1 for m in motions if m.get("status") == "swap"),
        "motions_total": len(motions),
        "chapters_covered": len(chapter_rows),
    }
    return {"summary": summary, "chapters": chapter_rows, "characters": rows}


def render_html(data):
    s = data["summary"]
    ch_trs = []
    for c in data["chapters"]:
        pct = (100.0 * c["swap"] / c["ds_total"]) if c["ds_total"] else 0.0
        ch_trs.append(
            f"<tr><td><b>{html.escape(c['chapter'])}</b></td><td>{c['ds_total']}</td>"
            f"<td>{c['swap']} ({pct:.0f}%)</td><td>{c['swap_high']}</td><td>{c['ds_only']}</td>"
            f"<td>{c['built_spm']}</td><td>{c['face']}</td><td>{c['blink']}</td>"
            f"<td>{c['motions_swap']}/{c['motions_swap'] + c['motions_ds_only']}</td></tr>"
        )
    char_trs = []
    for r in data["characters"]:
        cls = "ok" if r["status"] == "swap" and r["confidence"] == "high" else ("warn" if r["status"] == "swap" else "muted")
        nids = ",".join(str(x) for x in r["ps2_name_ids"]) or "-"
        chs = ",".join(r["chapters"])
        char_trs.append(
            f"<tr class='{cls}'><td>{r['ds_id']}</td><td><code>{html.escape(r['cid'])}</code></td>"
            f"<td>{html.escape(r['kind'])}</td><td>{html.escape(r['status'])} ({html.escape(r['confidence'])})</td>"
            f"<td><code>{html.escape(r['ps2_gig'])}</code></td><td>{html.escape(nids)}</td>"
            f"<td>{'yes' if r['has_spm'] else '-'}</td>"
            f"<td>{'yes' if r['has_face'] else '-'}</td>"
            f"<td>{'yes' if r['has_blink'] else '-'}</td>"
            f"<td class='chs'>{html.escape(chs)}</td></tr>"
        )
    return f"""<!doctype html>
<html lang="ru">
<head>
<meta charset="utf-8">
<title>Sunpetal — У5.15 Отчёт по персонажам (главы 0…18)</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, sans-serif; margin: 24px; color: #1f2328; }}
  h1, h2 {{ margin: 0 0 12px; }}
  .cards {{ display: flex; flex-wrap: wrap; gap: 12px; margin: 12px 0 24px; }}
  .card {{ background: #f6f8fa; border: 1px solid #d0d7de; border-radius: 8px; padding: 10px 14px; min-width: 120px; }}
  .card b {{ display: block; font-size: 20px; }}
  table {{ border-collapse: collapse; width: 100%; margin-bottom: 24px; font-size: 13px; }}
  th, td {{ border: 1px solid #d0d7de; padding: 4px 8px; text-align: left; }}
  th {{ background: #f6f8fa; position: sticky; top: 0; }}
  tr.ok td {{ background: #eefbf0; }}
  tr.warn td {{ background: #fff8e6; }}
  tr.muted td {{ background: #f6f8fa; color: #57606a; }}
  td.chs {{ font-size: 11px; color: #57606a; }}
</style>
</head>
<body>
<h1>Sunpetal — У5.15 Раскатка персонажей по главам</h1>
<div class="cards">
  <div class="card"><span>Персонажей DS</span><b>{s['ds_total']}</b></div>
  <div class="card"><span>С парой PS2</span><b>{s['swap_total']} ({s['swap_high']} high)</b></div>
  <div class="card"><span>Только DS</span><b>{s['ds_only']}</b></div>
  <div class="card"><span>Собранных SPM2</span><b>{s['built_spm']}</b></div>
  <div class="card"><span>Лица / мигание</span><b>{s['with_face']} / {s['with_blink']}</b></div>
  <div class="card"><span>Движения</span><b>{s['motions_swap']} / {s['motions_total']}</b></div>
  <div class="card"><span>Глав</span><b>{s['chapters_covered']}</b></div>
</div>
<h2>По главам</h2>
<table>
<thead><tr><th>Глава</th><th>DS всего</th><th>Swap</th><th>High</th><th>DS-only</th><th>SPM2</th><th>Face</th><th>Blink</th><th>Движения</th></tr></thead>
<tbody>{''.join(ch_trs)}</tbody>
</table>
<h2>Все персонажи (85)</h2>
<table>
<thead><tr><th>ID</th><th>Модель</th><th>Класс</th><th>Статус</th><th>PS2 GIG</th><th>name_id</th><th>SPM2</th><th>Face</th><th>Blink</th><th>Главы</th></tr></thead>
<tbody>{''.join(char_trs)}</tbody>
</table>
</body>
</html>
"""


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--chara", default=os.path.join(ROOT, "data", "ult", "chara.toml"))
    ap.add_argument("--faces", default=os.path.join(ROOT, "data", "ult", "faces.toml"))
    ap.add_argument("--motions", default=os.path.join(ROOT, "data", "ult", "motions.toml"))
    ap.add_argument("--chars-dir", default=os.path.join(ROOT, "build", "ult", "chars"))
    ap.add_argument("--out", default=os.path.join(ROOT, "build", "ult", "chars", "report.html"))
    args = ap.parse_args(argv)

    data = build_report_data(args.chara, args.faces, args.motions, args.chars_dir)
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        f.write(render_html(data))
    json_out = os.path.splitext(args.out)[0] + ".json"
    with open(json_out, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=2)
    s = data["summary"]
    print(
        f"У5.15 report: {s['chapters_covered']} chapters, {s['swap_total']}/{s['ds_total']} swap "
        f"({s['built_spm']} spm, {s['with_face']} face, {s['with_blink']} blink, "
        f"{s['motions_swap']}/{s['motions_total']} motions) -> {args.out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
