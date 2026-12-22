//! Native script handlers for world/flow/fade/portrait/elevator and small effect spawners (K-231, step Э5.7,
//! `docs/NATIVE-SCRIPT-CMDS.md`). Behind `SUNPETAL_NATIVE_FX=1` (also included under the `SUNPETAL_NATIVE=1`
//! umbrella; a comma-separated key list selects a subset for bisection).
use crate::abi::Cpu;
use crate::services::{mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

const SCAM_S: u32 = 0x0207_58EC; // script state block 0 (+0x02..+0x7C)
const SCAM_T: u32 = 0x0207_596C; // script state block 1 (+0x1C cmd ptr, +0x78 fade flag, …)
const SCAM_M: u32 = 0x0207_59EC; // script state block 2 (+0x1C voice/name, +0x34 portrait visible, …)
const SCAM_Q: u32 = 0x0207_5A6C; // +0x18..+0x20 map entry pos
const SCAM_CYC: u32 = 0x0206_577C; // wait/mode word
const FADE_SPEED: u32 = 0x0207_85E0; // u16 fade duration
const FADE_VAL: u32 = 0x0207_8591; // u8 fade step scale
const KATH_STATE: u32 = 0x0207_862C; // +0x48 / +0x4C Katharine state
const FACE_OBJ: u32 = 0x0207_5BD0; // portrait object (vtable at [FACE_OBJ])
const FACE_NAMES: u32 = 0x0206_57D4; // 8-byte entries of speaker names indexed by char id
const FACE_ID: u32 = 0x0207_40A4; // current speaker id

const CHECK_MAP: u32 = 0x0202_5D89; // Thumb map change check
const FACE_PATH: u32 = 0x0202_4631; // Thumb format portrait path into buffer
const FACE_SIDE: u32 = 0x0205_641D; // Thumb set portrait side (0/1)
const NAME_CLEAR: u32 = 0x0204_DC35; // Thumb clear speaker name box
const NAME_SET: u32 = 0x0204_DC6D; // Thumb set speaker name
const GX_BRIGHTNESS: u32 = 0x0200_350C; // ARM master brightness setter (0x0400006C)
const OBJ_ALLOC: u32 = 0x0202_BFA5; // Thumb heap alloc
const OBJ_FREE: u32 = 0x0202_BFB5; // Thumb heap free
const BASE_CTOR: u32 = 0x0205_0A11; // Thumb effect base ctor
const BASE_DTOR: u32 = 0x0205_0A29; // Thumb effect base dtor
const GET_MAP_INFO: u32 = 0x0202_4AD1; // Thumb current map info getter

const CMD_CHANGEMAP: u32 = 0x0204_8669;
const CMD_CALLKATHARINE: u32 = 0x0204_8E1D;
const CMD_SETFACE2: u32 = 0x0204_9179;
const CMD_FADE_OUT: u32 = 0x0204_9BB1;
const CMD_ELEVATOR: u32 = 0x0204_9E3D;
const CMD_EXPLODE: u32 = 0x0204_9F55;
const CMD_PAPER: u32 = 0x0204_A015;
const CMD_EYEBEAM: u32 = 0x0204_A0C9;
const CMD_EXPLODE2: u32 = 0x0204_A135;
const CMD_RADIATE: u32 = 0x0204_A1E5;
const CMD_CHANGEMAP2: u32 = 0x0204_A269;
const CMD_RING: u32 = 0x0204_A2B1;
const CMD_GOTTU: u32 = 0x0204_A329;
const CMD_F_S_R: u32 = 0x0204_A3B5;
const CMD_DEATHBALL: u32 = 0x0204_A401;
const CMD_SMOKE: u32 = 0x0204_A4A1;
const CMD_LIGHTER: u32 = 0x0204_A5B1;
const CMD_EXPLODE3: u32 = 0x0204_A6F1;
const CMD_EXPLODE4: u32 = 0x0204_A76D;
const CMD_SPLASH: u32 = 0x0204_A895;
const CMD_SR_START: u32 = 0x0204_A96D;
const CMD_SR_OPEN: u32 = 0x0204_A9D1;
const CMD_SR_CLOSE: u32 = 0x0204_AA2D;
const CMD_ED_TEXT_START: u32 = 0x0204_AA69;
const CMD_ED_TEXT_OPEN: u32 = 0x0204_AAE5;
const CMD_ED_TEXT_CLOSE: u32 = 0x0204_ABE9;

const FIND_CHAR: u32 = 0x0202_45B1;
const MODEL_NODE: u32 = 0x0201_F3ED;
const ED_DMA_FILL: u32 = 0x0200_51CC; // ARM NitroSDK MI_DmaFill32 / palette setup
const ED_TEXT_CLEAR: u32 = 0x0202_13F9;
const ED_TEXT_RESET: u32 = 0x0202_143D;
const ED_TEXT_DRAW: u32 = 0x0202_2389;
const ED_TEXT_STATE: u32 = 0x0202_CA51;
const ED_OBJ_INIT: u32 = 0x0205_911D;
const ED_OBJ_OPEN: u32 = 0x0205_914D;
const ED_OBJ_CLOSE: u32 = 0x0205_9919;

#[inline]
unsafe fn ret(c: *mut Cpu, lr: u32) {
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
}

unsafe fn cmd_ptr(c: *mut Cpu) -> u32 {
    mem_read32(c, SCAM_T + 0x1C)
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

/// Decodes the script fade type parameter (`CHANGEMAP` `[+0x1C]`, `FADE_OUT` `[+8]`) into
/// `(mode_byte -> SCAM_S+9, optional_color_u16 -> SCAM_S+0xA)` matching ARM signed `/2` and `%2`.
pub fn fade_mode(v: i32) -> (u8, Option<u16>) {
    let q = v / 2;
    let r = v % 2;
    if v < 4 {
        let color = match q {
            0 => Some(0),
            1 => Some(0x7FFF),
            _ => None,
        };
        (r as u8, color)
    } else {
        (q as u8, Some(if r == 0 { 0 } else { 0x7FFF }))
    }
}

unsafe fn apply_fade_mode(c: *mut Cpu, v: i32) {
    let (mode, color) = fade_mode(v);
    mem_write8(c, SCAM_S + 9, mode as u32);
    if let Some(col) = color {
        mem_write16(c, SCAM_S + 0xA, col as u32);
    }
}

/// `CHANGEMAP` (`0x02048668`): queue a map transition with entry position, fade type, and direction.
unsafe extern "C" fn cmd_changemap(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    if mem_read32(c, SCAM_S + 0x44) != 0 {
        let cmd = cmd_ptr(c);
        let map_id = mem_read32(c, cmd + 8);
        mem_write32(c, SCAM_S + 0x48, map_id);
        mem_write32(c, SCAM_Q + 0x18, mem_read32(c, cmd + 0xC));
        mem_write32(c, SCAM_Q + 0x1C, mem_read32(c, cmd + 0x10));
        mem_write32(c, SCAM_Q + 0x20, mem_read32(c, cmd + 0x14));
        apply_fade_mode(c, mem_read32(c, cmd + 0x1C) as i32);
        let map_cur = mem_read32(c, SCAM_S + 0x48);
        if map_cur != u32::MAX {
            (*c).r[13] = sp0.wrapping_sub(8);
            let res = call(c, CHECK_MAP, 0x0204_86E3, [map_cur, u32::MAX, (*c).r[2], (*c).r[3]]);
            (*c).r[13] = sp0;
            if res != 0 {
                mem_write32(c, SCAM_S + 0x1C, 1);
            }
        }
        let cmd = cmd_ptr(c);
        mem_write32(c, SCAM_S + 0x18, mem_read32(c, cmd + 0x18));
        mem_write32(c, SCAM_T + 0x78, 1);
        mem_write16(c, FADE_SPEED, 0x14);
        let fade_steps = (mem_read8(c, FADE_VAL) & 0xFF).wrapping_mul(0x14);
        mem_write32(c, SCAM_S + 0x50, fade_steps);
        mem_write32(c, SCAM_S + 0x74, 1);
    }
    ret(c, lr);
}

/// `CHANGEMAP2` (`0x0204A268`): immediate map change without fade setup.
unsafe extern "C" fn cmd_changemap2(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let cmd = cmd_ptr(c);
    let map_id = mem_read32(c, cmd + 8);
    let x = mem_read32(c, cmd + 0xC);
    let y = mem_read32(c, cmd + 0x10);
    let z = mem_read32(c, cmd + 0x14);
    let dir = mem_read32(c, cmd + 0x18);
    mem_write32(c, SCAM_Q + 0x18, x);
    mem_write32(c, SCAM_Q + 0x1C, y);
    mem_write32(c, SCAM_Q + 0x20, z);
    mem_write32(c, SCAM_S + 0x48, map_id);
    mem_write32(c, SCAM_S + 0x18, dir);
    mem_write32(c, SCAM_S + 0x60, 1);
    mem_write32(c, SCAM_T + 0x78, 1);
    mem_write32(c, SCAM_S + 0x74, 1);
    if map_id != u32::MAX {
        (*c).r[13] = sp0.wrapping_sub(16);
        let res = call(c, CHECK_MAP, 0x0204_A299, [map_id, u32::MAX, (*c).r[2], (*c).r[3]]);
        (*c).r[13] = sp0;
        if res != 0 {
            mem_write32(c, SCAM_S + 0x1C, 1);
        }
    }
    ret(c, lr);
}

/// `CALLKATHARINE` (`0x02048E1C`): trigger Katharine puzzle/device call mode.
unsafe extern "C" fn cmd_callkatharine(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = cmd_ptr(c);
    let p0 = mem_read32(c, cmd + 8) as i32;
    let p1 = mem_read32(c, cmd + 0xC);
    if p0 >= 0 {
        mem_write32(c, KATH_STATE + 0x4C, p0 as u32);
        mem_write8(c, SCAM_S + 8, 1);
        mem_write32(c, SCAM_T + 0x54, u32::from(p1 == 1));
    } else if p0 == -1 {
        mem_write8(c, SCAM_S + 8, 2);
    } else if p0 == -2 {
        mem_write8(c, SCAM_S + 8, 3);
        if p1 == 1 {
            mem_write32(c, SCAM_T + 0x54, 1);
            mem_write32(c, KATH_STATE + 0x48, u32::MAX);
        }
    }
    mem_write8(c, SCAM_S + 2, 0);
    mem_write32(c, SCAM_S + 0x74, 1);
    mem_write32(c, SCAM_S + 0x20, 0);
    mem_write32(c, SCAM_CYC, 0xFA << 2);
    ret(c, lr);
}

/// `SETFACE2` (`0x02049178`): load character portrait and speaker name plate.
unsafe extern "C" fn cmd_setface2(c: *mut Cpu) {
    let (sp0, lr, r5_in) = ((*c).r[13], (*c).r[14], (*c).r[5]);
    let sp = sp0.wrapping_sub(16 + 0x100);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let id = mem_read32(c, cmd + 8) as i32;
    let expr = mem_read32(c, cmd + 0xC);
    let side = mem_read32(c, cmd + 0x10);
    crate::ultface::on_setface2(id, expr, side);
    let (pos, hide) = match side {
        0 => (0, false),
        1 => (1, false),
        2 => (r5_in, true),
        _ => (r5_in, false),
    };
    if id == -1 || hide {
        mem_write32(c, SCAM_M + 0x34, 0);
    } else if id < -1 {
        let buf = sp.wrapping_add(0x80);
        call(c, FACE_PATH, 0x0204_91BF, [buf, id.wrapping_neg() as u32, expr, (*c).r[3]]);
        let vfn = mem_read32(c, mem_read32(c, FACE_OBJ));
        call(c, vfn, 0x0204_91C9, [FACE_OBJ, buf, vfn, (*c).r[3]]);
        call(c, FACE_SIDE, 0x0204_91D1, [FACE_OBJ, pos, (*c).r[2], (*c).r[3]]);
        mem_write32(c, SCAM_M + 0x34, 1);
    } else {
        call(c, FACE_PATH, 0x0204_91E1, [sp, id as u32, expr, (*c).r[3]]);
        let vfn = mem_read32(c, mem_read32(c, FACE_OBJ));
        call(c, vfn, 0x0204_91EB, [FACE_OBJ, sp, vfn, (*c).r[3]]);
        call(c, FACE_SIDE, 0x0204_91F3, [FACE_OBJ, pos, (*c).r[2], (*c).r[3]]);
        mem_write32(c, SCAM_M + 0x34, 1);
    }
    if id >= 0 {
        let box_ptr = mem_read32(c, SCAM_M + 0x1C);
        call(c, NAME_CLEAR, 0x0204_9205, [box_ptr, (*c).r[1], (*c).r[2], (*c).r[3]]);
        let off = (id as u32) << 3;
        let name_ptr = mem_read32(c, FACE_NAMES.wrapping_add(off));
        call(c, NAME_SET, 0x0204_920F, [name_ptr, off, (*c).r[2], (*c).r[3]]);
    } else {
        let box_ptr = mem_read32(c, SCAM_M + 0x1C);
        call(c, NAME_CLEAR, 0x0204_9219, [box_ptr, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    mem_write32(c, FACE_ID, id as u32);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `FADE_OUT` (`0x02049BB0`): set instant master brightness (12/13/-1) or timed fade-out.
unsafe extern "C" fn cmd_fade_out(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let cmd = cmd_ptr(c);
    let kind = mem_read32(c, cmd + 8) as i32;
    if kind == 12 {
        mem_write8(c, SCAM_S + 7, !0xFu32);
        (*c).r[13] = sp0.wrapping_sub(16);
        call(c, GX_BRIGHTNESS, 0x0204_9BCB, [0x0400_006C, !0xFu32, (*c).r[2], (*c).r[3]]);
        (*c).r[13] = sp0;
    } else if kind == 13 {
        mem_write8(c, SCAM_S + 7, 0x10);
        (*c).r[13] = sp0.wrapping_sub(16);
        call(c, GX_BRIGHTNESS, 0x0204_9BDD, [0x0400_006C, 0x10, (*c).r[2], (*c).r[3]]);
        (*c).r[13] = sp0;
    } else if kind == -1 {
        if (mem_read8(c, SCAM_S + 7) as i8) != 0 {
            mem_write8(c, SCAM_S + 7, 0);
            (*c).r[13] = sp0.wrapping_sub(16);
            call(c, GX_BRIGHTNESS, 0x0204_9BFB, [0x0400_006C, 0, SCAM_S, (*c).r[3]]);
            (*c).r[13] = sp0;
        }
    } else {
        apply_fade_mode(c, kind);
        mem_write32(c, SCAM_T + 0x78, 1);
        mem_write32(c, SCAM_S + 0x74, 1);
        mem_write16(c, FADE_SPEED, mem_read32(c, cmd + 0xC));
        let fade_steps = (mem_read8(c, FADE_VAL) & 0xFF).wrapping_mul(0x14);
        mem_write32(c, SCAM_S + 0x50, fade_steps);
    }
    ret(c, lr);
}

/// `ELEVATOR` (`0x02049E3C`): spawn elevator UI panels and select initial floor by current map id.
unsafe extern "C" fn cmd_elevator(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(8);
    let old1 = mem_read32(c, SCAM_S + 0x10);
    if old1 != 0 {
        call(c, BASE_DTOR, 0x0204_9E4F, [old1, (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, OBJ_FREE, 0x0204_9E55, [old1, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    let old2 = mem_read32(c, SCAM_S + 0x38);
    if old2 != 0 {
        call(c, BASE_DTOR, 0x0204_9E65, [old2, (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, OBJ_FREE, 0x0204_9E6B, [old2, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    let p1 = call(c, OBJ_ALLOC, 0x0204_9E71, [0x18, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if p1 != 0 {
        call(c, BASE_CTOR, 0x0204_9E79, [p1, (*c).r[1], (*c).r[2], (*c).r[3]]);
        mem_write32(c, p1, 0x0206_62B4);
    }
    mem_write32(c, SCAM_S + 0x10, p1);
    let p2 = call(c, OBJ_ALLOC, 0x0204_9E87, [0x18, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if p2 != 0 {
        call(c, BASE_CTOR, 0x0204_9E8F, [p2, (*c).r[1], (*c).r[2], (*c).r[3]]);
        mem_write32(c, p2, 0x0206_62A0);
    }
    mem_write32(c, SCAM_S + 0x38, p2);
    let o1 = mem_read32(c, SCAM_S + 0x10);
    let v1 = mem_read32(c, mem_read32(c, o1));
    call(c, v1, 0x0204_9EA1, [o1, 0x0206_5AB4, v1, (*c).r[3]]);
    let o2 = mem_read32(c, SCAM_S + 0x38);
    let v2 = mem_read32(c, mem_read32(c, o2));
    call(c, v2, 0x0204_9EAD, [o2, 0x0206_5ACC, v2, (*c).r[3]]);
    mem_write8(c, SCAM_S + 6, 0);
    let info = call(c, GET_MAP_INFO, 0x0204_9EB7, [SCAM_S, 0, (*c).r[2], (*c).r[3]]);
    let floor = match mem_read32(c, info + 0xC) {
        0xD => 0,
        0xE => 1,
        0x12 => 2,
        _ => 0,
    };
    mem_write8(c, SCAM_S + 6, floor);
    mem_write32(c, SCAM_CYC, !2u32);
    (*c).r[13] = sp0;
    ret(c, lr);
}

// ---- Э5.7.4: 20 small effect handlers ----

/// Destroys and frees an existing effect object at `slot` (if non-null) and clears the slot.
unsafe fn destroy_slot(c: *mut Cpu, slot: u32, dtor: u32, dtor_ret: u32, free_ret: u32) {
    let old = mem_read32(c, slot);
    if old != 0 {
        call(c, dtor, dtor_ret, [old, (*c).r[1], (*c).r[2], (*c).r[3]]);
        call(c, OBJ_FREE, free_ret, [old, (*c).r[1], (*c).r[2], (*c).r[3]]);
        mem_write32(c, slot, 0);
    }
}

/// Allocates `size` bytes, runs `ctor` (if non-null), stores in `slot`, and returns the pointer.
unsafe fn alloc_slot(c: *mut Cpu, slot: u32, size: u32, alloc_ret: u32, ctor: u32, ctor_ret: u32) -> u32 {
    let mut p = call(c, OBJ_ALLOC, alloc_ret, [size, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if p != 0 && ctor != 0 {
        p = call(c, ctor, ctor_ret, [p, (*c).r[1], (*c).r[2], (*c).r[3]]);
    }
    mem_write32(c, slot, p);
    p
}

struct SimplePosFx {
    slot: u32,
    dtor: u32,
    dtor_ret: u32,
    free_ret: u32,
    size: u32,
    alloc_ret: u32,
    ctor: u32,
    ctor_ret: u32,
    path: u32,
    init: u32,
    init_ret: u32,
}

/// Shared body for `EXPLODE2`, `RADIATE`, `SMOKE`, `EXPLODE3`, `EXPLODE4`:
/// replace slot, pass `cmd[+8..+0x10]` in `r1..r3` and `path` on `[sp]`.
unsafe fn run_simple_pos_fx(c: *mut Cpu, f: &SimplePosFx) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(8 + 0x10);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let (x, y, z) = (mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC), mem_read32(c, cmd + 0x10));
    mem_write32(c, sp + 4, x);
    mem_write32(c, sp + 8, y);
    mem_write32(c, sp + 0xC, z);
    destroy_slot(c, f.slot, f.dtor, f.dtor_ret, f.free_ret);
    let p = alloc_slot(c, f.slot, f.size, f.alloc_ret, f.ctor, f.ctor_ret);
    mem_write32(c, sp, f.path);
    call(c, f.init, f.init_ret, [p, x, y, z]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

const FX_EXPLODE2: SimplePosFx = SimplePosFx {
    slot: SCAM_T + 0x20,
    dtor: 0x0205_4875,
    dtor_ret: 0x0204_A157,
    free_ret: 0x0204_A15D,
    size: 0x78,
    alloc_ret: 0x0204_A169,
    ctor: 0x0205_4849,
    ctor_ret: 0x0204_A171,
    path: 0x0206_5B14,
    init: 0x0205_48A5,
    init_ret: 0x0204_A181,
};

const FX_RADIATE: SimplePosFx = SimplePosFx {
    slot: SCAM_S + 0x14,
    dtor: 0x0205_4D31,
    dtor_ret: 0x0204_A209,
    free_ret: 0x0204_A20F,
    size: 0x460,
    alloc_ret: 0x0204_A21D,
    ctor: 0x0205_4D05,
    ctor_ret: 0x0204_A225,
    path: 0x0206_5B2C,
    init: 0x0205_4D3D,
    init_ret: 0x0204_A235,
};

const FX_SMOKE: SimplePosFx = SimplePosFx {
    slot: SCAM_T + 0x04,
    dtor: 0x0205_5FED,
    dtor_ret: 0x0204_A4C3,
    free_ret: 0x0204_A4C9,
    size: 0xFC8,
    alloc_ret: 0x0204_A4D5,
    ctor: 0x0205_5FB9,
    ctor_ret: 0x0204_A4DD,
    path: 0x0206_5B94,
    init: 0x0205_5FF9,
    init_ret: 0x0204_A4ED,
};

const FX_EXPLODE3: SimplePosFx = SimplePosFx {
    slot: SCAM_T + 0x44,
    dtor: 0x0205_7615,
    dtor_ret: 0x0204_A713,
    free_ret: 0x0204_A719,
    size: 0x64,
    alloc_ret: 0x0204_A725,
    ctor: 0x0205_75E9,
    ctor_ret: 0x0204_A72D,
    path: 0x0206_5BD0,
    init: 0x0205_7645,
    init_ret: 0x0204_A73D,
};

const FX_EXPLODE4: SimplePosFx = SimplePosFx {
    slot: SCAM_T + 0x30,
    dtor: 0x0205_8071,
    dtor_ret: 0x0204_A78F,
    free_ret: 0x0204_A795,
    size: 0x28,
    alloc_ret: 0x0204_A7A1,
    ctor: 0x0205_805D,
    ctor_ret: 0x0204_A7A9,
    path: 0x0206_5BE4,
    init: 0x0205_807D,
    init_ret: 0x0204_A7B9,
};

unsafe extern "C" fn cmd_explode2(c: *mut Cpu) {
    run_simple_pos_fx(c, &FX_EXPLODE2);
}
unsafe extern "C" fn cmd_radiate(c: *mut Cpu) {
    run_simple_pos_fx(c, &FX_RADIATE);
}
unsafe extern "C" fn cmd_smoke(c: *mut Cpu) {
    run_simple_pos_fx(c, &FX_SMOKE);
}
unsafe extern "C" fn cmd_explode3(c: *mut Cpu) {
    run_simple_pos_fx(c, &FX_EXPLODE3);
}
unsafe extern "C" fn cmd_explode4(c: *mut Cpu) {
    run_simple_pos_fx(c, &FX_EXPLODE4);
}

/// `EXPLODE` (`0x02049F54`): attach explosion effect to character `cmd[+8]`.
unsafe extern "C" fn cmd_explode(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(12 + 0x14);
    (*c).r[13] = sp;
    let id = mem_read32(c, cmd_ptr(c) + 8);
    let ch = call(c, FIND_CHAR, 0x0204_9F63, [id, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if ch != 0 {
        let (x, y, z) = (mem_read32(c, ch + 0x18), mem_read32(c, ch + 0x1C), mem_read32(c, ch + 0x20));
        mem_write32(c, sp + 8, x);
        mem_write32(c, sp + 0xC, y);
        mem_write32(c, sp + 0x10, z);
        destroy_slot(c, SCAM_T + 0x2C, 0x0205_2AA5, 0x0204_9F83, 0x0204_9F89);
        let p = alloc_slot(c, SCAM_T + 0x2C, 0x500, 0x0204_9F97, 0x0205_2A75, 0x0204_9F9F);
        mem_write32(c, sp, ch.wrapping_add(0x18));
        mem_write32(c, sp + 4, 0x0206_5AE0);
        call(c, 0x0205_2AD9, 0x0204_9FB3, [p, x, y, z]);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `PAPER` (`0x0204A014`): spawn floating paper effect at `(x, y, z)`.
unsafe extern "C" fn cmd_paper(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(12 + 0xC);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let (x, y, z) = (mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC), mem_read32(c, cmd + 0x10));
    mem_write32(c, sp, x);
    mem_write32(c, sp + 4, y);
    mem_write32(c, sp + 8, z);
    destroy_slot(c, SCAM_S + 0x40, 0x0205_3AF9, 0x0204_A039, 0x0204_A03F);
    let p = alloc_slot(c, SCAM_S + 0x40, 0x210, 0x0204_A04D, 0x0205_3AE1, 0x0204_A055);
    call(c, 0x0205_3B1D, 0x0204_A061, [p, x, y, z]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `EYEBEAM` (`0x0204A0C8`): attach eye-beam effect to character `cmd[+8]`.
unsafe extern "C" fn cmd_eyebeam(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(16);
    let cmd = cmd_ptr(c);
    let id = mem_read32(c, cmd + 8);
    let flag = mem_read32(c, cmd + 0xC) & 0xFF;
    let ch = call(c, FIND_CHAR, 0x0204_A0D7, [id, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if ch != 0 {
        destroy_slot(c, SCAM_T + 0x24, BASE_DTOR, 0x0204_A0EB, 0x0204_A0F1);
        let node = call(c, MODEL_NODE, 0x0204_A103, [ch.wrapping_add(0x168), 0x0206_5AF4, (*c).r[2], (*c).r[3]]);
        let mut p = call(c, OBJ_ALLOC, 0x0204_A10B, [0x28, (*c).r[1], (*c).r[2], (*c).r[3]]);
        if p != 0 {
            p = call(c, 0x0205_4025, 0x0204_A11B, [p, ch, node, flag]);
        }
        mem_write32(c, SCAM_T + 0x24, p);
        let vfn = mem_read32(c, mem_read32(c, p));
        call(c, vfn, 0x0204_A127, [p, 0x0206_5B00, vfn, (*c).r[3]]);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `RING` (`0x0204A2B0`): spawn ring effect between two 3D vectors `cmd[+8..+0x10]` and `cmd[+0x14..+0x1C]`.
unsafe extern "C" fn cmd_ring(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(8 + 0x28);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let p0 = [mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC), mem_read32(c, cmd + 0x10)];
    let p1 = [mem_read32(c, cmd + 0x14), mem_read32(c, cmd + 0x18), mem_read32(c, cmd + 0x1C)];
    for k in 0..3u32 {
        mem_write32(c, sp + 0x1C + 4 * k, p0[k as usize]);
        mem_write32(c, sp + 0x10 + 4 * k, p1[k as usize]);
    }
    destroy_slot(c, SCAM_T + 0x14, 0x0205_4FD1, 0x0204_A2DF, 0x0204_A2E5);
    let p = alloc_slot(c, SCAM_T + 0x14, 0x28C, 0x0204_A2F3, 0x0205_4FBD, 0x0204_A2FB);
    for k in 0..3u32 {
        mem_write32(c, sp + 4 * k, p1[k as usize]);
    }
    mem_write32(c, sp + 0xC, 0x0206_5B40);
    call(c, 0x0205_4FDD, 0x0204_A31B, [p, p0[0], p0[1], p0[2]]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `GOTTU` (`0x0204A328`): spawn Gottu effect at `(x, y, z)` with script angle `cmd[+0x14]`.
unsafe extern "C" fn cmd_gottu(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(12 + 0x14);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let (x, y, z) = (mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC), mem_read32(c, cmd + 0x10));
    let deg = mem_read32(c, cmd + 0x14) as i32;
    mem_write32(c, sp + 8, x);
    mem_write32(c, sp + 0xC, y);
    mem_write32(c, sp + 0x10, z);
    let ang = crate::nativechar::direction(deg);
    crate::nativechar::spend(c, 2);
    destroy_slot(c, SCAM_T + 0x0C, 0x0205_58D1, 0x0204_A36B, 0x0204_A371);
    let p = alloc_slot(c, SCAM_T + 0x0C, 0x2C, 0x0204_A37D, 0x0205_58BD, 0x0204_A385);
    mem_write32(c, sp, ang);
    mem_write32(c, sp + 4, 0x0206_5B54);
    call(c, 0x0205_58DD, 0x0204_A397, [p, x, y, z]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `F_S_R` (`0x0204A3B4`): spawn title logo effect.
unsafe extern "C" fn cmd_f_s_r(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(8);
    destroy_slot(c, SCAM_M + 0x38, BASE_DTOR, 0x0204_A3C7, 0x0204_A3CD);
    let p = call(c, OBJ_ALLOC, 0x0204_A3D9, [0x1C, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if p != 0 {
        call(c, BASE_CTOR, 0x0204_A3E1, [p, (*c).r[1], (*c).r[2], (*c).r[3]]);
        mem_write32(c, p, 0x0206_5A04);
    }
    mem_write32(c, SCAM_M + 0x38, p);
    call(c, 0x0205_5A35, 0x0204_A3F1, [p, 0x0206_5B68, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `DEATHBALL` (`0x0204A400`): spawn deathball effect with two 3D vectors and byte flag.
unsafe extern "C" fn cmd_deathball(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(12 + 0x2C);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let p0 = [mem_read32(c, cmd + 8), mem_read32(c, cmd + 0xC), mem_read32(c, cmd + 0x10)];
    let p1 = [mem_read32(c, cmd + 0x14), mem_read32(c, cmd + 0x18), mem_read32(c, cmd + 0x1C)];
    let flag = mem_read32(c, cmd + 0x20) & 0xFF;
    for k in 0..3u32 {
        mem_write32(c, sp + 0x20 + 4 * k, p0[k as usize]);
        mem_write32(c, sp + 0x14 + 4 * k, p1[k as usize]);
    }
    destroy_slot(c, SCAM_T + 0x10, 0x0205_5301, 0x0204_A435, 0x0204_A43B);
    let p = alloc_slot(c, SCAM_T + 0x10, 0x38, 0x0204_A447, 0x0205_52ED, 0x0204_A44F);
    for k in 0..3u32 {
        mem_write32(c, sp + 4 * k, p1[k as usize]);
    }
    mem_write32(c, sp + 0xC, flag);
    mem_write32(c, sp + 0x10, 0x0206_5B7C);
    call(c, 0x0205_530D, 0x0204_A471, [p, p0[0], p0[1], p0[2]]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `LIGHTER` (`0x0204A5B0`): attach lighter flame effect to character `cmd[+8]`.
unsafe extern "C" fn cmd_lighter(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(16);
    let id = mem_read32(c, cmd_ptr(c) + 8);
    let ch = call(c, FIND_CHAR, 0x0204_A5BD, [id, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if ch != 0 {
        let node = call(c, MODEL_NODE, 0x0204_A5CD, [ch.wrapping_add(0x168), 0x0206_5BAC, (*c).r[2], (*c).r[3]]);
        destroy_slot(c, SCAM_M + 0x10, BASE_DTOR, 0x0204_A5DF, 0x0204_A5E5);
        let mut p = call(c, OBJ_ALLOC, 0x0204_A5F1, [0x24, (*c).r[1], (*c).r[2], (*c).r[3]]);
        if p != 0 {
            p = call(c, 0x0205_6CFD, 0x0204_A5FD, [p, ch, node, (*c).r[3]]);
        }
        mem_write32(c, SCAM_M + 0x10, p);
        let vfn = mem_read32(c, mem_read32(c, p));
        call(c, vfn, 0x0204_A609, [p, 0x0206_5BBC, vfn, (*c).r[3]]);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `SPLASH` (`0x0204A894`): attach water splash effect to character `cmd[+8]`.
unsafe extern "C" fn cmd_splash(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(24);
    let id = mem_read32(c, cmd_ptr(c) + 8);
    let ch = call(c, FIND_CHAR, 0x0204_A8A1, [id, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if ch != 0 {
        let cmd = cmd_ptr(c);
        let p1 = mem_read32(c, cmd + 0xC);
        let deg = mem_read32(c, cmd + 0x10) as i32;
        let ang = crate::nativechar::direction(deg);
        crate::nativechar::spend(c, 2);
        destroy_slot(c, SCAM_S + 0x3C, 0x0205_8379, 0x0204_A8D9, 0x0204_A8DF);
        let p = alloc_slot(c, SCAM_S + 0x3C, 0x814, 0x0204_A8EB, 0x0205_8361, 0x0204_A8F3);
        call(c, 0x0205_83A1, 0x0204_A901, [p, ch, p1, ang]);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `SR_START` (`0x0204A96C`): spawn ending slide-reel object at `SCAM_S+0x7C`.
unsafe extern "C" fn cmd_sr_start(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(8);
    destroy_slot(c, SCAM_S + 0x7C, 0x0205_8FB9, 0x0204_A97F, 0x0204_A985);
    let p = alloc_slot(c, SCAM_S + 0x7C, 0xC8, 0x0204_A991, 0x0205_8F95, 0x0204_A999);
    call(c, 0x0205_8FE1, 0x0204_A9A3, [p, 0x0206_5BFC, (*c).r[2], (*c).r[3]]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `SR_OPEN` (`0x0204A9D0`): open slide `cmd[+8..+0x1C]` in the active slide-reel object.
unsafe extern "C" fn cmd_sr_open(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(12 + 0x24);
    (*c).r[13] = sp;
    let sr = mem_read32(c, SCAM_S + 0x7C);
    if sr != 0 {
        let cmd = cmd_ptr(c);
        let w: [u32; 6] = std::array::from_fn(|k| mem_read32(c, cmd + 8 + 4 * k as u32));
        for k in 0..6u32 {
            mem_write32(c, sp + 0xC + 4 * k, w[k as usize]);
        }
        mem_write32(c, sp, w[3] & 0xFF);
        mem_write32(c, sp + 4, w[4] & 0xFF);
        mem_write32(c, sp + 8, w[5] & 0xFF);
        call(c, 0x0205_903D, 0x0204_AA21, [sr, w[0] & 0xFF, w[1] & 0xFFFF, w[2] & 0xFF]);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `SR_CLOSE` (`0x0204AA2C`): close one slide (< 6) or all 6 slides.
unsafe extern "C" fn cmd_sr_close(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(16);
    let sr = mem_read32(c, SCAM_S + 0x7C);
    if sr != 0 {
        let idx = mem_read32(c, cmd_ptr(c) + 8) & 0xFF;
        if idx < 6 {
            call(c, 0x0205_9029, 0x0204_AA49, [sr, idx, (*c).r[2], (*c).r[3]]);
        } else {
            for k in 0..6u32 {
                let cur = mem_read32(c, SCAM_S + 0x7C);
                call(c, 0x0205_9029, 0x0204_AA55, [cur, k, (*c).r[2], (*c).r[3]]);
                if k + 1 < 6 {
                    crate::nativechar::spend(c, 1);
                }
            }
        }
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `ED_TEXT_START` (`0x0204AA68`): initialize ending credits text overlay.
unsafe extern "C" fn cmd_ed_text_start(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(8);
    call(c, ED_DMA_FILL, 0x0204_AA77, [0x0206_5784, 0x1A0, 0x20, (*c).r[3]]);
    call(c, ED_TEXT_CLEAR, 0x0204_AA7F, [mem_read32(c, SCAM_T + 0x3C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    mem_write32(c, SCAM_S + 0x5C, 1);
    destroy_slot(c, SCAM_S + 0x6C, BASE_DTOR, 0x0204_AA93, 0x0204_AA99);
    let p = call(c, OBJ_ALLOC, 0x0204_AAA5, [0x30, (*c).r[1], (*c).r[2], (*c).r[3]]);
    if p != 0 {
        call(c, BASE_CTOR, 0x0204_AAAD, [p, (*c).r[1], (*c).r[2], (*c).r[3]]);
        mem_write32(c, p, 0x0206_59F0);
    }
    mem_write32(c, SCAM_S + 0x6C, p);
    call(c, ED_OBJ_INIT, 0x0204_AABD, [p, 0, (*c).r[2], (*c).r[3]]);
    call(c, NAME_CLEAR, 0x0204_AAC5, [mem_read32(c, SCAM_M + 0x1C), (*c).r[1], (*c).r[2], (*c).r[3]]);
    mem_write32(c, FACE_ID, 0);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// Computes tile box `(rx, ry, hw, hh)` for `ED_TEXT_OPEN` mode 0, matching ARM signed `/8` and `/2`.
pub fn ed_text_box(x0: i32, y0: i32, w_in: i32, h_in: i32) -> (i32, i32, i32, i32) {
    let hw = (w_in.wrapping_mul(12) / 8) / 2;
    let hh = (h_in.wrapping_mul(20) / 8) / 2;
    (x0.wrapping_sub(hw).max(0), y0.wrapping_sub(hh).max(2), hw, hh)
}

/// `ED_TEXT_OPEN` (`0x0204AAE4`): open ending credits text box (mode 0) or secondary panel (mode 1).
unsafe extern "C" fn cmd_ed_text_open(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let sp = sp0.wrapping_sub(20 + 0x1C);
    (*c).r[13] = sp;
    let cmd = cmd_ptr(c);
    let mode = mem_read32(c, cmd + 0x18);
    if mode == 0 {
        if mem_read32(c, SCAM_S + 0x6C) != 0 {
            let x0 = mem_read32(c, cmd + 8) as i32;
            let y0 = mem_read32(c, cmd + 0xC) as i32;
            let w_in = mem_read32(c, cmd + 0x10) as i32;
            let h_in = mem_read32(c, cmd + 0x14) as i32;
            mem_write32(c, sp + 0x18, y0 as u32);
            let st = call(c, ED_TEXT_STATE, 0x0204_AB27, [mem_read32(c, SCAM_T + 0x3C), (*c).r[1], (*c).r[2], (*c).r[3]]);
            if st == 1 {
                let (rx, ry, hw, hh) = ed_text_box(x0, y0, w_in, h_in);
                mem_write32(c, sp, 32i32.wrapping_sub(rx) as u32);
                mem_write32(c, sp + 4, 24i32.wrapping_sub(ry) as u32);
                mem_write32(c, sp + 8, 0);
                mem_write32(c, sp + 0xC, 0);
                mem_write32(c, sp + 0x10, 0xF);
                mem_write32(c, sp + 0x14, 5);
                call(c, ED_TEXT_DRAW, 0x0204_AB71, [mem_read32(c, SCAM_T + 0x3C), 0x0207_5AFC, rx as u32, ry.wrapping_sub(2) as u32]);
                mem_write32(c, sp, ((hh as u32) << 4).wrapping_add(0xC));
                call(
                    c,
                    ED_OBJ_OPEN,
                    0x0204_AB8D,
                    [mem_read32(c, SCAM_S + 0x6C), ((rx.wrapping_add(hw) as u32) << 3).wrapping_add(4), (ry.wrapping_add(hh) as u32) << 3, ((hw as u32) << 4).wrapping_add(0xE)],
                );
            }
        }
    } else if mode == 1 {
        if mem_read32(c, SCAM_T + 0x5C) == 0 {
            let p = call(c, OBJ_ALLOC, 0x0204_ABA1, [0x30, (*c).r[1], (*c).r[2], (*c).r[3]]);
            if p != 0 {
                call(c, BASE_CTOR, 0x0204_ABA9, [p, (*c).r[1], (*c).r[2], (*c).r[3]]);
                mem_write32(c, p, 0x0206_59F0);
            }
            mem_write32(c, SCAM_T + 0x5C, p);
        }
        call(c, ED_OBJ_INIT, 0x0204_ABBB, [mem_read32(c, SCAM_T + 0x5C), 1, (*c).r[2], (*c).r[3]]);
        let cmd = cmd_ptr(c);
        mem_write32(c, sp, 0x78);
        call(c, ED_OBJ_OPEN, 0x0204_ABD3, [mem_read32(c, SCAM_T + 0x5C), mem_read32(c, cmd + 8) << 3, mem_read32(c, cmd + 0xC) << 3, 0xA0]);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `ED_TEXT_CLOSE` (`0x0204ABE8`): close ending credits text overlay.
unsafe extern "C" fn cmd_ed_text_close(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    (*c).r[13] = sp0.wrapping_sub(8);
    let p0 = mem_read32(c, SCAM_S + 0x6C);
    if p0 != 0 {
        call(c, ED_OBJ_CLOSE, 0x0204_ABF7, [p0, (*c).r[1], (*c).r[2], (*c).r[3]]);
        let p1 = mem_read32(c, SCAM_T + 0x5C);
        if p1 != 0 {
            call(c, ED_OBJ_CLOSE, 0x0204_AC03, [p1, (*c).r[1], (*c).r[2], (*c).r[3]]);
        }
        let st = call(c, ED_TEXT_STATE, 0x0204_AC0B, [mem_read32(c, SCAM_T + 0x3C), (*c).r[1], (*c).r[2], (*c).r[3]]);
        if st == 3 {
            call(c, ED_TEXT_RESET, 0x0204_AC19, [mem_read32(c, SCAM_T + 0x3C), 0x0207_838C, (*c).r[2], (*c).r[3]]);
        }
        call(c, ED_TEXT_CLEAR, 0x0204_AC21, [mem_read32(c, SCAM_T + 0x3C), (*c).r[1], (*c).r[2], (*c).r[3]]);
        mem_write32(c, SCAM_S + 0x70, 0);
        mem_write32(c, SCAM_M + 8, 0);
        mem_write32(c, SCAM_M + 4, 0);
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

const ALL_KEYS: [&str; 26] = [
    "changemap",
    "changemap2",
    "katharine",
    "setface2",
    "fadeout",
    "elevator",
    "explode",
    "paper",
    "eyebeam",
    "explode2",
    "radiate",
    "ring",
    "gottu",
    "fsr",
    "deathball",
    "smoke",
    "lighter",
    "explode3",
    "explode4",
    "splash",
    "sr_start",
    "sr_open",
    "sr_close",
    "ed_start",
    "ed_open",
    "ed_close",
];

fn chosen() -> Vec<String> {
    match std::env::var("SUNPETAL_NATIVE_FX") {
        Ok(v) if v == "1" => ALL_KEYS.iter().map(|s| (*s).into()).collect(),
        Ok(v) if !v.is_empty() && v != "0" => v.split(',').map(|s| s.trim().into()).collect(),
        Ok(_) => Vec::new(),
        Err(_) if crate::nativeflag::on("SUNPETAL_NATIVE_FX") => ALL_KEYS.iter().map(|s| (*s).into()).collect(),
        Err(_) => Vec::new(),
    }
}

pub fn wanted() -> bool {
    !chosen().is_empty()
}

pub fn install() -> usize {
    let pick = chosen();
    let table: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
        ("changemap", CMD_CHANGEMAP, cmd_changemap),
        ("changemap2", CMD_CHANGEMAP2, cmd_changemap2),
        ("katharine", CMD_CALLKATHARINE, cmd_callkatharine),
        ("setface2", CMD_SETFACE2, cmd_setface2),
        ("fadeout", CMD_FADE_OUT, cmd_fade_out),
        ("elevator", CMD_ELEVATOR, cmd_elevator),
        ("explode", CMD_EXPLODE, cmd_explode),
        ("paper", CMD_PAPER, cmd_paper),
        ("eyebeam", CMD_EYEBEAM, cmd_eyebeam),
        ("explode2", CMD_EXPLODE2, cmd_explode2),
        ("radiate", CMD_RADIATE, cmd_radiate),
        ("ring", CMD_RING, cmd_ring),
        ("gottu", CMD_GOTTU, cmd_gottu),
        ("fsr", CMD_F_S_R, cmd_f_s_r),
        ("deathball", CMD_DEATHBALL, cmd_deathball),
        ("smoke", CMD_SMOKE, cmd_smoke),
        ("lighter", CMD_LIGHTER, cmd_lighter),
        ("explode3", CMD_EXPLODE3, cmd_explode3),
        ("explode4", CMD_EXPLODE4, cmd_explode4),
        ("splash", CMD_SPLASH, cmd_splash),
        ("sr_start", CMD_SR_START, cmd_sr_start),
        ("sr_open", CMD_SR_OPEN, cmd_sr_open),
        ("sr_close", CMD_SR_CLOSE, cmd_sr_close),
        ("ed_start", CMD_ED_TEXT_START, cmd_ed_text_start),
        ("ed_open", CMD_ED_TEXT_OPEN, cmd_ed_text_open),
        ("ed_close", CMD_ED_TEXT_CLOSE, cmd_ed_text_close),
    ];
    let mut n = 0;
    crate::machine(|m| {
        for &(k, addr, f) in table {
            if pick.iter().any(|p| p == k) {
                m.override_fn(9, addr, f);
                n += 1;
            }
        }
    });
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_mode_matches_arm_signed_div_and_rem() {
        assert_eq!(fade_mode(0), (0, Some(0)));
        assert_eq!(fade_mode(1), (1, Some(0)));
        assert_eq!(fade_mode(2), (0, Some(0x7FFF)));
        assert_eq!(fade_mode(3), (1, Some(0x7FFF)));
        assert_eq!(fade_mode(4), (2, Some(0)));
        assert_eq!(fade_mode(5), (2, Some(0x7FFF)));
        assert_eq!(fade_mode(6), (3, Some(0)));
        assert_eq!(fade_mode(7), (3, Some(0x7FFF)));
        assert_eq!(fade_mode(-1), (0xFF, Some(0)));
        assert_eq!(fade_mode(-2), (0, None));
    }

    #[test]
    fn ed_text_box_clamps_origin_and_divides_toward_zero() {
        assert_eq!(ed_text_box(16, 12, 8, 4), (10, 7, 6, 5));
        assert_eq!(ed_text_box(2, 3, 16, 8), (0, 2, 12, 10));
    }
}
