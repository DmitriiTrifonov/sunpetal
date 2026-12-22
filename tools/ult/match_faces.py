#!/usr/bin/env python3
"""Match DS SETFACE2/WINK characters to PS2 FaceDisp/Blink textures (docs/ULTIMATE-IMPORT.md, У5.9).

    match_faces.py EXPORT_DIR [--chara data/ult/chara.toml] [--y85 OUT_Y85/faces.tsv] [--out data/ult/faces.toml]

Reads `data/ult/chara.toml` (`ds_id` <-> `ps2_name_ids`) and `EXPORT_DIR/scenes/*.json`
(`chara[].face` / `chara[].blink` sha1s, offsets, sizes). If `--y85` is provided (from
`sunpetal-ee/tools/y85_faces.py`), overlays `scenes_agree` / `confidence` / `rule`.
Otherwise applies the Y-85/F-309 rule directly:
  ds_expr 0 -> left  (fallback center, right)   [92.2% agreement]
  ds_expr 1 -> right (fallback center, left)    [94.7% agreement]
  blink: WCharaBlinkTextureHeader (half, full), auto mBlinkCounter=182 (~3s @ 60Hz)
"""
import argparse
import collections
import glob
import json
import os
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))


def collect_ps2_faces(export_dir):
    """Return {name_id: {'left': Counter, 'center': Counter, 'right': Counter, 'half': Counter, 'full': Counter, 'scenes': set}}."""
    out = collections.defaultdict(
        lambda: {
            "left": collections.Counter(),
            "center": collections.Counter(),
            "right": collections.Counter(),
            "half": collections.Counter(),
            "full": collections.Counter(),
            "scenes": set(),
            "attr": None,
            "num": None,
        }
    )
    for p in sorted(glob.glob(os.path.join(export_dir, "scenes", "*.json"))):
        sc = os.path.splitext(os.path.basename(p))[0]
        with open(p, encoding="utf-8") as f:
            data = json.load(f)
        for ch in data.get("chara", []):
            nid = ch.get("name_id")
            if nid is None or nid == 65535:
                continue
            fc = ch.get("face")
            bl = ch.get("blink")
            if not fc and not bl:
                continue
            rec = out[int(nid)]
            rec["scenes"].add(sc)
            if fc and fc.get("textures"):
                if rec["attr"] is None:
                    rec["attr"] = int(fc.get("attr", 0))
                    rec["num"] = int(fc.get("num", 0))
                for k in ("left", "center", "right"):
                    t = fc["textures"].get(k)
                    if t and t.get("sha1"):
                        rec[k][t["sha1"]] += 1
            if bl and bl.get("textures"):
                for k in ("half", "full"):
                    t = bl["textures"].get(k)
                    if t and t.get("sha1"):
                        rec[k][t["sha1"]] += 1
    return out


def top_sha(counter):
    if not counter:
        return None
    return sorted(counter.items(), key=lambda kv: (-kv[1], kv[0]))[0][0]


def choose_dir(ps2_rec, expr):
    order = ("left", "center", "right") if expr == 0 else ("right", "center", "left")
    for k in order:
        sha = top_sha(ps2_rec[k])
        if sha:
            return k, sha, (k != order[0])
    return None, None, False


def build_table(chara_path, export_dir, y85_tsv=None):
    with open(chara_path, "rb") as f:
        charas = tomllib.load(f)["chara"]
    ps2_faces = collect_ps2_faces(export_dir)
    y85 = {}
    if y85_tsv and os.path.exists(y85_tsv):
        import csv

        with open(y85_tsv, encoding="utf-8") as f:
            for r in csv.DictReader(f, delimiter="\t"):
                if r["ds_char"].isdigit() and r["ds_expr"].isdigit():
                    y85[(int(r["ds_char"]), int(r["ds_expr"]))] = r

    entries = []
    with_face = 0
    with_blink = 0
    for c in sorted(charas, key=lambda x: int(x["ds_id"])):
        if c.get("status") != "swap":
            continue
        ds_id = int(c["ds_id"])
        nids = [int(n) for n in c.get("ps2_name_ids", [])]
        # Prefer the first name_id that actually has face or blink data
        nid = None
        for cand in nids:
            if cand in ps2_faces:
                nid = cand
                break
        if nid is None:
            continue
        rec = ps2_faces[nid]
        d0, s0, fb0 = choose_dir(rec, 0)
        d1, s1, fb1 = choose_dir(rec, 1)
        bh = top_sha(rec["half"])
        bf = top_sha(rec["full"])
        if not (s0 or s1 or bh or bf):
            continue
        if s0 or s1:
            with_face += 1
        if bh or bf:
            with_blink += 1
        y0 = y85.get((ds_id, 0))
        y1 = y85.get((ds_id, 1))
        entries.append(
            {
                "ds_id": ds_id,
                "ds_file": c["ds_file"],
                "ps2_gig": c["ps2_gig"],
                "ps2_name_id": nid,
                "scenes": len(rec["scenes"]),
                "expr0_dir": d0 or "",
                "expr0_sha": (y0["texture_sha"] if y0 and y0["texture_sha"] != "-" else s0) or "",
                "expr0_fallback": fb0,
                "expr1_dir": d1 or "",
                "expr1_sha": (y1["texture_sha"] if y1 and y1["texture_sha"] != "-" else s1) or "",
                "expr1_fallback": fb1,
                "blink_half_sha": bh or "",
                "blink_full_sha": bf or "",
                "source": "y85" if (y0 or y1) else "export_scenes+y85_rule",
            }
        )
    return entries, with_face, with_blink


def render_toml(entries, with_face, with_blink):
    lines = [
        "# Лица и мигание персонажей DS <-> PS2 (У5.9, tools/ult/match_faces.py; руками не править).",
        "# Правило Y-85/F-309: ds_expr 0 -> left (fallback center/right), ds_expr 1 -> right (fallback center/left).",
        "# Мигание PS2: WCharaBlinkTextureHeader (half/full), авто mBlinkCounter=182 (~3 с @ 60 Гц).",
        "version = 1",
        "",
        "[summary]",
        f"total = {len(entries)}",
        f"with_face = {with_face}",
        f"with_blink = {with_blink}",
        "blink_counter = 182",
        "",
    ]
    for e in entries:
        lines.extend(
            [
                "[[face]]",
                f"ds_id = {e['ds_id']}",
                f'ds_file = "{e["ds_file"]}"',
                f'ps2_gig = "{e["ps2_gig"]}"',
                f"ps2_name_id = {e['ps2_name_id']}",
                f"scenes = {e['scenes']}",
                f'expr0_dir = "{e["expr0_dir"]}"',
                f'expr0_sha = "{e["expr0_sha"]}"',
                f"expr0_fallback = {'true' if e['expr0_fallback'] else 'false'}",
                f'expr1_dir = "{e["expr1_dir"]}"',
                f'expr1_sha = "{e["expr1_sha"]}"',
                f"expr1_fallback = {'true' if e['expr1_fallback'] else 'false'}",
                f'blink_half_sha = "{e["blink_half_sha"]}"',
                f'blink_full_sha = "{e["blink_full_sha"]}"',
                f'source = "{e["source"]}"',
                "",
            ]
        )
    return "\n".join(lines)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("export_dir")
    ap.add_argument("--chara", default=os.path.join(ROOT, "data", "ult", "chara.toml"))
    ap.add_argument("--y85", default=None)
    ap.add_argument("--out", default=os.path.join(ROOT, "data", "ult", "faces.toml"))
    args = ap.parse_args(argv)
    entries, with_face, with_blink = build_table(args.chara, args.export_dir, args.y85)
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        f.write(render_toml(entries, with_face, with_blink))
    print(f"У5.9 faces.toml: {len(entries)} chars (face={with_face}, blink={with_blink}) -> {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
