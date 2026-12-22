//! The native character commands (K-190 step E1.3, K-231 step E5.6, `docs/NATIVE-ENGINE-PLAN.md`): the character
//! finder `0x020245B0`, `SETCHARPOS`, `SETDIRECTION`, `SETMOTION`, `CHARFOCUS*` (Э5.6.2), … as host code behind
//! `SUNPETAL_NATIVE_CHARS=1`. The characters are 16 records of `0x1E80` bytes at `[0x0206B460] + 4`, the id at `+0x5C`;
//! the finder also marks the id as met in the saved flag words `0x0209C9CC…` (`0x02024B6C`), that is part of its job.
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_write16, mem_write32, mem_write8};

const BASE_PTR: u32 = 0x0206_B460; // [..] = base of the table: [base] is the first record's pointer, records at base + 4
const STRIDE: u32 = 0x1E80;
const COUNT: u32 = 16;
const ID_OFF: u32 = 0x5C;
const SEEN: u32 = 0x0209_C9CC; // 64-bit masks for ids 1..=64 and 65..=128
const CMD_PTR: u32 = 0x0207_596C + 0x1C; // [..] = the running command: [+8] id, [+0xC..] parameters
const ALL_CHARS: u32 = 0x0207_6308; // the finder's answer for id -1
const SIN_COS: u32 = 0x0205_B1B8; // 4096 pairs of (sin, cos) s16 in 1.3.12 (NitroSDK FX_SinCosTable_)
const SCAM_S: u32 = 0x0207_58EC; // script camera state: +0x0C focus s16, +0x24 hero ptr, +0x30 linear speed, +0x4C cam obj, +0x54/+0x64 timers
const SCAM_T: u32 = 0x0207_596C; // +0x34 camera speed law (0 linear, 1 exp), +0x78 fade flag
const SCAM_M: u32 = 0x0207_59EC; // +0x40 walkto active, +0x44 orbit, +0x48 active, +0x5C eye goal, +0x68 target goal
const SCAM_Q: u32 = 0x0207_5A6C; // +0x18..+0x20 saved hero pos on scene end
const SCAM_SAVE: u32 = 0x0207_5AEC; // saved command params: +0x34 CHARFOCUS2* (6 words), +0x64 CHARFOCUS* (7 words)
const WALK_TICKS: u32 = 0x0207_5D08; // i32[128]: remaining WALKTO ticks per char_id
const WALK_MOTIONS: u32 = 0x0207_5F08; // (u32, u32)[128]: (walk_motion, end_motion) per char_id
const FADE_VAL: u32 = 0x0207_8591; // u8 fade level reset by 0x0204769C
const FX_ATAN2: u32 = 0x0200_3014; // ARM NitroSDK FX_Atan2(y, x) -> fx32 radians
const VEC_MAG: u32 = 0x0200_2C3C; // ARM NitroSDK VEC_Mag(v) -> fx32 length
const MOTION_SLOT: u32 = 0x0202_8BC1; // Thumb Character::setMotionBySlot(ch, blend, slot, loop)
const MOTION_CODE: u32 = 0x0202_8BF9; // Thumb Character::setMotionByCode(ch, blend, code, loop)
const HEAD_ROT: u32 = 0x0202_91B9; // Thumb Character::setHeadRot(ch, axis, deg, frames)
const BLINK_SET: u32 = 0x0202_9261; // Thumb Character::setBlink(ch, flag, idx, frame)
const SCENE_CLEANUP: u32 = 0x0202_2F21; // Thumb helper called from 0x0204769C when [SCAM_S+0x48] != -1
const CTRL_SET_HARD: u32 = 0x0201_EF65; // Thumb G3D clip switch without blend
const CTRL_SET_BLEND: u32 = 0x0201_F031; // Thumb G3D clip switch with blend
const CTRL_SET_TEX: u32 = 0x0201_F10D; // Thumb G3D texture-animation (blink) switch
const CTRL_TICK_TEX: u32 = 0x0201_F175; // Thumb G3D texture-animation frame clamp/wrap
const CTRL_TICK_ANM: u32 = 0x0201_F1A1; // Thumb G3D clip blend & frame clamp/wrap
const NNS_G3D_ADD_ANM: u32 = 0x0203_4F44; // ARM Nitro G3D NNS_G3dRenderObjAddAnmObj
const NNS_G3D_REM_ANM: u32 = 0x0203_5038; // ARM Nitro G3D NNS_G3dRenderObjRemoveAnmObj
const CHAR_COLLIDE: u32 = 0x0202_A3E1; // Thumb map collision step (E6)
const CHAR_FOOTSTEP: u32 = 0x0202_92A1; // Thumb character footstep sound (E7)

/// Head rotation target angle in the game's units (`(deg * 0x47) >> 12`, as `0x020291B8` computes it).
pub fn head_rot_target(deg: i32) -> i32 {
    deg.wrapping_mul(0x47) >> 12
}

/// Signed 32-bit division as the game's `0x020192EC` (`__aeabi_idiv`) computes it: dividing by 0 returns the dividend
/// `a` unchanged (the routine branches straight to sign restoration); otherwise wrapping truncated division.
pub fn idiv(a: i32, b: i32) -> i32 {
    if b == 0 {
        a
    } else {
        a.wrapping_div(b)
    }
}

/// Fixed-point angle (fx32 radians) to 16-bit turn angle, matching the game's `mul64(rad, 0x28BE60DB9391)` +
/// `adcs 0x800` (carry from bit 30 of `rad` left by `asrs r1, r0, #31` before `0x0201929C`) and `(r << 4) >> 16`.
pub fn rad_to_u16(rad: i32) -> u32 {
    let hi = ((rad as i64 as u64).wrapping_mul(0x28BE_60DB_9391) >> 32) as u32;
    let r = hi.wrapping_add(0x800).wrapping_add(((rad as u32) >> 30) & 1);
    (r << 4) >> 16
}

/// The 16-bit angle of a degree value the script gives (`SETDIRECTION`, `CHARFOCUS*`, …): `deg · 0x3243 / 180` → u16.
pub fn direction(deg: i32) -> u32 {
    let q = ((deg as u32).wrapping_mul(0x3243)) as i32 / 180;
    rad_to_u16(q)
}

/// `(a·b + 0x800) >> 12` in 64 bits, the low word (as `0x0201929C` followed by `+0x800`, `>> 12`).
pub fn mul_fx(a: i32, b: i32) -> i32 {
    ((a as i64).wrapping_mul(b as i64).wrapping_add(0x800) >> 12) as i32
}

/// `(sin, cos)` in 1.3.12 from NitroSDK's table `0x0205B1B8` for a 16-bit angle.
pub(crate) unsafe fn sincos(c: *mut Cpu, angle: u32) -> (i32, i32) {
    let idx = (angle & 0xFFFF) >> 4;
    let s = mem_read16(c, SIN_COS + 4 * idx) as i16 as i32;
    let co = mem_read16(c, SIN_COS + 4 * idx + 2) as i16 as i32;
    (s, co)
}

/// Offsets `(x, z)` by `(sin(angle)·dist, cos(angle)·dist)` in 1.19.12.
pub fn polar_xz(base: [i32; 2], sc: (i32, i32), dist: i32) -> [i32; 2] {
    [base[0].wrapping_add(mul_fx(sc.0, dist)), base[1].wrapping_add(mul_fx(sc.1, dist))]
}

/// The bit of an id in the two `met` masks, `(word index, bit)`, none outside 1..=128.
pub fn seen_bit(id: i32) -> Option<(u32, u32)> {
    match id {
        1..=64 => Some((0, id as u32 - 1)),
        65..=128 => Some((2, id as u32 - 65)),
        _ => None,
    }
}

unsafe fn mark_seen(c: *mut Cpu, id: i32) {
    if let Some((w, bit)) = seen_bit(id) {
        let a = SEEN + w * 4;
        let v = (mem_read32(c, a) as u64) | (mem_read32(c, a + 4) as u64) << 32 | 1u64 << bit;
        mem_write32(c, a, v as u32);
        mem_write32(c, a + 4, (v >> 32) as u32);
    }
}

/// `0x020245B0`: the record of the character with this id (0 if none) and the safe points the game's function
/// would have passed on the way (its call of `0x02024B6C`, the one inside it for a met-mask id, each step back of the
/// search). The game counts time by them, so the host spends the same.
unsafe fn find(c: *mut Cpu, id: u32) -> (u32, u32) {
    mark_seen(c, id as i32);
    let polls = 1 + seen_bit(id as i32).is_some() as u32;
    let base = mem_read32(c, BASE_PTR);
    if id == 0 {
        return (mem_read32(c, base), polls);
    }
    if id == u32::MAX {
        return (ALL_CHARS, polls);
    }
    // as the game: the first record's id is read through its pointer once, the others by their place
    if mem_read32(c, mem_read32(c, base).wrapping_add(ID_OFF)) == id {
        return (mem_read32(c, base), polls);
    }
    for i in 0..COUNT {
        if mem_read32(c, base.wrapping_add(0x60 + i * STRIDE)) == id {
            return (base.wrapping_add(4 + i * STRIDE), polls + i);
        }
    }
    (0, polls + COUNT - 1)
}

/// Spends `n` safe points as the recompiled code does: the budget runs down and `arm_poll` takes the time.
pub(crate) unsafe fn spend(c: *mut Cpu, n: u32) {
    for _ in 0..n {
        (*c).budget -= 1;
        if (*c).budget < 0 {
            crate::services::arm_poll(c);
        }
    }
}

unsafe fn ret(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
}

unsafe fn param(c: *mut Cpu, off: u32) -> u32 {
    mem_read32(c, mem_read32(c, CMD_PTR).wrapping_add(off))
}

unsafe extern "C" fn finder(c: *mut Cpu) {
    let id = (*c).r[0];
    let (rec, polls) = find(c, id);
    (*c).r[0] = rec;
    spend(c, polls);
    ret(c);
}

unsafe extern "C" fn set_char_pos(c: *mut Cpu) {
    let (ch, polls) = find(c, param(c, 8));
    if ch != 0 {
        for (i, off) in [0xC, 0x10, 0x14].into_iter().enumerate() {
            mem_write32(c, ch + 0x18 + 4 * i as u32, param(c, off));
        }
    }
    spend(c, 1 + polls); // the call of the finder
    ret(c);
}

unsafe extern "C" fn set_direction(c: *mut Cpu) {
    let angle = direction(param(c, 0xC) as i32);
    let (ch, polls) = find(c, param(c, 8));
    if ch != 0 {
        mem_write32(c, ch + 0x4C, angle);
    }
    spend(c, 3 + polls); // the division, the 64-bit product, the finder
    ret(c);
}

unsafe extern "C" fn set_motion(c: *mut Cpu) {
    let lr = (*c).r[14];
    let (id, motion, flag) = (param(c, 8), param(c, 0xC), (param(c, 0x10) == 1) as u32);
    let (ch, polls) = find(c, id);
    spend(c, 1 + polls);
    if ch != 0 {
        // the game's motion functions: `motion >= 100` is the other family
        let target = if motion as i32 >= 100 { 0x0202_8BF9 } else { 0x0202_8BC1 };
        (*c).r[0] = ch;
        (*c).r[1] = 0;
        (*c).r[2] = motion;
        (*c).r[3] = flag;
        (*c).r[14] = 0x0204_8795; // where the handler's own call returns
        spend(c, 1);
        crate::call(&mut *c, target);
    }
    (*c).r[14] = lr;
    ret(c);
}

/// Applies the script camera goals `(eye, target)` computed by `CHARFOCUS*` / `CHARFOCUS2*`, either snapping the
/// camera object immediately (`smooth == false`) or arming the linear/exp transition (`smooth == true`), and copies
/// `n_words` command parameters into `SCAM_SAVE + save_off`.
unsafe fn finish_focus(c: *mut Cpu, eye: [i32; 3], tgt: [i32; 3], smooth: bool, save_off: u32, n_words: u32) {
    for i in 0..3u32 {
        mem_write32(c, SCAM_M + 0x5C + 4 * i, eye[i as usize] as u32);
        mem_write32(c, SCAM_M + 0x68 + 4 * i, tgt[i as usize] as u32);
    }
    if smooth {
        let law = mem_read32(c, SCAM_T + 0x34);
        if law == 0 {
            let spd = mem_read32(c, SCAM_S + 0x30);
            mem_write32(c, SCAM_S + 0x54, spd);
            mem_write32(c, SCAM_S + 0x64, spd);
        } else if law == 1 {
            mem_write32(c, SCAM_S + 0x64, 0);
            mem_write32(c, SCAM_S + 0x54, 0);
        }
    } else {
        let cam = mem_read32(c, SCAM_S + 0x4C);
        for i in 0..3u32 {
            mem_write32(c, cam + 0x14 + 4 * i, eye[i as usize] as u32);
            mem_write32(c, cam + 0x20 + 4 * i, tgt[i as usize] as u32);
        }
        mem_write32(c, SCAM_S + 0x64, 0);
        mem_write32(c, SCAM_S + 0x54, 0);
    }
    mem_write32(c, SCAM_M + 0x48, 1);
    mem_write16(c, SCAM_S + 0x0C, 0xFFFF);
    mem_write32(c, SCAM_M + 0x44, 0);
    let cmd = mem_read32(c, CMD_PTR);
    for i in 0..n_words {
        mem_write32(c, SCAM_SAVE + save_off + 4 * i, mem_read32(c, cmd + 8 + 4 * i));
    }
}

/// `CHARFOCUS` (`0x02049268`) and `CHARFOCUS_MOVE` (`0x02049454`): `eye` and `target` at polar offsets from the
/// character's position and facing (`id, eye_dist, eye_deg, eye_dy, tgt_dist, tgt_deg, tgt_dy`).
unsafe fn do_charfocus(c: *mut Cpu, smooth: bool) {
    let cmd = mem_read32(c, CMD_PTR);
    let id = mem_read32(c, cmd + 0x08);
    let eye_dist = mem_read32(c, cmd + 0x0C) as i32;
    let eye_a = direction(mem_read32(c, cmd + 0x10) as i32);
    let eye_dy = mem_read32(c, cmd + 0x14) as i32;
    let tgt_dist = mem_read32(c, cmd + 0x18) as i32;
    let tgt_a = direction(mem_read32(c, cmd + 0x1C) as i32);
    let tgt_dy = mem_read32(c, cmd + 0x20) as i32;
    spend(c, 4); // two direction() calls: idiv + mul64 each
    if mem_read32(c, SCAM_S + 0x4C) != 0 {
        let (ch, fp) = find(c, id);
        spend(c, 1 + fp);
        if ch != 0 {
            let cx = mem_read32(c, ch + 0x18) as i32;
            let cy = mem_read32(c, ch + 0x1C) as i32;
            let cz = mem_read32(c, ch + 0x20) as i32;
            let yaw = mem_read32(c, ch + 0x4C);
            let [ex, ez] = polar_xz([cx, cz], sincos(c, eye_a.wrapping_add(yaw)), eye_dist);
            let [tx, tz] = polar_xz([cx, cz], sincos(c, tgt_a.wrapping_add(yaw)), tgt_dist);
            spend(c, 4); // four mul64 calls
            finish_focus(c, [ex, cy.wrapping_add(eye_dy), ez], [tx, cy.wrapping_add(tgt_dy), tz], smooth, 0x64, 7);
        }
    }
    ret(c);
}

/// `CHARFOCUS2` (`0x020497E4`) and `CHARFOCUS2_MOVE` (`0x020499AC`): `eye` at polar offset from the character,
/// `target` at the same distance from `eye` along `eye_angle + 180° + look_deg` (`id, dist, eye_deg, eye_dy, look_deg, tgt_dy`).
unsafe fn do_charfocus2(c: *mut Cpu, smooth: bool) {
    let cmd = mem_read32(c, CMD_PTR);
    let id = mem_read32(c, cmd + 0x08);
    let dist = mem_read32(c, cmd + 0x0C) as i32;
    let eye_a = direction(mem_read32(c, cmd + 0x10) as i32);
    let eye_dy = mem_read32(c, cmd + 0x14) as i32;
    let look_a = direction(mem_read32(c, cmd + 0x18) as i32);
    let tgt_dy = mem_read32(c, cmd + 0x1C) as i32;
    spend(c, 4); // two direction() calls: idiv + mul64 each
    if mem_read32(c, SCAM_S + 0x4C) != 0 {
        let (ch, fp) = find(c, id);
        spend(c, 1 + fp);
        if ch != 0 {
            let cx = mem_read32(c, ch + 0x18) as i32;
            let cy = mem_read32(c, ch + 0x1C) as i32;
            let cz = mem_read32(c, ch + 0x20) as i32;
            let yaw = mem_read32(c, ch + 0x4C);
            let a1 = eye_a.wrapping_add(yaw) & 0xFFFF;
            let [ex, ez] = polar_xz([cx, cz], sincos(c, a1), dist);
            let a2 = a1.wrapping_add(0x8000).wrapping_add(look_a) & 0xFFFF;
            let [tx, tz] = polar_xz([ex, ez], sincos(c, a2), dist);
            spend(c, 4); // four mul64 calls
            finish_focus(c, [ex, cy.wrapping_add(eye_dy), ez], [tx, cy.wrapping_add(tgt_dy), tz], smooth, 0x34, 6);
        }
    }
    ret(c);
}

unsafe extern "C" fn charfocus(c: *mut Cpu) {
    do_charfocus(c, false);
}

unsafe extern "C" fn charfocus_move(c: *mut Cpu) {
    do_charfocus(c, true);
}

unsafe extern "C" fn charfocus2(c: *mut Cpu) {
    do_charfocus2(c, false);
}

unsafe extern "C" fn charfocus2_move(c: *mut Cpu) {
    do_charfocus2(c, true);
}

/// Calls a game function (ARM or Thumb key) from return address `ret`, spending its call safe point first.
unsafe fn call(c: *mut Cpu, key: u32, ret: u32, args: [u32; 4]) -> u32 {
    for (i, a) in args.into_iter().enumerate() {
        (*c).r[i] = a;
    }
    (*c).r[14] = ret;
    spend(c, 1);
    crate::call(&mut *c, key);
    (*c).r[0]
}

/// `CHARLOOKAT` (`0x0204879C`): turns character `id1` to face character `id2` in XZ (0 if identical).
unsafe extern "C" fn char_look_at(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(16);
    let cmd = mem_read32(c, CMD_PTR);
    let (id1, id2) = (mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC));
    let (c1, p1) = find(c, id1);
    spend(c, 1 + p1);
    let (c2, p2) = find(c, id2);
    spend(c, 1 + p2);
    if c1 != 0 && c2 != 0 {
        let (x1, z1) = (mem_read32(c, c1 + 0x18), mem_read32(c, c1 + 0x20));
        let (x2, z2) = (mem_read32(c, c2 + 0x18), mem_read32(c, c2 + 0x20));
        if x1 == x2 && z1 == z2 {
            mem_write32(c, c1 + 0x4C, 0);
        } else {
            let rad = call(c, FX_ATAN2, 0x0204_87D9, [x2.wrapping_sub(x1), z2.wrapping_sub(z1), (*c).r[2], (*c).r[3]]);
            spend(c, 1); // mul64
            mem_write32(c, c1 + 0x4C, rad_to_u16(rad as i32));
        }
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `SETACTION` (`0x02048800`): sets motion, facing `deg`, and velocity `(sin(deg)·speed, vy, cos(deg)·speed)`.
unsafe extern "C" fn set_action(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(32);
    let cmd = mem_read32(c, CMD_PTR);
    let id = mem_read32(c, cmd + 0x08);
    let deg = mem_read32(c, cmd + 0x0C) as i32;
    let speed = mem_read32(c, cmd + 0x10) as i32;
    let vy = mem_read32(c, cmd + 0x14);
    let motion = mem_read32(c, cmd + 0x18);
    let loop_flag = (mem_read32(c, cmd + 0x1C) == 1) as u32;
    let angle = direction(deg);
    spend(c, 2); // idiv + mul64
    let (ch, fp) = find(c, id);
    spend(c, 1 + fp);
    if ch != 0 {
        let (target, r) = if motion as i32 >= 100 { (MOTION_CODE, 0x0204_8859) } else { (MOTION_SLOT, 0x0204_8865) };
        call(c, target, r, [ch, 0, motion, loop_flag]);
        mem_write32(c, ch + 0x4C, angle);
        let (s, co) = sincos(c, angle);
        spend(c, 2); // two mul64 calls
        mem_write32(c, ch + 0x24, mul_fx(s, speed) as u32);
        mem_write32(c, ch + 0x2C, mul_fx(co, speed) as u32);
        mem_write32(c, ch + 0x28, vy);
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `WALKTO` (`0x02048938`): records `(motion, end_motion)`, starts walking motion, faces target, computes tick count
/// `VEC_Mag(delta) / speed` into `WALK_TICKS[id]` and velocity `delta * speed / dist`.
unsafe extern "C" fn walk_to(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(32); // push {r4..r7, lr}; sub sp, #0xc
    (*c).r[13] = sp;
    let cmd = mem_read32(c, CMD_PTR);
    let id = mem_read32(c, cmd + 0x08);
    let (tx, ty, tz) = (mem_read32(c, cmd + 0x0C), mem_read32(c, cmd + 0x10), mem_read32(c, cmd + 0x14));
    let motion = mem_read32(c, cmd + 0x18);
    let end_motion = mem_read32(c, cmd + 0x1C);
    let speed = mem_read32(c, cmd + 0x20) as i32;
    mem_write32(c, WALK_MOTIONS.wrapping_add(id << 3), motion);
    mem_write32(c, (WALK_MOTIONS + 4).wrapping_add(id << 3), end_motion);
    let (ch, fp) = find(c, id);
    spend(c, 1 + fp);
    if ch != 0 {
        let (target, r) = if motion as i32 >= 100 { (MOTION_CODE, 0x0204_8977) } else { (MOTION_SLOT, 0x0204_8983) };
        call(c, target, r, [ch, 0, motion, 1]);
        let dx0 = tx.wrapping_sub(mem_read32(c, ch + 0x18));
        let dz0 = tz.wrapping_sub(mem_read32(c, ch + 0x20));
        let rad = call(c, FX_ATAN2, 0x0204_8993, [dx0, dz0, (*c).r[2], (*c).r[3]]);
        spend(c, 1); // mul64
        mem_write32(c, ch + 0x4C, rad_to_u16(rad as i32));
        let dx = tx.wrapping_sub(mem_read32(c, ch + 0x18)) as i32;
        let dy = ty.wrapping_sub(mem_read32(c, ch + 0x1C)) as i32;
        let dz = tz.wrapping_sub(mem_read32(c, ch + 0x20)) as i32;
        mem_write32(c, sp, dx as u32);
        mem_write32(c, sp + 4, dy as u32);
        mem_write32(c, sp + 8, dz as u32);
        let dist = call(c, VEC_MAG, 0x0204_89C5, [sp, (*c).r[1], (*c).r[2], (*c).r[3]]) as i32;
        spend(c, 4); // four idiv calls (frames, vx, vy, vz)
        mem_write32(c, WALK_TICKS.wrapping_add(id << 2), idiv(dist, speed) as u32);
        mem_write32(c, ch + 0x24, idiv(speed.wrapping_mul(dx), dist) as u32);
        mem_write32(c, ch + 0x28, idiv(speed.wrapping_mul(dy), dist) as u32);
        mem_write32(c, ch + 0x2C, idiv(speed.wrapping_mul(dz), dist) as u32);
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `SETCHARPOS2` (`0x02048FF0`): places `id1` at world polar offset `(dist, deg, dy)` from `id2`.
unsafe extern "C" fn set_char_pos2(c: *mut Cpu) {
    let cmd = mem_read32(c, CMD_PTR);
    let (id1, id2) = (mem_read32(c, cmd + 0x08), mem_read32(c, cmd + 0x0C));
    let dist = mem_read32(c, cmd + 0x10) as i32;
    let angle = direction(mem_read32(c, cmd + 0x14) as i32);
    let dy = mem_read32(c, cmd + 0x18) as i32;
    spend(c, 2); // direction
    if mem_read32(c, SCAM_S + 0x4C) != 0 {
        let (c1, p1) = find(c, id1);
        spend(c, 1 + p1);
        let (c2, p2) = find(c, id2);
        spend(c, 1 + p2);
        if c1 != 0 && c2 != 0 {
            let [nx, nz] = polar_xz([mem_read32(c, c2 + 0x18) as i32, mem_read32(c, c2 + 0x20) as i32], sincos(c, angle), dist);
            let ny = (mem_read32(c, c2 + 0x1C) as i32).wrapping_add(dy);
            spend(c, 2); // two mul64 calls
            mem_write32(c, c1 + 0x18, nx as u32);
            mem_write32(c, c1 + 0x1C, ny as u32);
            mem_write32(c, c1 + 0x20, nz as u32);
        }
    }
    ret(c);
}

/// `SETCHARPOS3` (`0x0204963C`): places `id1` at polar offset `(dist, deg1, dy)` from `id2` and faces `id2` plus `deg2`.
unsafe extern "C" fn set_char_pos3(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(40); // push {r3..r7, lr}; sub sp, #0x10
    let cmd = mem_read32(c, CMD_PTR);
    let (id1, id2) = (mem_read32(c, cmd + 0x08), mem_read32(c, cmd + 0x0C));
    let dist = mem_read32(c, cmd + 0x10) as i32;
    let a1 = direction(mem_read32(c, cmd + 0x14) as i32);
    let dy = mem_read32(c, cmd + 0x18) as i32;
    let a2 = direction(mem_read32(c, cmd + 0x1C) as i32);
    spend(c, 4); // two direction() calls
    if mem_read32(c, SCAM_S + 0x4C) != 0 {
        let (c1, p1) = find(c, id1);
        spend(c, 1 + p1);
        let (c2, p2) = find(c, id2);
        spend(c, 1 + p2);
        if c1 != 0 && c2 != 0 {
            let (x2, y2, z2) = (mem_read32(c, c2 + 0x18) as i32, mem_read32(c, c2 + 0x1C) as i32, mem_read32(c, c2 + 0x20) as i32);
            let [nx, nz] = polar_xz([x2, z2], sincos(c, a1), dist);
            let ny = y2.wrapping_add(dy);
            spend(c, 2); // two mul64 calls
            mem_write32(c, c1 + 0x18, nx as u32);
            mem_write32(c, c1 + 0x1C, ny as u32);
            mem_write32(c, c1 + 0x20, nz as u32);
            let dx = (mem_read32(c, c2 + 0x18) as i32).wrapping_sub(mem_read32(c, c1 + 0x18) as i32);
            let dz = (mem_read32(c, c2 + 0x20) as i32).wrapping_sub(nz);
            let rad = call(c, FX_ATAN2, 0x0204_971F, [dx as u32, dz as u32, (*c).r[2], (*c).r[3]]);
            spend(c, 1); // mul64
            mem_write32(c, c1 + 0x4C, a2.wrapping_add(rad_to_u16(rad as i32)));
        }
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `ROTHEAD` (`0x0204A1B0`): hands both head-rotation axes to `0x020291B8`.
unsafe extern "C" fn rot_head(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(24);
    let cmd = mem_read32(c, CMD_PTR);
    let (id, deg0, deg1, frames) = (mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC), mem_read32(c, cmd + 0x10), mem_read32(c, cmd + 0x14));
    let (ch, fp) = find(c, id);
    spend(c, 1 + fp);
    if ch != 0 {
        call(c, HEAD_ROT, 0x0204_A1D1, [ch, 0, deg0, frames]);
        call(c, HEAD_ROT, 0x0204_A1DD, [ch, 1, deg1, frames]);
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `WINK` (`0x0204A4FC`): hands blink mode (0 open, 1 closed at frame 0x3A, 2 auto-blink) to `0x02029260`.
unsafe extern "C" fn wink(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(8);
    let cmd = mem_read32(c, CMD_PTR);
    let (id, mode) = (mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC));
    crate::ultface::on_wink(id, mode);
    let (ch, fp) = find(c, id);
    spend(c, 1 + fp);
    if ch != 0 {
        match mode {
            0 => {
                call(c, BLINK_SET, 0x0204_A51D, [ch, 0, 0, 0]);
            }
            1 => {
                call(c, BLINK_SET, 0x0204_A52D, [ch, 0, 0, 0x3A]);
            }
            2 => {
                call(c, BLINK_SET, 0x0204_A53D, [ch, 1, 0, 0]);
            }
            _ => {}
        }
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `0x02047648()`: script-step `WALKTO` timer tick across all 128 character ids. Marks `SCAM_M+0x40 = 1` while any
/// timer is positive; when a timer reaches 1, stops that character's velocity and plays its `end_motion`.
unsafe extern "C" fn walk_tick(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(24);
    for id in 0..0x80u32 {
        let addr = WALK_TICKS + 4 * id;
        let t = mem_read32(c, addr) as i32;
        if t > 0 {
            mem_write32(c, SCAM_M + 0x40, 1);
            if t == 1 {
                let (ch, fp) = find(c, id);
                spend(c, 1 + fp);
                if ch != 0 {
                    mem_write32(c, ch + 0x24, 0);
                    mem_write32(c, ch + 0x28, 0);
                    mem_write32(c, ch + 0x2C, 0);
                    let end_m = mem_read32(c, WALK_MOTIONS + 8 * id + 4);
                    call(c, MOTION_CODE, 0x0204_767D, [ch, 0, end_m, 1]);
                }
            }
            let cur = mem_read32(c, addr);
            mem_write32(c, addr, cur.wrapping_sub(1));
        }
        if id + 1 < 0x80 {
            spend(c, 1); // loop back-edge ARM_POLL
        }
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `0x0204769C()`: finishes/cancels active `WALKTO` timers and restores hero position/facing on scene transition.
unsafe extern "C" fn walk_reset(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(24);
    mem_write8(c, FADE_VAL, 0x1F);
    for i in 0..3u32 {
        let hero = mem_read32(c, SCAM_S + 0x24);
        mem_write32(c, hero + 0x18 + 4 * i, mem_read32(c, SCAM_Q + 0x18 + 4 * i));
    }
    let st = mem_read32(c, SCAM_S + 0x48);
    if st != u32::MAX {
        call(c, SCENE_CLEANUP, 0x0204_76C7, [st, u32::MAX, (*c).r[2], (*c).r[3]]);
        mem_write32(c, SCAM_S + 0x48, u32::MAX);
        mem_write16(c, SCAM_S + 0x0C, 0xFFFF);
    }
    for i in 0..3u32 {
        let hero = mem_read32(c, SCAM_S + 0x24);
        mem_write32(c, hero + 0x24 + 4 * i, 0);
    }
    for id in 0..0x80u32 {
        let addr = WALK_TICKS + 4 * id;
        if (mem_read32(c, addr) as i32) > 0 {
            let (ch, fp) = find(c, id);
            spend(c, 1 + fp);
            if ch != 0 {
                mem_write32(c, ch + 0x24, 0);
                mem_write32(c, ch + 0x28, 0);
                mem_write32(c, ch + 0x2C, 0);
                call(c, MOTION_CODE, 0x0204_7707, [ch, 0, 1, 1]);
            }
            mem_write32(c, addr, 0);
        }
        if id + 1 < 0x80 {
            spend(c, 1); // loop back-edge ARM_POLL
        }
    }
    let angle = direction(mem_read32(c, SCAM_S + 0x18) as i32);
    spend(c, 2); // direction
    let hero = mem_read32(c, SCAM_S + 0x24);
    mem_write32(c, hero + 0x4C, angle);
    mem_write32(c, SCAM_S + 0x28, 1);
    mem_write32(c, SCAM_M + 0x48, 0);
    if mem_read32(c, SCAM_S + 0x60) == 0 {
        mem_write32(c, SCAM_T + 0x78, 0);
    }
    mem_write32(c, SCAM_S + 0x60, 0);
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

// ---- Э5.6.4: character motion/tick layer (`0x02028Bxx..0x020292xx`) and G3D clip controller (`0x0201EFxx..0x0201F1xx`) ----

/// `0x02028BC0(ch, blend, slot, loop)`: switches character clip by direct slot index and records `ch+0x160 = slot`.
unsafe extern "C" fn motion_by_slot(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (ch, blend, slot, loop_flag) = ((*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]);
    if mem_read32(c, ch + 0x58) != 0 {
        (*c).r[13] = sp0.wrapping_sub(16);
        let (target, r) = if blend == 0 { (CTRL_SET_HARD, 0x0202_8BDF) } else { (CTRL_SET_BLEND, 0x0202_8BEF) };
        call(c, target, r, [ch + 0x168, slot, loop_flag, (*c).r[3]]);
        mem_write32(c, ch + 0x160, slot);
        (*c).r[13] = sp0;
    }
    (*c).r[14] = lr;
    ret(c);
}

/// `0x02028BF8(ch, blend, code, loop)`: maps motion `code` via `ch+0x60[64]` to a clip slot, switches clip, records `ch+0x160 = code`.
unsafe extern "C" fn motion_by_code(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (ch, blend, code, loop_flag) = ((*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]);
    if mem_read32(c, ch + 0x58) != 0 {
        let mut slot = u32::MAX;
        if code != u32::MAX {
            for i in 0..0x40u32 {
                if mem_read32(c, ch + 0x60 + 4 * i) == code {
                    slot = i;
                    break;
                }
                if i + 1 < 0x40 {
                    spend(c, 1); // search loop back-edge ARM_POLL
                }
            }
            if slot == u32::MAX {
                (*c).r[14] = lr;
                ret(c);
                return;
            }
        }
        (*c).r[13] = sp0.wrapping_sub(24);
        let (target, r) = if blend == 0 { (CTRL_SET_HARD, 0x0202_8C41) } else { (CTRL_SET_BLEND, 0x0202_8C51) };
        call(c, target, r, [ch + 0x168, slot, loop_flag, (*c).r[3]]);
        mem_write32(c, ch + 0x160, code);
        (*c).r[13] = sp0;
    }
    (*c).r[14] = lr;
    ret(c);
}

/// `0x02028F38(ch, play)`: pauses (`0`) or resumes (`1`) advancing the character's clip frame (`ch+0x164`).
unsafe extern "C" fn set_motion_play(c: *mut Cpu) {
    let (ch, play) = ((*c).r[0], (*c).r[1]);
    mem_write32(c, ch + 0x164, play);
    ret(c);
}

/// `0x020291B8(ch, axis, deg, frames)`: sets up linear head-rotation interpolation on axis 0 (`+0x1E44`) or 1 (`+0x1E54`).
unsafe extern "C" fn set_head_rot(c: *mut Cpu) {
    let (ch, axis, deg, frames) = ((*c).r[0], (*c).r[1], (*c).r[2] as i32, (*c).r[3]);
    let base = match axis {
        0 => 0x1E44u32,
        1 => 0x1E54u32,
        _ => {
            ret(c);
            return;
        }
    };
    let target = head_rot_target(deg);
    mem_write32(c, ch + base + 8, frames);
    let cur = mem_read32(c, ch + base + 4) as i32;
    let delta = idiv(target.wrapping_sub(cur), frames as i32);
    spend(c, 1); // blx 0x020192EC
    mem_write32(c, ch + base + 12, delta as u32);
    mem_write32(c, ch + base, 0);
    if frames == 0 {
        mem_write32(c, ch + base + 4, target as u32);
    }
    ret(c);
}

/// `0x02029260(ch, flag, idx, frame)`: configures character blink texture animation (`+0x8F8`, `+0x8FC`, `+0x840`).
unsafe extern "C" fn set_blink(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (ch, flag, idx, frame) = ((*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]);
    if mem_read32(c, ch + 0x844) != u32::MAX {
        (*c).r[13] = sp0.wrapping_sub(16);
        mem_write32(c, ch + 0x8FC, flag);
        mem_write32(c, ch + 0x8F8, idx);
        call(c, CTRL_SET_TEX, 0x0202_9289, [ch + 0x168, idx, (*c).r[2], (*c).r[3]]);
        mem_write32(c, ch + 0x840, frame << 12);
        call(c, CTRL_TICK_TEX, 0x0202_929B, [ch + 0x168, (*c).r[1], (*c).r[2], (*c).r[3]]);
        (*c).r[13] = sp0;
    }
    (*c).r[14] = lr;
    ret(c);
}

/// `0x02028C58(ch)`: per-tick character update — advances clip and Sumio blink, runs map gravity/collision
/// (`0x0202A3E0`), ticks clip controller (`0x0201F1A0`), integrates `pos += vel`, copies transform to G3D block
/// `+0x16C..+0x18C`, advances head rotation (`+0x1E44`/`+0x1E54`), and triggers footsteps (`0x020292A0`).
unsafe extern "C" fn char_tick(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let ch = (*c).r[0];
    let hidden = mem_read32(c, ch + 0x18) == 0x7FFF_FFFF && mem_read32(c, ch + 0x1C) == 0x7FFF_FFFF && mem_read32(c, ch + 0x20) == 0x7FFF_FFFF;
    if mem_read32(c, ch + 0x58) == 0 || hidden {
        ret(c);
        return;
    }
    let sp = sp0.wrapping_sub(24); // push {r3, r4, lr}; sub sp, #0xc
    (*c).r[13] = sp;
    if mem_read32(c, ch + 0x164) != 0 {
        let f = mem_read32(c, ch + 0x1A0).wrapping_add(0x1000);
        mem_write32(c, ch + 0x1A0, f);
    }
    if mem_read32(c, ch + 0x5C) == 1 && mem_read32(c, ch + 0x8FC) == 1 {
        let bf = mem_read32(c, ch + 0x840).wrapping_add(0x1000);
        mem_write32(c, ch + 0x840, bf);
        call(c, CTRL_TICK_TEX, 0x0202_8CBD, [ch + 0x168, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    if mem_read32(c, ch + 0x54) != 0 {
        let map = mem_read32(c, ch + 0x8EC);
        if map != 0 {
            mem_write32(c, ch + 0x28, 0xFFFF_FC00);
            mem_write32(c, sp, ch + 0x48);
            mem_write32(c, sp + 4, ch + 0x3C);
            mem_write32(c, sp + 8, ch + 0x1E7C);
            let res = call(c, CHAR_COLLIDE, 0x0202_8CF1, [map, mem_read32(c, ch + 4), ch + 0x18, ch + 0x24]);
            mem_write32(c, ch + 0x10, res);
        }
    }
    let map = mem_read32(c, ch + 0x8EC);
    if map != 0 {
        mem_write32(c, ch + 0x0C, mem_read32(c, map + 0xFE8));
    }
    call(c, CTRL_TICK_ANM, 0x0202_8D0B, [ch + 0x168, (*c).r[1], (*c).r[2], (*c).r[3]]);
    for i in 0..3u32 {
        let p = mem_read32(c, ch + 0x18 + 4 * i).wrapping_add(mem_read32(c, ch + 0x24 + 4 * i));
        mem_write32(c, ch + 0x18 + 4 * i, p);
        mem_write32(c, ch + 0x16C + 4 * i, p);
    }
    for i in 0..3u32 {
        mem_write32(c, ch + 0x178 + 4 * i, mem_read32(c, ch + 0x48 + 4 * i));
        mem_write32(c, ch + 0x184 + 4 * i, mem_read32(c, ch + 0x30 + 4 * i));
    }
    for base in [0x1E44u32, 0x1E54u32] {
        let step = mem_read32(c, ch + base) as i32;
        let frames = mem_read32(c, ch + base + 8) as i32;
        if step < frames {
            mem_write32(c, ch + base, step.wrapping_add(1) as u32);
            let cur = mem_read32(c, ch + base + 4).wrapping_add(mem_read32(c, ch + base + 12));
            mem_write32(c, ch + base + 4, cur);
        }
    }
    call(c, CHAR_FOOTSTEP, 0x0202_8DB1, [ch, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `0x0201EF64(ctrl, idx, loop)`: immediate G3D clip switch (removes previous and blend clips, attaches new one).
unsafe extern "C" fn ctrl_set_hard(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (ctrl, idx, loop_flag) = ((*c).r[0], (*c).r[1], (*c).r[2]);
    if ctrl == 0 || mem_read32(c, ctrl + 0xA0) == 0 {
        ret(c);
        return;
    }
    (*c).r[13] = sp0.wrapping_sub(24);
    if idx == u32::MAX {
        let cur = mem_read32(c, ctrl + 0x34);
        if cur != u32::MAX {
            let anm = mem_read32(c, mem_read32(c, ctrl + 0xB4).wrapping_add(cur << 2));
            call(c, NNS_G3D_REM_ANM, 0x0201_EF99, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        }
        mem_write32(c, ctrl + 0x44, mem_read32(c, ctrl + 0x34));
        mem_write32(c, ctrl + 0x34, idx);
        mem_write32(c, ctrl + 0x38, 0);
        mem_write32(c, ctrl + 0x3C, 0);
        mem_write32(c, ctrl + 0x40, 0);
        mem_write32(c, ctrl + 0xAC, 0);
        (*c).r[13] = sp0;
        (*c).r[14] = lr;
        ret(c);
        return;
    }
    let cur = mem_read32(c, ctrl + 0x34);
    if cur == idx {
        mem_write32(c, ctrl + 0xB8, loop_flag);
    } else if (mem_read32(c, ctrl + 0xA4) as i32) > (idx as i32) {
        let arr = mem_read32(c, ctrl + 0xB4);
        if mem_read32(c, arr.wrapping_add(idx << 2)) != 0 {
            if cur != u32::MAX {
                let anm = mem_read32(c, arr.wrapping_add(cur << 2));
                call(c, NNS_G3D_REM_ANM, 0x0201_EFE1, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
            }
            let prev = mem_read32(c, ctrl + 0x44);
            if prev != u32::MAX {
                let arr2 = mem_read32(c, ctrl + 0xB4);
                let anm = mem_read32(c, arr2.wrapping_add(prev << 2));
                call(c, NNS_G3D_REM_ANM, 0x0201_EFFD, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
            }
            mem_write32(c, ctrl + 0x44, u32::MAX);
            mem_write32(c, ctrl + 0x34, idx);
            mem_write32(c, ctrl + 0x38, 0);
            mem_write32(c, ctrl + 0x3C, 0);
            mem_write32(c, ctrl + 0x40, 0);
            let anm = mem_read32(c, mem_read32(c, ctrl + 0xB4).wrapping_add(idx << 2));
            mem_write32(c, ctrl + 0xAC, anm);
            mem_write32(c, ctrl + 0xB8, loop_flag);
            call(c, NNS_G3D_ADD_ANM, 0x0201_F02D, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        }
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `0x0201F030(ctrl, idx, loop)`: blended G3D clip switch (keeps the previous clip in `+0x44` to cross-fade over 10 ticks).
unsafe extern "C" fn ctrl_set_blend(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (ctrl, idx, loop_flag) = ((*c).r[0], (*c).r[1], (*c).r[2]);
    if ctrl == 0 || mem_read32(c, ctrl + 0xA0) == 0 {
        ret(c);
        return;
    }
    (*c).r[13] = sp0.wrapping_sub(24);
    if idx == u32::MAX {
        let prev = mem_read32(c, ctrl + 0x44);
        if prev != u32::MAX {
            let anm = mem_read32(c, mem_read32(c, ctrl + 0xB4).wrapping_add(prev << 2));
            call(c, NNS_G3D_REM_ANM, 0x0201_F065, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        }
        let cur = mem_read32(c, ctrl + 0x34);
        if cur != u32::MAX {
            let anm = mem_read32(c, mem_read32(c, ctrl + 0xB4).wrapping_add(cur << 2));
            call(c, NNS_G3D_REM_ANM, 0x0201_F081, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        }
        mem_write32(c, ctrl + 0x44, u32::MAX);
        mem_write32(c, ctrl + 0x34, u32::MAX);
        mem_write32(c, ctrl + 0x38, 0);
        mem_write32(c, ctrl + 0x3C, 0);
        mem_write32(c, ctrl + 0x40, 0);
        mem_write32(c, ctrl + 0xAC, 0);
        (*c).r[13] = sp0;
        (*c).r[14] = lr;
        ret(c);
        return;
    }
    let cur = mem_read32(c, ctrl + 0x34);
    if cur == idx {
        mem_write32(c, ctrl + 0xB8, loop_flag);
    } else if (mem_read32(c, ctrl + 0xA4) as i32) > (idx as i32) {
        let arr = mem_read32(c, ctrl + 0xB4);
        if mem_read32(c, arr.wrapping_add(idx << 2)) != 0 {
            let bp = mem_read32(c, ctrl + 0x3C) as i32;
            let prev = mem_read32(c, ctrl + 0x44);
            if (bp >= 0 && prev != u32::MAX) || (bp == 0 && prev == idx) {
                let anm = mem_read32(c, arr.wrapping_add(prev << 2));
                call(c, NNS_G3D_REM_ANM, 0x0201_F0DD, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
            }
            mem_write32(c, ctrl + 0x44, mem_read32(c, ctrl + 0x34));
            mem_write32(c, ctrl + 0x34, idx);
            mem_write32(c, ctrl + 0x38, 0);
            mem_write32(c, ctrl + 0x3C, 0);
            mem_write32(c, ctrl + 0x40, 0);
            let anm = mem_read32(c, mem_read32(c, ctrl + 0xB4).wrapping_add(idx << 2));
            mem_write32(c, ctrl + 0xAC, anm);
            mem_write32(c, ctrl + 0xB8, loop_flag);
            call(c, NNS_G3D_ADD_ANM, 0x0201_F10B, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        }
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

/// `0x0201F10C(ctrl, idx)`: switches G3D texture-animation (blink/face) clip at `ctrl+0x6D4..+0x6E4`.
unsafe extern "C" fn ctrl_set_tex(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (ctrl, idx) = ((*c).r[0], (*c).r[1]);
    if ctrl == 0 || mem_read32(c, ctrl + 0xA0) == 0 {
        ret(c);
        return;
    }
    let cur = mem_read32(c, ctrl + 0x6D4);
    if cur != idx && (mem_read32(c, ctrl + 0x6DC) as i32) > (idx as i32) {
        (*c).r[13] = sp0.wrapping_sub(16);
        if cur != u32::MAX {
            let anm = mem_read32(c, mem_read32(c, ctrl + 0x6E4).wrapping_add(cur << 2));
            call(c, NNS_G3D_REM_ANM, 0x0201_F149, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        }
        mem_write32(c, ctrl + 0x6D4, idx);
        mem_write32(c, ctrl + 0x6D8, 0);
        let anm = mem_read32(c, mem_read32(c, ctrl + 0x6E4).wrapping_add(idx << 2));
        mem_write32(c, ctrl + 0x6E0, anm);
        call(c, NNS_G3D_ADD_ANM, 0x0201_F16F, [ctrl + 0x4C, anm, (*c).r[2], (*c).r[3]]);
        (*c).r[13] = sp0;
    }
    (*c).r[14] = lr;
    ret(c);
}

/// `0x0201F174(ctrl)`: writes texture-animation frame (`ctrl+0x6D8`) to `anmObj` and wraps past `numFrames << 12`.
unsafe extern "C" fn ctrl_tick_tex(c: *mut Cpu) {
    let ctrl = (*c).r[0];
    let anm = mem_read32(c, ctrl + 0x6E0);
    if anm != 0 {
        let frame = mem_read32(c, ctrl + 0x6D8) as i32;
        mem_write32(c, anm, frame as u32);
        let anm2 = mem_read32(c, ctrl + 0x6E0);
        let res = mem_read32(c, anm2 + 8);
        let limit = (mem_read16(c, res + 4) << 12) as i32;
        if frame > limit {
            mem_write32(c, anm, 0);
            mem_write32(c, ctrl + 0x6D8, 0);
        }
    }
    ret(c);
}

/// `0x0201F1A0(ctrl)`: advances clip cross-fade (`+0x19A`/tick, detaching old clip at `0x1000`), writes current
/// frame (`ctrl+0x38`) to `anmObj`, and wraps (when `+0xB8 != 0`) or clamps past `numFrames << 12`.
unsafe extern "C" fn ctrl_tick_anm(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let ctrl = (*c).r[0];
    let anm = mem_read32(c, ctrl + 0xAC);
    if anm == 0 {
        ret(c);
        return;
    }
    (*c).r[13] = sp0.wrapping_sub(16);
    let prev = mem_read32(c, ctrl + 0x44);
    if prev != u32::MAX {
        let prev_anm = mem_read32(c, mem_read32(c, ctrl + 0xB4).wrapping_add(prev << 2));
        let bp = (mem_read32(c, ctrl + 0x3C) as i32).wrapping_add(0x19A);
        mem_write32(c, ctrl + 0x3C, bp as u32);
        if bp >= 0x1000 {
            mem_write32(c, anm + 4, 0);
            mem_write32(c, prev_anm + 4, 0);
            call(c, NNS_G3D_REM_ANM, 0x0201_F1DF, [ctrl + 0x4C, prev_anm, (*c).r[2], (*c).r[3]]);
            mem_write32(c, ctrl + 0x44, u32::MAX);
            mem_write32(c, ctrl + 0x3C, 0);
        } else {
            let w = 0x1000i32.wrapping_sub(bp);
            mem_write32(c, ctrl + 0x40, if w > 0 { w as u32 } else { 0 });
        }
    }
    let frame = mem_read32(c, ctrl + 0x38) as i32;
    mem_write32(c, anm, frame as u32);
    let anm2 = mem_read32(c, ctrl + 0xAC);
    let res = mem_read32(c, anm2 + 8);
    let limit = (mem_read16(c, res + 4) << 12) as i32;
    if frame > limit {
        let v = if mem_read32(c, ctrl + 0xB8) != 0 { 0 } else { limit as u32 };
        mem_write32(c, anm, v);
        mem_write32(c, ctrl + 0x38, v);
    }
    (*c).r[13] = sp0;
    (*c).r[14] = lr;
    ret(c);
}

const ALL_KEYS: [&str; 16] =
    ["finder", "pos", "dir", "motion", "focus", "lookat", "action", "walkto", "pos2", "pos3", "rothead", "wink", "walktick", "charctrl", "chartick", "animctrl"];

/// `SUNPETAL_NATIVE_CHARS=1` is all of them; a comma list takes some, to bisect a mismatch.
fn chosen() -> Vec<String> {
    match std::env::var("SUNPETAL_NATIVE_CHARS") {
        Ok(v) if v == "1" => ALL_KEYS.map(String::from).to_vec(),
        Err(_) if crate::nativeflag::all() => ALL_KEYS.map(String::from).to_vec(),
        Ok(v) if !v.is_empty() && v != "0" => v.split(',').map(|s| s.trim().to_string()).collect(),
        _ => Vec::new(),
    }
}

pub fn wanted() -> bool {
    !chosen().is_empty()
}

pub fn install() {
    let table: [(&str, u32, unsafe extern "C" fn(*mut Cpu)); 28] = [
        ("finder", 0x0202_45B1, finder),
        ("pos", 0x0204_863D, set_char_pos),
        ("dir", 0x0204_975D, set_direction),
        ("motion", 0x0204_875D, set_motion),
        ("focus", 0x0204_9269, charfocus),
        ("focus", 0x0204_9455, charfocus_move),
        ("focus", 0x0204_97E5, charfocus2),
        ("focus", 0x0204_99AD, charfocus2_move),
        ("lookat", 0x0204_879D, char_look_at),
        ("action", 0x0204_8801, set_action),
        ("walkto", 0x0204_8939, walk_to),
        ("pos2", 0x0204_8FF1, set_char_pos2),
        ("pos3", 0x0204_963D, set_char_pos3),
        ("rothead", 0x0204_A1B1, rot_head),
        ("wink", 0x0204_A4FD, wink),
        ("walktick", 0x0204_7649, walk_tick),
        ("walktick", 0x0204_769D, walk_reset),
        ("charctrl", MOTION_SLOT, motion_by_slot),
        ("charctrl", MOTION_CODE, motion_by_code),
        ("charctrl", 0x0202_8F39, set_motion_play),
        ("charctrl", HEAD_ROT, set_head_rot),
        ("charctrl", BLINK_SET, set_blink),
        ("chartick", 0x0202_8C59, char_tick),
        ("animctrl", CTRL_SET_HARD, ctrl_set_hard),
        ("animctrl", CTRL_SET_BLEND, ctrl_set_blend),
        ("animctrl", CTRL_SET_TEX, ctrl_set_tex),
        ("animctrl", CTRL_TICK_TEX, ctrl_tick_tex),
        ("animctrl", CTRL_TICK_ANM, ctrl_tick_anm),
    ];
    let on = chosen();
    crate::machine(|m| {
        for (name, key, f) in table {
            if on.iter().any(|o| o == name) {
                m.override_fn(9, key, f);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degrees_become_sixteen_bit_angles() {
        // the game's own rounding is a little short of 65536/360 per degree (90 -> 16381): near, not equal
        let near = |a: u32, b: u32| a.abs_diff(b) <= 8;
        assert_eq!(direction(0), 0);
        assert!(near(direction(90), 0x4000), "{}", direction(90));
        assert!(near(direction(180), 0x8000), "{}", direction(180));
        // negative angles wrap into the upper half of u16
        assert!(near(direction(-90), 0xC000), "{}", direction(-90));
    }

    #[test]
    fn polar_offset_uses_fx12_rounding() {
        assert_eq!(polar_xz([100, 200], (0, 0x1000), 4096), [100, 4296]);
        assert_eq!(polar_xz([100, 200], (0x1000, 0), -2048), [-1948, 200]);
        assert_eq!(mul_fx(1, 0x800), 1);
        assert_eq!(mul_fx(-1, 0x800), 0);
    }

    #[test]
    fn idiv_matches_arm_zero_and_sign_cases() {
        assert_eq!(idiv(1234, 0), 1234);
        assert_eq!(idiv(-1234, 0), -1234);
        assert_eq!(idiv(-7, 2), -3);
        assert_eq!(idiv(7, -2), -3);
        assert_eq!(idiv(i32::MIN, -1), i32::MIN);
    }

    #[test]
    fn head_rotation_scales_by_0x47_over_4096() {
        assert_eq!(head_rot_target(0), 0);
        assert_eq!(head_rot_target(4096), 0x47);
        assert_eq!(head_rot_target(-4096), -0x47);
    }

    #[test]
    fn the_met_masks_cover_one_to_128() {
        assert_eq!(seen_bit(0), None);
        assert_eq!(seen_bit(1), Some((0, 0)));
        assert_eq!(seen_bit(64), Some((0, 63)));
        assert_eq!(seen_bit(65), Some((2, 0)));
        assert_eq!(seen_bit(128), Some((2, 63)));
        assert_eq!(seen_bit(129), None);
        assert_eq!(seen_bit(-1), None);
    }
}
