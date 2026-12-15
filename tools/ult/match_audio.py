#!/usr/bin/env python3
"""У7.6: пары звука DS ↔ PS2 и `data/ult/audio.toml`.

Берёт готовые пары `sunpetal-ee` Y-82/Y-84 (скриптовые кандидаты: `PLAYBGM`/`PLAYSE` ↔
`Pcm`/`Seq`/`SeInfo`), проверяет метаданные длительности PCM-треков, считает огибающую
PS2-тонов VAB для эффектов (огибающая/хромаграмма DS — если дан каталог `--ds-wav`,
иначе честно помечается `no_ds_wav`: рендер DS-треков — шаг У7.2) и пишет:

    data/ult/audio.toml            — пары BGM/ambient/SE, правила, спорные поля;
    data/ult/audio_disputed.tsv    — лист автору (У7.15): не-high и нерешённые пары.

Запуск:
    python3 tools/ult/match_audio.py [--ee ../sunpetal-ee] [--out data/ult/audio.toml]
                                     [--disputed data/ult/audio_disputed.tsv] [--ds-wav DIR]
                                     [--ps2-wav DIR]

Два прогона дают одинаковые файлы. Только читает выгрузку `sunpetal-ee`.
"""
import argparse
import array
import csv
import hashlib
import json
import math
import os
import re
import shutil
import sys
import wave
from collections import Counter

try:
    import numpy as np
except Exception:  # pragma: no cover - огибающая и TOML работают без numpy, хромаграмма нет
    np = None

DEFAULT_EE = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "..", "sunpetal-ee")
DEFAULT_OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "data", "ult", "audio.toml")
DEFAULT_DISPUTED = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "data", "ult", "audio_disputed.tsv")
ENVELOPE_BINS = 16


def read_tsv(path):
    rows = []
    with open(path, encoding="utf-8", newline="") as f:
        lines = [line for line in f if line.strip() and not line.startswith("#")]
    for r in csv.DictReader(lines, delimiter="\t"):
        rows.append({k: (v or "").strip() for k, v in r.items()})
    return rows


def pcm_track_id(name):
    """`PCM0.BIN#21` -> `pcm0:21` (id в секции AUDI)."""
    m = re.fullmatch(r"PCM([0-2])\.BIN#(\d+)", name.strip())
    if not m:
        raise ValueError(f"not a PCM track id: {name!r}")
    return f"pcm{m.group(1)}:{m.group(2)}"


def split_ps2_ids(text):
    return [x.strip() for x in text.split("|") if x.strip() and x.strip() != "-"]


def read_wav_mono(path, max_seconds=None):
    """PCM16 WAV -> (sample_rate, array('h') mono)."""
    with wave.open(path, "rb") as w:
        if w.getsampwidth() != 2:
            raise ValueError(f"{path}: only 16-bit PCM is supported")
        ch = w.getnchannels()
        rate = w.getframerate()
        n = w.getnframes()
        if max_seconds:
            n = min(n, int(rate * max_seconds))
        raw = w.readframes(n)
    a = array.array("h")
    a.frombytes(raw)
    if sys.byteorder != "little":
        a.byteswap()
    if ch == 1:
        return rate, a
    mono = array.array("h")
    for i in range(0, len(a) - ch + 1, ch):
        mono.append(int(sum(a[i:i + ch]) / ch))
    return rate, mono


def envelope(samples, bins=ENVELOPE_BINS):
    """Нормированная RMS-огибающая (0..1) по bins отрезкам."""
    n = len(samples)
    if n == 0:
        return [0.0] * bins
    out = []
    for i in range(bins):
        a = i * n // bins
        b = (i + 1) * n // bins
        if b <= a:
            out.append(0.0)
            continue
        s = 0.0
        for x in samples[a:b]:
            s += float(x) * float(x)
        out.append(math.sqrt(s / (b - a)))
    mx = max(out)
    if mx <= 0.0:
        return [0.0] * bins
    return [round(v / mx, 3) for v in out]


def envelope_corr(a, b):
    """Корреляция Пирсона двух огибающих (одинаковой длины)."""
    if not a or not b or len(a) != len(b):
        return 0.0
    ma = sum(a) / len(a)
    mb = sum(b) / len(b)
    num = sum((x - ma) * (y - mb) for x, y in zip(a, b))
    da = math.sqrt(sum((x - ma) ** 2 for x in a))
    db = math.sqrt(sum((y - mb) ** 2 for y in b))
    return round(num / (da * db), 4) if da > 0 and db > 0 else 0.0


def chroma(samples, rate, max_seconds=20.0, bins=12):
    """Хромаграмма 12 классов высоты (FFT 55..2000 Гц, окно Хэнна); None без numpy."""
    if np is None:
        return None
    n = min(len(samples), int(rate * max_seconds))
    if n < 16:
        return [0.0] * bins
    x = np.asarray(samples[:n], dtype=np.float64)
    x = (x - x.mean()) * np.hanning(n)
    mag = np.abs(np.fft.rfft(x))
    freqs = np.fft.rfftfreq(n, 1.0 / rate)
    mask = (freqs >= 55.0) & (freqs <= 2000.0)
    f = freqs[mask]
    p = mag[mask] ** 2
    midi = 69.0 + 12.0 * np.log2(f / 440.0)
    pc = np.mod(np.round(midi).astype(int), bins)
    out = np.zeros(bins)
    np.add.at(out, pc, p)
    total = float(out.sum())
    if total <= 0.0:
        return [0.0] * bins
    return [round(float(v / total), 4) for v in out]


def chroma_corr(a, b):
    if not a or not b or len(a) != len(b):
        return 0.0
    num = sum(x * y for x, y in zip(a, b))
    da = math.sqrt(sum(x * x for x in a))
    db = math.sqrt(sum(y * y for y in b))
    return round(num / (da * db), 4) if da > 0 and db > 0 else 0.0


def parse_conflict_overrides(text):
    """`C11:PCM2.BIN#3(...);C15:PCM1.BIN#21(...)` -> {'C11': 'pcm2:3', ...}."""
    out = {}
    for part in text.split(";"):
        m = re.match(r"^([A-Za-z0-9_]+)(?:\([^)]*\))?:(PCM[0-2]\.BIN#\d+)", part.strip())
        if m:
            out[m.group(1)] = pcm_track_id(m.group(2))
    return out


def tone_for_program(vab, prog, note):
    """Первый используемый тон программы, покрывающий note (иначе первый используемый)."""
    tones = [t for t in vab.get("tones", []) if int(t["index"]) // 16 == prog and int(t["vag"]) != 0]
    if not tones:
        return None
    for t in tones:
        if int(t["min"]) <= note <= int(t["max"]):
            return t
    return tones[0]


def load_pcm_meta(ee):
    meta = {}
    path = os.path.join(ee, "out/export/v1/audio/pcm.tsv")
    for r in read_tsv(path):
        tid = pcm_track_id(f"{r['file']}#{r['index']}")
        size = int(r["size"])
        rate = int(r["rate"])
        ch = int(r["channels"])
        dur = size / float(rate * ch * 2)
        meta[tid] = {
            "seconds": float(r["seconds"]),
            "computed": round(dur, 4),
            "duration_ok": abs(dur - float(r["seconds"])) <= 0.15,
            "rate": rate,
            "channels": ch,
            "size": size,
        }
    return meta


def load_seq_meta(ee):
    path = os.path.join(ee, "out/export/v1/audio/seq.json")
    if not os.path.isfile(path):
        return {}
    with open(path, encoding="utf-8") as f:
        return {int(x["id"]): x for x in json.load(f)}


def tone_wav_path(ee, bank, tone_index):
    return os.path.join(ee, f"out/export/v1/audio/vab/{bank}/tone_{tone_index:03d}.wav")


def analyze_tone(ee, bank, prog, note):
    """Находит VAB-тон и считает его длительность/огибающую; возвращает dict."""
    vpath = os.path.join(ee, f"out/export/v1/audio/vab/{bank}/vab.json")
    if not os.path.isfile(vpath):
        return {"tone_index": None, "tone_wav": None, "duration_ms": None, "envelope": None, "envelope_ok": False}
    with open(vpath, encoding="utf-8") as f:
        vab = json.load(f)
    tone = tone_for_program(vab, prog, note)
    if tone is None:
        return {"tone_index": None, "tone_wav": None, "duration_ms": None, "envelope": None, "envelope_ok": False}
    idx = int(tone["index"])
    path = tone_wav_path(ee, bank, idx)
    rel = os.path.relpath(path, ee).replace(os.sep, "/")
    if not os.path.isfile(path):
        return {"tone_index": idx, "tone_wav": rel, "duration_ms": None, "envelope": None, "envelope_ok": False}
    rate, samples = read_wav_mono(path)
    env = envelope(samples)
    peak = max((abs(int(x)) for x in samples), default=0)
    return {
        "tone_index": idx,
        "tone_wav": rel,
        "duration_ms": round(len(samples) * 1000.0 / rate, 1),
        "envelope": env,
        "envelope_ok": peak > 100 and len(samples) > 0,
    }


def build(ee, ds_wav_dir=None, ps2_wav_dir=None):
    """Собирает модель audio.toml и строки листа спорных."""
    y84 = read_tsv(os.path.join(ee, "out/y84/bgm_resolved.tsv"))
    y82 = read_tsv(os.path.join(ee, "out/y82/se_pairs.tsv"))
    conflicts = {int(r["ds_bgm"]): r for r in read_tsv(os.path.join(ee, "out/y84/conflicts.tsv")) if r["ds_bgm"].isdigit()}
    pcm_meta = load_pcm_meta(ee)
    load_seq_meta(ee)

    bgm, ambient, controls = [], [], []
    disputed = []
    for r in y84:
        ds_raw = r["ds_bgm"]
        conf = r["confidence"]
        source = r["source"]
        kind = r["ps2_kind"]
        ps2_raw = r["ps2_id"]
        rule = r["rule"]
        if ds_raw.startswith("ambient_se:"):
            ids = split_ps2_ids(ps2_raw)
            tracks = [pcm_track_id(x) for x in ids] if kind == "PCM" else []
            durations = [pcm_meta[t]["seconds"] for t in tracks if t in pcm_meta]
            env = None
            if ds_wav_dir:
                p = os.path.join(ds_wav_dir, f"{ds_raw.replace(':', '_')}.wav")
                if os.path.isfile(p):
                    rate, smp = read_wav_mono(p, 20.0)
                    env = envelope(smp)
            entry = {
                "ds_id": ds_raw,
                "ps2_kind": kind.lower() if kind != "-" else "",
                "tracks": tracks,
                "confidence": conf,
                "source": source,
                "duration_ok": bool(tracks) and all(t in pcm_meta and pcm_meta[t]["duration_ok"] for t in tracks),
                "durations": [round(x, 1) for x in durations],
                "audio_check": "ps2_envelope" if env else "duration_only",
                "rule": rule,
            }
            ambient.append(entry)
            if conf != "high":
                disputed.append(("ambient_se", ds_raw, ps2_raw, conf, rule))
            continue
        if kind == "control" or not ds_raw.isdigit():
            controls.append({"ds_id": ds_raw, "kind": kind, "ps2_id": ps2_raw, "rule": rule})
            continue
        ds_id = int(ds_raw)
        if kind == "PCM":
            ids = split_ps2_ids(ps2_raw)
            tracks = [pcm_track_id(x) for x in ids]
        else:
            tracks = []
        durations = [pcm_meta[t]["seconds"] for t in tracks if t in pcm_meta]
        overrides = {}
        if ds_id in conflicts:
            overrides = parse_conflict_overrides(conflicts[ds_id].get("per_chapter_map", ""))
        entry = {
            "ds_id": ds_id,
            "ps2_kind": kind.lower() if kind != "-" else "",
            "tracks": tracks,
            "confidence": conf,
            "source": source,
            "duration_ok": bool(tracks) and all(t in pcm_meta and pcm_meta[t]["duration_ok"] for t in tracks),
            "durations": [round(x, 1) for x in durations],
            "audio_check": "duration_only",
            "rule": rule,
        }
        if overrides:
            entry["per_chapter"] = overrides
        # необязательная сверка с DS/PS2 WAV (У7.2); без них — duration_only
        if ds_wav_dir:
            ds_wav = os.path.join(ds_wav_dir, f"bgm_{ds_id}.wav")
            ps2_map = {}
            for t in tracks:
                cand = []
                if ps2_wav_dir:
                    cand.append(os.path.join(ps2_wav_dir, t.replace(":", "_") + ".wav"))
                cand.append(os.path.join(ee, "out/pcm", t.replace(":", "_") + ".wav"))
                for p in cand:
                    if os.path.isfile(p):
                        ps2_map[t] = p
                        break
            if os.path.isfile(ds_wav) and ps2_map:
                rate, ds_s = read_wav_mono(ds_wav, 20.0)
                ds_ch = chroma(ds_s, rate)
                best = None
                for t, p in sorted(ps2_map.items()):
                    prate, ps2_s = read_wav_mono(p, 20.0)
                    ch = chroma(ps2_s, prate)
                    score = chroma_corr(ds_ch, ch)
                    if best is None or score > best[0]:
                        best = (score, t)
                entry["audio_check"] = "chroma_cmp"
                entry["chroma_corr"] = best[0]
                entry["chroma_track"] = best[1]
        bgm.append(entry)
        if conf != "high":
            disputed.append(("bgm", str(ds_id), ps2_raw, conf, rule))

    se, se_unmatched = [], []
    for r in y82:
        ds_id = int(r["ds_se"])
        conf = r["confidence"]
        ps2_raw = r["ps2_se"]
        if conf in ("high", "medium") and ps2_raw.isdigit():
            ps2_id = int(ps2_raw)
            bank = int(r["vab_bank"])
            prog = int(r["prog"])
            note = int(r["note"])
            feats = analyze_tone(ee, bank, prog, note)
            entry = {
                "ds_id": ds_id,
                "ps2_se": ps2_id,
                "vab_bank": bank,
                "prog": prog,
                "note": note,
                "tone_index": feats["tone_index"],
                "tone_wav": feats["tone_wav"],
                "duration_ms": feats["duration_ms"],
                "envelope": feats["envelope"],
                "confidence": conf,
                "rule": r["rule"],
                "audio_check": "ps2_envelope_only",
            }
            if ds_wav_dir:
                p = os.path.join(ds_wav_dir, f"se_{ds_id}.wav")
                if os.path.isfile(p):
                    rate, smp = read_wav_mono(p)
                    ds_env = envelope(smp)
                    if feats["envelope"]:
                        entry["envelope_corr"] = envelope_corr(ds_env, feats["envelope"])
                        entry["audio_check"] = "envelope_cmp"
            se.append(entry)
            # кластер 68/391/408/409 -> se#248 в Y-82 отмечен как непроверенный
            if ds_id in (68, 391, 408, 409):
                disputed.append(("se", str(ds_id), str(ps2_id), "medium", "cluster_68_391_408_409_unverified(Y-82 F-306)"))
            elif conf != "high":
                disputed.append(("se", str(ds_id), str(ps2_id), conf, r["rule"]))
        else:
            guess = ps2_raw.lstrip("?") if ps2_raw not in ("", "-") else ""
            se_unmatched.append({
                "ds_id": ds_id,
                "ps2_guess": int(guess) if guess.isdigit() else None,
                "confidence": conf,
                "rule": r["rule"],
            })
            disputed.append(("se", str(ds_id), ps2_raw if ps2_raw != "-" else "", conf, r["rule"]))

    bgm.sort(key=lambda e: e["ds_id"])
    ambient.sort(key=lambda e: e["ds_id"])
    se.sort(key=lambda e: e["ds_id"])
    se_unmatched.sort(key=lambda e: e["ds_id"])
    disputed.sort(key=lambda x: (0 if x[0] == "bgm" else 1 if x[0] == "se" else 2, int(x[1]) if x[1].lstrip("-").isdigit() else 0, x[1], x[2]))

    valid_bgm = [e for e in bgm if 0 <= e["ds_id"] < 0x47]
    paired = [e for e in valid_bgm if e["tracks"]]
    bgm_conf = Counter(e["confidence"] for e in valid_bgm)
    se_conf = Counter(e["confidence"] for e in se)
    se_conf["unknown"] += len(se_unmatched)
    summary = {
        "bgm_total": len(valid_bgm),
        "bgm_paired": len(paired),
        "bgm_share": round(len(paired) / len(valid_bgm), 4) if valid_bgm else 0.0,
        "bgm_high": bgm_conf.get("high", 0),
        "bgm_medium": bgm_conf.get("medium", 0),
        "bgm_per_chapter": bgm_conf.get("per_chapter", 0),
        "bgm_ds_only": bgm_conf.get("ds-only", 0),
        "bgm_unknown": bgm_conf.get("unknown", 0),
        "ambient_total": len(ambient),
        "ambient_paired": sum(1 for e in ambient if e["tracks"]),
        "se_freq_total": len(se) + len(se_unmatched),
        "se_paired": len(se),
        "se_share": round(len(se) / (len(se) + len(se_unmatched)), 4) if (se or se_unmatched) else 0.0,
        "se_high": se_conf.get("high", 0),
        "se_medium": se_conf.get("medium", 0),
        "se_unknown": se_conf.get("unknown", 0),
        "disputed_rows": len(disputed),
        "ds_wav_used": 0 if not ds_wav_dir else sum(1 for e in bgm + se if "chroma_corr" in e or "envelope_corr" in e),
        "controls": len(controls),
    }
    return {"summary": summary, "bgm": bgm, "ambient": ambient, "controls": controls, "se": se, "se_unmatched": se_unmatched}, disputed


def toml_str(s):
    return json.dumps(str(s), ensure_ascii=False)


def dump_toml(model):
    """Детерминированный TOML (без внешнего писателя)."""
    out = ["# Пары звука DS <-> PS2 (У7.6, tools/ult/match_audio.py; руками не править).", "version = 1", ""]
    s = model["summary"]
    out.append("[summary]")
    for k in sorted(s):
        out.append(f"{k} = {s[k] if not isinstance(s[k], str) else toml_str(s[k])}")
    out.append("")
    if model["controls"]:
        out.append("[[control]]")
        for c in model["controls"]:
            out.append(f"ds_id = {int(c['ds_id']) if c['ds_id'].lstrip('-').isdigit() else toml_str(c['ds_id'])}")
            out.append(f"kind = {toml_str(c['kind'])}")
            out.append(f"ps2_id = {toml_str(c['ps2_id'])}")
            out.append(f"rule = {toml_str(c['rule'])}")
            out.append("")
    for e in model["bgm"]:
        out.append("[[bgm]]")
        out.append(f"ds_id = {e['ds_id']}")
        out.append(f"ps2_kind = {toml_str(e['ps2_kind'])}")
        out.append("tracks = [" + ", ".join(toml_str(x) for x in e["tracks"]) + "]")
        out.append("durations = [" + ", ".join(str(x) for x in e["durations"]) + "]")
        out.append(f"duration_ok = {'true' if e['duration_ok'] else 'false'}")
        out.append(f"confidence = {toml_str(e['confidence'])}")
        out.append(f"source = {toml_str(e['source'])}")
        out.append(f"audio_check = {toml_str(e['audio_check'])}")
        if "chroma_corr" in e:
            out.append(f"chroma_corr = {e['chroma_corr']}")
            out.append(f"chroma_track = {toml_str(e['chroma_track'])}")
        out.append(f"rule = {toml_str(e['rule'])}")
        if "per_chapter" in e:
            out.append("[bgm.per_chapter]")
            for k in sorted(e["per_chapter"]):
                out.append(f"{k} = {toml_str(e['per_chapter'][k])}")
        out.append("")
    for e in model["ambient"]:
        out.append("[[ambient]]")
        out.append(f"ds_id = {toml_str(e['ds_id'])}")
        out.append(f"ps2_kind = {toml_str(e['ps2_kind'])}")
        out.append("tracks = [" + ", ".join(toml_str(x) for x in e["tracks"]) + "]")
        out.append("durations = [" + ", ".join(str(x) for x in e["durations"]) + "]")
        out.append(f"duration_ok = {'true' if e['duration_ok'] else 'false'}")
        out.append(f"confidence = {toml_str(e['confidence'])}")
        out.append(f"source = {toml_str(e['source'])}")
        out.append(f"audio_check = {toml_str(e['audio_check'])}")
        out.append(f"rule = {toml_str(e['rule'])}")
        out.append("")
    for e in model["se"]:
        out.append("[[se]]")
        out.append(f"ds_id = {e['ds_id']}")
        out.append(f"ps2_se = {e['ps2_se']}")
        out.append(f"vab_bank = {e['vab_bank']}")
        out.append(f"prog = {e['prog']}")
        out.append(f"note = {e['note']}")
        out.append(f"tone_index = {e['tone_index'] if e['tone_index'] is not None else '0'}")
        out.append(f"tone_wav = {toml_str(e['tone_wav'] or '')}")
        out.append(f"duration_ms = {e['duration_ms'] if e['duration_ms'] is not None else 0.0}")
        out.append("envelope = [" + ", ".join(str(x) for x in (e["envelope"] or [])) + "]")
        out.append(f"confidence = {toml_str(e['confidence'])}")
        out.append(f"audio_check = {toml_str(e['audio_check'])}")
        if "envelope_corr" in e:
            out.append(f"envelope_corr = {e['envelope_corr']}")
        out.append(f"rule = {toml_str(e['rule'])}")
        out.append("")
    return "\n".join(out).rstrip() + "\n"


def dump_disputed(rows):
    lines = ["kind\tds_id\tps2_guess\tconfidence\treason"]
    for kind, ds_id, guess, conf, reason in rows:
        lines.append("\t".join([kind, ds_id, guess, conf, reason]))
    return "\n".join(lines) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--ee", default=DEFAULT_EE, help="дерево sunpetal-ee (там out/y82, out/y84, out/export/v1)")
    ap.add_argument("--out", default=DEFAULT_OUT, help="выходной data/ult/audio.toml")
    ap.add_argument("--disputed", default=DEFAULT_DISPUTED, help="лист спорных для автора")
    ap.add_argument("--ds-wav", default=None, help="каталог DS-WAV (bgm_<id>.wav, se_<id>.wav) для сверки; нет — честно no_ds_wav")
    ap.add_argument("--ps2-wav", default=None, help="каталог PS2-WAV (pcm0_0.wav ...) для сверки с DS")
    a = ap.parse_args(argv)
    model, disputed = build(a.ee, a.ds_wav, a.ps2_wav)
    out = dump_toml(model)
    dis = dump_disputed(disputed)
    with open(a.out, "w", encoding="utf-8", newline="\n") as f:
        f.write(out)
    with open(a.disputed, "w", encoding="utf-8", newline="\n") as f:
        f.write(dis)
    s = model["summary"]
    print(json.dumps({
        "summary": s,
        "sha_audio_toml": hashlib.sha256(out.encode()).hexdigest()[:16],
        "sha_audio_disputed": hashlib.sha256(dis.encode()).hexdigest()[:16],
        "out": a.out,
        "disputed": a.disputed,
    }, indent=1, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
