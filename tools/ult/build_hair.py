#!/usr/bin/env python3
"""Build static GOM hair meshes (rest pose) for PS2 characters (docs/ULTIMATE-IMPORT.md, У5.12).

    build_hair.py EE_ROOT [--chara data/ult/chara.toml] [--out-tsv data/ult/hair.tsv] [--out-dir build/ult/chars/hair]

Reads the 26 GOM blobs (`0x89900` bytes each, `WCharaData +0x0c`) documented in `sunpetal-ee/notes/formats/gom.md`:
- writes `data/ult/hair.tsv` (26 metadata rows, safe for git)
- writes `<out-dir>/<Cnnn>.hair` (`SPHR` binary: `head_joint`, positions in head bone space, UV, RGBA, indices)
"""
import argparse
import glob
import hashlib
import json
import os
import struct
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
GOM_SIZE = 0x89900


def parse_gom_rest_mesh(blob):
    """Parse DrawType=1 ribbon rest-pose mesh directly from a `0x89900`-byte GOM blob."""
    if len(blob) != GOM_SIZE:
        raise ValueError(f"unexpected GOM size {len(blob):#x} != {GOM_SIZE:#x}")
    draw_type, _nodelen, total_tuft = struct.unpack_from("<ifi", blob, 0x40)
    head_joint = struct.unpack_from("<h", blob, 0x89490 + 0x10 + 2)[0]
    if draw_type != 1:
        raise ValueError(f"unsupported DrawType={draw_type}")
    tufts = []
    for i in range(total_tuft):
        base = 0x40 + 0x10 + i * 0x660
        node_sum = struct.unpack_from("<i", blob, base)[0]
        nodes = []
        for j in range(node_sum):
            nb = base + 0x20 + j * 0x50
            px, py, pz, _pw = struct.unpack_from("<4f", blob, nb)
            r, g, b, a = struct.unpack_from("<4B", blob, nb + 0x40)
            u, v = struct.unpack_from("<2f", blob, nb + 0x48)
            nodes.append((px, py, pz, u, v, r, g, b, a))
        tufts.append(nodes)
    verts = []
    idx = {}
    tris = []

    def add_v(v):
        k = v
        if k not in idx:
            idx[k] = len(verts)
            verts.append(v)
        return idx[k]

    for i in range(total_tuft - 1):
        t0, t1 = tufts[i], tufts[i + 1]
        n = min(len(t0), len(t1))
        for j in range(n - 1):
            a = add_v(t0[j])
            b = add_v(t0[j + 1])
            c = add_v(t1[j + 1])
            d = add_v(t1[j])
            tris.append((a, b, c))
            tris.append((a, c, d))
    return head_joint, verts, tris


def write_sphr(path, head_joint, verts, tris):
    buf = bytearray(b"SPHR")
    buf.extend(struct.pack("<HHII", 1, head_joint, len(verts), len(tris)))
    for px, py, pz, u, v, r, g, b, a in verts:
        buf.extend(struct.pack("<5f4B", px, py, pz, u, v, r, g, b, a))
    for i0, i1, i2 in tris:
        buf.extend(struct.pack("<3H", i0, i1, i2))
    with open(path, "wb") as f:
        f.write(buf)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("ee_root")
    ap.add_argument("--chara", default=os.path.join(ROOT, "data", "ult", "chara.toml"))
    ap.add_argument("--out-tsv", default=os.path.join(ROOT, "data", "ult", "hair.tsv"))
    ap.add_argument("--out-dir", default=os.path.join(ROOT, "build", "ult", "chars", "hair"))
    args = ap.parse_args(argv)

    with open(args.chara, "rb") as f:
        charas = [c for c in tomllib.load(f)["chara"] if c.get("status") == "swap"]
    nid_to_cid = {}
    for c in charas:
        cid = os.path.basename(c["ds_file"]).split(".")[0]
        for nid in c.get("ps2_name_ids", []):
            nid_to_cid.setdefault(int(nid), cid)

    roles_path = os.path.join(args.ee_root, "out", "assets", "roles.tsv")
    chara_recs = []
    with open(roles_path, encoding="utf-8") as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            if len(p) >= 5 and p[0] != "file" and p[4] == "Chara":
                chara_recs.append((p[0], int(p[1]), int(p[2]), int(p[3])))

    # Scene json metadata gives name_id per hair record via sha1 match
    ex_dir = os.path.join(args.ee_root, "out", "export", "v1", "scenes")
    sha_to_nid = {}
    for p in sorted(glob.glob(os.path.join(ex_dir, "*.json"))):
        sc = os.path.splitext(os.path.basename(p))[0]
        d = json.load(open(p, encoding="utf-8"))
        for ch in d.get("chara", []):
            h = ch.get("hair")
            if h and h.get("sha1"):
                sha_to_nid[(sc, h["sha1"][:10])] = ch.get("name_id")

    os.makedirs(args.out_dir, exist_ok=True)
    os.makedirs(os.path.dirname(args.out_tsv), exist_ok=True)

    file_cache = {}
    rows = []
    written_cids = set()
    for fn, idx, off, sz in chara_recs:
        if fn not in file_cache:
            ep = os.path.join(args.ee_root, "extract", "event", fn)
            if not os.path.exists(ep):
                ep = os.path.join(args.ee_root, "extract", "data", fn)
            file_cache[fn] = open(ep, "rb").read()
        rec = file_cache[fn][off : off + sz]
        if len(rec) < 0x30:
            continue
        slots = struct.unpack_from("<8I", rec, 0)
        if not (slots[3] and slots[4]):
            continue
        blob = rec[slots[3] : slots[3] + GOM_SIZE]
        sha10 = hashlib.sha1(blob).hexdigest()[:10]
        head_joint, verts, tris = parse_gom_rest_mesh(blob)
        sc = os.path.splitext(fn)[0]
        nid = sha_to_nid.get((sc, sha10))
        cid = nid_to_cid.get(int(nid)) if nid is not None else None
        rows.append((sc, idx, sha10, nid if nid is not None else -1, cid or "-", head_joint, len(verts), len(tris)))
        if cid and cid not in written_cids:
            write_sphr(os.path.join(args.out_dir, f"{cid}.hair"), head_joint, verts, tris)
            written_cids.add(cid)

    with open(args.out_tsv, "w", encoding="utf-8") as f:
        f.write("scene\trecord\tgom_sha1\tps2_name_id\tds_model\thead_joint\tverts\ttris\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")

    print(
        f"У5.12 hair: {len(rows)}/26 GOM records parsed, "
        f"{len(written_cids)} unique SPHR meshes -> {args.out_dir}, table -> {args.out_tsv}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
