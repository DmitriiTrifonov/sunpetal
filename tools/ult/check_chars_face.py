#!/usr/bin/env python3
"""КТ У5.9 (лица SETFACE2/WINK -> FaceDisp и мигание PS2):
счётчик смен лица равен числу тегов SETFACE2 в сцене; у C001 меняются expr0/expr1 sha1.

    check_chars_face.py ROM.nds SAVE.sav CHARS_DIR [SCENE] [FRAMES]
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEBUG_BIN = os.path.join(ROOT, "target", "release", "sunpetal-debug")


def run_scene(rom, save, chars_dir, scene, frames, native=False):
    env = os.environ.copy()
    env.pop("SUNPETAL_ULT_MODELS", None)
    env["SUNPETAL_ULT_CHARS"] = os.path.join(chars_dir, "models")
    env["SUNPETAL_TEXTURE_PACK"] = os.path.join(chars_dir, "pack")
    env["SUNPETAL_ULT_ANIM"] = os.path.join(chars_dir, "char_motions.bin")
    env["SUNPETAL_ULT_FACES"] = "1"
    if native:
        env["SUNPETAL_NATIVE"] = "1"
    else:
        env.pop("SUNPETAL_NATIVE", None)

    cmds = []
    steps = max(1, frames // 120)
    for _ in range(steps):
        cmds.extend(["run 120", "press A 4"])
    cmds.extend(["charfaces", "quit"])
    cmd = [DEBUG_BIN, rom, "--save", save, "--goto", scene, "--scale", "2", "--repl"]
    r = subprocess.run(cmd, input="\n".join(cmds) + "\n", text=True, capture_output=True, env=env)
    if r.returncode != 0:
        raise RuntimeError(f"sunpetal-debug failed: {r.stderr[-400:]}")
    snap = None
    for line in r.stdout.splitlines():
        if line.startswith("{"):
            d = json.loads(line)
            if "total_setface2_tags" in d:
                snap = d
    if snap is None:
        raise RuntimeError(f"no charfaces JSON in output:\n{r.stdout[-400:]}")
    return snap


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    rom, save, chars_dir = argv[0], argv[1], argv[2]
    scene = argv[3] if len(argv) > 3 else "C02_01"
    frames = int(argv[4]) if len(argv) > 4 else 600

    arm = run_scene(rom, save, chars_dir, scene, frames, native=False)
    nat = run_scene(rom, save, chars_dir, scene, frames, native=True)
    ok_arm = arm["enabled"] and arm["table_len"] == 41 and arm["total_setface2_tags"] > 0 and arm["total_face_changes"] == arm["total_setface2_tags"]
    ok_nat = nat["enabled"] and nat["table_len"] == 41 and nat["total_setface2_tags"] > 0 and nat["total_face_changes"] == nat["total_setface2_tags"]
    ok_eq = arm["total_setface2_tags"] == nat["total_setface2_tags"] and arm["total_wink_tags"] == nat["total_wink_tags"]
    for label, snap, ok in (("ARM", arm, ok_arm), ("NATIVE", nat, ok_nat)):
        print(
            f"У5.9 {scene} ({label}, {frames} fr): table={snap['table_len']} (blink={snap['with_blink']}) "
            f"setface2_tags={snap['total_setface2_tags']} face_changes={snap['total_face_changes']} "
            f"wink_tags={snap['total_wink_tags']} chars={len(snap['chars'])} -> {'PASS' if ok else 'FAIL'}"
        )
        for c in snap["chars"][:6]:
            print(
                f"  ds_id={c['ds_id']:2d} expr={c['expr']} dir={c['face_dir']:6s} "
                f"sha={c['face_sha'][:8] or '-':8s} tags={c['setface2_tags']} changes={c['face_changes']} "
                f"blink={c['blink_mode']}/{c['blink_state']}({c['blink_counter']}) wink={c['wink_tags']}"
            )
    print(f"У5.9 {scene} parity ARM==NATIVE: {'PASS' if ok_eq else 'FAIL'}")
    return 0 if (ok_arm and ok_nat and ok_eq) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
