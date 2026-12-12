//! Native boot/intro overlay `arm9_ov6` (`0x020A0520..0x020A1050`, 15 Thumb functions;
//! K-231, step Э8.6, `docs/NATIVE-UI.md`).
//!
//! Cartridge/save check, publisher logos, intro movie, splash screen, and transition to
//! `mode 7` (title) or `mode 2` (world).
//! Installed by `nativeui::install()` via `Machine::override_overlay_fn(9, 6, ...)` under
//! `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write32, mem_write8};

/// Overlay ID in ARM9 ROM (`mode 1` in `0x02061E14`).
pub const OVERLAY_ID: i32 = 6;

// Global ARM9 RAM & DS HW addresses
const KEY_TRG: u32 = 0x0206_CA72; // u16 triggered keys (A = 1, Start = 8)
const KEY_HOLD: u32 = 0x0206_CA74; // u16 held/repeat keys
const SAVE_CHECK_DONE: u32 = 0x0209_94C1; // u8 flag
const SAVE_SLOT_BUFS: u32 = 0x0209_96A8; // 3 x u32 save buffers (0x3370 bytes each)

const OV6_MOVIE_PATHS: u32 = 0x020A_1060; // 2 x u32 movie path pointers
const OV6_BG_FILE_TBL: u32 = 0x020A_1068; // 13 x u32 BG path pointers

const REG_DISPCNT_A: u32 = 0x0400_0000;
const REG_BG0CNT_A: u32 = 0x0400_0008;
const REG_DISPCNT_B: u32 = 0x0400_1000;
const REG_BG0CNT_B: u32 = 0x0400_1008;

// External ARM9 callees (NitroSDK / main ARM9 module)
const GX_DISP_ON: u32 = 0x0200_3440; // ARM
const MI_CPU_FILL_FAST: u32 = 0x0200_9448; // ARM
const RTC_GET_TIME: u32 = 0x0200_EDA0; // ARM
const SAVE_BUF_INIT: u32 = 0x0201_1B84; // ARM
const FADD: u32 = 0x0201_82C0; // ARM
const FCMP_GE: u32 = 0x0201_860C; // ARM
const FCMP_GT: u32 = 0x0201_86C4; // ARM
const FLOAT_TO_INT: u32 = 0x0201_8BB4; // ARM
const FSUB: u32 = 0x0201_8E1C; // ARM
const VEC_CTOR_WRAP: u32 = 0x0201_ADB4; // ARM
const VEC_DTOR_WRAP: u32 = 0x0201_AEF4; // ARM

const REQUEST_MODE: u32 = 0x0201_C5B1; // Thumb
const MOVIE_SYS_PREPARE: u32 = 0x0202_026D;
const MOVIE_START: u32 = 0x0202_05A9;
const MOVIE_STOP: u32 = 0x0202_0921;
const MOVIE_UPDATE: u32 = 0x0202_0AA1;
const MOVIE_FINISH: u32 = 0x0202_0D41;
const SPLASH_DRAW_BEGIN: u32 = 0x0202_0D51;
const SPLASH_DRAW_QUAD: u32 = 0x0202_0E59;
const WORLD_SCENE_INIT: u32 = 0x0202_25F9;
const BG_LOAD_BIND: u32 = 0x0202_BAED;
const BG_LOAD_FILE: u32 = 0x0202_BB59;
const HEAP_ALLOC_DEFAULT: u32 = 0x0202_BF45;
const HEAP_FREE_DEFAULT: u32 = 0x0202_BF71;
const OPERATOR_NEW: u32 = 0x0202_BFA5;
const OPERATOR_DELETE: u32 = 0x0202_BFB5;
const SET_BRIGHT_MAIN: u32 = 0x0202_C5F9;
const SET_BRIGHT_SUB: u32 = 0x0202_C611;
const TASK_SET_UPDATE: u32 = 0x0202_C8E9;
const TASK_STOP_SELF: u32 = 0x0202_C909;
const TASK_CURRENT_WORK: u32 = 0x0202_CA39;
const INPUT_CLEAR_QUEUE: u32 = 0x0202_CA61;
const INPUT_RESET: u32 = 0x0202_CA8D;
const SCRIPT_FLAG_PTR: u32 = 0x0203_F76D;
const TOUCH_PAD_CTOR: u32 = 0x0204_BE95;
const TOUCH_PAD_DTOR: u32 = 0x0204_BEBD;
const TOUCH_PAD_UPDATE: u32 = 0x0204_BECD;
const UI_GROUP_CTOR: u32 = 0x0204_C35D;
const UI_GROUP_DTOR: u32 = 0x0204_C379;
const UI_GROUP_UPDATE: u32 = 0x0204_C461;
const GAME_STATE_SET_MAP: u32 = 0x0204_E72D;
const DISP_CFG_BOTH_IDX: u32 = 0x0204_F53D;
const SPLASH_RNG_SEED: u32 = 0x0205_5AED;
const SPLASH_RNG_STEP: u32 = 0x0205_5CF1;
const CARD_CHECK_INIT: u32 = 0x0205_7911;
const CARD_READ_SLOT: u32 = 0x0205_7BD1;
const CARD_VERIFY_SLOT: u32 = 0x0205_7C11;
const CARD_CLEAR_SLOT: u32 = 0x0205_7D81;
const CARD_POLL_STATUS: u32 = 0x0205_7DC1;

// Hooked Thumb addresses inside arm9_ov6 (15 functions)
const BOOT_INIT: u32 = 0x020A_0521;
const BOOT_FINI: u32 = 0x020A_06A5;
const BOOT_TICK: u32 = 0x020A_06F9;
const STEP_CHECK_SAVE: u32 = 0x020A_0815;
const STEP_LOAD_RES: u32 = 0x020A_0911;
const STEP_LOGOS: u32 = 0x020A_0959;
const STEP_MOVIE: u32 = 0x020A_0BD1;
const STEP_SPLASH: u32 = 0x020A_0C9D;
const STEP_TO_EXIT: u32 = 0x020A_0D8D;
const MOVIE_SKIP_CHECK: u32 = 0x020A_0D91;
const MOVIE_STOP_LOCAL: u32 = 0x020A_0DBD;
const FADE_IN: u32 = 0x020A_0DE5;
const FADE_OUT: u32 = 0x020A_0E6D;
const LOAD_BG: u32 = 0x020A_0EF1;
const GFX_INIT: u32 = 0x020A_0FAD;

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
unsafe fn r8(c: *mut Cpu, a: u32) -> u32 {
    mem_read8(c, a)
}

#[inline]
unsafe fn r16(c: *mut Cpu, a: u32) -> u32 {
    mem_read16(c, a)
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
    crate::services::mem_write16(c, a, v);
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

unsafe extern "C" fn boot_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let param = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24 + 0x18);
    let sp = (*c).r[13];
    w32(c, sp.wrapping_add(4), param);

    let task_work = call(c, TASK_CURRENT_WORK, 0x020A_052B, [param, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, sp.wrapping_add(8), task_work);
    w32(c, sp.wrapping_add(0x0C), 0);
    w32(c, sp.wrapping_add(0x10), 0);
    w32(c, sp.wrapping_add(0x14), 0);

    for i in 0..3u32 {
        let slot_addr = SAVE_SLOT_BUFS.wrapping_add(i * 4);
        if r32(c, slot_addr) == 0 {
            let buf = call(c, HEAP_ALLOC_DEFAULT, 0x020A_0549, [0x3370, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, slot_addr, buf);
            call(c, SAVE_BUF_INIT, 0x020A_0553, [buf, 0, 0x3370, (*c).r[3]]);
        }
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }

    let w = call(c, OPERATOR_NEW, 0x020A_0561, [0xB4AC, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if w != 0 {
        w32(c, sp, UI_GROUP_DTOR);
        call(c, VEC_CTOR_WRAP, 0x020A_0577, [w.wrapping_add(0x38), 2, 0x10, UI_GROUP_CTOR]);
        call(c, TOUCH_PAD_CTOR, 0x020A_057F, [w.wrapping_add(0xB0D0), (*c).r[1], (*c).r[2], (*c).r[3]]);
    }

    w32(c, r32(c, sp.wrapping_add(8)), w);
    w32(c, w, 0);
    w32(c, w.wrapping_add(0xB270), 0xC180_0000); // -16.0f
    w32(c, w.wrapping_add(0xB274), 0);
    w32(c, w.wrapping_add(0xB27C), 0);
    w32(c, w.wrapping_add(0xB284), 0);
    w32(c, w.wrapping_add(0xB498), 0);
    w32(c, w.wrapping_add(0xB4A0), 0);
    w32(c, w.wrapping_add(0xB278), 0);
    w32(c, w.wrapping_add(0xB4A4), 0);
    w32(c, w.wrapping_add(0xB4A8), 0);

    for i in 0..4u32 {
        w32(c, w.wrapping_add(0xB46C + i * 4), 0);
        w32(c, w.wrapping_add(0xB47C + i * 4), 0);
        if i + 1 < 4 {
            crate::nativechar::spend(c, 1);
        }
    }
    w32(c, w.wrapping_add(0xB48C), 0);
    w32(c, w.wrapping_add(0xB490), 0);
    w32(c, w.wrapping_add(0xB494), 0);

    for i in 0..13u32 {
        w32(c, w.wrapping_add(4 + i * 4), 0);
        call(c, MI_CPU_FILL_FAST, 0x020A_05E9, [0, w.wrapping_add(0xB1D4 + i * 0x0C), 0x0C, (*c).r[3]]);
        if i + 1 < 13 {
            crate::nativechar::spend(c, 1);
        }
    }

    let mode_param = r32(c, sp.wrapping_add(4));
    w32(c, w.wrapping_add(0xB4A4), mode_param);
    match mode_param {
        0 => {
            w32(c, w.wrapping_add(0xB280), 0);
            w32(c, w.wrapping_add(0xB278), 0);
        }
        1 => {
            w32(c, w.wrapping_add(0xB280), 1);
            w32(c, w.wrapping_add(0xB278), 0);
        }
        2 => {
            w32(c, w.wrapping_add(0xB280), 1);
            w32(c, w.wrapping_add(0xB278), 1);
        }
        _ => {}
    }

    call(c, RTC_GET_TIME, 0x020A_0633, [sp.wrapping_add(0x0C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    let t0 = r32(c, sp.wrapping_add(0x0C));
    let t1 = r32(c, sp.wrapping_add(0x10));
    let t2 = r32(c, sp.wrapping_add(0x14));
    let seed = t0.wrapping_add(t1).wrapping_add(t2).wrapping_mul(0x2A);
    call(c, SPLASH_RNG_SEED, 0x020A_0649, [w.wrapping_add(0xB288), seed, t0.wrapping_add(t1).wrapping_add(t2), t2]);
    w32(c, w.wrapping_add(0xB468), 0);
    call(c, GFX_INIT, 0x020A_0653, [0xB468, 0, (*c).r[2], (*c).r[3]]);
    call(c, TASK_SET_UPDATE, 0x020A_0659, [BOOT_TICK, (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(24 + 0x18);
    ret(c, lr);
}

unsafe extern "C" fn boot_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    let task_work = call(c, TASK_CURRENT_WORK, 0x020A_06AB, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let w = r32(c, task_work);
    for i in 0..13u32 {
        let slot = w.wrapping_add(4 + i * 4);
        let ptr = r32(c, slot);
        if ptr != 0 {
            call(c, HEAP_FREE_DEFAULT, 0x020A_06BD, [ptr, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, slot, 0);
        }
        if i + 1 < 13 {
            crate::nativechar::spend(c, 1);
        }
    }
    call(c, INPUT_RESET, 0x020A_06CB, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    if w != 0 {
        call(c, TOUCH_PAD_DTOR, 0x020A_06D7, [w.wrapping_add(0xB0D0), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, VEC_DTOR_WRAP, 0x020A_06E5, [w.wrapping_add(0x38), 2, 0x10, UI_GROUP_DTOR]);
        call(c, OPERATOR_DELETE, 0x020A_06EB, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn boot_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let mut res = 1u32;
    let task_work = call(c, TASK_CURRENT_WORK, 0x020A_0701, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let w = r32(c, task_work);
    let state = r32(c, w);
    match state {
        0 => {
            let next = call(c, STEP_LOAD_RES, 0x020A_072D, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w, next);
        }
        1 => {
            let next = call(c, STEP_CHECK_SAVE, 0x020A_0737, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w, next);
        }
        2 => {
            let next = call(c, STEP_LOGOS, 0x020A_0741, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w, next);
        }
        3 => {
            let next = call(c, STEP_MOVIE, 0x020A_074B, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w, next);
        }
        4 => {
            let next = call(c, STEP_SPLASH, 0x020A_0755, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w, next);
        }
        7 => {
            let next = call(c, STEP_TO_EXIT, 0x020A_075F, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w, next);
        }
        8 => {
            let done = call(c, FADE_OUT, 0x020A_0769, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            if done != 0 {
                if r32(c, w.wrapping_add(0xB280)) == 1 {
                    call(c, REQUEST_MODE, 0x020A_077D, [7, 0, (*c).r[2], (*c).r[3]]);
                } else {
                    let flags = r32(c, w.wrapping_add(0xB498));
                    if flags & 2 != 0 {
                        call(c, REQUEST_MODE, 0x020A_0793, [7, 2 << 12, 0xB498, flags]);
                    } else if flags & 1 != 0 {
                        call(c, REQUEST_MODE, 0x020A_07A5, [7, 1 << 12, 0xB498, flags]);
                    } else if flags & 4 != 0 {
                        let slot = r32(c, w.wrapping_add(0xB49C));
                        call(c, REQUEST_MODE, 0x020A_07BD, [7, slot.wrapping_add(3 << 12), slot, flags]);
                    } else {
                        let p = call(c, SCRIPT_FLAG_PTR, 0x020A_07C3, [flags, 4, 0xB498, flags]);
                        w32(c, p, 0);
                        call(c, GAME_STATE_SET_MAP, 0x020A_07CD, [0x13, 0, (*c).r[2], (*c).r[3]]);
                        call(c, REQUEST_MODE, 0x020A_07D5, [2, 1, (*c).r[2], (*c).r[3]]);
                    }
                }
                call(c, TASK_STOP_SELF, 0x020A_07D9, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
                res = 0;
            }
        }
        _ => {}
    }

    let cur = r32(c, w);
    if cur != 7 && cur != 8 {
        call(c, TOUCH_PAD_UPDATE, 0x020A_07ED, [w.wrapping_add(0xB0D0), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, UI_GROUP_UPDATE, 0x020A_07F9, [w.wrapping_add(0x38), w.wrapping_add(0xB0D0), (*c).r[2], (*c).r[3]]);
        call(c, UI_GROUP_UPDATE, 0x020A_0805, [w.wrapping_add(0x48), w.wrapping_add(0xB0D0), (*c).r[2], (*c).r[3]]);
    }

    (*c).r[0] = res;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn step_check_save(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);

    if r8(c, SAVE_CHECK_DONE) == 0 {
        let rc = call(c, CARD_CHECK_INIT, 0x020A_0825, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
        if rc == 1 || rc == 2 || rc == 6 {
            let f = r32(c, w.wrapping_add(0xB498)) | 1;
            w32(c, w.wrapping_add(0xB498), f);
            (*c).r[0] = 7;
            (*c).r[13] = (*c).r[13].wrapping_add(24);
            ret(c, lr);
            return;
        }
        w8(c, SAVE_CHECK_DONE, 1);
    }

    for slot in 0..3u32 {
        let rc = call(c, CARD_READ_SLOT, 0x020A_084F, [slot & 0xFF, (*c).r[1], (*c).r[2], (*c).r[3]]);
        match rc {
            1 | 2 => {
                let f = r32(c, w.wrapping_add(0xB498)) | 1;
                w32(c, w.wrapping_add(0xB498), f);
                (*c).r[0] = 7;
                (*c).r[13] = (*c).r[13].wrapping_add(24);
                ret(c, lr);
                return;
            }
            6 => {
                let buf = r32(c, SAVE_SLOT_BUFS.wrapping_add(slot * 4));
                call(c, CARD_CLEAR_SLOT, 0x020A_0881, [buf, (*c).r[1], (*c).r[2], (*c).r[3]]);
            }
            _ => loop {
                let st = call(c, CARD_POLL_STATUS, 0x020A_0887, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
                if st == 1 {
                    let buf = r32(c, SAVE_SLOT_BUFS.wrapping_add(slot * 4));
                    let chk = call(c, CARD_VERIFY_SLOT, 0x020A_0893, [buf, (*c).r[1], (*c).r[2], (*c).r[3]]);
                    if chk == 1 {
                        let f = r32(c, w.wrapping_add(0xB498)) | 1;
                        w32(c, w.wrapping_add(0xB498), f);
                        (*c).r[0] = 7;
                        (*c).r[13] = (*c).r[13].wrapping_add(24);
                        ret(c, lr);
                        return;
                    }
                    if chk == 4 {
                        let b2 = r32(c, SAVE_SLOT_BUFS.wrapping_add(slot * 4));
                        call(c, CARD_CLEAR_SLOT, 0x020A_08B3, [b2, slot * 4, (*c).r[2], (*c).r[3]]);
                        let f = r32(c, w.wrapping_add(0xB498)) | 4;
                        w32(c, w.wrapping_add(0xB498), f);
                        w32(c, w.wrapping_add(0xB49C), slot);
                        (*c).r[0] = 7;
                        (*c).r[13] = (*c).r[13].wrapping_add(24);
                        ret(c, lr);
                        return;
                    }
                    if chk == 0 {
                        break;
                    }
                }
                if st == 7 || st == 0 || st == 4 || st == 6 {
                    let f = r32(c, w.wrapping_add(0xB498)) | 1;
                    w32(c, w.wrapping_add(0xB498), f);
                    (*c).r[0] = 7;
                    (*c).r[13] = (*c).r[13].wrapping_add(24);
                    ret(c, lr);
                    return;
                }
                if st == 5 {
                    let f = r32(c, w.wrapping_add(0xB498)) | 2;
                    w32(c, w.wrapping_add(0xB498), f);
                    (*c).r[0] = 7;
                    (*c).r[13] = (*c).r[13].wrapping_add(24);
                    ret(c, lr);
                    return;
                }
                crate::nativechar::spend(c, 1);
            },
        }
        if slot + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[0] = 2;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn step_load_res(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);
    w32(c, (*c).r[13], w);

    for i in 0..13u32 {
        let path = r32(c, OV6_BG_FILE_TBL.wrapping_add(i * 4));
        let h = call(c, BG_LOAD_FILE, 0x020A_0927, [w.wrapping_add(0xB1D4 + i * 0x0C), path, (*c).r[2], (*c).r[3]]);
        w32(c, w.wrapping_add(4 + i * 4), h);
        if i + 1 < 13 {
            crate::nativechar::spend(c, 1);
        }
    }
    call(c, INPUT_CLEAR_QUEUE, 0x020A_0939, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let w2 = r32(c, (*c).r[13]);
    (*c).r[0] = if r32(c, w2.wrapping_add(0xB280)) == 0 { 1 } else { 3 };
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

unsafe extern "C" fn step_logos(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);

    let mut next_state = 2u32;
    let mut fading = 0u32;

    if r32(c, w.wrapping_add(0xB46C)) == 0 {
        w32(c, w.wrapping_add(0xB274), 0x0C);
        call(c, LOAD_BG, 0x020A_0973, [w, 0xB274, 0x0C, (*c).r[3]]);
        call(c, SET_BRIGHT_MAIN, 0x020A_097B, [(-16i32) as u32, (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, SET_BRIGHT_SUB, 0x020A_0983, [(-16i32) as u32, (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, w.wrapping_add(0xB46C), 1);
    }

    if r32(c, w.wrapping_add(0xB470)) != 0 && r32(c, w.wrapping_add(0xB474)) == 0 && r32(c, w.wrapping_add(0xB478)) == 0 && r32(c, w.wrapping_add(0xB47C)) == 0 {
        w32(c, w.wrapping_add(0xB274), 1);
        call(c, LOAD_BG, 0x020A_09B7, [w, 1, (*c).r[2], (*c).r[3]]);
        call(c, SET_BRIGHT_MAIN, 0x020A_09BF, [(!0xFu32), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, SET_BRIGHT_SUB, 0x020A_09C7, [(!0xFu32), (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, w.wrapping_add(0xB47C), 1);
    }

    if r32(c, w.wrapping_add(0xB470)) != 0 && r32(c, w.wrapping_add(0xB474)) != 0 && r32(c, w.wrapping_add(0xB478)) == 0 && r32(c, w.wrapping_add(0xB480)) == 0 {
        w32(c, w.wrapping_add(0xB274), 5);
        call(c, LOAD_BG, 0x020A_09FB, [w, 5, (*c).r[2], (*c).r[3]]);
        call(c, SET_BRIGHT_SUB, 0x020A_0A03, [(!0xFu32), (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, w.wrapping_add(0xB480), 1);
    }

    if r32(c, w.wrapping_add(0xB470)) != 0 && r32(c, w.wrapping_add(0xB474)) != 0 && r32(c, w.wrapping_add(0xB478)) != 0 && r32(c, w.wrapping_add(0xB484)) == 0 {
        w32(c, w.wrapping_add(0xB274), 6);
        call(c, LOAD_BG, 0x020A_0A37, [w, 6, (*c).r[2], (*c).r[3]]);
        call(c, SET_BRIGHT_SUB, 0x020A_0A3F, [(!0xFu32), (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, w.wrapping_add(0xB484), 1);
    }

    let timer = r32(c, w.wrapping_add(0xB48C)) as i32;
    if timer > 0x20 {
        let t = timer + 1;
        w32(c, w.wrapping_add(0xB48C), t as u32);
        if t > 0x40 {
            if r32(c, w.wrapping_add(0xB46C)) != 0 && r32(c, w.wrapping_add(0xB470)) != 0 && r32(c, w.wrapping_add(0xB474)) != 0 && r32(c, w.wrapping_add(0xB478)) != 0 {
                if call(c, FADE_OUT, 0x020A_0A83, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
                    w32(c, w.wrapping_add(0xB48C), 0);
                    for i in 0..3u32 {
                        w32(c, w.wrapping_add(0xB46C + i * 4), 0);
                        w32(c, w.wrapping_add(0xB47C + i * 4), 0);
                        if i + 1 < 3 {
                            crate::nativechar::spend(c, 1);
                        }
                    }
                    w32(c, w.wrapping_add(0xB4A8), 0);
                    next_state = 3;
                } else {
                    fading = 1;
                }
            } else if call(c, FADE_OUT, 0x020A_0AB3, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
                w32(c, w.wrapping_add(0xB48C), 0);
                if r32(c, w.wrapping_add(0xB46C)) != 0 && r32(c, w.wrapping_add(0xB470)) == 0 {
                    w32(c, w.wrapping_add(0xB470), 1);
                } else if r32(c, w.wrapping_add(0xB470)) != 0 && r32(c, w.wrapping_add(0xB474)) == 0 {
                    w32(c, w.wrapping_add(0xB474), 1);
                } else if r32(c, w.wrapping_add(0xB474)) != 0 && r32(c, w.wrapping_add(0xB478)) == 0 {
                    w32(c, w.wrapping_add(0xB478), 1);
                }
            } else {
                fading = 1;
            }
        }
    } else if timer >= 4 {
        if call(c, FADE_IN, 0x020A_0B17, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
            let t = r32(c, w.wrapping_add(0xB48C)).wrapping_add(1);
            w32(c, w.wrapping_add(0xB48C), t);
        }
    } else {
        w32(c, w.wrapping_add(0xB48C), (timer + 1) as u32);
    }

    let t2 = r32(c, w.wrapping_add(0xB48C)) as i32;
    if (4..=0x1E).contains(&t2) || fading == 1 {
        let a = r32(c, w.wrapping_add(0xB470));
        let b = r32(c, w.wrapping_add(0xB474));
        let d = r32(c, w.wrapping_add(0xB478));
        let e = r32(c, w.wrapping_add(0xB47C));
        if a != 0 || b != 0 || d != 0 || e != 0 {
            let allow_skip = if a == 0 {
                true
            } else {
                let b2 = r32(c, w.wrapping_add(0xB474));
                let d2 = r32(c, w.wrapping_add(0xB478));
                let f2 = r32(c, w.wrapping_add(0xB480));
                b2 != 0 || d2 != 0 || f2 != 0
            };
            if allow_skip {
                if (r16(c, KEY_HOLD) & 1) != 0 || r32(c, w.wrapping_add(0xB0D8)) == 1 {
                    let cur = r32(c, w.wrapping_add(0xB48C)).wrapping_add(2);
                    w32(c, w.wrapping_add(0xB48C), cur);
                    w32(c, w.wrapping_add(0xB4A8), 1);
                } else {
                    w32(c, w.wrapping_add(0xB4A8), 0);
                }
            }
        }
    }

    (*c).r[0] = next_state;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn step_movie(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let mut next_state = 3u32;

    if r32(c, w.wrapping_add(0xB27C)) == 0 {
        call(c, MOVIE_SYS_PREPARE, 0x020A_0BE3, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
        let idx = r32(c, w.wrapping_add(0xB278));
        let path = r32(c, OV6_MOVIE_PATHS.wrapping_add(idx * 4));
        call(c, MOVIE_START, 0x020A_0BF7, [1, w.wrapping_add(0xB0EC), path, idx * 4]);
        w32(c, w.wrapping_add(0xB274), 3);
        call(c, LOAD_BG, 0x020A_0C03, [w, 3, (*c).r[2], (*c).r[3]]);
        w32(c, REG_DISPCNT_B, r32(c, REG_DISPCNT_B) & 0xFFFF_E0FF);
        w32(c, w.wrapping_add(0xB27C), 1);
    }

    if r32(c, w.wrapping_add(0xB14C)) != 0 {
        if call(c, FADE_OUT, 0x020A_0C21, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
            call(c, MOVIE_STOP_LOCAL, 0x020A_0C2B, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
            next_state = 4;
        }
    } else {
        if r32(c, w.wrapping_add(0xB27C)) == 1 {
            call(c, FADE_IN, 0x020A_0C3D, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
        }
        call(c, MOVIE_UPDATE, 0x020A_0C45, [w.wrapping_add(0xB0EC), (*c).r[1], (*c).r[2], (*c).r[3]]);
        next_state = call(c, MOVIE_SKIP_CHECK, 0x020A_0C4B, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
        if next_state == 3 && r32(c, w.wrapping_add(0xB0D8)) != 0 && r32(c, w.wrapping_add(0xB0DC)) == 0 {
            w32(c, w.wrapping_add(0xB284), 1);
            call(c, MOVIE_STOP_LOCAL, 0x020A_0C6D, [w, 1, (*c).r[2], (*c).r[3]]);
            next_state = 4;
        }
    }

    (*c).r[0] = next_state;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn step_splash(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16 + 0x30);
    let sp = (*c).r[13];
    let mut next_state = 4u32;

    if r32(c, w.wrapping_add(0xB284)) == 1 {
        if call(c, FADE_OUT, 0x020A_0CB1, [w, 1, (*c).r[2], (*c).r[3]]) != 0 {
            w32(c, w.wrapping_add(0xB284), 0);
        }
    } else {
        if r32(c, w.wrapping_add(0xB494)) == 0 {
            call(c, GFX_INIT, 0x020A_0CC9, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
            w32(c, w.wrapping_add(0xB274), 4);
            call(c, LOAD_BG, 0x020A_0CD5, [w, 4, (*c).r[2], (*c).r[3]]);
            w32(c, w.wrapping_add(0xB494), 1);
        }

        let t = r32(c, w.wrapping_add(0xB490)) as i32;
        if t > 0x1E {
            if call(c, FADE_OUT, 0x020A_0CE9, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
                w32(c, w.wrapping_add(0xB490), 0);
                w32(c, w.wrapping_add(0xB494), 0);
                next_state = 7;
            }
        } else if call(c, FADE_IN, 0x020A_0D01, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
            let v = r32(c, w.wrapping_add(0xB490)).wrapping_add(1);
            w32(c, w.wrapping_add(0xB490), v);
        }

        call(c, SPLASH_DRAW_BEGIN, 0x020A_0D11, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
        w32(c, sp, 0xC0);
        w32(c, sp.wrapping_add(0x04), 0);
        w32(c, sp.wrapping_add(0x08), 0);
        w32(c, sp.wrapping_add(0x0C), 0);
        w32(c, sp.wrapping_add(0x10), 0);
        w32(c, sp.wrapping_add(0x14), 0x1F);
        w32(c, sp.wrapping_add(0x18), 0);
        w32(c, sp.wrapping_add(0x1C), 0);
        w32(c, sp.wrapping_add(0x20), 0x3F);
        w32(c, sp.wrapping_add(0x24), 0);
        w32(c, sp.wrapping_add(0x28), 0);
        w32(c, sp.wrapping_add(0x2C), 0xC8);
        call(c, SPLASH_DRAW_QUAD, 0x020A_0D3D, [0, 0, 0, 0x100]);

        let frame = r32(c, w.wrapping_add(0xB468)).wrapping_add(1);
        w32(c, w.wrapping_add(0xB468), frame);
        let done = call(c, SPLASH_RNG_STEP, 0x020A_0D4F, [w.wrapping_add(0xB288), frame, (*c).r[2], (*c).r[3]]);
        if done == 0 {
            if call(c, FADE_OUT, 0x020A_0D59, [w, (*c).r[1], (*c).r[2], (*c).r[3]]) != 0 {
                w32(c, w.wrapping_add(0xB468), 0);
                next_state = 7;
            }
        } else {
            call(c, FADE_IN, 0x020A_0D6D, [w, (*c).r[1], (*c).r[2], (*c).r[3]]);
        }
    }

    (*c).r[0] = next_state;
    (*c).r[13] = (*c).r[13].wrapping_add(16 + 0x30);
    ret(c, lr);
}

unsafe extern "C" fn step_to_exit(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = 8;
    ret(c, lr);
}

unsafe extern "C" fn movie_skip_check(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let mut res = 3u32;
    let trg = r16(c, KEY_TRG);
    if (trg & 1) != 0 || (trg & 8) != 0 {
        w32(c, w.wrapping_add(0xB284), 1);
        call(c, MOVIE_STOP_LOCAL, 0x020A_0DAF, [w, 0xB284, 1, trg]);
        res = 4;
    }
    (*c).r[0] = res;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn movie_stop_local(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    w32(c, w.wrapping_add(0xB14C), 0);
    call(c, MOVIE_FINISH, 0x020A_0DCF, [w.wrapping_add(0xB0EC), 0, (*c).r[2], (*c).r[3]]);
    call(c, MOVIE_STOP, 0x020A_0DD7, [w.wrapping_add(0xB0EC), (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn fade_in(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let mut done = 0u32;

    let cur = r32(c, w.wrapping_add(0xB270));
    let step = if r32(c, w.wrapping_add(0xB4A8)) == 0 { 0x3F80_0000u32 } else { 0x4000_0000u32 };
    let ret_add = if step == 0x3F80_0000 { 0x020A_0DFF } else { 0x020A_0E0B };
    let next = call(c, FADD, ret_add, [cur, step, (*c).r[2], (*c).r[3]]);
    w32(c, w.wrapping_add(0xB270), next);

    call(c, FCMP_GE, 0x020A_0E19, [r32(c, w.wrapping_add(0xB270)), 0, (*c).r[2], (*c).r[3]]);
    if (*c).c != 0 {
        w32(c, w.wrapping_add(0xB270), 0);
        done = 1;
    }

    let i1 = call(c, FLOAT_TO_INT, 0x020A_0E2B, [r32(c, w.wrapping_add(0xB270)), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, SET_BRIGHT_MAIN, 0x020A_0E2F, [i1, (*c).r[1], (*c).r[2], (*c).r[3]]);
    let i2 = call(c, FLOAT_TO_INT, 0x020A_0E37, [r32(c, w.wrapping_add(0xB270)), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, SET_BRIGHT_SUB, 0x020A_0E3B, [i2, (*c).r[1], (*c).r[2], (*c).r[3]]);

    if r32(c, w) == 3 {
        call(c, SET_BRIGHT_MAIN, 0x020A_0E47, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    if r32(c, w.wrapping_add(0xB474)) != 0 && r32(c, w.wrapping_add(0xB478)) == 0 {
        call(c, SET_BRIGHT_MAIN, 0x020A_0E5D, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }

    (*c).r[0] = done;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn fade_out(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let mut done = 0u32;

    let cur = r32(c, w.wrapping_add(0xB270));
    let step = if r32(c, w.wrapping_add(0xB4A8)) == 0 { 0x3F80_0000u32 } else { 0x4080_0000u32 };
    let ret_sub = if step == 0x3F80_0000 { 0x020A_0E87 } else { 0x020A_0E91 };
    let next = call(c, FSUB, ret_sub, [cur, step, (*c).r[2], (*c).r[3]]);
    w32(c, w.wrapping_add(0xB270), next);

    call(c, FCMP_GT, 0x020A_0E9F, [r32(c, w.wrapping_add(0xB270)), 0xC180_0000, (*c).r[2], (*c).r[3]]);
    if !((*c).c != 0 && (*c).z == 0) {
        w32(c, w.wrapping_add(0xB270), 0xC180_0000);
        done = 1;
    }

    if r32(c, w.wrapping_add(0xB470)) != 0 && r32(c, w.wrapping_add(0xB474)) == 0 {
        call(c, SET_BRIGHT_MAIN, 0x020A_0EBF, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    } else {
        let i1 = call(c, FLOAT_TO_INT, 0x020A_0EC9, [r32(c, w.wrapping_add(0xB270)), (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, SET_BRIGHT_MAIN, 0x020A_0ECD, [i1, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }

    let i2 = call(c, FLOAT_TO_INT, 0x020A_0ED5, [r32(c, w.wrapping_add(0xB270)), (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, SET_BRIGHT_SUB, 0x020A_0ED9, [i2, (*c).r[1], (*c).r[2], (*c).r[3]]);

    (*c).r[0] = done;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn load_bg(c: *mut Cpu) {
    let lr = (*c).r[14];
    let w = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let bgs = w.wrapping_add(0xB1D4);
    let idx = r32(c, w.wrapping_add(0xB274));
    match idx {
        1 => {
            call(c, BG_LOAD_BIND, 0x020A_0F31, [2, r32(c, bgs.wrapping_add(0x48)), r32(c, bgs.wrapping_add(0x4C)), r32(c, bgs.wrapping_add(0x50))]);
            call(c, BG_LOAD_BIND, 0x020A_0F3D, [4, r32(c, bgs.wrapping_add(0x0C)), r32(c, bgs.wrapping_add(0x10)), r32(c, bgs.wrapping_add(0x14))]);
        }
        4 => {
            call(c, BG_LOAD_BIND, 0x020A_0F8B, [1, r32(c, bgs.wrapping_add(0x30)), r32(c, bgs.wrapping_add(0x34)), r32(c, bgs.wrapping_add(0x38))]);
        }
        5 => {
            if r32(c, w.wrapping_add(0xB4A0)) == 0 {
                call(c, BG_LOAD_BIND, 0x020A_0F53, [4, r32(c, bgs.wrapping_add(0x3C)), r32(c, bgs.wrapping_add(0x40)), r32(c, bgs.wrapping_add(0x44))]);
            } else {
                call(c, BG_LOAD_BIND, 0x020A_0F63, [4, r32(c, bgs.wrapping_add(0x78)), r32(c, bgs.wrapping_add(0x7C)), r32(c, bgs.wrapping_add(0x80))]);
            }
        }
        6 => {
            call(c, BG_LOAD_BIND, 0x020A_0F71, [2, r32(c, bgs), r32(c, bgs.wrapping_add(4)), r32(c, bgs.wrapping_add(8))]);
            call(c, BG_LOAD_BIND, 0x020A_0F7D, [4, r32(c, bgs.wrapping_add(0x18)), r32(c, bgs.wrapping_add(0x1C)), r32(c, bgs.wrapping_add(0x20))]);
        }
        12 => {
            call(c, BG_LOAD_BIND, 0x020A_0FA3, [2, r32(c, bgs.wrapping_add(0x90)), r32(c, bgs.wrapping_add(0x94)), r32(c, bgs.wrapping_add(0x98))]);
        }
        _ => {}
    }
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn gfx_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    call(c, WORLD_SCENE_INIT, 0x020A_0FB3, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, DISP_CFG_BOTH_IDX, 0x020A_0FB9, [3, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_DISP_ON, 0x020A_0FBD, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, REG_DISPCNT_B, r32(c, REG_DISPCNT_B) | (1 << 16));
    call(c, SET_BRIGHT_MAIN, 0x020A_0FCF, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, SET_BRIGHT_SUB, 0x020A_0FD5, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);

    w16(c, REG_BG0CNT_A, (r16(c, REG_BG0CNT_A) & !3) | 3);
    w16(c, REG_BG0CNT_A + 2, r16(c, REG_BG0CNT_A + 2) & !3);
    w16(c, REG_BG0CNT_A + 4, (r16(c, REG_BG0CNT_A + 4) & !3) | 1);
    w16(c, REG_BG0CNT_A + 6, (r16(c, REG_BG0CNT_A + 6) & !3) | 2);

    w16(c, REG_BG0CNT_B, (r16(c, REG_BG0CNT_B) & !3) | 1);
    w16(c, REG_BG0CNT_B + 2, (r16(c, REG_BG0CNT_B + 2) & !3) | 2);
    w16(c, REG_BG0CNT_B + 4, r16(c, REG_BG0CNT_B + 4) & !3);
    w16(c, REG_BG0CNT_B + 6, (r16(c, REG_BG0CNT_B + 6) & !3) | 3);

    w32(c, REG_DISPCNT_A, (r32(c, REG_DISPCNT_A) & 0xFFFF_E0FF) | 0x1700);
    w32(c, REG_DISPCNT_B, (r32(c, REG_DISPCNT_B) & 0xFFFF_E0FF) | 0x0100);
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

pub const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("ov6_boot_init", BOOT_INIT, boot_init),
    ("ov6_boot_fini", BOOT_FINI, boot_fini),
    ("ov6_boot_tick", BOOT_TICK, boot_tick),
    ("ov6_step_check_save", STEP_CHECK_SAVE, step_check_save),
    ("ov6_step_load_res", STEP_LOAD_RES, step_load_res),
    ("ov6_step_logos", STEP_LOGOS, step_logos),
    ("ov6_step_movie", STEP_MOVIE, step_movie),
    ("ov6_step_splash", STEP_SPLASH, step_splash),
    ("ov6_step_to_exit", STEP_TO_EXIT, step_to_exit),
    ("ov6_movie_skip_check", MOVIE_SKIP_CHECK, movie_skip_check),
    ("ov6_movie_stop_local", MOVIE_STOP_LOCAL, movie_stop_local),
    ("ov6_fade_in", FADE_IN, fade_in),
    ("ov6_fade_out", FADE_OUT, fade_out),
    ("ov6_load_bg", LOAD_BG, load_bg),
    ("ov6_gfx_init", GFX_INIT, gfx_init),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ov6_hook_table_has_15_unique_thumb_entries() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate ov6 hook name: {name}");
            assert!(addrs.insert(addr), "duplicate ov6 hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
            assert!((0x020A_0520..0x020A_1050).contains(&(addr & !1)), "addr out of ov6 range: {addr:#x}");
        }
        assert_eq!(ALL.len(), 15);
    }
}
