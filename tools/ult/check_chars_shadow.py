#!/usr/bin/env python3
"""КТ У5.13 (тени персонажей): DS `shadow.nsbmd` остаётся, центр тени под корнем PS2-персонажа ± 5 см.

    check_chars_shadow.py ROM.nds SAVE.sav CHARS_DIR [SCENE] [FRAMES]

Прогоняет сцену (по умолчанию `C02_01` со свободной ходьбой), собирает `charbones draw` и проверяет:
1) `shadow_count > 0` (DS `shadow.nsbmd` не скрыт подменой персонажей);
2) `max(shadow_dist_cm) <= 5.0` см (центр тени под корнем PS2-персонажа в пределах ±5 см).
"""
import json
import os
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")


def sample_shadows(rom, save, chars_dir, scene, frames):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")

    cmds = ["press UP 10"] + ["charbones draw"] * frames + ["quit"]
    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", scene, "--autoplay", "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(cmds) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed: {r.stderr[-400:]}")
    samples = []
    for line in r.stdout.splitlines():
        if not line.startswith("{"):
            continue
        d = json.loads(line)
        for c in d.get("chars", []):
            cnt = int(c.get("shadow_count", 0))
            dist = c.get("shadow_dist_cm")
            samples.append((c["model"], cnt, None if dist is None else float(dist)))
    return samples


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    scene = argv[3] if len(argv) > 3 else "C02_01"
    frames = int(argv[4]) if len(argv) > 4 else 60

    samples = sample_shadows(rom, save, chars_dir, scene, frames)
    if not samples:
        print(f"У5.13 {scene}: 0 кадров с персонажами за {frames} кадров")
        return 1
    with_shadow = [x for x in samples if x[1] > 0 and x[2] is not None]
    if not with_shadow:
        print(f"У5.13 {scene}: тень shadow.nsbmd не обнаружена ни на одном из {len(samples)} кадров")
        return 1
    dists = [x[2] for x in with_shadow]
    max_d = max(dists)
    med_d = statistics.median(dists)
    ok = len(with_shadow) == len(samples) and max_d <= 5.0
    print(
        f"У5.13 {scene} shadow.nsbmd ({len(with_shadow)}/{len(samples)} samples): "
        f"med={med_d:.2f} cm max={max_d:.2f} cm (limit <= 5.0 cm) -> {'PASS' if ok else 'FAIL'}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
