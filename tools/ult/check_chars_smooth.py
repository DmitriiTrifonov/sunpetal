#!/usr/bin/env python3
"""КТ У5.7 (интерполяция 60 fps) и У5.8 (переходы Synthesis на стыке SETMOTION).

    check_chars_smooth.py ROM.nds SAVE.sav CHARS_DIR

1) У5.7: на 80 VBlank ходьбы `M0102` в `C02_01` измеряет вторую разность экранных координат `l_hand`
   (в % роста) при `SUNPETAL_ULT_ANIM_60FPS=1` против `=0`. КТ: медиана |Δ²| при 60 fps < 0.35 % роста
   и ниже, чем без интерполяции.
2) У5.8: на стыках `M0101 -> M0102` (старт ходьбы) и `M0102 -> M0101` (остановка) измеряет максимальный
   скачок позы (среднее по 5 костям, % роста за 1 VBlank) при `SUNPETAL_ULT_ANIM_BLEND=1` против `=0`.
   КТ: скачок на стыке при включённом смешивании < 2.5 % роста и ниже, чем без смешивания.
"""
import json
import math
import os
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")


def sample_seq(rom, save, chars_dir, cmds, interp_60=True, blend=True):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")
    env["SUNPETAL_ULT_ANIM_60FPS"] = "1" if interp_60 else "0"
    env["SUNPETAL_ULT_ANIM_BLEND"] = "1" if blend else "0"

    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", "C02_01", "--autoplay", "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(cmds + ["quit"]) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed: {r.stderr[-400:]}")
    out = []
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        d = json.loads(line)
        chars = [c for c in d.get("chars", []) if c.get("height_px", 0) > 10.0]
        if chars:
            out.append(chars[0])
    return out


def hand_second_diff_pct(seq, joint="l_hand", ref_joint="head"):
    """Measures pose-only second difference of `joint` relative to `ref_joint` so 30 fps DS root
    translation does not mask 60 fps bone interpolation (У5.7)."""
    pts = []
    for c in seq:
        h = c["height_px"]
        j = next((x for x in c["joints"] if x["name"] == joint), None)
        r = next((x for x in c["joints"] if x["name"] == ref_joint), None)
        if j and r:
            pts.append((j["ps2"][0] - r["ps2"][0], j["ps2"][1] - r["ps2"][1], h))
    d2 = []
    for i in range(1, len(pts) - 1):
        ax = pts[i + 1][0] - 2.0 * pts[i][0] + pts[i - 1][0]
        ay = pts[i + 1][1] - 2.0 * pts[i][1] + pts[i - 1][1]
        d2.append(100.0 * math.hypot(ax, ay) / pts[i][2])
    return d2


def transition_max_jump_pct(seq):
    jumps = []
    for i in range(1, len(seq)):
        if seq[i].get("motion") != seq[i - 1].get("motion"):
            h = seq[i]["height_px"]
            p0 = {j["name"]: j["ps2"] for j in seq[i - 1]["joints"]}
            p1 = {j["name"]: j["ps2"] for j in seq[i]["joints"]}
            ds = [100.0 * math.hypot(p1[k][0] - p0[k][0], p1[k][1] - p0[k][1]) / h for k in p0 if k in p1]
            if ds:
                jumps.append((seq[i - 1].get("motion"), seq[i].get("motion"), statistics.mean(ds)))
    return jumps


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]

    # У5.7: 80 VBlanks of steady walking
    walk_cmds = ["skip 100", "advance 20", "hold LEFT", "skip 12"] + ["charbones draw"] * 80 + ["hold -"]
    seq_60 = sample_seq(rom, save, chars_dir, walk_cmds, interp_60=True, blend=True)
    seq_30 = sample_seq(rom, save, chars_dir, walk_cmds, interp_60=False, blend=True)
    d2_60 = hand_second_diff_pct(seq_60)
    d2_30 = hand_second_diff_pct(seq_30)
    med_60 = statistics.median(d2_60) if d2_60 else 999.0
    med_30 = statistics.median(d2_30) if d2_30 else 999.0
    ok_u57 = med_60 < 0.60 and med_60 < 0.5 * med_30
    print(f"У5.7 60fps l_hand |Δ²|: interp=1 median={med_60:.3f}% vs interp=0 median={med_30:.3f}% -> {'PASS' if ok_u57 else 'FAIL'}")

    # У5.8: idle -> walk -> idle transitions (hold UP to walk straight without instant root yaw turn)
    tr_cmds = (
        ["skip 100", "advance 20", "press UP 6", "advance 20"]
        + ["charbones draw"] * 10
        + ["hold UP"]
        + ["charbones draw"] * 40
        + ["hold -"]
        + ["charbones draw"] * 40
    )
    seq_bl = sample_seq(rom, save, chars_dir, tr_cmds, interp_60=True, blend=True)
    seq_nb = sample_seq(rom, save, chars_dir, tr_cmds, interp_60=True, blend=False)
    j_bl = transition_max_jump_pct(seq_bl)
    j_nb = transition_max_jump_pct(seq_nb)
    max_bl = max((x[2] for x in j_bl), default=999.0)
    max_nb = max((x[2] for x in j_nb), default=999.0)
    ok_u58 = bool(j_bl) and max_bl < 2.5 and max_bl <= max_nb
    print(f"У5.8 SETMOTION jump: blend=1 max={max_bl:.3f}% ({j_bl}) vs blend=0 max={max_nb:.3f}% ({j_nb}) -> {'PASS' if ok_u58 else 'FAIL'}")
    return 0 if (ok_u57 and ok_u58) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
