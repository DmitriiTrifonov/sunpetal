#!/usr/bin/env python3
"""КТ У5.6 (ворота Р-2): сравнение основного пути (PS2 GIM, У5.5) и запасного (DS-кости по карте У5.2)
на трёх движениях (стойка M0101, ходьба M0102, катсцена C08_02).

    check_chars_gate_r2.py ROM.nds SAVE.sav CHARS_DIR [OUT_DIR]

Для каждого движения и каждого режима (`gim` и `ds-bones`) снимает `charbones draw`, печатает таблицу
метрик (медиана / p95 / max % роста по 5 костям + активные кости скелета) и сохраняет пары снимков
`{idle,walk,cutscene}_{gim,ds_bones}.png` в OUT_DIR (`artifacts/ult/u56_gate_r2/` по умолчанию).
"""
import json
import math
import os
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")


def run_mode(rom, save, chars_dir, out_dir, mode, scene, cmds, shot_name, motion_filter=None):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")
    env["SUNPETAL_ULT_ANIM_MODE"] = mode

    shot_path = os.path.join(out_dir, f"{shot_name}_{mode}.png")
    full_cmds = list(cmds) + [f"shot {shot_path}", "quit"]
    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", scene, "--autoplay", "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(full_cmds) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed ({mode}, {scene}): {r.stderr[-400:]}")

    samples = []
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        d = json.loads(line)
        for c in d.get("chars", []):
            if c.get("height_px", 0) <= 10.0:
                continue
            if motion_filter and c.get("motion") != motion_filter:
                continue
            samples.append(c)
    return samples, shot_path


def summarize(samples):
    by_joint = {}
    all_pct = []
    for c in samples:
        h = c["height_px"]
        for j in c["joints"]:
            pct = 100.0 * math.hypot(j["ps2"][0] - j["ds"][0], j["ps2"][1] - j["ds"][1]) / h
            by_joint.setdefault(j["name"], []).append(pct)
            all_pct.append(pct)
    if not all_pct:
        return None
    all_sorted = sorted(all_pct)
    return {
        "frames": len(samples),
        "median": statistics.median(all_sorted),
        "p95": all_sorted[int(0.95 * (len(all_sorted) - 1))],
        "max": all_sorted[-1],
        "joints": {k: statistics.median(v) for k, v in by_joint.items()},
    }


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    out_dir = argv[3] if len(argv) > 3 else os.path.join(ROOT, "artifacts", "ult", "u56_gate_r2")
    os.makedirs(out_dir, exist_ok=True)

    cases = [
        ("idle", "C02_01", ["skip 100", "advance 20"] + ["charbones draw"] * 40, "M0101"),
        (
            "walk",
            "C02_01",
            ["skip 100", "advance 20", "hold LEFT", "skip 10"]
            + ["charbones draw"] * 50
            + ["hold RIGHT"]
            + ["charbones draw"] * 50
            + ["hold -"],
            "M0102",
        ),
        ("cutscene", "C08_02", ["skip 30"] + ["charbones draw"] * 40, None),
    ]

    print(f"{'Motion':10s} {'Path':10s} {'Frames':>6s} {'Med%':>7s} {'P95%':>7s} {'Max%':>7s}  joints(med%)")
    print("-" * 78)
    for name, scene, cmds, mfilt in cases:
        for mode in ("gim", "ds-bones"):
            samples, shot = run_mode(rom, save, chars_dir, out_dir, mode, scene, cmds, name, mfilt)
            st = summarize(samples)
            if not st:
                print(f"{name:10s} {mode:10s}      0       -       -       -  (no samples)")
                continue
            jstr = " ".join(f"{k}={v:.2f}" for k, v in sorted(st["joints"].items()))
            print(f"{name:10s} {mode:10s} {st['frames']:6d} {st['median']:6.2f}% {st['p95']:6.2f}% {st['max']:6.2f}%  {jstr}")
    print(f"\nShots saved to {out_dir}/{{idle,walk,cutscene}}_{{gim,ds-bones}}.png")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
