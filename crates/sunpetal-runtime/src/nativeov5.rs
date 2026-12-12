//! Native movie-player overlay `arm9_ov5` (`0x020A0520..0x020A0864`, 7 Thumb functions;
//! K-231, step Э8.6, `docs/NATIVE-UI.md`).
//!
//! Hardware/VRAM/3D/sub-screen setup and playback loop (`mode 5` -> `mode 7`).
//! Installed by `nativeui::install()` via `Machine::override_overlay_fn(9, 5, ...)` under
//! `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_write16, mem_write32};

/// Overlay ID in ARM9 ROM (`mode 5` in `0x02061E14`).
pub const OVERLAY_ID: i32 = 5;

// Global ARM9 / overlay RAM & DS HW addresses
const OV5_WORK_PTR: u32 = 0x020A_08C0;
const OV5_MOVIE_PATH: u32 = 0x020A_0894;

const REG_DISPCNT_A: u32 = 0x0400_0000;
const REG_BG0CNT_A: u32 = 0x0400_0008;
const REG_BG1CNT_A: u32 = 0x0400_000A;
const REG_BG2CNT_A: u32 = 0x0400_000C;
const REG_BG3CNT_A: u32 = 0x0400_000E;
const REG_BLDCNT_A: u32 = 0x0400_0050;
const REG_DISP3DCNT: u32 = 0x0400_0060;
const REG_IME: u32 = 0x0400_0208;
const REG_POWCNT1: u32 = 0x0400_0304;
const REG_SWAP_BUFFERS: u32 = 0x0400_0540;
const REG_VIEWPORT: u32 = 0x0400_0580;
const REG_DISPCNT_B: u32 = 0x0400_1000;
const REG_BG1CNT_B: u32 = 0x0400_100A;

// External ARM9 callees (NitroSDK / main ARM9 module)
const GX_DISP_OFF: u32 = 0x0200_31CC; // ARM
const GX_SET_GRAPHICS_MODE_INIT: u32 = 0x0200_3250; // ARM
const GX_VBLANK_INTR: u32 = 0x0200_33D0; // ARM
const GX_SET_OBJ_VRAM_MODE: u32 = 0x0200_3404; // ARM
const GX_DISP_ON: u32 = 0x0200_3440; // ARM
const GX_SET_GRAPHICS_MODE: u32 = 0x0200_3488; // ARM
const GXS_SET_GRAPHICS_MODE: u32 = 0x0200_34F0; // ARM
const GX_SET_BANK_FOR_BG: u32 = 0x0200_3690; // ARM
const GX_SET_BANK_FOR_OBJ: u32 = 0x0200_3A70; // ARM
const GX_SET_BANK_FOR_LCDC: u32 = 0x0200_40BC; // ARM
const GX_SET_BANK_FOR_SUB_BG: u32 = 0x0200_40DC; // ARM
const GX_SET_BANK_FOR_SUB_OBJ: u32 = 0x0200_4184; // ARM
const GX_SET_BANK_FOR_BG_EXT_PLTT: u32 = 0x0200_41F4; // ARM
const GX_SET_BANK_FOR_SUB_BG_EXT_PLTT: u32 = 0x0200_4274; // ARM
const GX_DISABLE_BANK_FOR_LCDC: u32 = 0x0200_4574; // ARM
const G3X_INIT: u32 = 0x0200_4D84; // ARM
const GX_SET_CLEAR_COLOR: u32 = 0x0200_4F24; // ARM
const OS_DISABLE_IRQ_MASK: u32 = 0x0200_6668; // ARM
const GX_INIT_EX: u32 = 0x0200_78EC; // ARM
const GX_RESET_BANK: u32 = 0x0200_81D0; // ARM
const MI_CPU_FILL_FAST: u32 = 0x0200_9448; // ARM

const REQUEST_MODE: u32 = 0x0201_C5B1; // Thumb
const MOVIE_SYS_PREPARE: u32 = 0x0202_026D; // Thumb
const MOVIE_START: u32 = 0x0202_05A9; // Thumb
const MOVIE_STOP: u32 = 0x0202_0921; // Thumb
const MOVIE_UPDATE: u32 = 0x0202_0AA1; // Thumb
const MOVIE_FINISH: u32 = 0x0202_0D41; // Thumb
const GFX_POST_SETUP: u32 = 0x0202_BBC5; // Thumb
const VBLANK_WAIT_TICK: u32 = 0x0202_C375; // Thumb
const SET_BRIGHT_MAIN: u32 = 0x0202_C5F9; // Thumb
const SET_BRIGHT_SUB: u32 = 0x0202_C611; // Thumb
const TASK_SET_UPDATE: u32 = 0x0202_C8E9; // Thumb
const TASK_CURRENT_WORK: u32 = 0x0202_CA39; // Thumb

// Hooked Thumb addresses inside arm9_ov5 (7 functions)
const HW_INIT: u32 = 0x020A_0521;
const VRAM_CLEAR: u32 = 0x020A_0589;
const GFX_SETUP: u32 = 0x020A_05E5;
const SUB_SETUP: u32 = 0x020A_06F5;
const MOVIE_INIT: u32 = 0x020A_0755;
const MOVIE_FINI: u32 = 0x020A_07C1;
const MOVIE_TICK: u32 = 0x020A_07C5;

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
unsafe fn r16(c: *mut Cpu, a: u32) -> u32 {
    mem_read16(c, a)
}

#[inline]
unsafe fn r32(c: *mut Cpu, a: u32) -> u32 {
    mem_read32(c, a)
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

unsafe extern "C" fn hw_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, GX_INIT_EX, 0x020A_0527, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_DISP_OFF, 0x020A_052B, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let pow = (r16(c, REG_POWCNT1) & 0xFFFF_FDF1) | 0x020E;
    w16(c, REG_POWCNT1, pow);
    call(c, GX_SET_GRAPHICS_MODE_INIT, 0x020A_053D, [pow, pow & 0xFFFF_FDF1, REG_POWCNT1, (*c).r[3]]);
    call(c, GX_RESET_BANK, 0x020A_0541, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_OBJ_VRAM_MODE, 0x020A_0545, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    let disp_b = r32(c, REG_DISPCNT_B) & 0xFFFE_FFFF;
    w32(c, REG_DISPCNT_B, disp_b);
    call(c, OS_DISABLE_IRQ_MASK, 0x020A_0555, [0x0002_0001, (*c).r[1], REG_DISPCNT_B, (*c).r[3]]);
    call(c, OS_DISABLE_IRQ_MASK, 0x020A_055D, [1 << 18, (*c).r[1], (*c).r[2], (*c).r[3]]);
    let _ = r16(c, REG_IME);
    w16(c, REG_IME, 1);
    call(c, GX_VBLANK_INTR, 0x020A_0569, [1, REG_IME, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn vram_clear(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, GX_SET_BANK_FOR_LCDC, 0x020A_0591, [0x1FF, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, MI_CPU_FILL_FAST, 0x020A_059F, [0, 0x0680_0000, 0x000A_4000, (*c).r[3]]);
    call(c, GX_DISABLE_BANK_FOR_LCDC, 0x020A_05A3, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, MI_CPU_FILL_FAST, 0x020A_05B1, [0xC0, 0x0700_0000, 0x400, (*c).r[3]]);
    call(c, MI_CPU_FILL_FAST, 0x020A_05BD, [0xC0, 0x0700_0400, 0x400, (*c).r[3]]);
    call(c, MI_CPU_FILL_FAST, 0x020A_05CB, [0, 0x0500_0000, 0x400, (*c).r[3]]);
    call(c, MI_CPU_FILL_FAST, 0x020A_05D7, [0, 0x0500_0400, 0x400, (*c).r[3]]);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn gfx_setup(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    call(c, G3X_INIT, 0x020A_05EB, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_BANK_FOR_BG, 0x020A_05F1, [1, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_BANK_FOR_OBJ, 0x020A_05F7, [0x20, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_GRAPHICS_MODE, 0x020A_0601, [1, 0, 0, (*c).r[3]]);

    let d0 = (r32(c, REG_DISPCNT_A) & 0xFFFF_E0FF) | 0x0100;
    w32(c, REG_DISPCNT_A, d0);
    let d1 = r32(c, REG_DISPCNT_A) & 0xF8FF_FFFF;
    w32(c, REG_DISPCNT_A, d1);
    let d2 = r32(c, REG_DISPCNT_A) & 0xC7FF_FFFF;
    w32(c, REG_DISPCNT_A, d2);

    w16(c, REG_BG0CNT_A, r16(c, REG_BG0CNT_A) & !0x40);
    w16(c, REG_BG0CNT_A, (r16(c, REG_BG0CNT_A) & 0x43) | 0xA0);
    w16(c, REG_BG0CNT_A, r16(c, REG_BG0CNT_A) & !3);
    w16(c, REG_BG1CNT_A, (r16(c, REG_BG1CNT_A) & !3) | 2);
    w16(c, REG_BG2CNT_A, (r16(c, REG_BG2CNT_A) & !3) | 3);
    w16(c, REG_BG3CNT_A, (r16(c, REG_BG3CNT_A) & !3) | 1);

    w16(c, REG_DISP3DCNT, r16(c, REG_DISP3DCNT) & 0xCFFD);
    w16(c, REG_DISP3DCNT, r16(c, REG_DISP3DCNT) & 0xCFEF);
    w16(c, REG_BLDCNT_A, 0);
    w32(c, REG_SWAP_BUFFERS, 2);

    w32(c, (*c).r[13], 0);
    call(c, GX_SET_CLEAR_COLOR, 0x020A_0695, [0x7FFF, 0, 0x7FFF, 0]);

    w16(c, REG_DISP3DCNT, r16(c, REG_DISP3DCNT) & 0xCFFB);
    w16(c, REG_DISP3DCNT, (r16(c, REG_DISP3DCNT) & 0xCFFF) | 8);
    w32(c, REG_VIEWPORT, 0xBFFF_0000);
    call(c, GX_DISP_ON, 0x020A_06B5, [REG_VIEWPORT, 0xBFFF_0000, (*c).r[2], (*c).r[3]]);
    w32(c, REG_DISPCNT_B, r32(c, REG_DISPCNT_B) | (1 << 16));
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

unsafe extern "C" fn sub_setup(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, GX_SET_BANK_FOR_BG_EXT_PLTT, 0x020A_06FD, [0x80, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_BANK_FOR_SUB_BG, 0x020A_0703, [4, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_BANK_FOR_SUB_BG_EXT_PLTT, 0x020A_070B, [0x100, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GX_SET_BANK_FOR_SUB_OBJ, 0x020A_0711, [8, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GXS_SET_GRAPHICS_MODE, 0x020A_0717, [0, (*c).r[1], (*c).r[2], (*c).r[3]]);

    w32(c, REG_DISPCNT_B, (r32(c, REG_DISPCNT_B) & 0xFFFF_E0FF) | 0x1200);
    w16(c, REG_BG1CNT_B, (r16(c, REG_BG1CNT_B) & 0x43) | 0x208C);
    w16(c, REG_BG1CNT_B, r16(c, REG_BG1CNT_B) & !3);
    w16(c, REG_BG1CNT_B, r16(c, REG_BG1CNT_B) & !0x40);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn movie_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let work = call(c, TASK_CURRENT_WORK, 0x020A_075B, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, OV5_WORK_PTR, work);
    call(c, HW_INIT, 0x020A_0763, [work, OV5_WORK_PTR, (*c).r[2], (*c).r[3]]);
    call(c, VRAM_CLEAR, 0x020A_0767, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GFX_SETUP, 0x020A_076B, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, SUB_SETUP, 0x020A_076F, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, GFX_POST_SETUP, 0x020A_0773, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);

    let w = r32(c, OV5_WORK_PTR);
    w32(c, w.wrapping_add(0x64), 1);
    w32(c, w, 0);
    w32(c, w.wrapping_add(0x08), 0x20);

    let b1 = (r32(c, r32(c, OV5_WORK_PTR).wrapping_add(0x08)) as i32 / 2) as u32;
    call(c, SET_BRIGHT_MAIN, 0x020A_0795, [b1, (*c).r[1], (*c).r[2], (*c).r[3]]);
    let b2 = (r32(c, r32(c, OV5_WORK_PTR).wrapping_add(0x08)) as i32 / 2) as u32;
    call(c, SET_BRIGHT_SUB, 0x020A_07A5, [b2, (*c).r[1], (*c).r[2], (*c).r[3]]);
    call(c, TASK_SET_UPDATE, 0x020A_07AB, [MOVIE_TICK, (*c).r[1], (*c).r[2], (*c).r[3]]);
    w32(c, r32(c, OV5_WORK_PTR).wrapping_add(0x0C), 0);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

unsafe extern "C" fn movie_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = 1;
    ret(c, lr);
}

unsafe extern "C" fn movie_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let mut res = 1u32;
    let state = r32(c, r32(c, OV5_WORK_PTR));
    if state == 0 {
        call(c, MOVIE_SYS_PREPARE, 0x020A_07D7, [state, (*c).r[1], (*c).r[2], (*c).r[3]]);
        let w = r32(c, OV5_WORK_PTR);
        call(c, MOVIE_START, 0x020A_07E5, [1, w.wrapping_add(0x10), OV5_MOVIE_PATH, (*c).r[3]]);
        let w = r32(c, OV5_WORK_PTR);
        w32(c, w, 1);
        w32(c, w.wrapping_add(4), 1);
    } else if state == 1 {
        loop {
            let w = r32(c, OV5_WORK_PTR);
            let bright = r32(c, w.wrapping_add(0x08)) as i32;
            if bright > 0 {
                w32(c, w.wrapping_add(0x08), (bright - 1) as u32);
                let b1 = (r32(c, r32(c, OV5_WORK_PTR).wrapping_add(0x08)) as i32 / 2) as u32;
                call(c, SET_BRIGHT_MAIN, 0x020A_0811, [b1, (*c).r[1], (*c).r[2], (*c).r[3]]);
                let b2 = (r32(c, r32(c, OV5_WORK_PTR).wrapping_add(0x08)) as i32 / 2) as u32;
                call(c, SET_BRIGHT_SUB, 0x020A_081F, [b2, (*c).r[1], (*c).r[2], (*c).r[3]]);
            }
            call(c, VBLANK_WAIT_TICK, 0x020A_0823, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
            let w = r32(c, OV5_WORK_PTR);
            if r32(c, w.wrapping_add(0x70)) != 0 {
                w32(c, w.wrapping_add(0x70), 0);
                let w = r32(c, OV5_WORK_PTR);
                call(c, MOVIE_FINISH, 0x020A_0839, [w.wrapping_add(0x10), (*c).r[1], (*c).r[2], (*c).r[3]]);
                let w = r32(c, OV5_WORK_PTR);
                call(c, MOVIE_STOP, 0x020A_0843, [w.wrapping_add(0x10), (*c).r[1], (*c).r[2], (*c).r[3]]);
                call(c, REQUEST_MODE, 0x020A_084B, [7, 1, (*c).r[2], (*c).r[3]]);
                res = 0;
                break;
            }
            call(c, MOVIE_UPDATE, 0x020A_0855, [w.wrapping_add(0x10), (*c).r[1], (*c).r[2], (*c).r[3]]);
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[0] = res;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

pub const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("ov5_hw_init", HW_INIT, hw_init),
    ("ov5_vram_clear", VRAM_CLEAR, vram_clear),
    ("ov5_gfx_setup", GFX_SETUP, gfx_setup),
    ("ov5_sub_setup", SUB_SETUP, sub_setup),
    ("ov5_movie_init", MOVIE_INIT, movie_init),
    ("ov5_movie_fini", MOVIE_FINI, movie_fini),
    ("ov5_movie_tick", MOVIE_TICK, movie_tick),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ov5_hook_table_has_7_unique_thumb_entries() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate ov5 hook name: {name}");
            assert!(addrs.insert(addr), "duplicate ov5 hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
            assert!((0x020A_0520..0x020A_0864).contains(&(addr & !1)), "addr out of ov5 range: {addr:#x}");
        }
        assert_eq!(ALL.len(), 7);
    }
}
