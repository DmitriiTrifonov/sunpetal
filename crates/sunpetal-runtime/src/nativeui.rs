//! Native UI infrastructure: mode dispatcher, task scheduler, overlay loader, and screen brightness
//! (K-231, step Э8, `docs/NATIVE-UI.md`).
//! Behind `SUNPETAL_NATIVE_UI=1` (also included under the `SUNPETAL_NATIVE=1` umbrella;
//! a comma-separated key list selects a subset for bisection).
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32};

// Global state addresses in ARM9 RAM
const MODE_TABLE: u32 = 0x0206_1E14; // 8-byte stride: (i32 overlay_id, u32 entry_desc)
const MODE_MGR: u32 = 0x0206_9B64; // +0: active_task, +4: next_mode, +8: next_param
const VBLANK_FLAG: u32 = 0x0206_9B70; // VBlank guard enable flag
const LOCK_COUNT: u32 = 0x0206_9B8C; // reference/lock counter
const SYS_HEAP: u32 = 0x0206_C808; // default system heap handle
const BRIGHT_STATE: u32 = 0x0206_CC50; // +0: i16 main MASTER_BRIGHT, +2: i16 sub MASTER_BRIGHT
const OVL_STATE: u32 = 0x0206_CC54; // +0: status (0/1/2), +4: ov_id, +8: FSOverlayInfo, +0x34: FSFile, +0x7C: entry_desc
const OVL_INFO: u32 = 0x0206_CC5C; // OVL_STATE + 0x08
const OVL_FILE: u32 = 0x0206_CC88; // OVL_STATE + 0x34 (+0x0C = stat, i.e. OVL_STATE + 0x40)
const OVL_PENDING: u32 = 0x0206_CCD4; // +0: param, +4: pending_task
const TASK_MGR: u32 = 0x0206_CCDC; // +0: u8 flag, +4: cur_task, +8: frame_count, +0xC: head_task
const TASK_BUCKETS: u32 = 0x0206_CCEC; // 64 x u32 priority bucket heads

const REG_MASTER_BRIGHT_A: u32 = 0x0400_006C;
const REG_MASTER_BRIGHT_B: u32 = 0x0400_106C;
const TASK_SIZE: u32 = 0x30;
const PRIORITY_COUNT: i32 = 64;

// Hooked Thumb addresses (Э8.2: mode dispatcher, brightness, overlay loader, task scheduler)
const MODE_MGR_INIT: u32 = 0x0201_C52D;
const MODE_MGR_TICK: u32 = 0x0201_C545;
const REQUEST_MODE: u32 = 0x0201_C5B1;
const SET_VBLANK_FLAG: u32 = 0x0201_C61D;
const GAME_ROOT_INIT: u32 = 0x0201_C629;
const GAME_ROOT_FINI: u32 = 0x0201_C655;
const GAME_ROOT_TICK: u32 = 0x0201_C661;
const LOCK_DEC: u32 = 0x0201_C671;
const LOCK_INC: u32 = 0x0201_C685;

const SET_BRIGHT_MAIN: u32 = 0x0202_C5F9;
const SET_BRIGHT_SUB: u32 = 0x0202_C611;
const GET_BRIGHT_MAIN: u32 = 0x0202_C629;
const GET_BRIGHT_SUB: u32 = 0x0202_C635;

const OVL_TASK_START: u32 = 0x0202_C641;
const OVL_TASK_POLL: u32 = 0x0202_C6A1;
const OVL_TASK_UNLOAD: u32 = 0x0202_C701;
const TASK_INSERT: u32 = 0x0202_C721;
const TASK_UNLINK: u32 = 0x0202_C7D9;
const TASK_MGR_INIT: u32 = 0x0202_C829;
const TASK_CREATE: u32 = 0x0202_C84D;
const TASK_INIT: u32 = 0x0202_C86D;
const TASK_SET_FLAGS: u32 = 0x0202_C8E5;
const TASK_SET_UPDATE: u32 = 0x0202_C8E9;
const TASK_FORCE_UPDATE: u32 = 0x0202_C901;
const TASK_STOP_SELF: u32 = 0x0202_C909;
const TASK_DESTROY: u32 = 0x0202_C91D;
const TASK_DESTROY_WRAP: u32 = 0x0202_C96D;
const TASK_MGR_TICK: u32 = 0x0202_C975;
const TASK_POLL_DONE: u32 = 0x0202_CA01;
const TASK_CURRENT: u32 = 0x0202_CA2D;
const TASK_CURRENT_WORK: u32 = 0x0202_CA39;
const TASK_SET_USER: u32 = 0x0202_CA45;
const TASK_GET_USER: u32 = 0x0202_CA51;
const TASK_MGR_FLAG: u32 = 0x0202_CA55;

// ARM9 callees (NitroSDK / runtime)
const GX_SET_MASTER_BRIGHT: u32 = 0x0200_350C; // ARM
const MEMSET: u32 = 0x0200_9568; // ARM
const FS_INIT_FILE: u32 = 0x0200_C1FC; // ARM
const FS_CLOSE_FILE: u32 = 0x0200_C524; // ARM
const FS_WAIT_ASYNC: u32 = 0x0200_C560; // ARM
const FS_LOAD_OVERLAY_INFO: u32 = 0x0200_CAC4; // ARM
const FS_LOAD_OVERLAY_IMAGE_ASYNC: u32 = 0x0200_CBC0; // ARM
const FS_START_OVERLAY: u32 = 0x0200_CCE0; // ARM
const FS_UNLOAD_OVERLAY: u32 = 0x0200_CEC4; // ARM
const SYS_SUBSYS_INIT: u32 = 0x0201_D829; // Thumb
const SYS_SUBSYS_FINI: u32 = 0x0201_D865; // Thumb
const HEAP_ALLOC_DEFAULT: u32 = 0x0202_BF45; // Thumb
const HEAP_FREE_DEFAULT: u32 = 0x0202_BF71; // Thumb
const HEAP_ALLOC: u32 = 0x0202_BF85; // Thumb
const HEAP_FREE: u32 = 0x0202_BF95; // Thumb
const TICK_AUX: u32 = 0x0202_CB7C; // ARM
const SND_SYS_INIT: u32 = 0x0204_DAE9; // Thumb
const SND_SYS_SETUP: u32 = 0x0204_DBB1; // Thumb
const SAVE_STATE_INIT: u32 = 0x0204_E659; // Thumb

/// Static game mode table mirroring ARM9 RODATA at `0x02061E14` (`(overlay_id, entry_desc)`).
pub const GAME_MODES: [(i32, u32); 9] = [
    (-1, 0x0000_0000), // 0: none
    (6, 0x020A_1184),  // 1: boot / save check / intro (ov6)
    (4, 0x020A_1E00),  // 2: main world / HUD / walk menu (ov4)
    (1, 0x020B_0B70),  // 3: suitcase / Katharine / puzzles / Guide Book (ov1)
    (-1, 0x0000_0000), // 4: unused
    (5, 0x020A_0880),  // 5: movie player (ov5)
    (-1, 0x0000_0000), // 6: unused
    (3, 0x020A_549C),  // 7: title / main menu / Request (ov3)
    (3, 0x020A_6324),  // 8: title alt entry (ov3)
];

/// Returns `(overlay_id, entry_desc)` for a known game mode id (0..9).
pub fn mode_entry(mode: u32) -> Option<(i32, u32)> {
    GAME_MODES.get(mode as usize).copied()
}

/// Returns the currently loaded ARM9 overlay id if an overlay is active (`[0x0206CC54] == 2`).
pub fn active_overlay() -> Option<u32> {
    crate::machine(|m| if m.read_mem(9, OVL_STATE, 4) == Some(2) { m.read_mem(9, OVL_STATE + 4, 4) } else { None })
}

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

unsafe fn call_raw(c: *mut Cpu, target: u32, ret_addr: u32) -> u32 {
    (*c).r[14] = ret_addr;
    crate::nativechar::spend(c, 1);
    crate::call(&mut *c, target);
    (*c).r[0]
}

// ============================================================================
// Mode dispatcher (0x0201C52C..0x0201C68C)
// ============================================================================

/// `0x0201C52C`: initialize mode manager and save state.
unsafe extern "C" fn mode_mgr_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, MEMSET, 0x0201_C539, [MODE_MGR, 0, 12, 0]);
    call(c, SAVE_STATE_INIT, 0x0201_C53D, [(*c).r[0], 0, 0, 0]);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0201C544`: per-frame mode switcher.
unsafe extern "C" fn mode_mgr_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    let cur = r32(c, MODE_MGR);
    if cur != 0 && call(c, TASK_POLL_DONE, 0x0201_C553, [cur, 0, 0, 0]) != 0 {
        w32(c, MODE_MGR, 0);
    }
    if r32(c, MODE_MGR) == 0 {
        let next_mode = r32(c, MODE_MGR + 4);
        if next_mode != 0 {
            let row_addr = MODE_TABLE.wrapping_add(next_mode << 3);
            let ov_id = r32(c, row_addr) as i32;
            let entry = r32(c, row_addr + 4);
            let param = r32(c, MODE_MGR + 8);
            let task = if ov_id != -1 { call(c, OVL_TASK_START, 0x0201_C583, [ov_id as u32, entry, param, 0]) } else { call(c, TASK_CREATE, 0x0201_C58F, [entry, param, 0, 0]) };
            w32(c, MODE_MGR, task);
            let cur_task = r32(c, MODE_MGR);
            call(c, TASK_SET_FLAGS, 0x0201_C59D, [cur_task, 1, 0, 0]);
            w32(c, MODE_MGR + 4, 0);
            w32(c, MODE_MGR + 8, 0);
        }
    }
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0201C5B0`: schedule transition to `mode` with `param`.
unsafe extern "C" fn request_mode(c: *mut Cpu) {
    let mode = (*c).r[0];
    let param = (*c).r[1];
    w32(c, MODE_MGR + 4, mode);
    w32(c, MODE_MGR + 8, param);
    ret(c, (*c).r[14]);
}

/// `0x0201C61C`: set VBlank guard enable flag.
unsafe extern "C" fn set_vblank_flag(c: *mut Cpu) {
    w32(c, VBLANK_FLAG, (*c).r[0]);
    ret(c, (*c).r[14]);
}

/// `0x0201C628`: root game task init.
unsafe extern "C" fn game_root_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call_raw(c, SYS_SUBSYS_INIT, 0x0201_C62F);
    call_raw(c, MODE_MGR_INIT, 0x0201_C633);
    call_raw(c, SND_SYS_INIT, 0x0201_C637);
    call(c, SND_SYS_SETUP, 0x0201_C63D, [0, 0, 0, 0]);
    call(c, REQUEST_MODE, 0x0201_C645, [1, 0, 0, 0]);
    call(c, TASK_SET_UPDATE, 0x0201_C64B, [GAME_ROOT_TICK, 0, 0, 0]);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0201C654`: root game task fini.
unsafe extern "C" fn game_root_fini(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call_raw(c, SYS_SUBSYS_FINI, 0x0201_C65B);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0201C660`: root game task per-frame update.
unsafe extern "C" fn game_root_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call_raw(c, MODE_MGR_TICK, 0x0201_C667);
    call_raw(c, TICK_AUX, 0x0201_C66B);
    (*c).r[0] = 1;
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0201C670`: decrement lock counter if > 0.
unsafe extern "C" fn lock_dec(c: *mut Cpu) {
    let v = r32(c, LOCK_COUNT) as i32;
    if v > 0 {
        w32(c, LOCK_COUNT, (v - 1) as u32);
    }
    ret(c, (*c).r[14]);
}

/// `0x0201C684`: increment lock counter.
unsafe extern "C" fn lock_inc(c: *mut Cpu) {
    let v = r32(c, LOCK_COUNT).wrapping_add(1);
    w32(c, LOCK_COUNT, v);
    ret(c, (*c).r[14]);
}

// ============================================================================
// Screen brightness controller (0x0202C5F8..0x0202C63C)
// ============================================================================

/// `0x0202C5F8`: set main engine MASTER_BRIGHT (tail-calls `0x0200350C`).
unsafe extern "C" fn set_bright_main(c: *mut Cpu) {
    let val = (*c).r[0];
    w16(c, BRIGHT_STATE, val);
    (*c).r[0] = REG_MASTER_BRIGHT_A;
    (*c).r[1] = val;
    crate::call(&mut *c, GX_SET_MASTER_BRIGHT);
}

/// `0x0202C610`: set sub engine MASTER_BRIGHT (tail-calls `0x0200350C`).
unsafe extern "C" fn set_bright_sub(c: *mut Cpu) {
    let val = (*c).r[0];
    w16(c, BRIGHT_STATE + 2, val);
    (*c).r[0] = REG_MASTER_BRIGHT_B;
    (*c).r[1] = val;
    crate::call(&mut *c, GX_SET_MASTER_BRIGHT);
}

/// `0x0202C628`: get main engine MASTER_BRIGHT (sign-extended i16).
unsafe extern "C" fn get_bright_main(c: *mut Cpu) {
    (*c).r[0] = (r16(c, BRIGHT_STATE) as i16 as i32) as u32;
    ret(c, (*c).r[14]);
}

/// `0x0202C634`: get sub engine MASTER_BRIGHT (sign-extended i16).
unsafe extern "C" fn get_bright_sub(c: *mut Cpu) {
    (*c).r[0] = (r16(c, BRIGHT_STATE + 2) as i16 as i32) as u32;
    ret(c, (*c).r[14]);
}

// ============================================================================
// Overlay loader & task scheduler (0x0202C640..0x0202CA5C)
// ============================================================================

/// `0x0202C640`: allocate a pending task and start async overlay load.
unsafe extern "C" fn ovl_task_start(c: *mut Cpu) {
    let lr = (*c).r[14];
    let ov_id = (*c).r[0];
    let entry_desc = (*c).r[1];
    let param = (*c).r[2];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);

    w32(c, OVL_STATE, 1);
    w32(c, OVL_STATE + 4, ov_id);
    w32(c, OVL_STATE + 0x7C, entry_desc);
    w32(c, OVL_PENDING, param);

    let heap = r32(c, SYS_HEAP);
    let task = call(c, HEAP_ALLOC, 0x0202_C65D, [TASK_SIZE, heap, 0, 0]);
    w32(c, OVL_PENDING + 4, task);
    w32(c, task + 0x18, u32::MAX);
    w32(c, task + 0x14, u32::MAX);

    call(c, FS_LOAD_OVERLAY_INFO, 0x0202_C677, [OVL_INFO, 0, ov_id, 0]);
    call(c, FS_INIT_FILE, 0x0202_C67D, [OVL_FILE, 0, 0, 0]);
    call(c, FS_LOAD_OVERLAY_IMAGE_ASYNC, 0x0202_C685, [OVL_INFO, OVL_FILE, 0, 0]);

    (*c).r[0] = r32(c, OVL_PENDING + 4);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0202C6A0`: poll async overlay load; start overlay & init task once ready.
unsafe extern "C" fn ovl_task_poll(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    if r32(c, OVL_STATE) == 1 && (r32(c, OVL_STATE + 0x40) & 1) == 0 {
        call(c, FS_WAIT_ASYNC, 0x0202_C6BF, [OVL_FILE, 0, 0, 0]);
        call(c, FS_CLOSE_FILE, 0x0202_C6C5, [OVL_FILE, 0, 0, 0]);
        call(c, FS_START_OVERLAY, 0x0202_C6CB, [OVL_INFO, 0, 0, 0]);

        let task = r32(c, OVL_PENDING + 4);
        let entry_desc = r32(c, OVL_STATE + 0x7C);
        let param = r32(c, OVL_PENDING);
        call(c, TASK_INIT, 0x0202_C6D9, [task, entry_desc, param, 0]);

        let task2 = r32(c, OVL_PENDING + 4);
        call(c, TASK_SET_FLAGS, 0x0202_C6E3, [task2, 3, 0, 0]);
        w32(c, OVL_STATE, 2);
        (*c).r[0] = 1;
    } else {
        (*c).r[0] = 0;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0202C700`: unload active overlay.
unsafe extern "C" fn ovl_task_unload(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, FS_UNLOAD_OVERLAY, 0x0202_C709, [OVL_INFO, 0, 0, 0]);
    w32(c, OVL_PENDING + 4, 0);
    w32(c, OVL_STATE, 0);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0202C720`: insert task into priority-ordered doubly-linked list (64 priority buckets).
unsafe extern "C" fn task_insert(c: *mut Cpu) {
    let task = (*c).r[0];
    let prio = r32(c, task + 0x10) as i32;
    let head = r32(c, TASK_MGR + 0x0C);
    if head == 0 {
        w32(c, TASK_MGR + 0x0C, task);
        w32(c, task + 0x08, 0);
        w32(c, task + 0x0C, 0);
        w32(c, TASK_BUCKETS + ((prio as u32) << 2), task);
        ret(c, (*c).r[14]);
        return;
    }

    let bucket_head = r32(c, TASK_BUCKETS + ((prio as u32) << 2));
    let (prev, next): (u32, u32);
    if bucket_head != 0 {
        let mut cur = bucket_head;
        let mut nxt: u32;
        loop {
            nxt = r32(c, cur + 0x0C);
            if nxt == 0 {
                break;
            }
            if r32(c, nxt + 0x10) as i32 == prio {
                crate::nativechar::spend(c, 1);
                cur = nxt;
            } else {
                break;
            }
        }
        prev = cur;
        next = nxt;
    } else {
        // Find first non-empty bucket after `prio` -> `next`
        let mut found_next = 0u32;
        let mut p = prio + 1;
        while p < PRIORITY_COUNT {
            let b = r32(c, TASK_BUCKETS + ((p as u32) << 2));
            if b != 0 {
                found_next = b;
                break;
            }
            p += 1;
            if p < PRIORITY_COUNT {
                crate::nativechar::spend(c, 1);
            }
        }
        // Find last node of first non-empty bucket before `prio` -> `prev`
        let mut found_prev = 0u32;
        let mut q = prio - 1;
        while q >= 0 {
            let b = r32(c, TASK_BUCKETS + ((q as u32) << 2));
            if b != 0 {
                let mut cur = b;
                loop {
                    let nxt = r32(c, cur + 0x0C);
                    if nxt == 0 {
                        break;
                    }
                    if r32(c, nxt + 0x10) as i32 == q {
                        crate::nativechar::spend(c, 1);
                        cur = nxt;
                    } else {
                        break;
                    }
                }
                found_prev = cur;
                break;
            }
            q -= 1;
            if q >= 0 {
                crate::nativechar::spend(c, 1);
            }
        }
        w32(c, TASK_BUCKETS + ((prio as u32) << 2), task);
        prev = found_prev;
        next = found_next;
    }

    w32(c, task + 0x0C, next);
    w32(c, task + 0x08, prev);
    if next != 0 {
        w32(c, next + 0x08, task);
    }
    if prev != 0 {
        w32(c, prev + 0x0C, task);
    } else {
        w32(c, TASK_MGR + 0x0C, task);
    }
    ret(c, (*c).r[14]);
}

/// `0x0202C7D8`: unlink task from doubly-linked list and priority bucket table.
unsafe extern "C" fn task_unlink(c: *mut Cpu) {
    let task = (*c).r[0];
    let prio = r32(c, task + 0x10);
    if r32(c, TASK_MGR + 0x0C) == task {
        w32(c, TASK_MGR + 0x0C, r32(c, task + 0x0C));
    }
    let bucket_addr = TASK_BUCKETS + (prio << 2);
    if r32(c, bucket_addr) == task {
        let nxt = r32(c, task + 0x0C);
        if nxt != 0 && r32(c, nxt + 0x10) == prio {
            w32(c, bucket_addr, nxt);
        } else {
            w32(c, bucket_addr, 0);
        }
    }
    let nxt = r32(c, task + 0x0C);
    if nxt != 0 {
        w32(c, nxt + 0x08, r32(c, task + 0x08));
    }
    let prev = r32(c, task + 0x08);
    if prev != 0 {
        w32(c, prev + 0x0C, r32(c, task + 0x0C));
    }
    ret(c, (*c).r[14]);
}

/// `0x0202C828`: initialize task manager and clear all 64 priority buckets.
unsafe extern "C" fn task_mgr_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    call(c, MEMSET, 0x0202_C837, [TASK_BUCKETS, 0, 0x100, 0]);
    w32(c, TASK_MGR + 0x0C, 0);
    w32(c, TASK_MGR + 0x04, 0);
    w32(c, TASK_MGR + 0x08, 0);
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0202C84C`: allocate `0x30`-byte task and initialize with `desc` and `param`.
unsafe extern "C" fn task_create(c: *mut Cpu) {
    let lr = (*c).r[14];
    let desc = (*c).r[0];
    let param = (*c).r[1];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);
    let heap = r32(c, SYS_HEAP);
    let task = call(c, HEAP_ALLOC, 0x0202_C85D, [TASK_SIZE, heap, 0, 0]);
    let res = call(c, TASK_INIT, 0x0202_C865, [task, desc, param, 0]);
    (*c).r[0] = res;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

/// `0x0202C86C`: initialize task struct from descriptor, allocate work buffer, insert, run init_fn.
unsafe extern "C" fn task_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    let desc = (*c).r[1];
    let param = (*c).r[2];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);

    w32(c, task, 0);
    w32(c, task + 0x04, r32(c, TASK_MGR + 0x04));
    w32(c, task + 0x10, r32(c, desc));

    let heap_ptr = r32(c, desc + 0x10);
    let heap_id = if heap_ptr != 0 { r32(c, heap_ptr) } else { 0 };
    w32(c, task + 0x20, heap_id);

    let work_size = r32(c, desc + 0x0C);
    w32(c, task + 0x28, work_size);
    w32(c, task + 0x14, 0);
    w32(c, task + 0x18, 0);
    w32(c, task + 0x1C, r32(c, desc + 0x08));
    w32(c, task + 0x2C, 0);

    let work_size2 = r32(c, task + 0x28);
    if work_size2 != 0 {
        let hid = r32(c, task + 0x20);
        let work = if hid != 0 { call(c, HEAP_ALLOC, 0x0202_C8AD, [work_size2, hid, 0, 0]) } else { call(c, HEAP_ALLOC_DEFAULT, 0x0202_C8B3, [work_size2, hid, 0, 0]) };
        w32(c, task + 0x24, work);
        let w = r32(c, task + 0x24);
        let sz = r32(c, task + 0x28);
        call(c, MEMSET, 0x0202_C8BF, [w, 0, sz, 0]);
    } else {
        w32(c, task + 0x24, 0);
    }

    call(c, TASK_INSERT, 0x0202_C8C9, [task, 0, 0, 0]);

    let prev_cur = r32(c, TASK_MGR + 0x04);
    w32(c, TASK_MGR + 0x04, task);
    let init_fn = r32(c, desc + 0x04);
    if init_fn != 0 {
        call(c, arm_iw(init_fn), 0x0202_C8D9, [param, init_fn, 0, 0]);
    }
    w32(c, TASK_MGR + 0x04, prev_cur);

    (*c).r[0] = task;
    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

/// `0x0202C8E4`: set task flags (`[task + 0] = flags`).
unsafe extern "C" fn task_set_flags(c: *mut Cpu) {
    w32(c, (*c).r[0], (*c).r[1]);
    ret(c, (*c).r[14]);
}

/// `0x0202C8E8`: set current task's update handler (or deferred `next_update` if already set).
unsafe extern "C" fn task_set_update(c: *mut Cpu) {
    let func = (*c).r[0];
    let cur = r32(c, TASK_MGR + 0x04);
    if r32(c, cur + 0x14) != 0 {
        w32(c, cur + 0x18, func);
    } else {
        w32(c, cur + 0x14, func);
    }
    ret(c, (*c).r[14]);
}

/// `0x0202C900`: force `task`'s update handler immediately and clear `next_update`.
unsafe extern "C" fn task_force_update(c: *mut Cpu) {
    let task = (*c).r[0];
    w32(c, task + 0x14, (*c).r[1]);
    w32(c, task + 0x18, 0);
    ret(c, (*c).r[14]);
}

/// `0x0202C908`: stop current task (`update = 0`, `next_update = 0`).
unsafe extern "C" fn task_stop_self(c: *mut Cpu) {
    let cur = r32(c, TASK_MGR + 0x04);
    w32(c, cur + 0x18, 0);
    let cur2 = r32(c, TASK_MGR + 0x04);
    let v = r32(c, cur2 + 0x18);
    w32(c, cur2 + 0x14, v);
    ret(c, (*c).r[14]);
}

/// `0x0202C91C`: run `fini_fn`, unlink task, free work buffer and task struct, return `next`.
unsafe extern "C" fn task_destroy(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(16);

    let prev_cur = r32(c, TASK_MGR + 0x04);
    w32(c, TASK_MGR + 0x04, task);
    let fini_fn = r32(c, task + 0x1C);
    if fini_fn != 0 {
        (*c).r[0] = fini_fn;
        call_raw(c, arm_iw(fini_fn), 0x0202_C92F);
    }
    w32(c, task, 0);
    w32(c, TASK_MGR + 0x04, prev_cur);

    call(c, TASK_UNLINK, 0x0202_C93D, [task, 0, 0, 0]);
    let work = r32(c, task + 0x24);
    let next = r32(c, task + 0x0C);
    if work != 0 {
        let hid = r32(c, task + 0x20);
        if hid != 0 {
            call(c, HEAP_FREE, 0x0202_C94F, [work, hid, 0, 0]);
        } else {
            call(c, HEAP_FREE_DEFAULT, 0x0202_C955, [work, hid, 0, 0]);
        }
    }
    let heap = r32(c, SYS_HEAP);
    call(c, HEAP_FREE, 0x0202_C95F, [task, heap, 0, 0]);

    (*c).r[0] = next;
    (*c).r[13] = (*c).r[13].wrapping_add(16);
    ret(c, lr);
}

/// `0x0202C96C`: tail-call wrapper for `task_destroy`.
unsafe extern "C" fn task_destroy_wrap(c: *mut Cpu) {
    task_destroy(c);
}

/// `0x0202C974`: run one frame of the task scheduler (`paused` in r0).
unsafe extern "C" fn task_mgr_tick(c: *mut Cpu) {
    let lr = (*c).r[14];
    let paused = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(24);

    let head = r32(c, TASK_MGR + 0x0C);
    w32(c, TASK_MGR + 0x04, head);
    call_raw(c, OVL_TASK_POLL, 0x0202_C983);

    let mut cur = r32(c, TASK_MGR + 0x04);
    if cur != 0 {
        loop {
            let upd = r32(c, cur + 0x14);
            let next: u32;
            if upd == 0 {
                let flags = r32(c, cur);
                let nxt = r32(c, cur + 0x0C);
                if (flags & 1) == 0 {
                    next = call(c, TASK_DESTROY, 0x0202_C9AF, [cur, flags, cur, nxt]);
                } else {
                    next = nxt;
                }
            } else if upd == u32::MAX {
                next = r32(c, cur + 0x0C);
            } else {
                let run = paused == 0 || (r32(c, cur) & 4) != 0;
                if run {
                    (*c).r[0] = upd;
                    let keep = call_raw(c, arm_iw(upd), 0x0202_C9C5);
                    if keep == 0 {
                        let c1 = r32(c, TASK_MGR + 0x04);
                        w32(c, c1 + 0x14, 0);
                        let c2 = r32(c, TASK_MGR + 0x04);
                        w32(c, c2 + 0x18, 0);
                    }
                    let c3 = r32(c, TASK_MGR + 0x04);
                    let nxt_upd = r32(c, c3 + 0x18);
                    if nxt_upd != 0 {
                        w32(c, c3 + 0x14, nxt_upd);
                        let c4 = r32(c, TASK_MGR + 0x04);
                        w32(c, c4 + 0x18, 0);
                    }
                }
                let c5 = r32(c, TASK_MGR + 0x04);
                next = r32(c, c5 + 0x0C);
            }
            cur = next;
            w32(c, TASK_MGR + 0x04, next);
            if next == 0 {
                break;
            }
            crate::nativechar::spend(c, 1);
        }
    }

    w32(c, TASK_MGR + 0x04, 0);
    if paused == 0 {
        let cnt = r32(c, TASK_MGR + 0x08).wrapping_add(1);
        w32(c, TASK_MGR + 0x08, cnt);
    }

    (*c).r[13] = (*c).r[13].wrapping_add(24);
    ret(c, lr);
}

/// `0x0202CA00`: check if task finished; if so, destroy (bit 0) and unload overlay (bit 1).
unsafe extern "C" fn task_poll_done(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    (*c).r[13] = (*c).r[13].wrapping_sub(8);
    if r32(c, task + 0x14) == 0 && r32(c, task + 0x18) == 0 {
        let flags = r32(c, task);
        if (flags & 1) != 0 {
            call(c, TASK_DESTROY_WRAP, 0x0202_CA1B, [task, 1, 0, 0]);
        }
        if (flags & 2) != 0 {
            call(c, OVL_TASK_UNLOAD, 0x0202_CA25, [2, 0, 0, 0]);
        }
        (*c).r[0] = 1;
    } else {
        (*c).r[0] = 0;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(8);
    ret(c, lr);
}

/// `0x0202CA2C`: return current executing task pointer.
unsafe extern "C" fn task_current(c: *mut Cpu) {
    (*c).r[0] = r32(c, TASK_MGR + 0x04);
    ret(c, (*c).r[14]);
}

/// `0x0202CA38`: return current executing task's work buffer pointer.
unsafe extern "C" fn task_current_work(c: *mut Cpu) {
    let cur = r32(c, TASK_MGR + 0x04);
    (*c).r[0] = r32(c, cur + 0x24);
    ret(c, (*c).r[14]);
}

/// `0x0202CA44`: set current executing task's user value (`[cur + 0x2C]`).
unsafe extern "C" fn task_set_user(c: *mut Cpu) {
    let cur = r32(c, TASK_MGR + 0x04);
    w32(c, cur + 0x2C, (*c).r[0]);
    ret(c, (*c).r[14]);
}

/// `0x0202CA50`: get `task`'s user value (`[task + 0x2C]`).
unsafe extern "C" fn task_get_user(c: *mut Cpu) {
    (*c).r[0] = r32(c, (*c).r[0] + 0x2C);
    ret(c, (*c).r[14]);
}

/// `0x0202CA54`: get task manager status byte (`[TASK_MGR + 0]`).
unsafe extern "C" fn task_mgr_flag(c: *mut Cpu) {
    (*c).r[0] = r8(c, TASK_MGR);
    ret(c, (*c).r[14]);
}

const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("mode_mgr_init", MODE_MGR_INIT, mode_mgr_init),
    ("mode_mgr_tick", MODE_MGR_TICK, mode_mgr_tick),
    ("request_mode", REQUEST_MODE, request_mode),
    ("set_vblank_flag", SET_VBLANK_FLAG, set_vblank_flag),
    ("game_root_init", GAME_ROOT_INIT, game_root_init),
    ("game_root_fini", GAME_ROOT_FINI, game_root_fini),
    ("game_root_tick", GAME_ROOT_TICK, game_root_tick),
    ("lock_dec", LOCK_DEC, lock_dec),
    ("lock_inc", LOCK_INC, lock_inc),
    ("set_bright_main", SET_BRIGHT_MAIN, set_bright_main),
    ("set_bright_sub", SET_BRIGHT_SUB, set_bright_sub),
    ("get_bright_main", GET_BRIGHT_MAIN, get_bright_main),
    ("get_bright_sub", GET_BRIGHT_SUB, get_bright_sub),
    ("ovl_task_start", OVL_TASK_START, ovl_task_start),
    ("ovl_task_poll", OVL_TASK_POLL, ovl_task_poll),
    ("ovl_task_unload", OVL_TASK_UNLOAD, ovl_task_unload),
    ("task_insert", TASK_INSERT, task_insert),
    ("task_unlink", TASK_UNLINK, task_unlink),
    ("task_mgr_init", TASK_MGR_INIT, task_mgr_init),
    ("task_create", TASK_CREATE, task_create),
    ("task_init", TASK_INIT, task_init),
    ("task_set_flags", TASK_SET_FLAGS, task_set_flags),
    ("task_set_update", TASK_SET_UPDATE, task_set_update),
    ("task_force_update", TASK_FORCE_UPDATE, task_force_update),
    ("task_stop_self", TASK_STOP_SELF, task_stop_self),
    ("task_destroy", TASK_DESTROY, task_destroy),
    ("task_destroy_wrap", TASK_DESTROY_WRAP, task_destroy_wrap),
    ("task_mgr_tick", TASK_MGR_TICK, task_mgr_tick),
    ("task_poll_done", TASK_POLL_DONE, task_poll_done),
    ("task_current", TASK_CURRENT, task_current),
    ("task_current_work", TASK_CURRENT_WORK, task_current_work),
    ("task_set_user", TASK_SET_USER, task_set_user),
    ("task_get_user", TASK_GET_USER, task_get_user),
    ("task_mgr_flag", TASK_MGR_FLAG, task_mgr_flag),
];

/// Whether `SUNPETAL_NATIVE_UI` (or the `SUNPETAL_NATIVE` umbrella) requests any UI hooks.
pub fn enabled() -> bool {
    match std::env::var("SUNPETAL_NATIVE_UI") {
        Ok(v) if v == "0" || v.is_empty() => false,
        Ok(_) => true,
        Err(_) => crate::nativeflag::all(),
    }
}

/// Installs the selected UI native hooks (`SUNPETAL_NATIVE_UI=1` or comma-separated keys).
pub fn install() -> usize {
    let raw = std::env::var("SUNPETAL_NATIVE_UI").ok();
    let pick: Option<Vec<&str>> = match raw.as_deref() {
        Some("1") => None,
        Some(s) if !s.is_empty() && s != "0" => Some(s.split(',').collect()),
        Some(_) => return 0,
        None if crate::nativeflag::all() => None,
        None => return 0,
    };
    let mut n = 0;
    crate::machine(|m| {
        for &(name, addr, f) in ALL {
            if pick.as_ref().is_none_or(|p| p.contains(&name)) {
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
    fn mode_table_matches_known_overlays() {
        assert_eq!(mode_entry(0), Some((-1, 0)));
        assert_eq!(mode_entry(1), Some((6, 0x020A_1184)));
        assert_eq!(mode_entry(2), Some((4, 0x020A_1E00)));
        assert_eq!(mode_entry(3), Some((1, 0x020B_0B70)));
        assert_eq!(mode_entry(5), Some((5, 0x020A_0880)));
        assert_eq!(mode_entry(7), Some((3, 0x020A_549C)));
        assert_eq!(mode_entry(8), Some((3, 0x020A_6324)));
        assert_eq!(mode_entry(9), None);
    }

    #[test]
    fn hook_table_has_unique_keys_and_addresses() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate hook name: {name}");
            assert!(addrs.insert(addr), "duplicate hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
        }
        assert_eq!(ALL.len(), 34);
    }
}
