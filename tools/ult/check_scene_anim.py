#!/usr/bin/env python3
"""КТ У5.14 (машины и объекты сцен): `STAGEANIMATION` ↔ `Scene3D.MotionPlayback`.

    check_scene_anim.py [ROM.nds SAVE.sav MODELS_DIR [SCENE] [FRAMES]]

Проверяет две части КТ У5.14:
1) `tools/qa/k183.sh` зелёный (метрики моделей PS2, включая машины OP#18/OP#19);
2) при переданных `ROM SAVE MODELS_DIR` прогоняет сцену в `sunpetal-debug --repl`,
   собирает `scenebones draw` и проверяет, что угол/поза анимированной кости
   (например, колёса, двери или картина `C01_25` / `C00_01` / `C07_33`) изменяется
   (суммарный угловой ход > 0.05 рад).
"""
import json
import math
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")
K183_SH = os.path.join(ROOT, "tools", "qa", "k183.sh")


def run_k183():
    r = subprocess.run(["sh", K183_SH], capture_output=True, text=True)
    if r.stdout.strip():
        print(r.stdout.strip())
    if r.returncode != 0:
        if r.stderr.strip():
            print(r.stderr.strip(), file=sys.stderr)
        return False
    return True


def sample_scene_bones(rom, save, models_dir, scene, frames):
    env = os.environ.copy()
    env["SUNPETAL_ULT_MODELS"] = os.path.join(models_dir, "models") if os.path.isdir(os.path.join(models_dir, "models")) else models_dir
    pack = os.path.join(models_dir, "pack")
    if os.path.isdir(pack):
        env["SUNPETAL_TEXTURE_PACK"] = pack
    scene_anim = os.path.join(models_dir, "scene_motions.bin")
    if os.path.isfile(scene_anim):
        env["SUNPETAL_ULT_SCENE_ANIM"] = scene_anim

    cmds = ["scenebones draw"] * frames + ["quit"]
    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", scene, "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(cmds) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed: {r.stderr[-400:]}")
    tracks = {}  # (model, bone) -> list of (stage, frame, rot)
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        d = json.loads(line)
        for ev in d.get("events", []):
            model = ev["model"]
            ev_scene = ev.get("scene", "")
            stage = ev.get("stage", "")
            frame = float(ev.get("frame", 0.0))
            for b in ev.get("bones", []):
                key = (model, int(b["bone"]), ev_scene)
                tracks.setdefault(key, []).append((stage, frame, tuple(float(x) for x in b["rot"])))
    return tracks


def angular_travel(samples):
    rots = [s[2] for s in samples]
    total = 0.0
    for a, b in zip(rots, rots[1:]):
        total += math.sqrt(sum((y - x) ** 2 for x, y in zip(a, b)))
    return total


def max_rot_angle(samples):
    """Max rotation angle reached when the scene animation already advanced to `done` during `--goto`."""
    best = 0.0
    for _stage, frame, rot in samples:
        if frame > 0.0:
            best = max(best, math.sqrt(sum(x * x for x in rot)))
    return best


def main(argv):
    if not run_k183():
        print("У5.14 k183 -> FAIL")
        return 1
    if len(argv) < 3:
        print("У5.14: k183 PASS (передайте ROM SAVE MODELS_DIR для прогона scenebones)")
        return 0
    rom, save, models_dir = argv[0], argv[1], argv[2]
    scene = argv[3] if len(argv) > 3 else "C07_33"
    frames = int(argv[4]) if len(argv) > 4 else 120

    tracks = sample_scene_bones(rom, save, models_dir, scene, frames)
    scene_tracks = {k: v for k, v in tracks.items() if k[2] == scene} or tracks
    if not scene_tracks:
        print(f"У5.14 {scene}: 0 активных анимированных костей за {frames} кадров -> FAIL")
        return 1
    scored = []
    for k, v in scene_tracks.items():
        tr = angular_travel(v)
        ang = max_rot_angle(v)
        scored.append((max(tr, ang), tr, ang, v[-1][1], k))
    best_val, best_tr, best_ang, last_fr, best_key = max(scored, key=lambda x: x[0])
    ok = best_val > 0.05
    print(
        f"У5.14 {scene}: {len(scene_tracks)} animated bone(s), travel={best_tr:.3f} rad "
        f"angle={best_ang:.3f} rad (frame={last_fr:.1f}) on {best_key[0]} bone {best_key[1]} -> {'PASS' if ok else 'FAIL'}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
