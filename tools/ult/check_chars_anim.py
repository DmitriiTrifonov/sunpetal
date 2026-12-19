#!/usr/bin/env python3
"""КТ У5.5: screen-space positions of hands, feet and head of the PS2 skeleton (`ps2::pose` under `SUNPETAL_ULT_ANIM`)
against DS bones over 100 walking frames (`M0102` in `C02_01`) — median error < 4 % of character height.

    check_chars_anim.py ROM.nds SAVE.sav CHARS_DIR [OUT_DIR]

Drives the hero in `C02_01` for 100 walking frames (alternating LEFT / RIGHT so he stays in full view),
samples `charbones draw` every frame, reports median and p95 error (% of height) per joint and overall,
and saves a DS vs PS2 mid-stride comparison pair to OUT_DIR (`artifacts/ult/u55_anim/` by default).
Exits 0 iff median error < 4.0 % on >= 100 walking frames.
"""
import json
import math
import os
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")
THRESHOLD_PCT = 4.0


def run_walk_sample(rom, save, chars_dir, out_dir):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")

    cmds = ["skip 100", "advance 20"]
    # Warm up 10 VBlanks into steady M0102 walk, then sample 200 VBlanks (= 100 rendered 3D frames at 30 fps)
    cmds += ["hold LEFT", "skip 10"]
    shot_stride_ps2 = os.path.join(out_dir, "walk_stride_ps2.png")
    for seg_i, key in enumerate(["LEFT", "RIGHT", "LEFT", "RIGHT"]):
        cmds.append(f"hold {key}")
        for f in range(50):
            cmds.append("charbones draw")
            if seg_i == 0 and f == 12:
                cmds.append(f"shot {shot_stride_ps2}")
    cmds += ["hold -", "quit"]

    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", "C02_01", "--autoplay", "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(cmds) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed ({r.returncode}): {r.stderr[-400:]}")

    # Also capture the matching DS mid-stride frame for side-by-side eye check
    env_ds = os.environ.copy()
    for k in ("SUNPETAL_ULT_CHARS", "SUNPETAL_ULT_MODELS", "SUNPETAL_TEXTURE_PACK", "SUNPETAL_ULT_ANIM"):
        env_ds.pop(k, None)
    shot_stride_ds = os.path.join(out_dir, "walk_stride_ds.png")
    ds_cmds = ["skip 100", "advance 20", "hold LEFT", "skip 23", f"shot {shot_stride_ds}", "quit"]
    subprocess.run(cmd, input="\n".join(ds_cmds) + "\n", text=True, capture_output=True, env=env_ds)

    samples = []
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        d = json.loads(line)
        if "chars" not in d:
            continue
        for c in d["chars"]:
            if c.get("motion") == "M0102" and c.get("height_px", 0) > 10.0:
                samples.append(c)
    return samples


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    out_dir = argv[3] if len(argv) > 3 else os.path.join(ROOT, "artifacts", "ult", "u55_anim")
    os.makedirs(out_dir, exist_ok=True)

    samples = run_walk_sample(rom, save, chars_dir, out_dir)
    by_joint = {}
    all_pct = []
    for c in samples:
        h = c["height_px"]
        for j in c["joints"]:
            pct = 100.0 * math.hypot(j["ps2"][0] - j["ds"][0], j["ps2"][1] - j["ds"][1]) / h
            by_joint.setdefault(j["name"], []).append(pct)
            all_pct.append(pct)

    print(f"У5.5 walk samples (M0102): {len(samples)} frames, {len(all_pct)} joint measurements")
    for name in ("head", "l_hand", "r_hand", "l_foot", "r_foot"):
        vals = sorted(by_joint.get(name, []))
        if not vals:
            continue
        med = statistics.median(vals)
        p95 = vals[int(0.95 * (len(vals) - 1))]
        print(f"  {name:7s}: median={med:.2f}%  p95={p95:.2f}%  max={vals[-1]:.2f}%")

    if not all_pct or len(samples) < 100:
        print(f"FAIL: expected >= 100 M0102 frames, got {len(samples)}")
        return 1

    overall_med = statistics.median(all_pct)
    overall_p95 = sorted(all_pct)[int(0.95 * (len(all_pct) - 1))]
    ok = overall_med < THRESHOLD_PCT
    print(f"OVERALL: median={overall_med:.2f}% (threshold < {THRESHOLD_PCT:.1f}%), p95={overall_p95:.2f}% -> {'PASS' if ok else 'FAIL'}")
    print(f"shots: {out_dir}/walk_stride_{{ds,ps2}}.png")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
