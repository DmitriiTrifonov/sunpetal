#!/usr/bin/env python3
"""КТ У5.10 (поворот головы ROTHEAD, взгляд): угол головы PS2 = DS ± 2° на сцене с ROTHEAD.

    check_chars_head.py ROM.nds SAVE.sav CHARS_DIR [SCENE] [FRAMES]

Прогоняет сцену (по умолчанию `C02_01`, можно указать любую сцену с `<ROTHEAD>`), собирает кадры,
на которых у персонажа ненулевой `head_rot` (`ch+0x1E48`/`+0x1E58`), и проверяет:
1) при `SUNPETAL_ULT_HEAD_ROT=auto` (умолчание): `head_rot_applied == True` и `max(head_err_deg) <= 2.0`;
2) при `SUNPETAL_ULT_HEAD_ROT=0`: ошибка больше (подтверждение, что наложение реально работает).
"""
import json
import os
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")


def sample_scene(rom, save, chars_dir, scene, frames, head_rot_mode):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")
    env["SUNPETAL_ULT_HEAD_ROT"] = head_rot_mode

    cmds = ["charbones draw"] * frames + ["quit"]
    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", scene, "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(cmds) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed: {r.stderr[-400:]}")
    active = []
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        d = json.loads(line)
        for c in d.get("chars", []):
            hr = c.get("head_rot", [0, 0])
            err = c.get("head_err_deg")
            if (hr[0] != 0 or hr[1] != 0) and err is not None:
                active.append((c["model"], hr, bool(c.get("head_rot_applied")), float(err)))
    return active


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    scene = argv[3] if len(argv) > 3 else "C02_01"
    frames = int(argv[4]) if len(argv) > 4 else 240

    on = sample_scene(rom, save, chars_dir, scene, frames, "auto")
    off = sample_scene(rom, save, chars_dir, scene, frames, "0")
    if not on:
        print(f"У5.10 {scene}: 0 активных кадров ROTHEAD за {frames} кадров (попробуйте другую сцену или увеличьте FRAMES)")
        return 1
    errs_on = [x[3] for x in on]
    errs_off = [x[3] for x in off]
    applied = sum(1 for x in on if x[2])
    max_on = max(errs_on)
    med_on = statistics.median(errs_on)
    max_off = max(errs_off) if errs_off else 0.0
    med_off = statistics.median(errs_off) if errs_off else 0.0
    ok = applied == len(on) and max_on <= 2.0 and (max_off == 0.0 or max_on < max_off)
    print(
        f"У5.10 {scene} ROTHEAD ({len(on)} samples, applied={applied}): "
        f"on max={max_on:.3f}° med={med_on:.3f}° vs off max={max_off:.3f}° med={med_off:.3f}° -> {'PASS' if ok else 'FAIL'}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
