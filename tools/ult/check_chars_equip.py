#!/usr/bin/env python3
"""КТ У5.11 (предметы в руках `SETEQUIP` <-> `AttachItem`): предмет привязан к кости кисти, расстояние до кисти постоянно.

    check_chars_equip.py ROM.nds SAVE.sav CHARS_DIR [SCENE] [FRAMES]

Прогоняет сцену (по умолчанию `C02_01`, где Сумио несёт чемодан `I01.nsbmd` в руке), собирает кадры
`charbones draw` с активными `equips` и проверяет:
1) у персонажа есть хотя бы 1 привязанный предмет (`attached == True`);
2) `max(dist_after_cm) <= 0.1` и разброс расстояния до кисти между кадрами `<= 0.1` см (постоянное расстояние).
"""
import json
import os
import statistics
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")


def sample_equip(rom, save, chars_dir, scene, frames):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")
    env["SUNPETAL_ULT_EQUIP"] = "1"
    items_dir = os.path.join(chars_dir, "items")
    if os.path.isdir(items_dir):
        env["SUNPETAL_ULT_ITEMS"] = items_dir

    cmds = ["press UP 15"] + ["charbones draw"] * frames + ["quit"]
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
            for eq in c.get("equips", []):
                samples.append(
                    (
                        c["model"],
                        int(eq["item_id"]),
                        int(eq["ds_node"]),
                        eq.get("ps2_std"),
                        bool(eq.get("is_ps2_item")),
                        bool(eq.get("attached")),
                        float(eq.get("dist_before_cm", 0.0)),
                        float(eq.get("dist_after_cm", 0.0)),
                    )
                )
    return samples


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    scene = argv[3] if len(argv) > 3 else "C02_01"
    frames = int(argv[4]) if len(argv) > 4 else 90

    samples = sample_equip(rom, save, chars_dir, scene, frames)
    if not samples:
        print(f"У5.11 {scene}: 0 записей equips за {frames} кадров")
        return 1
    attached = sum(1 for x in samples if x[5])
    before = [x[6] for x in samples]
    after = [x[7] for x in samples]
    max_after = max(after)
    spread = max(after) - min(after)
    med_before = statistics.median(before)
    ok = attached == len(samples) and max_after <= 0.1 and spread <= 0.1
    print(
        f"У5.11 {scene} SETEQUIP ({len(samples)} samples, attached={attached}): "
        f"before med={med_before:.2f} cm max={max(before):.2f} cm -> "
        f"after max={max_after:.3f} cm spread={spread:.3f} cm -> {'PASS' if ok else 'FAIL'}"
    )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
