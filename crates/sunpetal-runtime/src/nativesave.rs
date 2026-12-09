//! Native GameState, save/load packing, display-config applier, and text canvas ctor
//! (`0x0204E620..0x0204F574`, 22 Thumb functions; K-231, step Э8.4, `docs/NATIVE-UI.md`).
//! Installed by `nativeui::install()` under `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

// Global RAM addresses
const SAVE_CARD_STATE: u32 = 0x0207_8614; // +0: status (1=ok, 5=err), +4: lock_id
const GAME_STATE: u32 = 0x0207_861C; // global GameState struct
const GAME_STATE_WORLD: u32 = 0x0207_8638; // GameState + 0x1C (reset by 0x0204E70C)
const GAME_STATE_BASE10: u32 = 0x0207_862C; // GameState + 0x10 (used as base for char slots)
const GAME_STATE_5C: u32 = 0x0207_865C; // +0x14 -> 0x02078670 (u16)
const GAME_STATE_BUF: u32 = 0x0207_8674; // 0x3000-byte area cleared on init
const GAME_STATE_FLAGS: u32 = 0x0207_869C; // +0, +4, +8 (3 bytes), +0xC
const GAME_STATE_A4: u32 = 0x0207_86A4; // 3-byte array cleared with memset
const CHAR_SLOTS_BASE: u32 = 0x0207_86AC; // 16 character save slots, stride 0x1E80
const MAP_ANIM_BACKUP: u32 = 0x0209_8D2C; // backup of map stage animation state
const WORLD_FLAGS_A: u32 = 0x0209_8D9C; // +0x40: u32 (packed as u8)
const WORLD_FLAGS_B: u32 = 0x0209_949C; // +0x18..+0x2C
const WORLD_FLAGS_C: u32 = 0x0209_94BC; // +0x04, +0x05, +0x0F
const SAVE_META: u32 = 0x0209_96B4; // +0: u8 default map, +4: u32, +8: u16
const SAVE_WORK_PTR: u32 = 0x0209_96C0; // GameState + 0x68
const SAVE_VALID_FLAG: u32 = 0x0209_C6B4; // +0x0C: u8 has_packed_save
const SAVE_DEFAULT_BUF: u32 = 0x0209_C6C4; // default save buffer passed to save_set_buffer

const DISP_CFG_TABLE: u32 = 0x0206_5D08; // array of 0xFC-byte display configs
const VTABLE_TEXT_CANVAS: u32 = 0x0206_61FC;
const TEXT_PALETTE_DATA: u32 = 0x0206_6204;

const REG_DISPCNT_A: u32 = 0x0400_0000;
const REG_BG0CNT_A: u32 = 0x0400_0008;
const REG_BG1CNT_A: u32 = 0x0400_000A;
const REG_BG2CNT_A: u32 = 0x0400_000C;
const REG_BG3CNT_A: u32 = 0x0400_000E;
const REG_DISPCNT_B: u32 = 0x0400_1000;
const REG_BG0CNT_B: u32 = 0x0400_1008;
const REG_BG1CNT_B: u32 = 0x0400_100A;
const REG_BG2CNT_B: u32 = 0x0400_100C;
const REG_BG3CNT_B: u32 = 0x0400_100E;

const CHAR_SLOT_STRIDE: u32 = 0x1E80; // 0x7A << 6
const CHAR_SLOT_COUNT: usize = 16;
const SUB_SLOT_OFFSET: u32 = 0x904;
const SUB_SLOT_STRIDE: u32 = 0x714;
const DISP_CFG_STRIDE: u32 = 0xFC;

// Hooked Thumb addresses (0x0204E620..0x0204F574)
const SAVE_CARD_FINISH: u32 = 0x0204_E621;
const GAME_STATE_INIT: u32 = 0x0204_E659;
const GAME_STATE_RESET_WORLD: u32 = 0x0204_E70D;
const GAME_STATE_SET_MAP: u32 = 0x0204_E72D;
const CHAR_SLOT_ALLOC: u32 = 0x0204_E73D;
const CHAR_SLOT_FIND: u32 = 0x0204_E779;
const CHAR_SLOTS_RESET: u32 = 0x0204_E7BD;
const CHAR_SLOT_SAVE: u32 = 0x0204_E7DD;
const CHAR_SLOT_RESTORE: u32 = 0x0204_E8BD;
const MAP_ANIM_SAVE: u32 = 0x0204_EA21;
const MAP_ANIM_RESTORE: u32 = 0x0204_EA51;
const SAVE_PACK_STATE: u32 = 0x0204_EA95;
const SAVE_UNPACK_STATE: u32 = 0x0204_EC7D;
const SAVE_APPLY_LOAD: u32 = 0x0204_EE39;
const SAVE_SET_BUFFER: u32 = 0x0204_EE71;
const GAME_STATE_CTOR_CHARS: u32 = 0x0204_EE8D;
const DISP_CFG_MAIN: u32 = 0x0204_EEA9;
const DISP_CFG_SUB: u32 = 0x0204_F1F9;
const DISP_CFG_BOTH_IDX: u32 = 0x0204_F53D;
const DISP_CFG_MAIN_IDX: u32 = 0x0204_F54D;
const DISP_CFG_SUB_IDX: u32 = 0x0204_F561;
const TEXT_CANVAS_CTOR: u32 = 0x0204_F575;

// External ARM/Thumb callees
const GX_SET_GRAPHICS_MODE: u32 = 0x0200_3488;
const GXS_SET_GRAPHICS_MODE: u32 = 0x0200_34F0;
const GX_SET_BANK_BG: u32 = 0x0200_3690;
const GX_SET_BANK_OBJ: u32 = 0x0200_3920;
const GX_SET_BANK_BG_EXT_PLTT: u32 = 0x0200_3A70;
const GX_SET_BANK_OBJ_EXT_PLTT: u32 = 0x0200_3B70;
const GX_SET_BANK_TEX: u32 = 0x0200_3C1C;
const GX_SET_BANK_TEX_PLTT: u32 = 0x0200_3DF4;
const GX_SET_BANK_CLEAR_IMAGE: u32 = 0x0200_3EDC;
const GX_SET_BANK_ARM7: u32 = 0x0200_4010;
const GX_SET_BANK_LCDC: u32 = 0x0200_40BC;
const GX_SET_BANK_SUB_BG: u32 = 0x0200_40DC;
const GX_SET_BANK_SUB_OBJ: u32 = 0x0200_4184;
const GX_SET_BANK_SUB_BG_EXT_PLTT: u32 = 0x0200_41F4;
const GX_SET_BANK_SUB_OBJ_EXT_PLTT: u32 = 0x0200_4274;
const G2_GET_BG0_SCR_PTR: u32 = 0x0200_4610;
const G2S_GET_BG0_SCR_PTR: u32 = 0x0200_4644;
const G2_GET_BG1_SCR_PTR: u32 = 0x0200_4664;
const G2S_GET_BG1_SCR_PTR: u32 = 0x0200_4698;
const G2_GET_BG2_SCR_PTR: u32 = 0x0200_46B8;
const G2S_GET_BG2_SCR_PTR: u32 = 0x0200_473C;
const G2_GET_BG3_SCR_PTR: u32 = 0x0200_47B0;
const G2S_GET_BG3_SCR_PTR: u32 = 0x0200_4834;
const OS_RELEASE_LOCK_ID: u32 = 0x0200_6A94;
const MI_CPU_FILL: u32 = 0x0200_9448;
const MEMSET: u32 = 0x0200_9568;
const MI_CPU_COPY: u32 = 0x0200_9624;
const CARD_GET_RESULT_CODE: u32 = 0x0200_F7C0;
const CARD_UNLOCK_BACKUP: u32 = 0x0200_F81C;
const VECTOR_CONSTRUCT: u32 = 0x0201_AEF4;
const LOCK_DEC: u32 = 0x0201_C671;
const GET_WORLD_MAP: u32 = 0x0202_4ABD;
const CHAR_CTOR_THUMB: u32 = 0x0202_8695;
const CHAR_RESET_SLOT: u32 = 0x0202_8705;
const CHAR_SET_MOTION: u32 = 0x0202_8BC1;
const CHAR_SET_MOTION_HI: u32 = 0x0202_8BF9;
const CHAR_SET_SUB_MOTION: u32 = 0x0202_8F91;
const STAGE_ANIM_RESTORE: u32 = 0x0202_AEDD;
const HEAP_ALLOC: u32 = 0x0202_BF59;
const CHAR_CANVAS_INIT_BG: u32 = 0x0203_4234;
const CHAR_CANVAS_MAKE_CELL: u32 = 0x0203_42E8;
const GX_LOAD_PLTT_WRAP: u32 = 0x0203_E26C;
const GET_SCRIPT_VARS: u32 = 0x0203_F76D;
const SCRIPT_RESET_STATE: u32 = 0x0204_6FC1;
const SAVE_EXTRA_INIT: u32 = 0x0205_78F9;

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
    crate::call(&mut *c, target);
    (*c).r[0]
}

/// Pure helper: pack a 2D BGxCNT control halfword preserving priority/mosaic bits (`old & 0x43`).
pub fn pack_bg_cnt(old: u16, size: u32, b7: u32, scr_base: u32, char_base: u32, b13: u32, extra: u32) -> u16 {
    let v = (old as u32 & 0x43) | (size << 14) | (b13 << 13) | (scr_base << 8) | (b7 << 7) | (char_base << 2) | extra;
    v as u16
}

/// Pure helper: pack two signed event bytes (`hi = +0x62`, `lo = +0x63`) as `save_pack_state` does.
pub fn pack_event_pair(hi_signed: i8, lo_signed: i8) -> i32 {
    let hi = ((hi_signed as i32 as u32) << 16) >> 8;
    let lo = lo_signed as i32 as u32;
    ((hi | lo) << 16) as i32 >> 16
}

/// `0x0204E620`: CARD backup unlock callback.
unsafe extern "C" fn save_card_finish(c: *mut Cpu) {
    let lr = (*c).r[14];
    w32(c, SAVE_CARD_STATE, 1);
    let lock_id = r32(c, SAVE_CARD_STATE + 4) & 0xFFFF;
    call(c, CARD_UNLOCK_BACKUP, 0x0204_E633, [lock_id, 0, 0, 0]);
    let lock_id2 = r32(c, SAVE_CARD_STATE + 4) & 0xFFFF;
    call(c, OS_RELEASE_LOCK_ID, 0x0204_E63F, [lock_id2, 0, 0, 0]);
    call(c, LOCK_DEC, 0x0204_E643, [0, 0, 0, 0]);
    let res = call(c, CARD_GET_RESULT_CODE, 0x0204_E647, [0, 0, 0, 0]);
    if res != 0 {
        w32(c, SAVE_CARD_STATE, 5);
    }
    ret(c, lr);
}

/// `0x0204E658`: initialize global GameState and save buffers.
unsafe extern "C" fn game_state_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    w32(c, GAME_STATE + 0x10, 0);
    w32(c, GAME_STATE + 0x14, 0);
    w32(c, GAME_STATE + 0x5C, 1);
    w32(c, GAME_STATE + 0x64, GAME_STATE_BUF);
    call(c, GAME_STATE_RESET_WORLD, 0x0204_E671, [GAME_STATE_WORLD, 0, 0, 0]);
    w16(c, GAME_STATE_5C + 0x14, 0x1111);
    w32(c, GAME_STATE + 0x68, SAVE_WORK_PTR);
    w32(c, GAME_STATE + 0x58, 0xFFFF_FFFF);
    w32(c, GAME_STATE + 0x5C, 0);
    w32(c, GAME_STATE + 0x64, GAME_STATE_BUF);
    // MI_CpuFill(val=0, dst=GAME_STATE_BUF, size=0x3000) — r0=0, r1=0x020996C0? No: check args!
    // In ARM: r0=0, r1=0x020996C0, r2=0x3000 -> MI_CpuFill(val=0, dst=0x020996C0, size=0x3000)
    call(c, MI_CPU_FILL, 0x0204_E693, [0, SAVE_WORK_PTR, 0x3000, GAME_STATE_BUF]);
    w32(c, GAME_STATE + 0x7C, 0);
    w32(c, GAME_STATE + 0x6C, 0);
    w32(c, GAME_STATE + 0x70, 0);
    w32(c, GAME_STATE + 0x74, 0);
    w32(c, GAME_STATE + 0x78, 0);
    w32(c, GAME_STATE_FLAGS + 4, 0);
    w32(c, GAME_STATE_FLAGS, 0);
    call(c, MEMSET, 0x0204_E6AF, [GAME_STATE_A4, 0, 3, 0]);
    w32(c, GAME_STATE_FLAGS + 0x0C, 0);
    call(c, CHAR_SLOTS_RESET, 0x0204_E6B9, [0, 0, 0, 0]);
    w8(c, WORLD_FLAGS_C + 4, 0);
    w8(c, WORLD_FLAGS_C + 5, 0);
    w16(c, WORLD_FLAGS_B + 0x26, 0xFFFF);
    w16(c, WORLD_FLAGS_B + 0x28, 0xFFFF);
    w16(c, WORLD_FLAGS_B + 0x2A, 0xFFFF);
    w16(c, WORLD_FLAGS_B + 0x2C, 0xFFFF);
    w8(c, WORLD_FLAGS_C + 0x0F, 0xFF);
    call(c, SAVE_EXTRA_INIT, 0x0204_E6D3, [WORLD_FLAGS_B, WORLD_FLAGS_C, 0xFFFF_FFFF, 0]);
    w32(c, GAME_STATE, 0);
    call(c, SAVE_SET_BUFFER, 0x0204_E6DF, [SAVE_DEFAULT_BUF, 0, 0, 0]);
    ret(c, lr);
}

/// `0x0204E70C`: reset world state fields inside GameState (`0x02078638`).
unsafe extern "C" fn game_state_reset_world(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = (*c).r[0];
    w32(c, p, 1);
    w32(c, p + 0x04, 0);
    w32(c, p + 0x08, 0);
    w32(c, p + 0x0C, 0x2E);
    w32(c, p + 0x10, 0);
    w32(c, p + 0x14, 0);
    w32(c, p + 0x18, 0);
    w32(c, p + 0x20, 1);
    w32(c, p + 0x24, 0);
    w32(c, p + 0x28, 0xFFFF_FFFF);
    ret(c, lr);
}

/// `0x0204E72C`: set pending map id (`+0x1C`) and dirty flag (`+0x3C = 1`).
unsafe extern "C" fn game_state_set_map(c: *mut Cpu) {
    let lr = (*c).r[14];
    let map_id = (*c).r[0];
    w32(c, GAME_STATE + 0x1C, map_id);
    w32(c, GAME_STATE + 0x3C, 1);
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x0204E73C`: find first free character save slot (`[slot + 0x5C] == -1`).
unsafe extern "C" fn char_slot_alloc(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mut base = GAME_STATE_BASE10;
    for i in 0..CHAR_SLOT_COUNT {
        if r32(c, base + 0xDC) == 0xFFFF_FFFF {
            (*c).r[0] = CHAR_SLOTS_BASE.wrapping_add((i as u32).wrapping_mul(CHAR_SLOT_STRIDE));
            ret(c, lr);
            return;
        }
        base = base.wrapping_add(CHAR_SLOT_STRIDE);
        if i + 1 < CHAR_SLOT_COUNT {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[0] = 0;
    ret(c, lr);
}

/// `0x0204E778`: find unused character save slot matching `r0` (`[slot + 0x5C] == id && [slot + 4] == 0`).
unsafe extern "C" fn char_slot_find(c: *mut Cpu) {
    let lr = (*c).r[14];
    let id = (*c).r[0];
    let mut base = GAME_STATE_BASE10;
    for i in 0..CHAR_SLOT_COUNT {
        if r32(c, base + 0xDC) == id && r32(c, base + 0x84) == 0 {
            (*c).r[0] = CHAR_SLOTS_BASE.wrapping_add((i as u32).wrapping_mul(CHAR_SLOT_STRIDE));
            ret(c, lr);
            return;
        }
        base = base.wrapping_add(CHAR_SLOT_STRIDE);
        if i + 1 < CHAR_SLOT_COUNT {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[0] = 0;
    ret(c, lr);
}

/// `0x0204E7BC`: reset all 16 character save slots.
unsafe extern "C" fn char_slots_reset(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mut slot = CHAR_SLOTS_BASE;
    for i in 0..CHAR_SLOT_COUNT {
        call(c, CHAR_RESET_SLOT, 0x0204_E7CD, [slot, 0, 0, 0]);
        slot = slot.wrapping_add(CHAR_SLOT_STRIDE);
        if i + 1 < CHAR_SLOT_COUNT {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x0204E7DC`: save a character's state into a free save slot.
unsafe extern "C" fn char_slot_save(c: *mut Cpu) {
    let lr = (*c).r[14];
    let src = (*c).r[0];
    let dst = call(c, CHAR_SLOT_ALLOC, 0x0204_E7E5, [src, 0, 0, 0]);
    call(c, MI_CPU_COPY, 0x0204_E7F5, [src.wrapping_add(0x18), dst.wrapping_add(0x18), 0x0C, 0]);
    call(c, MI_CPU_COPY, 0x0204_E803, [src.wrapping_add(0x24), dst.wrapping_add(0x24), 0x0C, 0]);
    call(c, MI_CPU_COPY, 0x0204_E811, [src.wrapping_add(0x48), dst.wrapping_add(0x48), 0x0C, 0]);
    w32(c, dst.wrapping_add(0x54), r32(c, src.wrapping_add(0x54)));
    w32(c, dst.wrapping_add(0x58), r32(c, src.wrapping_add(0x58)));
    w32(c, dst.wrapping_add(0x5C), r32(c, src.wrapping_add(0x5C)));
    w32(c, dst.wrapping_add(0x160), r32(c, src.wrapping_add(0x160)));
    w32(c, dst.wrapping_add(0x220), r32(c, src.wrapping_add(0x220)));
    w32(c, dst.wrapping_add(0x164), r32(c, src.wrapping_add(0x164)));
    for i in 0..3u32 {
        let off = SUB_SLOT_OFFSET.wrapping_add(i.wrapping_mul(SUB_SLOT_STRIDE));
        w32(c, dst.wrapping_add(off), r32(c, src.wrapping_add(off)));
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }
    for j in 0..8u32 {
        let off = 0x1E44u32.wrapping_add(j * 4);
        w32(c, dst.wrapping_add(off), r32(c, src.wrapping_add(off)));
    }
    w32(c, dst.wrapping_add(0x220), r32(c, src.wrapping_add(0x220)));
    ret(c, lr);
}

/// `0x0204E8BC`: restore a character's state from a save slot (`r0 = dst`, `r1 = idx or -1`).
unsafe extern "C" fn char_slot_restore(c: *mut Cpu) {
    let lr = (*c).r[14];
    let dst = (*c).r[0];
    let idx = (*c).r[1];
    let slot = if idx != 0xFFFF_FFFF {
        let mut s = CHAR_SLOTS_BASE.wrapping_add(idx.wrapping_mul(CHAR_SLOT_STRIDE));
        let want_id = r32(c, dst.wrapping_add(0x5C));
        if r32(c, s.wrapping_add(0x5C)) != want_id {
            s = call(c, CHAR_SLOT_FIND, 0x0204_E8DF, [want_id, r32(c, s.wrapping_add(0x5C)), 0, 0]);
        }
        if s == 0 {
            ret(c, lr);
            return;
        }
        w32(c, s.wrapping_add(0x04), 1);
        s
    } else {
        let want_id = r32(c, dst.wrapping_add(0x5C));
        call(c, CHAR_SLOT_FIND, 0x0204_E8F3, [want_id, idx, 0, 0])
    };
    call(c, MI_CPU_COPY, 0x0204_E903, [slot.wrapping_add(0x18), dst.wrapping_add(0x18), 0x0C, 0]);
    call(c, MI_CPU_COPY, 0x0204_E911, [slot.wrapping_add(0x24), dst.wrapping_add(0x24), 0x0C, 0]);
    call(c, MI_CPU_COPY, 0x0204_E91F, [slot.wrapping_add(0x48), dst.wrapping_add(0x48), 0x0C, 0]);
    w32(c, dst.wrapping_add(0x54), r32(c, slot.wrapping_add(0x54)));
    w32(c, dst.wrapping_add(0x58), r32(c, slot.wrapping_add(0x58)));
    w32(c, dst.wrapping_add(0x5C), r32(c, slot.wrapping_add(0x5C)));
    w32(c, dst.wrapping_add(0x160), r32(c, slot.wrapping_add(0x160)));
    w32(c, dst.wrapping_add(0x220), r32(c, slot.wrapping_add(0x220)));
    w32(c, dst.wrapping_add(0x164), r32(c, slot.wrapping_add(0x164)));
    for i in 0..3u32 {
        let off = SUB_SLOT_OFFSET.wrapping_add(i.wrapping_mul(SUB_SLOT_STRIDE));
        w32(c, dst.wrapping_add(off), r32(c, slot.wrapping_add(off)));
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }
    for j in 0..8u32 {
        let off = 0x1E44u32.wrapping_add(j * 4);
        w32(c, dst.wrapping_add(off), r32(c, slot.wrapping_add(off)));
    }
    w32(c, dst.wrapping_add(0x220), r32(c, slot.wrapping_add(0x220)));
    let loop_flag = r32(c, dst.wrapping_add(0x220));
    if r32(c, dst.wrapping_add(0x04)) == 0 {
        let motion = r32(c, dst.wrapping_add(0x160));
        if (motion as i32) < 10 {
            call(c, CHAR_SET_MOTION, 0x0204_E9D5, [dst, 0, motion, loop_flag]);
        } else {
            call(c, CHAR_SET_MOTION_HI, 0x0204_E9E1, [dst, 0, motion, loop_flag]);
        }
    } else {
        call(c, CHAR_SET_MOTION, 0x0204_E9EF, [dst, 0, 0, loop_flag]);
    }
    for i in 0..3u32 {
        let sub_id = r32(c, dst.wrapping_add(SUB_SLOT_OFFSET.wrapping_add(i.wrapping_mul(SUB_SLOT_STRIDE))));
        if sub_id != 0xFFFF_FFFF {
            call(c, CHAR_SET_SUB_MOTION, 0x0204_EA05, [dst, i, sub_id, 0]);
        }
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x0204EA20`: save map stage-animation state into `0x02098D2C`.
unsafe extern "C" fn map_anim_save(c: *mut Cpu) {
    let lr = (*c).r[14];
    let src = (*c).r[0];
    w8(c, MAP_ANIM_BACKUP + 0x788, r8(c, src.wrapping_add(0x788)));
    w32(c, MAP_ANIM_BACKUP + 0x78C, r32(c, src.wrapping_add(0x78C)));
    w32(c, MAP_ANIM_BACKUP + 0x790, r32(c, src.wrapping_add(0x790)));
    w32(c, MAP_ANIM_BACKUP + 0xB0, r32(c, src.wrapping_add(0xB0)));
    ret(c, lr);
}

/// `0x0204EA50`: restore map stage-animation state from `0x02098D2C`.
unsafe extern "C" fn map_anim_restore(c: *mut Cpu) {
    let lr = (*c).r[14];
    let dst = (*c).r[0];
    let map_obj = call(c, GET_WORLD_MAP, 0x0204_EA5B, [dst, 0, 0, 0]);
    let sp0 = (*c).r[13];
    let sp_call = sp0.wrapping_sub(4);
    (*c).r[13] = sp_call;
    w32(c, sp_call, r32(c, MAP_ANIM_BACKUP + 0xB0));
    let a1 = r8(c, MAP_ANIM_BACKUP + 0x788);
    let a2 = r32(c, MAP_ANIM_BACKUP + 0x78C);
    let a3 = r32(c, MAP_ANIM_BACKUP + 0x790);
    call(c, STAGE_ANIM_RESTORE, 0x0204_EA73, [map_obj, a1, a2, a3]);
    (*c).r[13] = sp0;
    w8(c, dst.wrapping_add(0x788), r8(c, MAP_ANIM_BACKUP + 0x788));
    w32(c, dst.wrapping_add(0x78C), r32(c, MAP_ANIM_BACKUP + 0x78C));
    w32(c, dst.wrapping_add(0x790), r32(c, MAP_ANIM_BACKUP + 0x790));
    ret(c, lr);
}

/// `0x0204EA94`: pack runtime world/event/char/script state into the save buffer.
unsafe extern "C" fn save_pack_state(c: *mut Cpu) {
    let lr = (*c).r[14];
    let vars_base = call(c, GET_SCRIPT_VARS, 0x0204_EA9D, [0, 0, 0, 0]);
    let save_buf = r32(c, GAME_STATE);
    call(c, MI_CPU_FILL, 0x0204_EAAD, [0, save_buf, 0xC2 << 2, 0]);
    if r32(c, GAME_STATE + 0x40) == 0 {
        let ev_mgr = r32(c, GAME_STATE + 0x10);
        let ev_count = r32(c, ev_mgr.wrapping_add(4)) as i32;
        if ev_count > 0 {
            let mut ev = r32(c, ev_mgr.wrapping_add(8));
            let mut vars_cur = vars_base;
            let dst_flags = r32(c, GAME_STATE).wrapping_add(1);
            for i in 0..ev_count {
                w8(c, dst_flags.wrapping_add(i as u32), r32(c, ev.wrapping_add(0x30)));
                if r32(c, ev.wrapping_add(0x38)) & 0x2000 != 0 {
                    let hi = r8s(c, ev.wrapping_add(0x62)) as i8;
                    let lo = r8s(c, ev.wrapping_add(0x63)) as i8;
                    w32(c, vars_cur.wrapping_add(0x80), pack_event_pair(hi, lo) as u32);
                    vars_cur = vars_cur.wrapping_add(4);
                }
                ev = ev.wrapping_add(0x68);
                if i + 1 < ev_count {
                    crate::nativechar::spend(c, 1);
                }
            }
        }
        // Mark 12 packed char slots as empty (-1 at +0x1B6 + i*0x1C)
        for i in 0..12u32 {
            let buf = r32(c, GAME_STATE);
            w8(c, buf.wrapping_add(i * 0x1C).wrapping_add(0x1B6), 0xFF);
            if i + 1 < 12 {
                crate::nativechar::spend(c, 1);
            }
        }
        // Pack up to 16 active character slots
        let mut out_off = 0u32;
        let mut slot = CHAR_SLOTS_BASE;
        let mut base = GAME_STATE_BASE10;
        for i in 0..CHAR_SLOT_COUNT {
            if r32(c, base.wrapping_add(0xDC)) != 0xFFFF_FFFF {
                let rec = r32(c, GAME_STATE).wrapping_add(0x1A4).wrapping_add(out_off);
                call(c, MI_CPU_COPY, 0x0204_EB4B, [slot.wrapping_add(0x18), rec, 0x0C, 0]);
                call(c, MI_CPU_COPY, 0x0204_EB59, [slot.wrapping_add(0x4C), rec.wrapping_add(0x0C), 4, 0]);
                w8(c, rec.wrapping_add(0x10), r32(c, slot.wrapping_add(0x54)));
                w8(c, rec.wrapping_add(0x11), r32(c, slot.wrapping_add(0x58)));
                w8(c, rec.wrapping_add(0x12), r32(c, slot.wrapping_add(0x5C)));
                w16(c, rec.wrapping_add(0x16), r32(c, slot.wrapping_add(0x160)));
                w8(c, rec.wrapping_add(0x14), r32(c, slot.wrapping_add(0x220)));
                w8(c, rec.wrapping_add(0x13), r32(c, slot.wrapping_add(0x164)));
                w8(c, rec.wrapping_add(0x11), r32(c, slot.wrapping_add(0x58)));
                for j in 0..3u32 {
                    let sub_v = r32(c, slot.wrapping_add(SUB_SLOT_OFFSET.wrapping_add(j.wrapping_mul(SUB_SLOT_STRIDE))));
                    w8(c, rec.wrapping_add(0x18).wrapping_add(j), sub_v);
                    if j + 1 < 3 {
                        crate::nativechar::spend(c, 1);
                    }
                }
                out_off = out_off.wrapping_add(0x1C);
            }
            slot = slot.wrapping_add(CHAR_SLOT_STRIDE);
            base = base.wrapping_add(CHAR_SLOT_STRIDE);
            if i + 1 < CHAR_SLOT_COUNT {
                crate::nativechar::spend(c, 1);
            }
        }
        // Pack world flags at buf + 0x2F4 (0xBD << 2)
        let buf = r32(c, GAME_STATE);
        let wf = buf.wrapping_add(0x2F4);
        w8(c, wf, r8(c, GAME_STATE_BASE10 + 0x0002_0E88));
        w8(c, wf.wrapping_add(1), r32(c, GAME_STATE_BASE10 + 0x0002_0E8C));
        w32(c, wf.wrapping_add(4), r32(c, GAME_STATE_BASE10 + 0x0002_0E90));
        w8(c, wf.wrapping_add(8), r32(c, GAME_STATE_BASE10 + 0x0002_07B0));
        // Pack 64 script vars as u16 at buf + 0x124..0x1A2
        let hdr = r32(c, GAME_STATE).wrapping_add(0x122);
        let mut vptr = vars_base;
        let mut dst_v = hdr;
        for i in 0..0x40u32 {
            w16(c, dst_v.wrapping_add(2), r32(c, vptr));
            dst_v = dst_v.wrapping_add(2);
            vptr = vptr.wrapping_add(4);
            if i + 1 < 0x40 {
                crate::nativechar::spend(c, 1);
            }
        }
        w8(c, hdr, r32(c, GAME_STATE_BASE10 + 0x0C));
        w8(c, hdr.wrapping_add(1), r32(c, GAME_STATE_BASE10 + 0x18));
        w8(c, SAVE_VALID_FLAG + 0x0C, 1);
        let buf2 = r32(c, GAME_STATE);
        w16(c, buf2.wrapping_add(0x300), r16s(c, GAME_STATE_BASE10 + 0x0002_0E9C) as u32);
        for i in 0..3u32 {
            let v = r16s(c, GAME_STATE_BASE10 + 0x0002_0E96 + i * 2) as u32;
            let b = r32(c, GAME_STATE);
            w16(c, b.wrapping_add(0x302 + i * 2), v);
            if i + 1 < 3 {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    w16(c, SAVE_META + 8, r16(c, GAME_STATE_BASE10 + 0x44));
    w32(c, SAVE_META + 4, r32(c, GAME_STATE_BASE10 + 0x7C));
    ret(c, lr);
}

/// `0x0204EC7C`: unpack save buffer into runtime world/event/char/script state.
unsafe extern "C" fn save_unpack_state(c: *mut Cpu) {
    let lr = (*c).r[14];
    let ev_mgr = r32(c, GAME_STATE + 0x10);
    if ev_mgr != 0 {
        let ev_count = r32(c, ev_mgr.wrapping_add(4)) as i32;
        if ev_count > 0 {
            let mut ev = r32(c, ev_mgr.wrapping_add(8));
            let src_flags = r32(c, GAME_STATE).wrapping_add(1);
            for i in 0..ev_count {
                w32(c, ev.wrapping_add(0x30), r8(c, src_flags.wrapping_add(i as u32)));
                ev = ev.wrapping_add(0x68);
                let cur_count = r32(c, ev_mgr.wrapping_add(4)) as i32;
                if i + 1 < cur_count {
                    crate::nativechar::spend(c, 1);
                }
            }
        }
        // Unpack up to 11 packed char slots
        let mut slot = CHAR_SLOTS_BASE;
        let mut rec_off = 0u32;
        for i in 0..11u32 {
            let buf = r32(c, GAME_STATE);
            if r8s(c, buf.wrapping_add(rec_off).wrapping_add(0x1B6)) != -1 {
                let rec = buf.wrapping_add(0x1A4).wrapping_add(rec_off);
                call(c, MI_CPU_COPY, 0x0204_ECDF, [rec, slot.wrapping_add(0x18), 0x0C, 0]);
                call(c, MI_CPU_COPY, 0x0204_ECED, [rec.wrapping_add(0x0C), slot.wrapping_add(0x4C), 4, 0]);
                w32(c, slot.wrapping_add(0x54), r8(c, rec.wrapping_add(0x10)));
                w32(c, slot.wrapping_add(0x58), r8(c, rec.wrapping_add(0x11)));
                w32(c, slot.wrapping_add(0x5C), r8s(c, rec.wrapping_add(0x12)) as u32);
                w32(c, slot.wrapping_add(0x160), r16s(c, rec.wrapping_add(0x16)) as u32);
                w32(c, slot.wrapping_add(0x220), r8(c, rec.wrapping_add(0x14)));
                w32(c, slot.wrapping_add(0x164), r8(c, rec.wrapping_add(0x13)));
                w32(c, slot.wrapping_add(0x58), r8(c, rec.wrapping_add(0x11)));
                for j in 0..3u32 {
                    let sub_v = r8s(c, rec.wrapping_add(0x18).wrapping_add(j)) as u32;
                    w32(c, slot.wrapping_add(SUB_SLOT_OFFSET.wrapping_add(j.wrapping_mul(SUB_SLOT_STRIDE))), sub_v);
                    if j + 1 < 3 {
                        crate::nativechar::spend(c, 1);
                    }
                }
                slot = slot.wrapping_add(CHAR_SLOT_STRIDE);
            }
            rec_off = rec_off.wrapping_add(0x1C);
            if i + 1 < 11 {
                crate::nativechar::spend(c, 1);
            }
        }
        // Unpack world flags from buf + 0x2F4
        let wf = r32(c, GAME_STATE).wrapping_add(0x2F4);
        w8(c, WORLD_FLAGS_B + 0x18, r8(c, wf));
        w32(c, WORLD_FLAGS_B + 0x1C, r8(c, wf.wrapping_add(1)));
        w32(c, WORLD_FLAGS_B + 0x20, r32(c, wf.wrapping_add(4)));
        w32(c, WORLD_FLAGS_A + 0x40, r8(c, wf.wrapping_add(8)));
        // Unpack 64 script vars
        let vars_base = call(c, GET_SCRIPT_VARS, 0x0204_ED65, [0, 0, 0, 0]);
        let mut src_v = r32(c, GAME_STATE).wrapping_add(0x122);
        let mut dst_v = vars_base;
        for i in 0..0x40u32 {
            w32(c, dst_v, r16s(c, src_v.wrapping_add(2)) as u32);
            src_v = src_v.wrapping_add(2);
            dst_v = dst_v.wrapping_add(4);
            if i + 1 < 0x40 {
                crate::nativechar::spend(c, 1);
            }
        }
        // Restore packed event pairs for events with flag 0x2000
        let ev_mgr2 = r32(c, GAME_STATE + 0x10);
        let ev_count2 = r32(c, ev_mgr.wrapping_add(4)) as i32;
        if ev_count2 > 0 {
            let mut ev = r32(c, ev_mgr2.wrapping_add(8));
            let mut vcur = vars_base;
            let mut idx = 0i32;
            loop {
                if r32(c, ev.wrapping_add(0x38)) & 0x2000 != 0 {
                    let word = r32(c, vcur.wrapping_add(0x80)) & 0xFFFF;
                    w8(c, ev.wrapping_add(0x62), ((word as i32) >> 8) as u32);
                    w8(c, ev.wrapping_add(0x63), r32(c, vcur.wrapping_add(0x80)));
                    vcur = vcur.wrapping_add(4);
                }
                idx += 1;
                ev = ev.wrapping_add(0x68);
                let lim = r32(c, ev_mgr.wrapping_add(4)) as i32;
                if idx < lim {
                    crate::nativechar::spend(c, 1);
                } else {
                    break;
                }
            }
        }
    }
    let buf = r32(c, GAME_STATE);
    let hdr = buf.wrapping_add(0x122);
    w32(c, GAME_STATE + 0x1C, r8(c, hdr));
    w32(c, GAME_STATE + 0x28, r8(c, hdr.wrapping_add(1)));
    w16(c, WORLD_FLAGS_B + 0x2C, r16s(c, buf.wrapping_add(0x300)) as u32);
    for i in 0..3u32 {
        let v = r16s(c, buf.wrapping_add(0x302 + i * 2)) as u32;
        w16(c, GAME_STATE_BASE10 + 0x0002_0E96 + i * 2, v);
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }
    w32(c, GAME_STATE_FLAGS + 0x0C, r32(c, SAVE_META + 4));
    ret(c, lr);
}

/// `0x0204EE38`: reset script state and apply loaded save (or default map).
unsafe extern "C" fn save_apply_load(c: *mut Cpu) {
    let lr = (*c).r[14];
    call(c, SCRIPT_RESET_STATE, 0x0204_EE3F, [0, 0, 0, 0]);
    if r8(c, SAVE_VALID_FLAG + 0x0C) != 0 {
        call(c, SAVE_UNPACK_STATE, 0x0204_EE4B, [0, 0, 0, 0]);
        let map_id = r32(c, GAME_STATE + 0x1C);
        call(c, GAME_STATE_SET_MAP, 0x0204_EE53, [map_id, 0, 0, 0]);
        w32(c, GAME_STATE + 0x4C, 1);
    } else {
        let def_map = r8(c, SAVE_META);
        call(c, GAME_STATE_SET_MAP, 0x0204_EE63, [def_map, 0, 0, 0]);
    }
    ret(c, lr);
}

/// `0x0204EE70`: set save buffer pointer and copy metadata halfword.
unsafe extern "C" fn save_set_buffer(c: *mut Cpu) {
    let lr = (*c).r[14];
    let buf = (*c).r[0];
    w32(c, GAME_STATE, buf);
    w16(c, GAME_STATE_5C + 0x14, r16(c, SAVE_META + 8));
    ret(c, lr);
}

/// `0x0204EE8C`: construct 17 character slots inside `GameState` (`r0 + 0x80`).
unsafe extern "C" fn game_state_ctor_chars(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    call(c, VECTOR_CONSTRUCT, 0x0204_EE9F, [this.wrapping_add(0x80), 0x11, CHAR_SLOT_STRIDE, CHAR_CTOR_THUMB]);
    (*c).r[0] = this;
    ret(c, lr);
}

/// `0x0204EEA8`: apply Main 2D display & VRAM bank configuration struct (`r0`).
unsafe extern "C" fn disp_cfg_main(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cfg = (*c).r[0];
    call(c, GX_SET_BANK_LCDC, 0x0204_EEB5, [r32(c, cfg), 0, 0, 0]);
    call(c, GX_SET_BANK_ARM7, 0x0204_EEBB, [r32(c, cfg + 0x04), 0, 0, 0]);
    call(c, GX_SET_BANK_BG, 0x0204_EEC1, [r32(c, cfg + 0x08), 0, 0, 0]);
    call(c, GX_SET_BANK_OBJ, 0x0204_EEC7, [r32(c, cfg + 0x0C), 0, 0, 0]);
    call(c, GX_SET_BANK_BG_EXT_PLTT, 0x0204_EECD, [r32(c, cfg + 0x10), 0, 0, 0]);
    call(c, GX_SET_BANK_OBJ_EXT_PLTT, 0x0204_EED3, [r32(c, cfg + 0x14), 0, 0, 0]);
    call(c, GX_SET_BANK_TEX, 0x0204_EED9, [r32(c, cfg + 0x28), 0, 0, 0]);
    call(c, GX_SET_BANK_TEX_PLTT, 0x0204_EEDF, [r32(c, cfg + 0x2C), 0, 0, 0]);
    call(c, GX_SET_BANK_CLEAR_IMAGE, 0x0204_EEE5, [r32(c, cfg + 0x30), 0, 0, 0]);
    call(c, GX_SET_GRAPHICS_MODE, 0x0204_EEEF, [r32(c, cfg + 0x34), r32(c, cfg + 0x38), r32(c, cfg + 0x3C), 0]);
    let d0 = r32(c, REG_DISPCNT_A);
    w32(c, REG_DISPCNT_A, (d0 & 0xC7FF_FFFF) | (r32(c, cfg + 0x40) << 27));
    let d1 = r32(c, REG_DISPCNT_A);
    w32(c, REG_DISPCNT_A, (d1 & 0xF8FF_FFFF) | (r32(c, cfg + 0x44) << 24));

    let dispcnt = r32(c, REG_DISPCNT_A);
    let bg_mode = dispcnt & 7;
    if (dispcnt & 8) == 0 && bg_mode != 6 {
        let old = r16(c, REG_BG0CNT_A) as u16;
        let v = pack_bg_cnt(old, r32(c, cfg + 0x4C), r32(c, cfg + 0x50), r32(c, cfg + 0x54), r32(c, cfg + 0x58), r32(c, cfg + 0x5C), 0);
        w16(c, REG_BG0CNT_A, v as u32);
    }
    if bg_mode != 6 {
        let old = r16(c, REG_BG1CNT_A) as u16;
        let v = pack_bg_cnt(old, r32(c, cfg + 0x60), r32(c, cfg + 0x64), r32(c, cfg + 0x68), r32(c, cfg + 0x6C), r32(c, cfg + 0x70), 0);
        w16(c, REG_BG1CNT_A, v as u32);
    }
    match bg_mode {
        0 | 1 | 3 => {
            let old = r16(c, REG_BG2CNT_A) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0x74), r32(c, cfg + 0x78), r32(c, cfg + 0x7C), r32(c, cfg + 0x80), 0, 0);
            w16(c, REG_BG2CNT_A, v as u32);
        }
        2 | 4 => {
            let old = r16(c, REG_BG2CNT_A) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0x74), 0, r32(c, cfg + 0x7C), r32(c, cfg + 0x80), r32(c, cfg + 0x78), 0);
            w16(c, REG_BG2CNT_A, v as u32);
        }
        5 => {
            let old = r16(c, REG_BG2CNT_A) as u16;
            match r32(c, cfg + 0x74) {
                0 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0x78), 0, r32(c, cfg + 0x80), r32(c, cfg + 0x84), r32(c, cfg + 0x7C), 0);
                    w16(c, REG_BG2CNT_A, v as u32);
                }
                1 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0x78), 0, r32(c, cfg + 0x80), 0, r32(c, cfg + 0x7C), 0x80);
                    w16(c, REG_BG2CNT_A, v as u32);
                }
                2 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0x78), 0, r32(c, cfg + 0x80), 0, r32(c, cfg + 0x7C), 0x84);
                    w16(c, REG_BG2CNT_A, v as u32);
                }
                _ => {}
            }
        }
        6 => {
            let old = r16(c, REG_BG2CNT_A) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0x74), 0, 0, 0, r32(c, cfg + 0x78), 0);
            w16(c, REG_BG2CNT_A, v as u32);
        }
        _ => {}
    }
    match bg_mode {
        0 => {
            let old = r16(c, REG_BG3CNT_A) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0x88), r32(c, cfg + 0x8C), r32(c, cfg + 0x90), r32(c, cfg + 0x94), 0, 0);
            w16(c, REG_BG3CNT_A, v as u32);
        }
        1 | 2 => {
            let old = r16(c, REG_BG3CNT_A) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0x88), 0, r32(c, cfg + 0x90), r32(c, cfg + 0x94), r32(c, cfg + 0x8C), 0);
            w16(c, REG_BG3CNT_A, v as u32);
        }
        3..=5 => {
            let old = r16(c, REG_BG3CNT_A) as u16;
            match r32(c, cfg + 0x88) {
                0 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0x8C), 0, r32(c, cfg + 0x94), r32(c, cfg + 0x98), r32(c, cfg + 0x90), 0);
                    w16(c, REG_BG3CNT_A, v as u32);
                }
                1 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0x8C), 0, r32(c, cfg + 0x94), 0, r32(c, cfg + 0x90), 0x80);
                    w16(c, REG_BG3CNT_A, v as u32);
                }
                2 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0x8C), 0, r32(c, cfg + 0x94), 0, r32(c, cfg + 0x90), 0x84);
                    w16(c, REG_BG3CNT_A, v as u32);
                }
                _ => {}
            }
        }
        _ => {}
    }
    let d2 = r32(c, REG_DISPCNT_A);
    w32(c, REG_DISPCNT_A, (d2 & 0xFFCF_FFEF) | r32(c, cfg + 0xEC));
    ret(c, lr);
}

/// `0x0204F1F8`: apply Sub 2D display & VRAM bank configuration struct (`r0`).
unsafe extern "C" fn disp_cfg_sub(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cfg = (*c).r[0];
    call(c, GX_SET_BANK_SUB_BG, 0x0204_F205, [r32(c, cfg + 0x18), 0, 0, 0]);
    call(c, GX_SET_BANK_SUB_OBJ, 0x0204_F20B, [r32(c, cfg + 0x1C), 0, 0, 0]);
    call(c, GX_SET_BANK_SUB_BG_EXT_PLTT, 0x0204_F211, [r32(c, cfg + 0x20), 0, 0, 0]);
    call(c, GX_SET_BANK_SUB_OBJ_EXT_PLTT, 0x0204_F217, [r32(c, cfg + 0x24), 0, 0, 0]);
    call(c, GXS_SET_GRAPHICS_MODE, 0x0204_F21D, [r32(c, cfg + 0x48), 0, 0, 0]);

    let dispcnt = r32(c, REG_DISPCNT_B);
    let bg_mode = dispcnt & 7;
    if bg_mode != 6 {
        let old0 = r16(c, REG_BG0CNT_B) as u16;
        let v0 = pack_bg_cnt(old0, r32(c, cfg + 0x9C), r32(c, cfg + 0xA0), r32(c, cfg + 0xA4), r32(c, cfg + 0xA8), r32(c, cfg + 0xAC), 0);
        w16(c, REG_BG0CNT_B, v0 as u32);

        let old1 = r16(c, REG_BG1CNT_B) as u16;
        let v1 = pack_bg_cnt(old1, r32(c, cfg + 0xB0), r32(c, cfg + 0xB4), r32(c, cfg + 0xB8), r32(c, cfg + 0xBC), r32(c, cfg + 0xC0), 0);
        w16(c, REG_BG1CNT_B, v1 as u32);
    }
    match bg_mode {
        0 | 1 | 3 => {
            let old = r16(c, REG_BG2CNT_B) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0xC4), r32(c, cfg + 0xC8), r32(c, cfg + 0xCC), r32(c, cfg + 0xD0), 0, 0);
            w16(c, REG_BG2CNT_B, v as u32);
        }
        2 | 4 => {
            let old = r16(c, REG_BG2CNT_B) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0xC4), 0, r32(c, cfg + 0xCC), r32(c, cfg + 0xD0), r32(c, cfg + 0xC8), 0);
            w16(c, REG_BG2CNT_B, v as u32);
        }
        5 => {
            let old = r16(c, REG_BG2CNT_B) as u16;
            match r32(c, cfg + 0xC4) {
                0 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0xC8), 0, r32(c, cfg + 0xD0), r32(c, cfg + 0xD4), r32(c, cfg + 0xCC), 0);
                    w16(c, REG_BG2CNT_B, v as u32);
                }
                1 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0xC8), 0, r32(c, cfg + 0xD0), 0, r32(c, cfg + 0xCC), 0x80);
                    w16(c, REG_BG2CNT_B, v as u32);
                }
                2 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0xC8), 0, r32(c, cfg + 0xD0), 0, r32(c, cfg + 0xCC), 0x84);
                    w16(c, REG_BG2CNT_B, v as u32);
                }
                _ => {}
            }
        }
        _ => {}
    }
    match bg_mode {
        0 => {
            let old = r16(c, REG_BG3CNT_B) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0xD8), r32(c, cfg + 0xDC), r32(c, cfg + 0xE0), r32(c, cfg + 0xE4), 0, 0);
            w16(c, REG_BG3CNT_B, v as u32);
        }
        1 | 2 => {
            let old = r16(c, REG_BG3CNT_B) as u16;
            let v = pack_bg_cnt(old, r32(c, cfg + 0xD8), 0, r32(c, cfg + 0xE0), r32(c, cfg + 0xE4), r32(c, cfg + 0xDC), 0);
            w16(c, REG_BG3CNT_B, v as u32);
        }
        3..=5 => {
            let old = r16(c, REG_BG3CNT_B) as u16;
            match r32(c, cfg + 0xD8) {
                0 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0xDC), 0, r32(c, cfg + 0xE4), r32(c, cfg + 0xE8), r32(c, cfg + 0xE0), 0);
                    w16(c, REG_BG3CNT_B, v as u32);
                }
                1 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0xDC), 0, r32(c, cfg + 0xE4), 0, r32(c, cfg + 0xE0), 0x80);
                    w16(c, REG_BG3CNT_B, v as u32);
                }
                2 => {
                    let v = pack_bg_cnt(old, r32(c, cfg + 0xDC), 0, r32(c, cfg + 0xE4), 0, r32(c, cfg + 0xE0), 0x84);
                    w16(c, REG_BG3CNT_B, v as u32);
                }
                _ => {}
            }
        }
        _ => {}
    }
    let d1 = r32(c, REG_DISPCNT_B);
    w32(c, REG_DISPCNT_B, (d1 & 0xFFCF_FFEF) | r32(c, cfg + 0xF0));
    ret(c, lr);
}

/// `0x0204F53C`: apply both Main and Sub display configs by table index `r0`.
unsafe extern "C" fn disp_cfg_both_idx(c: *mut Cpu) {
    let lr = (*c).r[14];
    let idx = (*c).r[0];
    call(c, DISP_CFG_MAIN_IDX, 0x0204_F545, [idx, 0, 0, 0]);
    call(c, DISP_CFG_SUB_IDX, 0x0204_F54B, [idx, 0, 0, 0]);
    ret(c, lr);
}

/// `0x0204F54C`: tail-call `disp_cfg_main(DISP_CFG_TABLE + idx * 0xFC)`.
unsafe extern "C" fn disp_cfg_main_idx(c: *mut Cpu) {
    let idx = (*c).r[0];
    (*c).r[0] = DISP_CFG_TABLE.wrapping_add(idx.wrapping_mul(DISP_CFG_STRIDE));
    crate::call(&mut *c, DISP_CFG_MAIN);
}

/// `0x0204F560`: tail-call `disp_cfg_sub(DISP_CFG_TABLE + idx * 0xFC)`.
unsafe extern "C" fn disp_cfg_sub_idx(c: *mut Cpu) {
    let idx = (*c).r[0];
    (*c).r[0] = DISP_CFG_TABLE.wrapping_add(idx.wrapping_mul(DISP_CFG_STRIDE));
    crate::call(&mut *c, DISP_CFG_SUB);
}

/// `0x0204F574`: construct a 2D text canvas object (`vtable 0x020661FC`) from descriptor `r1`.
unsafe extern "C" fn text_canvas_ctor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let this = (*c).r[0];
    let desc = (*c).r[1];
    w32(c, this, VTABLE_TEXT_CANVAS);
    let bg = r32(c, desc);
    w32(c, this + 0x34, bg);
    let bg_info: Option<(u32, u32, u32)> = match bg {
        0 => Some((G2_GET_BG0_SCR_PTR, 0x0204_F5A9, 0x04)),
        1 => Some((G2_GET_BG1_SCR_PTR, 0x0204_F5B5, 0x05)),
        2 => Some((G2_GET_BG2_SCR_PTR, 0x0204_F5C1, 0x06)),
        3 => Some((G2_GET_BG3_SCR_PTR, 0x0204_F5CD, 0x07)),
        4 => Some((G2S_GET_BG0_SCR_PTR, 0x0204_F5D9, 0x14)),
        5 => Some((G2S_GET_BG1_SCR_PTR, 0x0204_F5E5, 0x15)),
        6 => Some((G2S_GET_BG2_SCR_PTR, 0x0204_F5F1, 0x16)),
        7 => Some((G2S_GET_BG3_SCR_PTR, 0x0204_F5FD, 0x17)),
        _ => None,
    };
    if let Some((getter, ret_a, id)) = bg_info {
        let scr_ptr = call(c, getter, ret_a, [0, 0, 0, 0]);
        w32(c, this + 0x38, scr_ptr);
        w32(c, this + 0x3C, id);
    }
    let w_tiles = r32(c, desc + 0x0C);
    let h_tiles = r32(c, desc + 0x10);
    w32(c, this + 0x40, w_tiles);
    w32(c, this + 0x44, h_tiles);
    let buf_size = w_tiles.wrapping_mul(h_tiles) << 5;
    w32(c, this + 0x20, buf_size);
    let buf = call(c, HEAP_ALLOC, 0x0204_F619, [buf_size, 4, 0, 0]);
    w32(c, this + 0x1C, buf);
    let sz = r32(c, this + 0x20);
    call(c, MEMSET, 0x0204_F623, [buf, 0, sz, 0]);

    let sp0 = (*c).r[13];
    let sp_call = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp_call;
    w32(c, sp_call, r32(c, desc + 0x08));
    w32(c, sp_call + 4, r32(c, desc + 0x1C));
    w32(c, sp_call + 8, r32(c, desc + 0x14));
    w32(c, sp_call + 0x0C, r32(c, desc + 0x18));
    call(c, CHAR_CANVAS_MAKE_CELL, 0x0204_F63F, [r32(c, this + 0x38), r32(c, this + 0x40), r32(c, this + 0x44), r32(c, desc + 0x04)]);
    w32(c, sp_call, 4);
    call(c, CHAR_CANVAS_INIT_BG, 0x0204_F64F, [this.wrapping_add(4), r32(c, this + 0x1C), r32(c, this + 0x40), r32(c, this + 0x44)]);
    (*c).r[13] = sp0;

    let pltt_off = r32(c, desc + 0x18) << 5;
    if r32(c, this + 0x34) <= 3 {
        call(c, GX_LOAD_PLTT_WRAP, 0x0204_F663, [0x0F, pltt_off, TEXT_PALETTE_DATA, 0x20]);
    } else {
        call(c, GX_LOAD_PLTT_WRAP, 0x0204_F673, [0x1F, pltt_off, TEXT_PALETTE_DATA, 0x20]);
    }
    w16(c, this + 0x24, 2);
    w16(c, this + 0x26, 2);
    w32(c, this + 0x28, 1);
    w16(c, this + 0x2C, 0);
    w16(c, this + 0x2E, 0);
    w32(c, this + 0x30, 0);
    (*c).r[0] = this;
    ret(c, lr);
}

pub(crate) const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("save_card_finish", SAVE_CARD_FINISH, save_card_finish),
    ("game_state_init", GAME_STATE_INIT, game_state_init),
    ("game_state_reset_world", GAME_STATE_RESET_WORLD, game_state_reset_world),
    ("game_state_set_map", GAME_STATE_SET_MAP, game_state_set_map),
    ("char_slot_alloc", CHAR_SLOT_ALLOC, char_slot_alloc),
    ("char_slot_find", CHAR_SLOT_FIND, char_slot_find),
    ("char_slots_reset", CHAR_SLOTS_RESET, char_slots_reset),
    ("char_slot_save", CHAR_SLOT_SAVE, char_slot_save),
    ("char_slot_restore", CHAR_SLOT_RESTORE, char_slot_restore),
    ("map_anim_save", MAP_ANIM_SAVE, map_anim_save),
    ("map_anim_restore", MAP_ANIM_RESTORE, map_anim_restore),
    ("save_pack_state", SAVE_PACK_STATE, save_pack_state),
    ("save_unpack_state", SAVE_UNPACK_STATE, save_unpack_state),
    ("save_apply_load", SAVE_APPLY_LOAD, save_apply_load),
    ("save_set_buffer", SAVE_SET_BUFFER, save_set_buffer),
    ("game_state_ctor_chars", GAME_STATE_CTOR_CHARS, game_state_ctor_chars),
    ("disp_cfg_main", DISP_CFG_MAIN, disp_cfg_main),
    ("disp_cfg_sub", DISP_CFG_SUB, disp_cfg_sub),
    ("disp_cfg_both_idx", DISP_CFG_BOTH_IDX, disp_cfg_both_idx),
    ("disp_cfg_main_idx", DISP_CFG_MAIN_IDX, disp_cfg_main_idx),
    ("disp_cfg_sub_idx", DISP_CFG_SUB_IDX, disp_cfg_sub_idx),
    ("text_canvas_ctor", TEXT_CANVAS_CTOR, text_canvas_ctor),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_bg_cnt_preserves_priority_and_mosaic() {
        assert_eq!(pack_bg_cnt(0xFFFF, 1, 1, 2, 3, 1, 0), 0x62CF);
        assert_eq!(pack_bg_cnt(0x0043, 0, 0, 0, 0, 0, 0x84), 0x00C7);
    }

    #[test]
    fn pack_event_pair_matches_arm_shift_semantics() {
        assert_eq!(pack_event_pair(1, 2), 0x0102);
        assert_eq!(pack_event_pair(-1, 5), -251); // 0xFF05 sign-extended
        assert_eq!(pack_event_pair(0, -1), -1); // 0x00FF | 0xFFFF_FFFF -> -1
    }
}
