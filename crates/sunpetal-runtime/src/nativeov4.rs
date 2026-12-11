//! Native world-mode overlay `arm9_ov4` (`0x020A0520..0x020A1D28`, 58 Thumb functions;
//! K-231, step Э8.5, `docs/NATIVE-UI.md`).
//!
//! World root task, lower-screen HUD (virtual stick, action rings A/B, step badge, pedometer,
//! sub-palette fade animator), and continue/pause wait sub-screen.
//! Installed by `nativeui::install()` via `Machine::override_overlay_fn(9, 4, ...)` under
//! `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

/// Overlay ID in ARM9 ROM (`mode 2` in `0x02061E14`).
pub const OVERLAY_ID: i32 = 4;

// Global ARM9 RAM / HW addresses
const KEY_PAD_EDGE: u32 = 0x0206_B344; // u16 button trigger mask (bit 11 = 0x0800)
const WORLD_EXIT_FLAG: u32 = 0x0206_B46C; // nonzero -> exit world task
const KEY_TRG: u32 = 0x0206_CA72; // u16 triggered keys (A = 1, Start = 8)
const WORLD_MGR: u32 = 0x0207_862C; // +0x0C chapter, +0x2C/30 flags, +0x5C/60/64/68/6C HUD state
const STICK_DIR_X: u32 = 0x0207_869C; // output stick direction X (fixed/float)
const STICK_DIR_Y: u32 = 0x0207_86A0; // output stick direction Y
const SUB_SCREEN_STATE: u32 = 0x0209_94AC; // +0x1F = 0xFF on wait screen
const PROGRESS_STATE: u32 = 0x0209_C9B4; // +0x64 step count, +0x68 flags
const GAME_FLAGS_BASE: u32 = 0x0209_CA14; // +0x0E i8 badge value
const SUB_PALETTE_RAM: u32 = 0x0500_0400; // DS sub-screen BG palette RAM (only HW access in ov4)

// RODATA tables inside arm9_ov4
const OV4_HUD_RECT_TBL: u32 = 0x020A_1D28;
const OV4_BADGE_BASE_POS: u32 = 0x020A_1D2C;
const OV4_BADGE_HIDE_OFF: u32 = 0x020A_1D30;
const OV4_PEDOMETER_POS: u32 = 0x020A_1D34;
const OV4_HUD_SPR_CFG: u32 = 0x020A_1D48;
const OV4_WAIT_SPR_CFG: u32 = 0x020A_1D58;
const OV4_RING_HIT_CFG: u32 = 0x020A_1D68;
const OV4_BADGE_DIGIT_CFG: u32 = 0x020A_1D6C;
const OV4_BADGE_DIGIT_TBL: u32 = 0x020A_1D70;
const OV4_RING_B_DESC: u32 = 0x020A_1D80;
const OV4_RING_A_DESC: u32 = 0x020A_1D9C;
const OV4_VTABLE_STICK: u32 = 0x020A_1E1C;
const OV4_HUD_BTN_DESC: u32 = 0x020A_1E3C;
const OV4_VTABLE_PANEL: u32 = 0x020A_1E80;
const OV4_PAL_FILE_A: u32 = 0x020A_1E98;
const OV4_PAL_FILE_B: u32 = 0x020A_1EAC;
const OV4_BG_FILE_STR: u32 = 0x020A_1EC8;
const OV4_WAIT_BTN_DESC: u32 = 0x020A_1EFC;
const OV4_SUBTASK_DESC: u32 = 0x020A_1F38;
const OV4_SUBTASK_INIT_TBL: u32 = 0x020A_1F4C;
const OV4_SUBTASK_FINI_TBL: u32 = 0x020A_1F50;
const OV4_BADGE_BTN0_DESC: u32 = 0x020A_1F6C;
const OV4_BADGE_BTN1_DESC: u32 = 0x020A_1F88;
const OV4_BADGE_BTN1_OFF: u32 = 0x020A_1F8A;
const OV4_VTABLE_PAL_FADE: u32 = 0x020A_204C;
const OV4_VTABLE_PAL_ELEM: u32 = 0x020A_205C;
const OV4_VTABLE_BADGE: u32 = 0x020A_206C;
const OV4_VTABLE_RING_B: u32 = 0x020A_2080;
const OV4_VTABLE_RING_A: u32 = 0x020A_20A0;

// External ARM9 callees (NitroSDK / main ARM9 module)
const GX_SET_CLEAR_COLOR: u32 = 0x0200_4F24; // ARM
const MEMSET: u32 = 0x0200_9568; // ARM
const FADD: u32 = 0x0201_82C0; // ARM
const FCMP_GT: u32 = 0x0201_8668; // ARM
const FLOAT_TO_INT: u32 = 0x0201_8BB4; // ARM
const FMUL: u32 = 0x0201_8C30; // ARM
const FSUB: u32 = 0x0201_8E1C; // ARM
const SDIV: u32 = 0x0201_92EC; // ARM
const VEC_NEW: u32 = 0x0201_ACFC; // ARM
const VEC_CTOR_WRAP: u32 = 0x0201_ADB4; // ARM
const VEC_DTOR_WRAP: u32 = 0x0201_AEF4; // ARM
const VEC_DELETE: u32 = 0x0201_AF50; // ARM
const SPR_MGR_INIT: u32 = 0x0201_D3C5; // Thumb
const SPR_MGR_FINI: u32 = 0x0201_D425; // Thumb
const SPR_MGR_UPDATE: u32 = 0x0201_D489; // Thumb
const WORLD_SUB_INIT_A: u32 = 0x0202_2401;
const WORLD_SUB_INIT_B: u32 = 0x0202_24FD;
const WORLD_SUB_INIT_C: u32 = 0x0202_256D;
const WORLD_SCENE_FINI: u32 = 0x0202_25C9;
const WORLD_SCENE_INIT: u32 = 0x0202_25F9;
const WORLD_SCENE_BIND: u32 = 0x0202_2631;
const WORLD_SCENE_CLOSE: u32 = 0x0202_2C69;
const WORLD_3D_TICK: u32 = 0x0202_3745;
const SCENE_GET_STATE: u32 = 0x0202_45B1;
const WORLD_TRIGGER_MODE: u32 = 0x0202_46AD;
const WORLD_RESTORE_EVENT: u32 = 0x0202_5CB9;
const CHAR_SLOT_CTOR: u32 = 0x0202_8681;
const CHAR_SLOT_DTOR: u32 = 0x0202_8695;
const WORLD_COLL_CTOR: u32 = 0x0202_95B1;
const WORLD_COLL_DTOR: u32 = 0x0202_95C1;
const BG_LOAD_BIND: u32 = 0x0202_BAED;
const RES_LOAD_FILE: u32 = 0x0202_BB31;
const BG_LOAD_FILE: u32 = 0x0202_BB59;
const HEAP_FREE_DEFAULT: u32 = 0x0202_BF71;
const OPERATOR_NEW: u32 = 0x0202_BFA5;
const OPERATOR_DELETE: u32 = 0x0202_BFB5;
const TASK_CREATE: u32 = 0x0202_C84D;
const TASK_SET_UPDATE: u32 = 0x0202_C8E9;
const TASK_DESTROY_WRAP: u32 = 0x0202_C96D;
const TASK_CURRENT_WORK: u32 = 0x0202_CA39;
const TASK_SET_USER: u32 = 0x0202_CA45;
const TASK_GET_USER: u32 = 0x0202_CA51;
const GX_LOAD_SUB_PLTT: u32 = 0x0203_E26C; // ARM
const SCRIPT_IS_BUSY: u32 = 0x0204_6915;
const TOUCH_PAD_CTOR: u32 = 0x0204_BE95;
const TOUCH_PAD_DTOR: u32 = 0x0204_BEBD;
const TOUCH_PAD_UPDATE: u32 = 0x0204_BECD;
const UI_BTN_CTOR2: u32 = 0x0204_C041;
const UI_BTN_DTOR: u32 = 0x0204_C075;
const UI_BTN_INIT: u32 = 0x0204_C0D1;
const UI_BTN_UPDATE: u32 = 0x0204_C15D;
const UI_BTN_SET_STATE_0: u32 = 0x0204_C1B9;
const UI_BTN_SET_STATE_1: u32 = 0x0204_C1CD;
const UI_BTN_SET_POS: u32 = 0x0204_C209;
const UI_BTN_GET_POS: u32 = 0x0204_C275;
const UI_BTN_SET_VISIBLE: u32 = 0x0204_C295;
const UI_GROUP_CTOR: u32 = 0x0204_C35D;
const UI_GROUP_DTOR: u32 = 0x0204_C379;
const UI_GROUP_CREATE: u32 = 0x0204_C3A9;
const UI_GROUP_UPDATE: u32 = 0x0204_C461;
const UI_GROUP_SET_POS: u32 = 0x0204_C489;
const UI_GROUP_SYNC_POS: u32 = 0x0204_C495;
const UI_GROUP_GET: u32 = 0x0204_C4E9;
const UI_GROUP_GET_BTN: u32 = 0x0204_C505;
const UI_PANEL_CTOR: u32 = 0x0204_C535;
const UI_PANEL_DTOR: u32 = 0x0204_C5DD;
const UI_PANEL_UPDATE: u32 = 0x0204_C5FD;
const NUM_WIDGET_CTOR: u32 = 0x0204_C7A1;
const PEDOMETER_CTOR: u32 = 0x0204_C7CD;
const PEDOMETER_DTOR: u32 = 0x0204_C7F9;
const NUM_WIDGET_DTOR: u32 = 0x0204_C81D;
const NUM_WIDGET_INIT: u32 = 0x0204_C82D;
const NUM_WIDGET_SET_VAL: u32 = 0x0204_C8D5;
const NUM_WIDGET_SET_POS: u32 = 0x0204_C961;
const NUM_WIDGET_SET_CFG: u32 = 0x0204_C97D;
const NUM_WIDGET_SET_VIS: u32 = 0x0204_C9DD;
const UI_BTN_APPLY_STATE: u32 = 0x0204_CA11;
const VEC2_I16_LEN: u32 = 0x0204_CAB5;
const VEC2_I16_NORM: u32 = 0x0204_CADD;
const VEC2_I16_ADD: u32 = 0x0204_CBCD;
const VEC2_I16_SUB: u32 = 0x0204_CBF1;
const VEC2_I16_ADD_INPLACE: u32 = 0x0204_CC5D;
const FADE_TASK_CREATE: u32 = 0x0205_03E1;
const INTERP_CTOR: u32 = 0x0205_06D1;
const INTERP_DTOR: u32 = 0x0205_06F5;
const INTERP_START: u32 = 0x0205_0705;
const INTERP_STEP: u32 = 0x0205_0721;
const INTERP_VALUE: u32 = 0x0205_07CD;
const WAIT_SCREEN_ACTIVE: u32 = 0x0205_10ED;
const SND_PLAY_SE: u32 = 0x0205_6775;
const SND_FADE_BGM: u32 = 0x0205_6A21;

// Hooked Thumb addresses inside arm9_ov4 (58 functions)
const WORLD_INIT: u32 = 0x020A_0521;
const WORLD_FINI: u32 = 0x020A_05CD;
const WORLD_TICK: u32 = 0x020A_0621;
const HUD_SEND_CMD: u32 = 0x020A_0789;
const HUD_INIT: u32 = 0x020A_07AD;
const HUD_STUB_SET1: u32 = 0x020A_0B41;
const HUD_PANEL_DTOR_0: u32 = 0x020A_0B4D;
const HUD_PANEL_DTOR_1: u32 = 0x020A_0B59;
const HUD_PANEL_DTOR_2: u32 = 0x020A_0B65;
const HUD_BADGE_DTOR: u32 = 0x020A_0B71;
const HUD_FINI: u32 = 0x020A_0B8D;
const HUD_TICK: u32 = 0x020A_0C71;
const HUD_PROCESS_CMD: u32 = 0x020A_0F35;
const HUD_LOAD_BG: u32 = 0x020A_101D;
const HUD_PANEL_DEL_DTOR: u32 = 0x020A_1051;
const HUD_STICK_DEL_DTOR: u32 = 0x020A_1065;
const WAIT_INIT: u32 = 0x020A_1071;
const WAIT_FINI: u32 = 0x020A_1101;
const WAIT_TICK: u32 = 0x020A_1135;
const WAIT_STEP_IDLE: u32 = 0x020A_116D;
const WAIT_STEP_FADE: u32 = 0x020A_11FD;
const WAIT_STEP_DONE: u32 = 0x020A_120D;
const SUBTASK_INIT: u32 = 0x020A_1231;
const SUBTASK_FINI: u32 = 0x020A_1255;
const STICK_UPDATE: u32 = 0x020A_1261;
const STICK_GET_DIR: u32 = 0x020A_135D;
const STICK_CALC_DELTA: u32 = 0x020A_137D;
const RING_A_CTOR: u32 = 0x020A_13AD;
const RING_A_UPDATE: u32 = 0x020A_13FD;
const RING_A_INIT: u32 = 0x020A_1595;
const RING_A_IS_ACTIVE: u32 = 0x020A_1625;
const RING_B_CTOR: u32 = 0x020A_1645;
const RING_B_UPDATE: u32 = 0x020A_168D;
const RING_B_INIT: u32 = 0x020A_17D9;
const RING_B_IS_ACTIVE: u32 = 0x020A_1869;
const BADGE_INIT: u32 = 0x020A_1881;
const BADGE_SETUP_SPRITES: u32 = 0x020A_18A9;
const BADGE_SET_POS: u32 = 0x020A_18ED;
const BADGE_SHOW: u32 = 0x020A_193D;
const BADGE_HIDE: u32 = 0x020A_1951;
const BADGE_SET_VAL: u32 = 0x020A_195D;
const BADGE_SYNC_VIS: u32 = 0x020A_1979;
const BADGE_UPDATE: u32 = 0x020A_19B1;
const PAL_ELEM_UPDATE: u32 = 0x020A_19BD;
const PAL_FADE_CTOR: u32 = 0x020A_1A89;
const PAL_FADE_DTOR: u32 = 0x020A_1AAD;
const PAL_FADE_DEL_DTOR: u32 = 0x020A_1AC1;
const PAL_FADE_INIT: u32 = 0x020A_1ADD;
const PAL_ELEM_CTOR: u32 = 0x020A_1B31;
const PAL_ELEM_DTOR: u32 = 0x020A_1B4D;
const PAL_FADE_FREE: u32 = 0x020A_1B5D;
const PAL_FADE_UPDATE: u32 = 0x020A_1B7D;
const PAL_FADE_SPAWN: u32 = 0x020A_1BDD;
const PAL_FADE_RESET: u32 = 0x020A_1C91;
const PAL_ELEM_DEL_DTOR: u32 = 0x020A_1CC9;
const BADGE_DEL_DTOR: u32 = 0x020A_1CDD;
const RING_A_DEL_DTOR: u32 = 0x020A_1D01;
const RING_B_DEL_DTOR: u32 = 0x020A_1D15;

#[inline]
fn arm_iw(x: u32) -> u32 {
    if x & 1 != 0 {
        x
    } else {
        x & !3
    }
}

#[inline]
unsafe fn ret(c: *mut Cpu, lr: u32) {
    (*c).pc = arm_iw(lr);
}

#[inline]
unsafe fn r8s(c: *mut Cpu, a: u32) -> i32 {
    (mem_read8(c, a) as u8 as i8) as i32
}

#[inline]
unsafe fn r16(c: *mut Cpu, a: u32) -> u32 {
    mem_read16(c, a)
}

#[inline]
unsafe fn r16s(c: *mut Cpu, a: u32) -> i32 {
    (mem_read16(c, a) as u16 as i16) as i32
}

#[inline]
unsafe fn r32(c: *mut Cpu, a: u32) -> u32 {
    mem_read32(c, a)
}

#[inline]
unsafe fn w8(c: *mut Cpu, a: u32, v: u32) {
    mem_write8(c, a, v);
}

#[inline]
unsafe fn w16(c: *mut Cpu, a: u32, v: u32) {
    mem_write16(c, a, v);
}

#[inline]
unsafe fn w32(c: *mut Cpu, a: u32, v: u32) {
    mem_write32(c, a, v);
}

unsafe fn call(c: *mut Cpu, target: u32, ret_addr: u32, args: [u32; 4]) -> u32 {
    (*c).r[0] = args[0];
    (*c).r[1] = args[1];
    (*c).r[2] = args[2];
    (*c).r[3] = args[3];
    (*c).r[14] = ret_addr;
    crate::nativechar::spend(c, 1);
    crate::call(&mut *c, arm_iw(target));
    (*c).r[0]
}

/// Pure helper: RGB555 linear interpolation with signed Q12 factor (`0..=4096`), matching
/// ARM9 truncating-toward-zero division in `0x020A19BC`.
pub fn lerp_rgb555(c0: u16, c1: u16, factor: i32) -> u16 {
    let r0 = (c0 & 0x1F) as i32;
    let g0 = ((c0 >> 5) & 0x1F) as i32;
    let b0 = ((c0 >> 10) & 0x1F) as i32;
    let r1 = (c1 & 0x1F) as i32;
    let g1 = ((c1 >> 5) & 0x1F) as i32;
    let b1 = ((c1 >> 10) & 0x1F) as i32;
    let step = |a: i32, b: i32| -> i32 {
        let p = (b - a).wrapping_mul(factor);
        let bias = ((p >> 11) as u32 >> 20) as i32;
        a + ((p.wrapping_add(bias)) >> 12)
    };
    let r = step(r0, r1) as u32;
    let g = step(g0, g1) as u32;
    let b = step(b0, b1) as u32;
    ((b << 10) | (g << 5) | r) as u16
}

// =========================================================================
// 1. World root task (0x020A0520..0x020A0788)
// =========================================================================

unsafe extern "C" fn world_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let param = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    let work = call(c, TASK_CURRENT_WORK, 0x020A_0529, [param, (*c).r[1], (*c).r[2], (*c).r[3]]);
    let obj = call(c, OPERATOR_NEW, 0x020A_0531, [0x0002_3AAC, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if obj != 0 {
        let base = obj.wrapping_add(0x30);
        w32(c, sp, CHAR_SLOT_DTOR);
        call(c, VEC_CTOR_WRAP, 0x020A_054B, [base.wrapping_add(4), 0x10, 0x7A << 6, CHAR_SLOT_CTOR]);
        call(c, WORLD_COLL_CTOR, 0x020A_0553, [base.wrapping_add(0x0001_EC44), (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    w32(c, work, obj);
    call(c, WORLD_SCENE_INIT, 0x020A_0559, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, WORLD_SUB_INIT_A, 0x020A_055F, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, WORLD_SUB_INIT_B, 0x020A_0565, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, WORLD_SUB_INIT_C, 0x020A_0569, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let a0 = r32(c, WORLD_MGR + 0x2C);
    let a1 = r32(c, WORLD_MGR + 0x0C);
    call(c, WORLD_SCENE_BIND, 0x020A_0577, [a0, a1, obj.wrapping_add(0x30), (*c).r[3]]);
    let sub = call(c, TASK_CREATE, 0x020A_057F, [OV4_SUBTASK_DESC, param, (*c).r[2], (*c).r[3]]);
    w32(c, obj, sub);
    w32(c, WORLD_MGR + 0x5C, sub);
    call(c, TASK_SET_UPDATE, 0x020A_058B, [WORLD_TICK, WORLD_MGR, (*c).r[2], (*c).r[3]]);
    w32(c, obj.wrapping_add(0x0002_3AA4), 0);
    w32(c, obj.wrapping_add(0x0002_3AA8), 0);
    w32(c, sp, 0);
    let fade = call(c, FADE_TASK_CREATE, 0x020A_05A1, [2, 0x10, 3, 0]);
    w32(c, obj.wrapping_add(0x0002_3AA8), fade);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn world_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_05D3, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let obj = r32(c, work);
    let arg = r32(c, WORLD_MGR + 0x30);
    call(c, WORLD_SCENE_CLOSE, 0x020A_05DD, [arg, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, WORLD_SCENE_FINI, 0x020A_05E1, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let sub = r32(c, obj);
    call(c, TASK_DESTROY_WRAP, 0x020A_05E7, [sub, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, WORLD_MGR + 0x5C, 0);
    if obj != 0 {
        call(c, WORLD_COLL_DTOR, 0x020A_05F9, [obj.wrapping_add(0x0001_EC74), 0, (*c).r[2], (*c).r[3]]);
        call(c, VEC_DTOR_WRAP, 0x020A_0609, [obj.wrapping_add(0x34), 0x10, 0x7A << 6, CHAR_SLOT_DTOR]);
        call(c, OPERATOR_DELETE, 0x020A_060F, [obj, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn world_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    let mut keep_alive = 1u32;
    let work = call(c, TASK_CURRENT_WORK, 0x020A_062B, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let obj = r32(c, work);
    let mut can_menu = 0u32;
    let fade = r32(c, obj.wrapping_add(0x0002_3AA8));
    if fade != 0 && call(c, TASK_GET_USER, 0x020A_063B, [fade, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
        let fade2 = r32(c, obj.wrapping_add(0x0002_3AA8));
        call(c, TASK_DESTROY_WRAP, 0x020A_0647, [fade2, (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, obj.wrapping_add(0x0002_3AA8), 0);
    }
    call(c, WORLD_3D_TICK, 0x020A_0651, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, sp, 0);
    call(c, GX_SET_CLEAR_COLOR, 0x020A_0661, [0x1F << 10, 0, 0x7FFF, 0]);
    let st = call(c, SCENE_GET_STATE, 0x020A_0667, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if r32(c, st.wrapping_add(0x1E6C)) != 0 {
        can_menu = 1;
    } else {
        let s5c = r32(c, st.wrapping_add(0x5C));
        if s5c == 0x17 || s5c == 0x19 {
            can_menu = 1;
        }
    }
    if call(c, SCRIPT_IS_BUSY, 0x020A_0683, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]) == 0 && r32(c, obj.wrapping_add(0x0002_3AA8)) == 0 && can_menu != 0 {
        let sub = r32(c, obj);
        let u = call(c, TASK_GET_USER, 0x020A_0699, [sub, (*c).r[1], (*c).r[2], (*c).r[3]]);
        if u != 0 || (r16(c, KEY_PAD_EDGE) & 0x0800) != 0 {
            call(c, WORLD_TRIGGER_MODE, 0x020A_06AF, [6, (*c).r[1], (*c).r[2], (*c).r[3]]);
        }
    }
    if call(c, WAIT_SCREEN_ACTIVE, 0x020A_06B3, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 && r32(c, obj.wrapping_add(0x0002_3AA4)) == 0 {
        let sub = r32(c, obj);
        call(c, TASK_DESTROY_WRAP, 0x020A_06C5, [sub, (*c).r[1], (*c).r[2], (*c).r[3]]);
        let nsub = call(c, TASK_CREATE, 0x020A_06CD, [OV4_SUBTASK_DESC, 2, (*c).r[2], (*c).r[3]]);
        w32(c, obj, nsub);
        w32(c, WORLD_MGR + 0x5C, 0);
        w32(c, obj.wrapping_add(0x0002_3AA4), 1);
        w8(c, SUB_SCREEN_STATE + 0x1F, 0xFF);
    } else if call(c, WAIT_SCREEN_ACTIVE, 0x020A_06E7, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]) == 0 && r32(c, obj.wrapping_add(0x0002_3AA4)) != 0 {
        let sub = r32(c, obj);
        call(c, TASK_DESTROY_WRAP, 0x020A_06F9, [sub, (*c).r[1], (*c).r[2], (*c).r[3]]);
        let nsub = call(c, TASK_CREATE, 0x020A_0701, [OV4_SUBTASK_DESC, 0, (*c).r[2], (*c).r[3]]);
        w32(c, obj, nsub);
        w32(c, WORLD_MGR + 0x5C, nsub);
        w32(c, obj.wrapping_add(0x0002_3AA4), 0);
        call(c, WORLD_RESTORE_EVENT, 0x020A_0713, [0x43, 0, (*c).r[2], (*c).r[3]]);
    }
    if r32(c, obj.wrapping_add(0x0002_3AA8)) == 0 {
        let u1 = call(c, TASK_GET_USER, 0x020A_0721, [r32(c, obj), (*c).r[1], (*c).r[2], (*c).r[3]]);
        let trigger = u1 == 2 || call(c, TASK_GET_USER, 0x020A_072B, [r32(c, obj), (*c).r[1], (*c).r[2], (*c).r[3]]) == 3;
        if trigger {
            if call(c, TASK_GET_USER, 0x020A_0735, [r32(c, obj), (*c).r[1], (*c).r[2], (*c).r[3]]) == 2 {
                call(c, WORLD_TRIGGER_MODE, 0x020A_073F, [3, (*c).r[1], (*c).r[2], (*c).r[3]]);
            }
            if call(c, TASK_GET_USER, 0x020A_0745, [r32(c, obj), (*c).r[1], (*c).r[2], (*c).r[3]]) == 3 {
                call(c, WORLD_TRIGGER_MODE, 0x020A_074F, [4, (*c).r[1], (*c).r[2], (*c).r[3]]);
            }
            w32(c, WORLD_MGR + 0x30, 1);
        }
    }
    if r32(c, WORLD_EXIT_FLAG) != 0 {
        keep_alive = 0;
    }
    (*c).r[0] = keep_alive;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

// =========================================================================
// 2. Lower-screen HUD subtask (0x020A0788..0x020A1070)
// =========================================================================

unsafe extern "C" fn hud_send_cmd(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    let cmd = (*c).r[1];
    let payload = (*c).r[2];
    let work = r32(c, task.wrapping_add(0x24));
    if r32(c, work.wrapping_add(4)) == 0 {
        let hud = r32(c, work.wrapping_add(8));
        if payload != 0 {
            w32(c, hud.wrapping_add(8), r32(c, payload));
            w32(c, hud.wrapping_add(0x0C), r32(c, payload.wrapping_add(4)));
            w32(c, hud.wrapping_add(0x10), r32(c, payload.wrapping_add(8)));
        }
        w32(c, hud.wrapping_add(4), cmd);
    }
    ret(c, lr);
}

unsafe extern "C" fn hud_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(56);
    let sp = (*c).r[13];
    let work = call(c, TASK_CURRENT_WORK, 0x020A_07B5, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let hud = call(c, OPERATOR_NEW, 0x020A_07BD, [0x5B30, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if hud != 0 {
        call(c, TOUCH_PAD_CTOR, 0x020A_07C9, [hud.wrapping_add(0x5850), (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, hud.wrapping_add(0x586C), OV4_VTABLE_STICK);
        w32(c, hud.wrapping_add(0x5870), 2);
        w32(c, hud.wrapping_add(0x5874), 0);
        for off in (0x5878u32..=0x5886u32).step_by(2) {
            w16(c, hud.wrapping_add(off), 0);
        }
        call(c, RING_A_CTOR, 0x020A_0815, [hud.wrapping_add(0x5888), 0, (*c).r[2], (*c).r[3]]);
        call(c, RING_B_CTOR, 0x020A_081D, [hud.wrapping_add(0x5918), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_PANEL_CTOR, 0x020A_0825, [hud.wrapping_add(0x59A0), (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, hud.wrapping_add(0x59A0), OV4_VTABLE_PANEL);
        call(c, NUM_WIDGET_CTOR, 0x020A_0833, [hud.wrapping_add(0x5A18), (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, hud.wrapping_add(0x5A18), OV4_VTABLE_BADGE);
        call(c, UI_BTN_CTOR2, 0x020A_0841, [hud.wrapping_add(0x5A44), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_BTN_CTOR2, 0x020A_0849, [hud.wrapping_add(0x5A74), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, PEDOMETER_CTOR, 0x020A_0851, [hud.wrapping_add(0x5AA8), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_GROUP_CTOR, 0x020A_0859, [hud.wrapping_add(0x5AD8), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, PAL_FADE_CTOR, 0x020A_0861, [hud.wrapping_add(0x5AE8), (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    w32(c, work.wrapping_add(8), hud);
    w32(c, hud.wrapping_add(0x5870), 2);
    w32(c, hud.wrapping_add(0x5874), 0);
    for off in (0x5878u32..=0x5886u32).step_by(2) {
        w16(c, hud.wrapping_add(off), 0);
    }
    w16(c, hud.wrapping_add(0x5878), r16(c, OV4_HUD_RECT_TBL + 0x1A));
    w16(c, hud.wrapping_add(0x587A), r16(c, OV4_HUD_RECT_TBL + 0x1C));
    w16(c, hud.wrapping_add(0x587C), 0x28);
    w16(c, hud.wrapping_add(0x587E), r16(c, OV4_HUD_RECT_TBL + 0x14));
    w16(c, hud.wrapping_add(0x5880), r16(c, OV4_HUD_RECT_TBL + 0x16));
    w16(c, hud.wrapping_add(0x5882), 0x54);
    w32(c, hud.wrapping_add(4), 0);
    call(c, MEMSET, 0x020A_08DB, [hud.wrapping_add(8), 0, 0x0C, (*c).r[3]]);
    w32(c, hud.wrapping_add(0x5A10), 0);
    for i in 0..4u32 {
        w32(c, sp.wrapping_add(0x18 + i * 4), r32(c, OV4_HUD_SPR_CFG + i * 4));
    }
    call(c, SPR_MGR_INIT, 0x020A_08F9, [hud.wrapping_add(0x14), sp.wrapping_add(0x18), sp.wrapping_add(0x18), (*c).r[3]]);

    let ring_a = hud.wrapping_add(0x5888);
    let vt_a = r32(c, ring_a);
    call(c, r32(c, vt_a.wrapping_add(8)), 0x020A_0907, [ring_a, hud.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);

    let ring_b = hud.wrapping_add(0x5918);
    let vt_b = r32(c, ring_b);
    call(c, r32(c, vt_b.wrapping_add(8)), 0x020A_0915, [ring_b, hud.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);

    w16(c, hud.wrapping_add(0x5A04), r16s(c, OV4_HUD_RECT_TBL + 0x10) as u32);
    w16(c, hud.wrapping_add(0x5A06), r16s(c, OV4_HUD_RECT_TBL + 0x12) as u32);
    w16(c, hud.wrapping_add(0x5A08), (0x12u32.wrapping_sub(0x52)) & 0xFFFF);
    w16(c, hud.wrapping_add(0x5A0A), 0);
    w32(c, hud.wrapping_add(0x59BC), 0x0A);
    w32(c, hud.wrapping_add(0x59C0), 0x0A);

    let panel = hud.wrapping_add(0x59A0);
    let vt_p = r32(c, panel);
    call(c, r32(c, vt_p.wrapping_add(8)), 0x020A_094F, [panel, hud.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);
    let vt_p2 = r32(c, panel);
    call(c, r32(c, vt_p2.wrapping_add(0x10)), 0x020A_095B, [panel, 1, (*c).r[2], (*c).r[3]]);

    w32(c, hud.wrapping_add(0x5AD4), 0);
    call(c, HUD_LOAD_BG, 0x020A_0967, [hud, 0, (*c).r[2], (*c).r[3]]);

    let pal_a = call(c, RES_LOAD_FILE, 0x020A_0971, [hud.wrapping_add(0x5B24), OV4_PAL_FILE_A, (*c).r[2], (*c).r[3]]);
    w32(c, hud.wrapping_add(0x5B20), pal_a);
    let pal_b = call(c, RES_LOAD_FILE, 0x020A_097F, [hud.wrapping_add(0x5B2C), OV4_PAL_FILE_B, (*c).r[2], (*c).r[3]]);
    w32(c, hud.wrapping_add(0x5B28), pal_b);

    w32(c, sp, 0);
    w32(c, sp.wrapping_add(4), 0);
    w32(c, sp.wrapping_add(8), 0x40);
    w32(c, sp.wrapping_add(0x0C), 4);
    w32(c, sp.wrapping_add(0x10), 4 << 9);
    let p2 = r32(c, r32(c, hud.wrapping_add(0x5B24)).wrapping_add(0x0C));
    let p3 = r32(c, r32(c, hud.wrapping_add(0x5B2C)).wrapping_add(0x0C));
    call(c, PAL_FADE_INIT, 0x020A_09AD, [hud.wrapping_add(0x5AE8), 0x10, p2, p3]);
    call(c, PAL_FADE_RESET, 0x020A_09B5, [hud.wrapping_add(0x5AE8), (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, hud.wrapping_add(0x5B00), 0x18);
    w32(c, hud.wrapping_add(0x5B18), 0x3C);

    w32(c, sp, 1);
    call(c, UI_GROUP_CREATE, 0x020A_09D9, [hud.wrapping_add(0x5AD8), hud.wrapping_add(0x14), 0, OV4_HUD_BTN_DESC]);

    let ch = r32(c, WORLD_MGR + 0x0C);
    if ch.wrapping_sub(0x0C) <= 1 {
        let btn = call(c, UI_GROUP_GET_BTN, 0x020A_09ED, [hud.wrapping_add(0x5AD8), 0, (*c).r[2], (*c).r[3]]);
        w16(c, btn.wrapping_add(0x22), 2);
        call(c, UI_BTN_APPLY_STATE, 0x020A_09F7, [btn, 2, (*c).r[2], (*c).r[3]]);
        w16(c, btn.wrapping_add(0x24), 3);
        call(c, UI_BTN_APPLY_STATE, 0x020A_0A01, [btn, (*c).r[1], (*c).r[2], (*c).r[3]]);
        w16(c, btn.wrapping_add(0x26), 3);
        call(c, UI_BTN_APPLY_STATE, 0x020A_0A0B, [btn, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }

    let badge_val = r8s(c, GAME_FLAGS_BASE + 0x0E) as u32;
    w32(c, hud.wrapping_add(0x5A14), badge_val);
    call(c, BADGE_INIT, 0x020A_0A21, [hud.wrapping_add(0x5A18), hud.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);
    call(c, BADGE_SET_POS, 0x020A_0A2B, [hud.wrapping_add(0x5A18), OV4_BADGE_BASE_POS, (*c).r[2], (*c).r[3]]);
    let bv = r32(c, hud.wrapping_add(0x5A14));
    call(c, BADGE_SET_VAL, 0x020A_0A37, [hud.wrapping_add(0x5A18), bv, (*c).r[2], (*c).r[3]]);
    call(c, BADGE_HIDE, 0x020A_0A3F, [hud.wrapping_add(0x5A18), (*c).r[1], (*c).r[2], (*c).r[3]]);

    w16(c, sp.wrapping_add(0x14), 0);
    w16(c, sp.wrapping_add(0x16), 0);
    w32(c, sp, sp.wrapping_add(0x14));
    let ped = hud.wrapping_add(0x5AA8);
    let vt_ped = r32(c, ped);
    call(c, r32(c, vt_ped.wrapping_add(8)), 0x020A_0A5B, [ped, hud.wrapping_add(0x14), 8, 0x11]);
    call(c, NUM_WIDGET_SET_POS, 0x020A_0A65, [ped, OV4_PEDOMETER_POS, (*c).r[2], (*c).r[3]]);
    call(c, NUM_WIDGET_SET_CFG, 0x020A_0A6F, [ped, OV4_HUD_RECT_TBL, (*c).r[2], (*c).r[3]]);
    w32(c, hud.wrapping_add(0x5AC8), 0);
    let steps = r32(c, PROGRESS_STATE + 0x64);
    w32(c, hud.wrapping_add(0x5AA4), steps);
    call(c, NUM_WIDGET_SET_VAL, 0x020A_0A8D, [ped, steps, (*c).r[2], (*c).r[3]]);
    call(c, TASK_SET_UPDATE, 0x020A_0A93, [HUD_TICK, (*c).r[1], (*c).r[2], (*c).r[3]]);

    let stick_st = r32(c, hud.wrapping_add(0x5870));
    if stick_st != 0 && stick_st != 1 {
        w32(c, hud.wrapping_add(0x5870), 0);
        w32(c, hud.wrapping_add(0x5874), 0);
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(56);
    ret(c, lr);
}

unsafe extern "C" fn hud_stub_set1(c: *mut Cpu) {
    let lr = (*c).r[14];
    w32(c, (*c).r[0].wrapping_add(4), 1);
    ret(c, lr);
}

unsafe extern "C" fn hud_panel_dtor_0(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_DTOR, 0x020A_0B55, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn hud_panel_dtor_1(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_DTOR, 0x020A_0B61, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn hud_panel_dtor_2(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_DTOR, 0x020A_0B6D, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn hud_badge_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_BTN_DTOR, 0x020A_0B7B, [this.wrapping_add(0x5C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, UI_BTN_DTOR, 0x020A_0B83, [this.wrapping_add(0x2C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, NUM_WIDGET_DTOR, 0x020A_0B89, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn hud_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_0B93, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let hud = r32(c, work.wrapping_add(8));
    call(c, SPR_MGR_FINI, 0x020A_0B9D, [hud.wrapping_add(0x14), (*c).r[1], (*c).r[2], (*c).r[3]]);
    let bg = r32(c, hud.wrapping_add(0x5AD4));
    if bg != 0 {
        call(c, HEAP_FREE_DEFAULT, 0x020A_0BA9, [bg, (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, hud.wrapping_add(0x5AD4), 0);
    }
    for i in 0..2u32 {
        let off = 0x5B20 + i * 8;
        let p = r32(c, hud.wrapping_add(off));
        if p != 0 {
            call(c, HEAP_FREE_DEFAULT, 0x020A_0BC1, [p, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, hud.wrapping_add(off), 0);
        }
        if i == 0 {
            crate::nativechar::spend(c, 1);
        }
    }
    let fade = r32(c, hud.wrapping_add(0x5A10));
    if fade != 0 {
        call(c, TASK_DESTROY_WRAP, 0x020A_0BD9, [fade, (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, hud.wrapping_add(0x5A10), 0);
    }
    if hud != 0 {
        call(c, PAL_FADE_DTOR, 0x020A_0BEB, [hud.wrapping_add(0x5AE8), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_GROUP_DTOR, 0x020A_0BF3, [hud.wrapping_add(0x5AD8), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, PEDOMETER_DTOR, 0x020A_0BFB, [hud.wrapping_add(0x5AA8), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_BTN_DTOR, 0x020A_0C03, [hud.wrapping_add(0x5A74), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_BTN_DTOR, 0x020A_0C0B, [hud.wrapping_add(0x5A44), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, NUM_WIDGET_DTOR, 0x020A_0C13, [hud.wrapping_add(0x5A18), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_PANEL_DTOR, 0x020A_0C1B, [hud.wrapping_add(0x59A0), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_PANEL_DTOR, 0x020A_0C23, [hud.wrapping_add(0x5918), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_PANEL_DTOR, 0x020A_0C2B, [hud.wrapping_add(0x5888), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, TOUCH_PAD_DTOR, 0x020A_0C33, [hud.wrapping_add(0x5850), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, OPERATOR_DELETE, 0x020A_0C39, [hud, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn hud_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(48);
    let sp = (*c).r[13];
    let work = call(c, TASK_CURRENT_WORK, 0x020A_0C79, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let hud = r32(c, work.wrapping_add(8));
    let fade = r32(c, hud.wrapping_add(0x5A10));
    if fade != 0 {
        if call(c, TASK_GET_USER, 0x020A_0C89, [fade, 0x5A10, (*c).r[2], (*c).r[3]]) != 0 {
            let fade2 = r32(c, hud.wrapping_add(0x5A10));
            call(c, TASK_DESTROY_WRAP, 0x020A_0C95, [fade2, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, hud.wrapping_add(0x5A10), 0);
        }
        (*c).r[0] = 1;
        (*c).r[13] = (*c).r[13].wrapping_add(48);
        ret(c, lr);
        return;
    }

    let menu_btn = call(c, UI_GROUP_GET_BTN, 0x020A_0CAB, [hud.wrapping_add(0x5AD8), 0, (*c).r[2], (*c).r[3]]);
    call(c, PAL_FADE_UPDATE, 0x020A_0CB5, [hud.wrapping_add(0x5AE8), (*c).r[1], (*c).r[2], (*c).r[3]]);
    let pad = hud.wrapping_add(0x5850);
    call(c, TOUCH_PAD_UPDATE, 0x020A_0CBD, [pad, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, UI_GROUP_UPDATE, 0x020A_0CC9, [hud.wrapping_add(0x5AD8), pad, (*c).r[2], (*c).r[3]]);

    let ring_a = hud.wrapping_add(0x5888);
    let vt_a = r32(c, ring_a);
    call(c, r32(c, vt_a.wrapping_add(0x0C)), 0x020A_0CD7, [ring_a, pad, (*c).r[2], (*c).r[3]]);

    let ring_b = hud.wrapping_add(0x5918);
    let vt_b = r32(c, ring_b);
    call(c, r32(c, vt_b.wrapping_add(0x0C)), 0x020A_0CE5, [ring_b, pad, (*c).r[2], (*c).r[3]]);

    call(c, BADGE_UPDATE, 0x020A_0CF1, [hud.wrapping_add(0x5A18), pad, (*c).r[2], (*c).r[3]]);

    let panel = hud.wrapping_add(0x59A0);
    let vt_p = r32(c, panel);
    call(c, r32(c, vt_p.wrapping_add(0x0C)), 0x020A_0CFF, [panel, pad, (*c).r[2], (*c).r[3]]);

    call(c, HUD_PROCESS_CMD, 0x020A_0D05, [hud, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, STICK_UPDATE, 0x020A_0D11, [hud.wrapping_add(0x586C), pad, (*c).r[2], (*c).r[3]]);

    let st_mode = match r32(c, hud.wrapping_add(0x5874)) {
        1 => 1,
        2 => 2,
        _ => 0,
    };
    w32(c, WORLD_MGR + 0x6C, st_mode);
    call(c, STICK_GET_DIR, 0x020A_0D45, [hud.wrapping_add(0x586C), STICK_DIR_X, STICK_DIR_Y, (*c).r[3]]);
    let act_a = call(c, RING_A_IS_ACTIVE, 0x020A_0D4D, [ring_a, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, WORLD_MGR + 0x64, act_a);
    let act_b = call(c, RING_B_IS_ACTIVE, 0x020A_0D59, [ring_b, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, WORLD_MGR + 0x68, act_b);

    let sc = call(c, SCENE_GET_STATE, 0x020A_0D63, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w16(c, sp.wrapping_add(0x10), r16(c, hud.wrapping_add(0x59B0)));
    w16(c, sp.wrapping_add(0x12), r16(c, hud.wrapping_add(0x59B2)));
    w16(c, sp.wrapping_add(0x14), 0x18);
    w16(c, sp.wrapping_add(0x16), 0x2A);
    call(c, VEC2_I16_ADD_INPLACE, 0x020A_0D85, [sp.wrapping_add(0x14), sp.wrapping_add(0x10), (*c).r[2], (*c).r[3]]);
    let bx = r16s(c, sp.wrapping_add(0x14)) as u32;
    let by = r16s(c, sp.wrapping_add(0x16)) as u32;
    call(c, UI_BTN_SET_POS, 0x020A_0D95, [menu_btn, bx, by, sp]);

    let sum = call(c, VEC2_I16_ADD, 0x020A_0D9D, [OV4_BADGE_BASE_POS, sp.wrapping_add(0x10), (*c).r[2], (*c).r[3]]);
    let sx = sum & 0xFFFF;
    let sy = sum >> 16;
    w16(c, sp.wrapping_add(4), sx);
    w16(c, sp.wrapping_add(6), sy);
    w16(c, sp.wrapping_add(0x0C), sx);
    w16(c, sp.wrapping_add(0x0E), sy);
    w16(c, sp.wrapping_add(0x14), sx);
    w16(c, sp.wrapping_add(0x16), sy);
    call(c, BADGE_SET_POS, 0x020A_0DC3, [hud.wrapping_add(0x5A18), sp.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);

    let mut hide_panel = 0u32;
    if r32(c, sc.wrapping_add(0x1E6C)) == 0 && r32(c, sc.wrapping_add(0x5C)).wrapping_sub(1) <= 1 {
        hide_panel = 1;
    }

    if r32(c, sc.wrapping_add(0x5C)) == 1 && (r32(c, PROGRESS_STATE + 0x68) & 1) != 0 {
        if r32(c, hud.wrapping_add(0x5A54)) == 0 {
            call(c, BADGE_SHOW, 0x020A_0DF5, [hud.wrapping_add(0x5A18), 0, (*c).r[2], (*c).r[3]]);
        }
        let cur_b = r8s(c, GAME_FLAGS_BASE + 0x0E) as u32;
        if r32(c, hud.wrapping_add(0x5A14)) != cur_b {
            w32(c, hud.wrapping_add(0x5A14), cur_b);
            call(c, BADGE_SET_VAL, 0x020A_0E0F, [hud.wrapping_add(0x5A18), cur_b, cur_b, (*c).r[3]]);
        }
    } else {
        call(c, BADGE_HIDE, 0x020A_0E19, [hud.wrapping_add(0x5A18), (*c).r[1], (*c).r[2], (*c).r[3]]);
        let hsum = call(c, VEC2_I16_ADD, 0x020A_0E21, [OV4_BADGE_BASE_POS, OV4_BADGE_HIDE_OFF, (*c).r[2], (*c).r[3]]);
        let hx = hsum & 0xFFFF;
        let hy = hsum >> 16;
        w16(c, sp, hx);
        w16(c, sp.wrapping_add(2), hy);
        w16(c, sp.wrapping_add(8), hx);
        w16(c, sp.wrapping_add(0x0A), hy);
        call(c, BADGE_SET_POS, 0x020A_0E3B, [hud.wrapping_add(0x5A18), sp.wrapping_add(8), sp, (*c).r[3]]);
    }

    let steps = r32(c, PROGRESS_STATE + 0x64);
    if r32(c, hud.wrapping_add(0x5AA4)) != steps {
        w32(c, hud.wrapping_add(0x5AA4), steps);
        call(c, NUM_WIDGET_SET_VAL, 0x020A_0E53, [hud.wrapping_add(0x5AA8), steps, steps, (*c).r[3]]);
    }

    if call(c, SCRIPT_IS_BUSY, 0x020A_0E57, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 || hide_panel != 0 {
        let vt = r32(c, panel);
        call(c, r32(c, vt.wrapping_add(0x10)), 0x020A_0E6B, [panel, 0, (*c).r[2], (*c).r[3]]);
        call(c, UI_BTN_SET_STATE_0, 0x020A_0E71, [menu_btn, (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, BADGE_HIDE, 0x020A_0E79, [hud.wrapping_add(0x5A18), (*c).r[1], (*c).r[2], (*c).r[3]]);
    } else {
        let vt = r32(c, panel);
        call(c, r32(c, vt.wrapping_add(0x14)), 0x020A_0E87, [panel, 0, (*c).r[2], (*c).r[3]]);
        if r32(c, menu_btn.wrapping_add(0x10)) == 0 {
            call(c, UI_BTN_SET_STATE_1, 0x020A_0E93, [menu_btn, (*c).r[1], (*c).r[2], (*c).r[3]]);
        }
    }

    let badge_trig = u32::from(r32(c, hud.wrapping_add(0x5A54)) == 2);
    w32(c, WORLD_MGR + 0x60, badge_trig);

    let b0 = call(c, UI_GROUP_GET_BTN, 0x020A_0EAF, [hud.wrapping_add(0x5AD8), 0, (*c).r[2], (*c).r[3]]);
    if r32(c, b0.wrapping_add(0x10)) == 2 {
        call(c, SND_PLAY_SE, 0x020A_0EBF, [0x4A, 0, 0, (*c).r[3]]);
        call(c, TASK_SET_USER, 0x020A_0EC5, [1, (*c).r[1], (*c).r[2], (*c).r[3]]);
    } else {
        call(c, TASK_SET_USER, 0x020A_0ECD, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }

    call(c, SPR_MGR_UPDATE, 0x020A_0ED5, [hud.wrapping_add(0x14), (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(48);
    ret(c, lr);
}

unsafe extern "C" fn hud_process_cmd(c: *mut Cpu) {
    let lr = (*c).r[14];
    let hud = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let sp = (*c).r[13];
    let cmd = r32(c, hud.wrapping_add(4));
    if cmd <= 6 {
        let off = r16s(c, 0x020A_0F4Cu32.wrapping_add(cmd * 2));
        let target = 0x020A_0F4Eu32.wrapping_add(off as u32) & !1;
        match target {
            0x020A_0F5A => {
                let ra = hud.wrapping_add(0x5888);
                let vt = r32(c, ra);
                call(c, r32(c, vt.wrapping_add(0x14)), 0x020A_0F67, [ra, 0, (*c).r[2], (*c).r[3]]);
                w32(c, hud.wrapping_add(0x5B1C), 1);
            }
            0x020A_0F6E => {
                let ra = hud.wrapping_add(0x5888);
                let vt = r32(c, ra);
                call(c, r32(c, vt.wrapping_add(0x10)), 0x020A_0F7B, [ra, 1, (*c).r[2], (*c).r[3]]);
                call(c, PAL_FADE_RESET, 0x020A_0F83, [hud.wrapping_add(0x5AE8), (*c).r[1], (*c).r[2], (*c).r[3]]);
                w32(c, hud.wrapping_add(0x5B00), 0x18);
                w32(c, hud.wrapping_add(0x5B18), 0x3C);
                w32(c, hud.wrapping_add(0x5B1C), 0);
            }
            0x020A_0F9A => {
                let rb = hud.wrapping_add(0x5918);
                let vt = r32(c, rb);
                call(c, r32(c, vt.wrapping_add(0x14)), 0x020A_0FA7, [rb, 0, (*c).r[2], (*c).r[3]]);
                w32(c, hud.wrapping_add(0x5B1C), 1);
            }
            0x020A_0FAE => {
                let rb = hud.wrapping_add(0x5918);
                let vt = r32(c, rb);
                call(c, r32(c, vt.wrapping_add(0x10)), 0x020A_0FBB, [rb, 1, (*c).r[2], (*c).r[3]]);
                call(c, PAL_FADE_RESET, 0x020A_0FC3, [hud.wrapping_add(0x5AE8), (*c).r[1], (*c).r[2], (*c).r[3]]);
                w32(c, hud.wrapping_add(0x5B00), 0x18);
                w32(c, hud.wrapping_add(0x5B18), 0x3C);
                w32(c, hud.wrapping_add(0x5B1C), 0);
            }
            0x020A_0FDA => {
                let p = r32(c, hud.wrapping_add(8));
                call(c, HUD_LOAD_BG, 0x020A_0FE1, [hud, p, (*c).r[2], (*c).r[3]]);
            }
            0x020A_0FE2 => {
                let fade = r32(c, hud.wrapping_add(0x5A10));
                if fade != 0 {
                    call(c, TASK_DESTROY_WRAP, 0x020A_0FEF, [fade, (*c).r[1], (*c).r[2], (*c).r[3]]);
                }
                w32(c, sp, 0);
                let a0 = r32(c, hud.wrapping_add(0x0C));
                let a1 = r32(c, hud.wrapping_add(0x10));
                let a2 = r32(c, hud.wrapping_add(8));
                let nf = call(c, FADE_TASK_CREATE, 0x020A_0FFD, [a0, a1, a2, 0]);
                w32(c, hud.wrapping_add(0x5A10), nf);
            }
            _ => {}
        }
    }
    w32(c, hud.wrapping_add(4), 0);
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn hud_load_bg(c: *mut Cpu) {
    let lr = (*c).r[14];
    let hud = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    if r32(c, hud.wrapping_add(0x5AD4)) == 0 {
        let buf = call(c, BG_LOAD_FILE, 0x020A_1033, [sp, OV4_BG_FILE_STR, (*c).r[2], (*c).r[3]]);
        w32(c, hud.wrapping_add(0x5AD4), buf);
        let a1 = r32(c, sp);
        let a2 = r32(c, sp.wrapping_add(4));
        let a3 = r32(c, sp.wrapping_add(8));
        call(c, BG_LOAD_BIND, 0x020A_1043, [4, a1, a2, a3]);
    }
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn hud_panel_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_DTOR, 0x020A_1059, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, OPERATOR_DELETE, 0x020A_105F, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn hud_stick_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, OPERATOR_DELETE, 0x020A_106D, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

// =========================================================================
// 3. Continue / wait sub-screen (0x020A1070..0x020A1230)
// =========================================================================

unsafe extern "C" fn wait_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(32);
    let sp = (*c).r[13];
    let work = call(c, TASK_CURRENT_WORK, 0x020A_1079, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let obj = call(c, OPERATOR_NEW, 0x020A_1081, [0x5880, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if obj != 0 {
        call(c, TOUCH_PAD_CTOR, 0x020A_108D, [obj.wrapping_add(0x5840), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_GROUP_CTOR, 0x020A_1095, [obj.wrapping_add(0x5864), (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    w32(c, work.wrapping_add(8), obj);
    w32(c, obj.wrapping_add(0x5874), 0);
    w32(c, obj.wrapping_add(0x5878), 0);
    w32(c, obj.wrapping_add(0x587C), 0);
    for i in 0..4u32 {
        w32(c, sp.wrapping_add(4 + i * 4), r32(c, OV4_WAIT_SPR_CFG + i * 4));
    }
    call(c, SPR_MGR_INIT, 0x020A_10BB, [obj.wrapping_add(4), sp.wrapping_add(4), sp.wrapping_add(4), (*c).r[3]]);
    w32(c, sp, 1);
    call(c, UI_GROUP_CREATE, 0x020A_10CD, [obj.wrapping_add(0x5864), obj.wrapping_add(4), 0, OV4_WAIT_BTN_DESC]);
    w32(c, obj, 0);
    call(c, TASK_SET_UPDATE, 0x020A_10D7, [WAIT_TICK, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, TOUCH_PAD_UPDATE, 0x020A_10DF, [obj.wrapping_add(0x5840), (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(32);
    ret(c, lr);
}

unsafe extern "C" fn wait_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_1107, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let obj = r32(c, work.wrapping_add(8));
    call(c, SPR_MGR_FINI, 0x020A_110F, [obj.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
    if obj != 0 {
        call(c, UI_GROUP_DTOR, 0x020A_111B, [obj.wrapping_add(0x5864), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, TOUCH_PAD_DTOR, 0x020A_1123, [obj.wrapping_add(0x5840), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, OPERATOR_DELETE, 0x020A_1129, [obj, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn wait_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_113B, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let obj = r32(c, work.wrapping_add(8));
    let next = match r32(c, obj) {
        0 => Some(call(c, WAIT_STEP_IDLE, 0x020A_1153, [obj, (*c).r[1], (*c).r[2], (*c).r[3]])),
        1 => Some(call(c, WAIT_STEP_FADE, 0x020A_115D, [obj, (*c).r[1], (*c).r[2], (*c).r[3]])),
        2 => Some(call(c, WAIT_STEP_DONE, 0x020A_1167, [obj, (*c).r[1], (*c).r[2], (*c).r[3]])),
        _ => None,
    };
    if let Some(v) = next {
        w32(c, obj, v);
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn wait_step_idle(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let mut done = 0u32;
    let btn = call(c, UI_GROUP_GET_BTN, 0x020A_117D, [obj.wrapping_add(0x5864), 0, (*c).r[2], (*c).r[3]]);
    let pad = obj.wrapping_add(0x5840);
    call(c, TOUCH_PAD_UPDATE, 0x020A_1187, [pad, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, UI_GROUP_UPDATE, 0x020A_1193, [obj.wrapping_add(0x5864), pad, (*c).r[2], (*c).r[3]]);
    call(c, SPR_MGR_UPDATE, 0x020A_1199, [obj.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
    let trg = r16(c, KEY_TRG);
    if (trg & 0x08) != 0 || (trg & 0x01) != 0 {
        done = 1;
    }
    if done == 0 && r32(c, obj.wrapping_add(0x5848)) != 0 && r32(c, obj.wrapping_add(0x584C)) == 0 && r32(c, btn.wrapping_add(0x10)) == 2 {
        done = 1;
    }
    if done == 0 {
        let cnt = r32(c, obj.wrapping_add(0x587C)).wrapping_add(1);
        w32(c, obj.wrapping_add(0x587C), cnt);
        if (cnt as i32) > 0x834 {
            done = 1;
            w32(c, obj.wrapping_add(0x5878), 1);
        }
    }
    (*c).r[0] = done;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn wait_step_fade(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, SND_FADE_BGM, 0x020A_1207, [0, 0x1E, (*c).r[2], (*c).r[3]]);
    (*c).r[0] = 2;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn wait_step_done(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    if r32(c, obj.wrapping_add(0x5878)) == 0 {
        call(c, TASK_SET_USER, 0x020A_121D, [2, (*c).r[1], (*c).r[2], (*c).r[3]]);
    } else {
        call(c, TASK_SET_USER, 0x020A_1225, [3, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    (*c).r[0] = 0xFFFF_FFFF;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

// =========================================================================
// 4. Subtask dispatcher (0x020A1230..0x020A1260)
// =========================================================================

unsafe extern "C" fn subtask_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mode = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_1239, [mode, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, work.wrapping_add(4), mode);
    let off = mode << 3;
    w32(c, work, r32(c, OV4_SUBTASK_FINI_TBL.wrapping_add(off)));
    let init_fn = r32(c, OV4_SUBTASK_INIT_TBL.wrapping_add(off));
    call(c, init_fn, 0x020A_124B, [mode, init_fn, off, (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn subtask_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_125B, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let fini_fn = r32(c, work);
    call(c, fini_fn, 0x020A_125F, [fini_fn, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

// =========================================================================
// 5. Virtual touch stick (0x020A1260..0x020A13AC)
// =========================================================================

unsafe extern "C" fn stick_update(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let pad = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(40);
    let sp = (*c).r[13];
    w16(c, this.wrapping_add(0x18), 0);
    w16(c, this.wrapping_add(0x1A), 0);
    w32(c, this.wrapping_add(8), 0);
    let state = r32(c, this.wrapping_add(4));
    match state {
        0 => {
            if r32(c, pad.wrapping_add(8)) != 0 && r32(c, pad.wrapping_add(0x0C)) == 0 {
                let d1 = call(c, VEC2_I16_SUB, 0x020A_1297, [pad.wrapping_add(4), this.wrapping_add(0x12), (*c).r[2], (*c).r[3]]);
                let x1 = d1 & 0xFFFF;
                let y1 = d1 >> 16;
                w16(c, sp.wrapping_add(8), x1);
                w16(c, sp.wrapping_add(0x0A), y1);
                w16(c, sp.wrapping_add(0x14), x1);
                w16(c, sp.wrapping_add(0x16), y1);
                let len1 = call(c, VEC2_I16_LEN, 0x020A_12AD, [sp.wrapping_add(0x14), sp, y1, (*c).r[3]]);
                let r_outer = r16s(c, this.wrapping_add(0x16)) as u32;
                if r_outer >= len1 {
                    let d2 = call(c, VEC2_I16_SUB, 0x020A_12C9, [pad.wrapping_add(4), this.wrapping_add(0x0C), (*c).r[2], (*c).r[3]]);
                    let x2 = d2 & 0xFFFF;
                    let y2 = d2 >> 16;
                    w16(c, sp.wrapping_add(4), x2);
                    w16(c, sp.wrapping_add(6), y2);
                    w16(c, sp.wrapping_add(0x10), x2);
                    w16(c, sp.wrapping_add(0x12), y2);
                    let len2 = call(c, VEC2_I16_LEN, 0x020A_12DF, [sp.wrapping_add(0x10), sp, y2, (*c).r[3]]);
                    let r_inner = r16s(c, this.wrapping_add(0x10)) as u32;
                    w32(c, this.wrapping_add(8), if r_inner >= len2 { 1 } else { 2 });
                    call(c, STICK_CALC_DELTA, 0x020A_1301, [this, pad, (*c).r[2], (*c).r[3]]);
                    w32(c, this.wrapping_add(4), 1);
                }
            }
        }
        1 => {
            if r32(c, pad.wrapping_add(8)) != 0 {
                let d2 = call(c, VEC2_I16_SUB, 0x020A_1319, [pad.wrapping_add(4), this.wrapping_add(0x0C), (*c).r[2], (*c).r[3]]);
                let x2 = d2 & 0xFFFF;
                let y2 = d2 >> 16;
                w16(c, sp, x2);
                w16(c, sp.wrapping_add(2), y2);
                w16(c, sp.wrapping_add(0x0C), x2);
                w16(c, sp.wrapping_add(0x0E), y2);
                let len2 = call(c, VEC2_I16_LEN, 0x020A_132F, [sp.wrapping_add(0x0C), sp, y2, (*c).r[3]]);
                let r_inner = r16s(c, this.wrapping_add(0x10)) as u32;
                w32(c, this.wrapping_add(8), if r_inner >= len2 { 1 } else { 2 });
                call(c, STICK_CALC_DELTA, 0x020A_1351, [this, pad, (*c).r[2], (*c).r[3]]);
            } else {
                w32(c, this.wrapping_add(4), 0);
            }
        }
        _ => {}
    }
    (*c).r[13] = (*c).r[13].wrapping_add(40);
    ret(c, lr);
}

unsafe extern "C" fn stick_get_dir(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let out_x = (*c).r[1];
    let out_y = (*c).r[2];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let dx = r16s(c, this.wrapping_add(0x18));
    let dy = r16s(c, this.wrapping_add(0x1A));
    if (dx | dy) != 0 {
        call(c, VEC2_I16_NORM, 0x020A_1371, [this.wrapping_add(0x18), out_x, out_y, (dx | dy) as u32]);
    } else {
        w32(c, out_y, 0);
        w32(c, out_x, 0);
    }
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn stick_calc_delta(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let pad = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let sp = (*c).r[13];
    let d = call(c, VEC2_I16_SUB, 0x020A_138D, [pad.wrapping_add(4), this.wrapping_add(0x0C), (*c).r[2], (*c).r[3]]);
    let x = d & 0xFFFF;
    let y = d >> 16;
    w16(c, sp, x);
    w16(c, sp.wrapping_add(2), y);
    w16(c, sp.wrapping_add(4), x);
    w16(c, sp.wrapping_add(6), y);
    w16(c, this.wrapping_add(0x18), x);
    w16(c, this.wrapping_add(0x1A), y);
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

// =========================================================================
// 6. Action rings A & B (0x020A13AC..0x020A1880)
// =========================================================================

unsafe extern "C" fn ring_a_ctor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_CTOR, 0x020A_13B5, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, this, OV4_VTABLE_RING_A);
    w16(c, this.wrapping_add(0x70), 0x80);
    w16(c, this.wrapping_add(0x72), 0x60);
    w16(c, this.wrapping_add(0x74), 0x54);
    w32(c, this.wrapping_add(0x78), 0);
    w32(c, this.wrapping_add(0x7C), 0);
    w32(c, this.wrapping_add(0x80), 0);
    w16(c, this.wrapping_add(0x84), 0);
    w16(c, this.wrapping_add(0x86), 0);
    w16(c, this.wrapping_add(0x88), 0);
    w32(c, this.wrapping_add(0x8C), 0);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn ring_a_update(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let pad = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(48);
    let sp = (*c).r[13];
    w16(c, sp.wrapping_add(0x1A), r16(c, this.wrapping_add(0x70)));
    w16(c, sp.wrapping_add(0x1C), r16(c, this.wrapping_add(0x72)));
    w16(c, sp.wrapping_add(0x1E), r16(c, this.wrapping_add(0x74)));
    call(c, VEC2_I16_ADD_INPLACE, 0x020A_142B, [sp.wrapping_add(0x1A), this.wrapping_add(0x10), sp, (*c).r[3]]);
    w32(c, this.wrapping_add(0x78), 0);
    w32(c, this.wrapping_add(0x8C), 0);

    if r32(c, pad.wrapping_add(8)) != 0 && r32(c, pad.wrapping_add(0x0C)) == 0 {
        let d1 = call(c, VEC2_I16_SUB, 0x020A_144B, [pad.wrapping_add(4), sp.wrapping_add(0x1A), (*c).r[2], (*c).r[3]]);
        let x1 = d1 & 0xFFFF;
        let y1 = d1 >> 16;
        w16(c, sp.wrapping_add(4), x1);
        w16(c, sp.wrapping_add(6), y1);
        w16(c, sp.wrapping_add(0x0C), x1);
        w16(c, sp.wrapping_add(0x0E), y1);
        let len1 = call(c, VEC2_I16_LEN, 0x020A_1461, [sp.wrapping_add(0x0C), sp, y1, (*c).r[3]]);
        let rad = r16s(c, sp.wrapping_add(0x1E)) as u32;
        let hit = u32::from(rad >= len1);
        w32(c, this.wrapping_add(0x78), hit);
        w32(c, this.wrapping_add(0x80), 0);
        if hit != 0 {
            w32(c, this.wrapping_add(0x7C), 1);
        }
        if r32(c, this.wrapping_add(4)) == 1 {
            w16(c, sp.wrapping_add(0x14), r16(c, this.wrapping_add(0x84)));
            w16(c, sp.wrapping_add(0x16), r16(c, this.wrapping_add(0x86)));
            w16(c, sp.wrapping_add(0x18), r16(c, this.wrapping_add(0x88)));
            let btn = call(c, UI_GROUP_GET, 0x020A_14AF, [this.wrapping_add(0x0C), 0, (*c).r[2], (*c).r[3]]);
            call(c, UI_BTN_GET_POS, 0x020A_14B9, [btn, sp.wrapping_add(0x10), sp.wrapping_add(0x12), (*c).r[3]]);
            call(c, VEC2_I16_ADD_INPLACE, 0x020A_14C1, [sp.wrapping_add(0x14), sp.wrapping_add(0x10), (*c).r[2], (*c).r[3]]);
            let d2 = call(c, VEC2_I16_SUB, 0x020A_14C9, [pad.wrapping_add(4), sp.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);
            let x2 = d2 & 0xFFFF;
            let y2 = d2 >> 16;
            w16(c, sp, x2);
            w16(c, sp.wrapping_add(2), y2);
            w16(c, sp.wrapping_add(8), x2);
            w16(c, sp.wrapping_add(0x0A), y2);
            let len2 = call(c, VEC2_I16_LEN, 0x020A_14DF, [sp.wrapping_add(8), sp, y2, (*c).r[3]]);
            let rad2 = r16s(c, sp.wrapping_add(0x18)) as u32;
            w32(c, this.wrapping_add(0x8C), u32::from(rad2 >= len2));
        }
    }

    if r32(c, pad.wrapping_add(8)) != 0 {
        let t = r32(c, this.wrapping_add(0x7C)) as i32;
        if t > 0 && t < 6 {
            w32(c, this.wrapping_add(0x7C), (t + 1) as u32);
        }
    } else if r32(c, this.wrapping_add(0x80)) != 0 {
        w32(c, this.wrapping_add(0x7C), 0);
        w32(c, this.wrapping_add(0x80), 0);
    } else if r32(c, this.wrapping_add(0x7C)) != 0 {
        w32(c, this.wrapping_add(0x80), 1);
    }

    if r32(c, this.wrapping_add(0x78)) == 0 {
        let prev = r32(c, this.wrapping_add(4));
        call(c, UI_PANEL_UPDATE, 0x020A_153F, [this, pad, (*c).r[2], (*c).r[3]]);
        let cur = r32(c, this.wrapping_add(4));
        if prev != cur {
            if cur == 1 {
                let mut i = 0i32;
                let n = r32(c, this.wrapping_add(0x14)) as i32;
                while i < n {
                    let b = call(c, UI_GROUP_GET, 0x020A_155D, [this.wrapping_add(0x0C), i as u32, (*c).r[2], (*c).r[3]]);
                    call(c, UI_BTN_SET_STATE_1, 0x020A_1561, [b, (*c).r[1], (*c).r[2], (*c).r[3]]);
                    i += 1;
                    let n2 = r32(c, this.wrapping_add(0x14)) as i32;
                    if i < n2 {
                        crate::nativechar::spend(c, 1);
                    } else {
                        break;
                    }
                }
            } else if cur == 2 {
                let mut i = 0i32;
                let n = r32(c, this.wrapping_add(0x14)) as i32;
                while i < n {
                    let b = call(c, UI_GROUP_GET, 0x020A_1585, [this.wrapping_add(0x0C), i as u32, (*c).r[2], (*c).r[3]]);
                    call(c, UI_BTN_SET_STATE_0, 0x020A_1589, [b, (*c).r[1], (*c).r[2], (*c).r[3]]);
                    i += 1;
                    let n2 = r32(c, this.wrapping_add(0x14)) as i32;
                    if i < n2 {
                        crate::nativechar::spend(c, 1);
                    } else {
                        break;
                    }
                }
            }
        }
    }
    (*c).r[13] = (*c).r[13].wrapping_add(48);
    ret(c, lr);
}

unsafe extern "C" fn ring_a_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let spr = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    w32(c, sp, 1);
    call(c, UI_GROUP_CREATE, 0x020A_15AB, [this.wrapping_add(0x0C), spr, 0, OV4_RING_A_DESC]);
    w32(c, this.wrapping_add(4), 2);
    call(c, UI_GROUP_SET_POS, 0x020A_15BB, [this.wrapping_add(0x0C), 0, 0, (*c).r[3]]);
    call(c, UI_GROUP_SYNC_POS, 0x020A_15C3, [this.wrapping_add(0x0C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, this.wrapping_add(0x1C), 0x20);
    w32(c, this.wrapping_add(0x20), 0x20);
    w16(c, sp.wrapping_add(8), 0);
    w16(c, sp.wrapping_add(0x0A), 0);
    w16(c, sp.wrapping_add(4), 0);
    w16(c, sp.wrapping_add(6), 0);
    w16(c, this.wrapping_add(0x64), 0);
    w16(c, this.wrapping_add(0x66), 0);
    w16(c, this.wrapping_add(0x68), 0);
    w16(c, this.wrapping_add(0x6A), 0);
    w16(c, this.wrapping_add(0x84), r16(c, OV4_RING_HIT_CFG + 0x12));
    w16(c, this.wrapping_add(0x86), r16(c, OV4_RING_HIT_CFG + 0x14));
    w16(c, this.wrapping_add(0x88), 0x12);
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn ring_a_is_active(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let act = (r32(c, this.wrapping_add(0x80)) != 0 && (r32(c, this.wrapping_add(0x7C)) as i32) < 6) || r32(c, this.wrapping_add(0x8C)) != 0;
    (*c).r[0] = u32::from(act);
    ret(c, lr);
}

unsafe extern "C" fn ring_b_ctor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_CTOR, 0x020A_164D, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, this, OV4_VTABLE_RING_B);
    w16(c, this.wrapping_add(0x70), 0x80);
    w16(c, this.wrapping_add(0x72), 0x60);
    w16(c, this.wrapping_add(0x74), 0x54);
    w32(c, this.wrapping_add(0x78), 0);
    w16(c, this.wrapping_add(0x7C), 0);
    w16(c, this.wrapping_add(0x7E), 0);
    w16(c, this.wrapping_add(0x80), 0);
    w32(c, this.wrapping_add(0x84), 0);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn ring_b_update(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let pad = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(48);
    let sp = (*c).r[13];
    w16(c, sp.wrapping_add(0x1A), r16(c, this.wrapping_add(0x70)));
    w16(c, sp.wrapping_add(0x1C), r16(c, this.wrapping_add(0x72)));
    w16(c, sp.wrapping_add(0x1E), r16(c, this.wrapping_add(0x74)));
    call(c, VEC2_I16_ADD_INPLACE, 0x020A_16BB, [sp.wrapping_add(0x1A), this.wrapping_add(0x10), sp, (*c).r[3]]);
    w32(c, this.wrapping_add(0x78), 0);
    w32(c, this.wrapping_add(0x84), 0);

    if r32(c, pad.wrapping_add(8)) != 0 && r32(c, pad.wrapping_add(0x0C)) == 0 {
        let d1 = call(c, VEC2_I16_SUB, 0x020A_16DB, [pad.wrapping_add(4), sp.wrapping_add(0x1A), (*c).r[2], (*c).r[3]]);
        let x1 = d1 & 0xFFFF;
        let y1 = d1 >> 16;
        w16(c, sp.wrapping_add(4), x1);
        w16(c, sp.wrapping_add(6), y1);
        w16(c, sp.wrapping_add(0x0C), x1);
        w16(c, sp.wrapping_add(0x0E), y1);
        let len1 = call(c, VEC2_I16_LEN, 0x020A_16F1, [sp.wrapping_add(0x0C), sp, y1, (*c).r[3]]);
        let rad = r16s(c, sp.wrapping_add(0x1E)) as u32;
        w32(c, this.wrapping_add(0x78), u32::from(rad >= len1));
        if r32(c, this.wrapping_add(4)) == 1 {
            w16(c, sp.wrapping_add(0x14), r16(c, this.wrapping_add(0x7C)));
            w16(c, sp.wrapping_add(0x16), r16(c, this.wrapping_add(0x7E)));
            w16(c, sp.wrapping_add(0x18), r16(c, this.wrapping_add(0x80)));
            let btn = call(c, UI_GROUP_GET, 0x020A_172D, [this.wrapping_add(0x0C), 0, (*c).r[2], (*c).r[3]]);
            call(c, UI_BTN_GET_POS, 0x020A_1737, [btn, sp.wrapping_add(0x10), sp.wrapping_add(0x12), (*c).r[3]]);
            call(c, VEC2_I16_ADD_INPLACE, 0x020A_173F, [sp.wrapping_add(0x14), sp.wrapping_add(0x10), (*c).r[2], (*c).r[3]]);
            let d2 = call(c, VEC2_I16_SUB, 0x020A_1747, [pad.wrapping_add(4), sp.wrapping_add(0x14), (*c).r[2], (*c).r[3]]);
            let x2 = d2 & 0xFFFF;
            let y2 = d2 >> 16;
            w16(c, sp, x2);
            w16(c, sp.wrapping_add(2), y2);
            w16(c, sp.wrapping_add(8), x2);
            w16(c, sp.wrapping_add(0x0A), y2);
            let len2 = call(c, VEC2_I16_LEN, 0x020A_175D, [sp.wrapping_add(8), sp, y2, (*c).r[3]]);
            let rad2 = r16s(c, sp.wrapping_add(0x18)) as u32;
            w32(c, this.wrapping_add(0x84), u32::from(rad2 >= len2));
        }
    }

    if r32(c, this.wrapping_add(0x78)) == 0 {
        let prev = r32(c, this.wrapping_add(4));
        call(c, UI_PANEL_UPDATE, 0x020A_1783, [this, pad, (*c).r[2], (*c).r[3]]);
        let cur = r32(c, this.wrapping_add(4));
        if prev != cur {
            if cur == 1 {
                let mut i = 0i32;
                let n = r32(c, this.wrapping_add(0x14)) as i32;
                while i < n {
                    let b = call(c, UI_GROUP_GET, 0x020A_17A1, [this.wrapping_add(0x0C), i as u32, (*c).r[2], (*c).r[3]]);
                    call(c, UI_BTN_SET_STATE_1, 0x020A_17A5, [b, (*c).r[1], (*c).r[2], (*c).r[3]]);
                    i += 1;
                    let n2 = r32(c, this.wrapping_add(0x14)) as i32;
                    if i < n2 {
                        crate::nativechar::spend(c, 1);
                    } else {
                        break;
                    }
                }
            } else if cur == 2 {
                let mut i = 0i32;
                let n = r32(c, this.wrapping_add(0x14)) as i32;
                while i < n {
                    let b = call(c, UI_GROUP_GET, 0x020A_17C9, [this.wrapping_add(0x0C), i as u32, (*c).r[2], (*c).r[3]]);
                    call(c, UI_BTN_SET_STATE_0, 0x020A_17CD, [b, (*c).r[1], (*c).r[2], (*c).r[3]]);
                    i += 1;
                    let n2 = r32(c, this.wrapping_add(0x14)) as i32;
                    if i < n2 {
                        crate::nativechar::spend(c, 1);
                    } else {
                        break;
                    }
                }
            }
        }
    }
    (*c).r[13] = (*c).r[13].wrapping_add(48);
    ret(c, lr);
}

unsafe extern "C" fn ring_b_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let spr = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    w32(c, sp, 1);
    call(c, UI_GROUP_CREATE, 0x020A_17EF, [this.wrapping_add(0x0C), spr, 0, OV4_RING_B_DESC]);
    w32(c, this.wrapping_add(4), 2);
    call(c, UI_GROUP_SET_POS, 0x020A_17FF, [this.wrapping_add(0x0C), 0, 0, (*c).r[3]]);
    call(c, UI_GROUP_SYNC_POS, 0x020A_1807, [this.wrapping_add(0x0C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, this.wrapping_add(0x1C), 0x20);
    w32(c, this.wrapping_add(0x20), 0x20);
    w16(c, sp.wrapping_add(8), 0);
    w16(c, sp.wrapping_add(0x0A), 0);
    w16(c, sp.wrapping_add(4), 0);
    w16(c, sp.wrapping_add(6), 0);
    w16(c, this.wrapping_add(0x64), 0);
    w16(c, this.wrapping_add(0x66), 0);
    w16(c, this.wrapping_add(0x68), 0);
    w16(c, this.wrapping_add(0x6A), 0);
    w16(c, this.wrapping_add(0x7C), r16(c, OV4_RING_HIT_CFG + 0x12));
    w16(c, this.wrapping_add(0x7E), r16(c, OV4_RING_HIT_CFG + 0x14));
    w16(c, this.wrapping_add(0x80), 0x12);
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn ring_b_is_active(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let act = r32(c, this.wrapping_add(0x78)) != 0 || r32(c, this.wrapping_add(0x84)) != 0;
    (*c).r[0] = u32::from(act);
    ret(c, lr);
}

// =========================================================================
// 7. Step / counter badge (0x020A1880..0x020A19BC)
// =========================================================================

unsafe extern "C" fn badge_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let spr = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let sp = (*c).r[13];
    w32(c, sp, OV4_BADGE_DIGIT_TBL);
    let vt = r32(c, this);
    call(c, r32(c, vt.wrapping_add(8)), 0x020A_1893, [this, spr, 3, 6]);
    call(c, NUM_WIDGET_SET_CFG, 0x020A_189B, [this, OV4_BADGE_DIGIT_CFG, (*c).r[2], (*c).r[3]]);
    w32(c, this.wrapping_add(0x20), 1);
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn badge_setup_sprites(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let spr = (*c).r[1];
    let a2 = (*c).r[2];
    let a3 = (*c).r[3];
    let arg4 = r32(c, (*c).r[13]);
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    w32(c, sp, arg4);
    call(c, NUM_WIDGET_INIT, 0x020A_18B9, [this, spr, a2, a3]);
    call(c, UI_BTN_INIT, 0x020A_18C7, [this.wrapping_add(0x5C), spr, 0, OV4_BADGE_BTN1_DESC]);
    call(c, UI_BTN_SET_VISIBLE, 0x020A_18D1, [this.wrapping_add(0x5C), 0, (*c).r[2], (*c).r[3]]);
    call(c, UI_BTN_INIT, 0x020A_18DF, [this.wrapping_add(0x2C), spr, 0, OV4_BADGE_BTN0_DESC]);
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn badge_set_pos(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let pos = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    let x = r16s(c, pos) as u32;
    let y = r16s(c, pos.wrapping_add(2)) as u32;
    call(c, UI_BTN_SET_POS, 0x020A_1903, [this.wrapping_add(0x2C), x, y, (*c).r[3]]);
    let sum = call(c, VEC2_I16_ADD, 0x020A_190B, [pos, OV4_BADGE_BTN1_OFF, (*c).r[2], (*c).r[3]]);
    let sx = sum & 0xFFFF;
    let sy = sum >> 16;
    w16(c, sp, sx);
    w16(c, sp.wrapping_add(2), sy);
    w16(c, sp.wrapping_add(4), sx);
    w16(c, sp.wrapping_add(6), sy);
    let x2 = r16s(c, sp.wrapping_add(4)) as u32;
    let y2 = r16s(c, sp.wrapping_add(6)) as u32;
    call(c, UI_BTN_SET_POS, 0x020A_192B, [this.wrapping_add(0x5C), x2, y2, sp]);
    call(c, NUM_WIDGET_SET_POS, 0x020A_1933, [this, pos, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn badge_show(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_BTN_SET_STATE_1, 0x020A_1947, [this.wrapping_add(0x2C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, BADGE_SYNC_VIS, 0x020A_194F, [this, 1, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn badge_hide(c: *mut Cpu) {
    // Tail call without ARM_POLL: r0 += 0x2C; bx 0x0204C1B9
    (*c).r[0] = (*c).r[0].wrapping_add(0x2C);
    (*c).r[3] = UI_BTN_SET_STATE_0;
    crate::call(&mut *c, UI_BTN_SET_STATE_0);
}

unsafe extern "C" fn badge_set_val(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let val = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, NUM_WIDGET_SET_VAL, 0x020A_1965, [this, val, (*c).r[2], (*c).r[3]]);
    let vis = u32::from(r32(c, this.wrapping_add(0x3C)) != 0);
    call(c, BADGE_SYNC_VIS, 0x020A_1977, [this, vis, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn badge_sync_vis(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let vis = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let neg_vis = u32::from((r32(c, this.wrapping_add(0x1C)) as i32) < 0 && vis != 0);
    call(c, UI_BTN_SET_VISIBLE, 0x020A_1997, [this.wrapping_add(0x5C), neg_vis, (*c).r[2], (*c).r[3]]);
    let pos_vis = u32::from((r32(c, this.wrapping_add(0x1C)) as i32) >= 0 && vis != 0);
    call(c, NUM_WIDGET_SET_VIS, 0x020A_19AD, [this, pos_vis, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn badge_update(c: *mut Cpu) {
    // Tail call without ARM_POLL: r0 += 0x2C; bx 0x0204C15D
    (*c).r[0] = (*c).r[0].wrapping_add(0x2C);
    (*c).r[3] = UI_BTN_UPDATE;
    crate::call(&mut *c, UI_BTN_UPDATE);
}

// =========================================================================
// 8. Sub-palette fade animator (0x020A19BC..0x020A1D28)
// =========================================================================

unsafe extern "C" fn pal_elem_update(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    if r32(c, this.wrapping_add(0x20)) == 0 && r32(c, this.wrapping_add(0x28)) != 0 {
        call(c, INTERP_STEP, 0x020A_19D9, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
        let v0 = call(c, INTERP_VALUE, 0x020A_19DF, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, FCMP_GT, 0x020A_19E5, [v0, 0, (*c).r[2], (*c).r[3]]);
        let gt_zero = (*c).c != 0 && (*c).z == 0;
        let scaled = if gt_zero {
            let v1 = call(c, INTERP_VALUE, 0x020A_19ED, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
            let prod = call(c, FMUL, 0x020A_19F5, [0x4580_0000, v1, (*c).r[2], (*c).r[3]]);
            call(c, FADD, 0x020A_19FF, [0x3F00_0000, prod, (*c).r[2], (*c).r[3]])
        } else {
            let v1 = call(c, INTERP_VALUE, 0x020A_1A07, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
            let prod = call(c, FMUL, 0x020A_1A0F, [0x4580_0000, v1, (*c).r[2], (*c).r[3]]);
            call(c, FSUB, 0x020A_1A17, [prod, 0x3F00_0000, (*c).r[2], (*c).r[3]])
        };
        let factor = call(c, FLOAT_TO_INT, 0x020A_1A1B, [scaled, (*c).r[1], (*c).r[2], (*c).r[3]]) as i32;
        let c0 = r16(c, this.wrapping_add(0x24)) as u16;
        let c1 = r16(c, this.wrapping_add(0x26)) as u16;
        let col = lerp_rgb555(c0, c1, factor);
        let dst = r32(c, this.wrapping_add(0x28));
        w16(c, dst, col as u32);
    }
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_ctor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    w32(c, this, OV4_VTABLE_PAL_FADE);
    w32(c, this.wrapping_add(4), 0);
    w32(c, this.wrapping_add(8), 0);
    w32(c, this.wrapping_add(0x0C), 1);
    for off in (0x10u32..=0x2Cu32).step_by(4) {
        w32(c, this.wrapping_add(off), 0);
    }
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    w32(c, this, OV4_VTABLE_PAL_FADE);
    call(c, PAL_FADE_FREE, 0x020A_1AB9, [this, OV4_VTABLE_PAL_FADE, (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    w32(c, this, OV4_VTABLE_PAL_FADE);
    call(c, PAL_FADE_FREE, 0x020A_1ACD, [this, OV4_VTABLE_PAL_FADE, (*c).r[2], (*c).r[3]]);
    call(c, OPERATOR_DELETE, 0x020A_1AD3, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let count = (*c).r[1];
    let src_a = (*c).r[2];
    let src_b = (*c).r[3];
    let caller_sp = (*c).r[13];
    let arg4 = r32(c, caller_sp);
    let arg5 = r32(c, caller_sp.wrapping_add(4));
    let arg6 = r32(c, caller_sp.wrapping_add(8));
    let arg7 = r32(c, caller_sp.wrapping_add(0x0C));
    let arg8 = r32(c, caller_sp.wrapping_add(0x10));
    (*c).r[13] = caller_sp.wrapping_sub(24);
    let sp = (*c).r[13];

    call(c, PAL_FADE_FREE, 0x020A_1AEB, [this, count, src_a, src_b]);
    w32(c, this.wrapping_add(8), count);
    w32(c, sp, PAL_ELEM_DTOR);
    let arr = call(c, VEC_NEW, 0x020A_1AFD, [count, 0x2C, 8, PAL_ELEM_CTOR]);
    w32(c, this.wrapping_add(4), arr);
    w32(c, this.wrapping_add(0x0C), arg7);
    w32(c, this.wrapping_add(0x10), arg8);
    w32(c, this.wrapping_add(0x14), 0);
    w32(c, this.wrapping_add(0x18), 0x18);
    w32(c, this.wrapping_add(0x28), src_a);
    w32(c, this.wrapping_add(0x2C), src_b);
    w32(c, this.wrapping_add(0x20), arg4);
    w32(c, this.wrapping_add(0x24), arg5);
    w32(c, this.wrapping_add(0x1C), arg6);
    w32(c, this.wrapping_add(0x30), 0xFFFF_FFFF);
    w32(c, this.wrapping_add(0x34), 0);
    (*c).r[13] = caller_sp;
    ret(c, lr);
}

unsafe extern "C" fn pal_elem_ctor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    w32(c, this, OV4_VTABLE_PAL_ELEM);
    call(c, INTERP_CTOR, 0x020A_1B3F, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, this.wrapping_add(0x28), 0);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn pal_elem_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, INTERP_DTOR, 0x020A_1B57, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_free(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let arr = r32(c, this.wrapping_add(4));
    if arr != 0 {
        call(c, VEC_DELETE, 0x020A_1B71, [arr, 0x2C, 8, PAL_ELEM_DTOR]);
        w32(c, this.wrapping_add(4), 0);
        w32(c, this.wrapping_add(8), 0);
    }
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_update(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    if r32(c, this.wrapping_add(0x34)) != 0 && r32(c, this.wrapping_add(4)) != 0 {
        let mut i = 0i32;
        let mut off = 0u32;
        let n = r32(c, this.wrapping_add(8)) as i32;
        while i < n {
            let elem = r32(c, this.wrapping_add(4)).wrapping_add(off);
            call(c, PAL_ELEM_UPDATE, 0x020A_1B9F, [elem, (*c).r[1], (*c).r[2], (*c).r[3]]);
            i += 1;
            off = off.wrapping_add(0x2C);
            let n2 = r32(c, this.wrapping_add(8)) as i32;
            if i < n2 {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
        let acc = r32(c, this.wrapping_add(0x14)) as i32;
        if acc >= 0 {
            w32(c, this.wrapping_add(0x14), (acc - 0x1000) as u32);
        }
        while (r32(c, this.wrapping_add(0x14)) as i32) < 0 {
            let spawned = call(c, PAL_FADE_SPAWN, 0x020A_1BC9, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
            if spawned == 0 {
                break;
            }
            let next_acc = r32(c, this.wrapping_add(0x14)).wrapping_add(r32(c, this.wrapping_add(0x10)));
            w32(c, this.wrapping_add(0x14), next_acc);
            if (next_acc as i32) < 0 {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_spawn(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let sp = (*c).r[13];
    let mut spawned = 0u32;
    let n = r32(c, this.wrapping_add(8)) as i32;
    if n > 0 {
        let mut i = 0i32;
        let mut off = 0u32;
        loop {
            let elem = r32(c, this.wrapping_add(4)).wrapping_add(off);
            let busy = r32(c, elem.wrapping_add(0x20)) == 0 && r32(c, elem.wrapping_add(0x28)) != 0;
            if !busy {
                if (r32(c, this.wrapping_add(0x18)) & 0x0F) == 0 {
                    let cur = r32(c, this.wrapping_add(0x18)).wrapping_add(1);
                    w32(c, this.wrapping_add(0x18), cur);
                }
                let idx = r32(c, this.wrapping_add(0x18)) as i32;
                let limit = r32(c, this.wrapping_add(0x1C)) as i32;
                if idx < limit && r32(c, this.wrapping_add(0x30)) != 0 {
                    let dst_base = r32(c, this.wrapping_add(0x24));
                    let dur = r32(c, this.wrapping_add(0x0C));
                    let b_idx = (dst_base.wrapping_add(idx as u32) & 0xFF) << 1;
                    let col_b = r16(c, r32(c, this.wrapping_add(0x2C)).wrapping_add(b_idx));
                    let src_base = r32(c, this.wrapping_add(0x20));
                    let a_idx = (src_base.wrapping_add(idx as u32) & 0xFF) << 1;
                    let col_a = r16(c, r32(c, this.wrapping_add(0x28)).wrapping_add(a_idx));

                    let slot = r32(c, this.wrapping_add(4)).wrapping_add((i as u32).wrapping_mul(0x2C));
                    let pal_addr = SUB_PALETTE_RAM.wrapping_add(dst_base << 1).wrapping_add((idx as u32) << 1);
                    w32(c, slot.wrapping_add(0x28), pal_addr);
                    w32(c, sp, 2);
                    call(c, INTERP_START, 0x020A_1C5F, [slot.wrapping_add(4), 0, 0xFE << 22, dur]);
                    w16(c, slot.wrapping_add(0x24), col_a);
                    w16(c, slot.wrapping_add(0x26), col_b);

                    let next_idx = r32(c, this.wrapping_add(0x18)).wrapping_add(1);
                    w32(c, this.wrapping_add(0x18), next_idx);
                    let lim = r32(c, this.wrapping_add(0x1C));
                    call(c, SDIV, 0x020A_1C6F, [next_idx, lim, (*c).r[2], (*c).r[3]]);
                    let rem = (*c).r[1];
                    w32(c, this.wrapping_add(0x18), rem);
                    let left = r32(c, this.wrapping_add(0x30)) as i32;
                    if left > 0 {
                        w32(c, this.wrapping_add(0x30), (left - 1) as u32);
                    }
                    spawned = 1;
                    break;
                }
            }
            i += 1;
            off = off.wrapping_add(0x2C);
            let n2 = r32(c, this.wrapping_add(8)) as i32;
            if i < n2 {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
    }
    (*c).r[0] = spawned;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn pal_fade_reset(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    w32(c, this.wrapping_add(0x14), 0);
    w32(c, this.wrapping_add(0x18), 0);
    let dst = r32(c, this.wrapping_add(0x24)) << 1;
    let src = r32(c, this.wrapping_add(0x28));
    let len = r32(c, this.wrapping_add(0x1C)) << 1;
    call(c, GX_LOAD_SUB_PLTT, 0x020A_1CAB, [0x1F, dst, src, len]);
    let n = r32(c, this.wrapping_add(8)) as i32;
    if n > 0 {
        let mut i = 0i32;
        let mut off = 0u32;
        loop {
            let elem = r32(c, this.wrapping_add(4)).wrapping_add(off);
            w32(c, elem.wrapping_add(0x20), 1);
            i += 1;
            off = off.wrapping_add(0x2C);
            let n2 = r32(c, this.wrapping_add(8)) as i32;
            if i < n2 {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
    }
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn pal_elem_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, INTERP_DTOR, 0x020A_1CD3, [this.wrapping_add(4), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, OPERATOR_DELETE, 0x020A_1CD9, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn badge_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_BTN_DTOR, 0x020A_1CE7, [this.wrapping_add(0x5C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, UI_BTN_DTOR, 0x020A_1CEF, [this.wrapping_add(0x2C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, NUM_WIDGET_DTOR, 0x020A_1CF5, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, OPERATOR_DELETE, 0x020A_1CFB, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn ring_a_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_DTOR, 0x020A_1D09, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, OPERATOR_DELETE, 0x020A_1D0F, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn ring_b_del_dtor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, UI_PANEL_DTOR, 0x020A_1D1D, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, OPERATOR_DELETE, 0x020A_1D23, [this, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = this;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

pub const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("ov4_world_init", WORLD_INIT, world_init),
    ("ov4_world_fini", WORLD_FINI, world_fini),
    ("ov4_world_tick", WORLD_TICK, world_tick),
    ("ov4_hud_send_cmd", HUD_SEND_CMD, hud_send_cmd),
    ("ov4_hud_init", HUD_INIT, hud_init),
    ("ov4_hud_stub_set1", HUD_STUB_SET1, hud_stub_set1),
    ("ov4_hud_panel_dtor_0", HUD_PANEL_DTOR_0, hud_panel_dtor_0),
    ("ov4_hud_panel_dtor_1", HUD_PANEL_DTOR_1, hud_panel_dtor_1),
    ("ov4_hud_panel_dtor_2", HUD_PANEL_DTOR_2, hud_panel_dtor_2),
    ("ov4_hud_badge_dtor", HUD_BADGE_DTOR, hud_badge_dtor),
    ("ov4_hud_fini", HUD_FINI, hud_fini),
    ("ov4_hud_tick", HUD_TICK, hud_tick),
    ("ov4_hud_process_cmd", HUD_PROCESS_CMD, hud_process_cmd),
    ("ov4_hud_load_bg", HUD_LOAD_BG, hud_load_bg),
    ("ov4_hud_panel_del_dtor", HUD_PANEL_DEL_DTOR, hud_panel_del_dtor),
    ("ov4_hud_stick_del_dtor", HUD_STICK_DEL_DTOR, hud_stick_del_dtor),
    ("ov4_wait_init", WAIT_INIT, wait_init),
    ("ov4_wait_fini", WAIT_FINI, wait_fini),
    ("ov4_wait_tick", WAIT_TICK, wait_tick),
    ("ov4_wait_step_idle", WAIT_STEP_IDLE, wait_step_idle),
    ("ov4_wait_step_fade", WAIT_STEP_FADE, wait_step_fade),
    ("ov4_wait_step_done", WAIT_STEP_DONE, wait_step_done),
    ("ov4_subtask_init", SUBTASK_INIT, subtask_init),
    ("ov4_subtask_fini", SUBTASK_FINI, subtask_fini),
    ("ov4_stick_update", STICK_UPDATE, stick_update),
    ("ov4_stick_get_dir", STICK_GET_DIR, stick_get_dir),
    ("ov4_stick_calc_delta", STICK_CALC_DELTA, stick_calc_delta),
    ("ov4_ring_a_ctor", RING_A_CTOR, ring_a_ctor),
    ("ov4_ring_a_update", RING_A_UPDATE, ring_a_update),
    ("ov4_ring_a_init", RING_A_INIT, ring_a_init),
    ("ov4_ring_a_is_active", RING_A_IS_ACTIVE, ring_a_is_active),
    ("ov4_ring_b_ctor", RING_B_CTOR, ring_b_ctor),
    ("ov4_ring_b_update", RING_B_UPDATE, ring_b_update),
    ("ov4_ring_b_init", RING_B_INIT, ring_b_init),
    ("ov4_ring_b_is_active", RING_B_IS_ACTIVE, ring_b_is_active),
    ("ov4_badge_init", BADGE_INIT, badge_init),
    ("ov4_badge_setup_sprites", BADGE_SETUP_SPRITES, badge_setup_sprites),
    ("ov4_badge_set_pos", BADGE_SET_POS, badge_set_pos),
    ("ov4_badge_show", BADGE_SHOW, badge_show),
    ("ov4_badge_hide", BADGE_HIDE, badge_hide),
    ("ov4_badge_set_val", BADGE_SET_VAL, badge_set_val),
    ("ov4_badge_sync_vis", BADGE_SYNC_VIS, badge_sync_vis),
    ("ov4_badge_update", BADGE_UPDATE, badge_update),
    ("ov4_pal_elem_update", PAL_ELEM_UPDATE, pal_elem_update),
    ("ov4_pal_fade_ctor", PAL_FADE_CTOR, pal_fade_ctor),
    ("ov4_pal_fade_dtor", PAL_FADE_DTOR, pal_fade_dtor),
    ("ov4_pal_fade_del_dtor", PAL_FADE_DEL_DTOR, pal_fade_del_dtor),
    ("ov4_pal_fade_init", PAL_FADE_INIT, pal_fade_init),
    ("ov4_pal_elem_ctor", PAL_ELEM_CTOR, pal_elem_ctor),
    ("ov4_pal_elem_dtor", PAL_ELEM_DTOR, pal_elem_dtor),
    ("ov4_pal_fade_free", PAL_FADE_FREE, pal_fade_free),
    ("ov4_pal_fade_update", PAL_FADE_UPDATE, pal_fade_update),
    ("ov4_pal_fade_spawn", PAL_FADE_SPAWN, pal_fade_spawn),
    ("ov4_pal_fade_reset", PAL_FADE_RESET, pal_fade_reset),
    ("ov4_pal_elem_del_dtor", PAL_ELEM_DEL_DTOR, pal_elem_del_dtor),
    ("ov4_badge_del_dtor", BADGE_DEL_DTOR, badge_del_dtor),
    ("ov4_ring_a_del_dtor", RING_A_DEL_DTOR, ring_a_del_dtor),
    ("ov4_ring_b_del_dtor", RING_B_DEL_DTOR, ring_b_del_dtor),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ov4_hook_table_has_58_unique_thumb_entries() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate ov4 hook name: {name}");
            assert!(addrs.insert(addr), "duplicate ov4 hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
            assert!((0x020A_0520..0x020A_1D28).contains(&(addr & !1)), "addr out of ov4 range: {addr:#x}");
        }
        assert_eq!(ALL.len(), 58);
    }

    #[test]
    fn lerp_rgb555_matches_endpoints_and_midpoint() {
        let black = 0x0000u16;
        let white = 0x7FFFu16;
        assert_eq!(lerp_rgb555(black, white, 0), black);
        assert_eq!(lerp_rgb555(black, white, 4096), white);
        // midpoint: (31 * 2048) / 4096 = 15 per channel
        assert_eq!(lerp_rgb555(black, white, 2048), (15 << 10) | (15 << 5) | 15);
        // reverse direction truncates toward zero: 31 + (-31 * 2048) / 4096 = 31 - 15 = 16
        assert_eq!(lerp_rgb555(white, black, 2048), (16 << 10) | (16 << 5) | 16);
    }
}
