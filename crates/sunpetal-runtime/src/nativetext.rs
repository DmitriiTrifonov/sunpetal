//! Native text window controller, UTF-8/UTF-16 codecs, font/canvas wrappers, and choice UI
//! (`0x02021394..0x020223EC`, 39 Thumb functions; K-231, step Э8.4, `docs/NATIVE-UI.md`).
//! Installed by `nativeui::install()` under `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

// Global RAM / RODATA addresses
const KEY_TRG: u32 = 0x0206_CA72;
const HEAP_OBJ_PTR: u32 = 0x0206_C810;
const PROGRESS_STATE: u32 = 0x0209_C9B4; // +0x68: bitflags
const TEXT_TASK_DESC: u32 = 0x0206_1F18;
const PORTRAIT_TABLE: u32 = 0x0206_20AC;
const TEXT_PALETTE_SRC: u32 = 0x0206_20C4;
const FONT_PATH_STR: u32 = 0x0206_22E0;

const REG_DISPCNT_A: u32 = 0x0400_0000;
const REG_BG0CNT_A: u32 = 0x0400_0008;
const REG_BG1CNT_A: u32 = 0x0400_000A;
const REG_BG2CNT_A: u32 = 0x0400_000C;
const REG_BG3CNT_A: u32 = 0x0400_000E;
const REG_BG0CNT_B: u32 = 0x0400_1008;
const REG_BG1CNT_B: u32 = 0x0400_100A;
const REG_BG2CNT_B: u32 = 0x0400_100C;
const REG_BG3CNT_B: u32 = 0x0400_100E;

// External ARM/Thumb callees
const G2_GET_BG0_SCR_PTR: u32 = 0x0200_4610;
const G2S_GET_BG0_SCR_PTR: u32 = 0x0200_4644;
const G2_GET_BG1_SCR_PTR: u32 = 0x0200_4664;
const G2S_GET_BG1_SCR_PTR: u32 = 0x0200_4698;
const G2_GET_BG2_SCR_PTR: u32 = 0x0200_46B8;
const G2S_GET_BG2_SCR_PTR: u32 = 0x0200_473C;
const G2_GET_BG3_SCR_PTR: u32 = 0x0200_47B0;
const G2S_GET_BG3_SCR_PTR: u32 = 0x0200_4834;
const GX_LOAD_BG_PLTT: u32 = 0x0200_51CC;
const MI_CPU_COPY_32: u32 = 0x0200_93F8;
const MI_CPU_FILL: u32 = 0x0200_9448;
const MI_CPU_COPY_FAST: u32 = 0x0200_94A4;
const MEMSET: u32 = 0x0200_9568;
const STRLEN: u32 = 0x0201_4058;
const STRCPY: u32 = 0x0201_4074;
const WCSLEN: u32 = 0x0201_68B4;
const SDIV: u32 = 0x0201_92EC;
const SDIVMOD: u32 = 0x0201_94F8;
const FILE_LOAD_ALLOC: u32 = 0x0201_D869;
const TEXT_WORK_REINIT: u32 = 0x0202_1001;
const TEXT_TASK_TICK_COMMON: u32 = 0x0202_11DD;
const TEXT_TOUCH_ADVANCE: u32 = 0x0202_125D;
const TEXT_CB_OPEN: u32 = 0x0202_12B1;
const TEXT_CB_IDLE: u32 = 0x0202_1309;
const TEXT_CB_CLOSE: u32 = 0x0202_133D;
const PORTRAIT_BIND: u32 = 0x0202_BAED;
const PORTRAIT_LOAD: u32 = 0x0202_BB59;
const HEAP_ALLOC_DEFAULT: u32 = 0x0202_BF45;
const HEAP_FREE: u32 = 0x0202_BF71;
const TASK_CREATE: u32 = 0x0202_C84D;
const TASK_SET_UPDATE: u32 = 0x0202_C8E9;
const TASK_FORCE_UPDATE: u32 = 0x0202_C901;
const TASK_DESTROY_WRAP: u32 = 0x0202_C96D;
const TASK_CURRENT: u32 = 0x0202_CA2D;
const TASK_CURRENT_WORK: u32 = 0x0202_CA39;
const TASK_SET_USER: u32 = 0x0202_CA45;
const TASK_MGR_FLAG: u32 = 0x0202_CA55;
const HEAP_COMPACT: u32 = 0x0203_1630;
const FONT_INIT: u32 = 0x0203_325C;
const FONT_FIND_GLYPH: u32 = 0x0203_3280;
const FONT_CHAR_WIDTHS: u32 = 0x0203_32C8;
const CANVAS_DRAW_CHAR: u32 = 0x0203_4110;
const CANVAS_INIT_BG: u32 = 0x0203_4234;
const CANVAS_MAKE_TEXT_SCR: u32 = 0x0203_42E8;
const TEXT_SCREEN_DRAW: u32 = 0x0203_4908;
const GX_LOAD_VRAM_WRAP: u32 = 0x0203_E26C;
const ICON_SHOW: u32 = 0x0203_ED35;
const ICON_HIDE: u32 = 0x0203_ED3D;
const ICON_SET_BLINK: u32 = 0x0203_ED45;
const CHOICE_SET_CURSOR: u32 = 0x0203_EDE5;
const CHOICE_FLASH_ITEM: u32 = 0x0203_EE35;
const CHOICE_FINISH: u32 = 0x0203_EE89;
const CHOICE_HIT_TEST: u32 = 0x0203_EF01;
const ICON_UPDATE: u32 = 0x0203_EF55;

// Hooked Thumb addresses (0x02021394..0x020223EC)
const TEXT_RECONFIG_TASK: u32 = 0x0202_1395;
const TEXT_OPEN_WINDOW: u32 = 0x0202_13AD;
const TEXT_CLEAR_WINDOW: u32 = 0x0202_13D9;
const TEXT_CLOSE_WINDOW: u32 = 0x0202_13F9;
const TEXT_APPEND_STR: u32 = 0x0202_143D;
const TEXT_NEWLINE: u32 = 0x0202_147D;
const TEXT_HANDLE_CTRL: u32 = 0x0202_14CD;
const TEXT_NEXT_CHAR: u32 = 0x0202_15FD;
const TEXT_MEASURE_LINE: u32 = 0x0202_16E9;
const TEXT_ALIGN_LINE: u32 = 0x0202_1845;
const TEXT_DRAW_ONE_CHAR: u32 = 0x0202_1891;
const TEXT_STEP_TYPEWRITER: u32 = 0x0202_1915;
const TEXT_HAS_MORE: u32 = 0x0202_197D;
const TEXT_UPDATE_TYPING: u32 = 0x0202_19BD;
const TEXT_UPDATE_WAIT: u32 = 0x0202_1A2D;
const TEXT_UPDATE_CHOICE: u32 = 0x0202_1AFD;
const FONT_LOAD_FILE: u32 = 0x0202_1C59;
const FONT_UNLOAD_FILE: u32 = 0x0202_1C71;
const BG_GET_SCR_PTR: u32 = 0x0202_1C8D;
const FONT_GET_BPP: u32 = 0x0202_1CF1;
const FONT_GEN_PALETTE: u32 = 0x0202_1CF9;
const TEXT_WIN_INIT_CANVAS: u32 = 0x0202_1D5D;
const TEXT_WIN_FREE_BUF: u32 = 0x0202_1F11;
const TEXT_WIN_UPLOAD_VRAM: u32 = 0x0202_1F1D;
const TEXT_WIN_CLEAR_CANVAS: u32 = 0x0202_1F35;
const TEXT_WIN_DRAW_STR: u32 = 0x0202_1F45;
const TEXT_WIN_DRAW_CHAR: u32 = 0x0202_1FB9;
const TEXT_WIN_FONT_HEIGHT: u32 = 0x0202_1FDD;
const TEXT_WIN_GET_GLYPH: u32 = 0x0202_1FE9;
const TEXT_WIN_SCROLL_UP: u32 = 0x0202_2025;
const UTF16_TO_UTF8: u32 = 0x0202_20F5;
const UTF8_TO_UTF16: u32 = 0x0202_216D;
const LANG_TO_FONT_ID: u32 = 0x0202_21FD;
const PROGRESS_TIER_A: u32 = 0x0202_2241;
const PROGRESS_TIER_B: u32 = 0x0202_2295;
const PORTRAIT_LOAD_SLOT: u32 = 0x0202_22C9;
const TEXT_SPAWN_WINDOW: u32 = 0x0202_2309;
const TEXT_RECONFIG_WINDOW: u32 = 0x0202_2389;
const TEXT_DESTROY_WINDOW: u32 = 0x0202_23ED;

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

/// Pure helper: map language/region index `0..=7` to font/script table id (`0x020221FC`).
pub fn lang_to_font_id_pure(idx: u32) -> u32 {
    match idx {
        0 => 0x01,
        1 => 0x5D,
        2 => 0x62,
        3 => 0x61,
        4 => 0x5F,
        5 => 0x60,
        6 => 0x63,
        7 => 0x5E,
        _ => 0,
    }
}

/// Pure helper: progress tier A (`0x02022240`) from progress bitflags `[0x0209C9B4 + 0x68]`.
pub fn progress_tier_a_pure(flags: u32) -> i32 {
    if flags & 0x01 == 0 {
        0
    } else if flags & 0x10 != 0 {
        -1
    } else if flags & 0x8000 != 0 {
        50
    } else if flags & 0x4000 != 0 {
        25
    } else if flags & 0x08 != 0 {
        20
    } else if flags & 0x04 != 0 {
        15
    } else if flags & 0x02 != 0 {
        10
    } else {
        5
    }
}

/// Pure helper: progress tier B (`0x02022294`) from progress bitflags `[0x0209C9B4 + 0x68]`.
pub fn progress_tier_b_pure(flags: u32) -> i32 {
    if flags & 0x01 == 0 {
        100
    } else if flags & 0x10 != 0 {
        -1
    } else if flags & 0xC000 != 0 {
        50
    } else {
        100
    }
}

/// Decode one UTF-8 byte sequence at `buf + pos` matching `0x020215FC`/`0x020216E8`/`0x0202216C`.
unsafe fn decode_utf8_unit(c: *mut Cpu, buf: u32, pos: u32) -> Option<(u16, u32)> {
    let b0 = r8s(c, buf.wrapping_add(pos));
    if (0x20..0x80).contains(&b0) {
        Some((b0 as u16, 1))
    } else if (b0 & 0xE0) == 0xC0 {
        let b1 = r8s(c, buf.wrapping_add(pos + 1));
        let cp = (((b0 & 0x1F) as u16) << 6) | ((b1 & 0x3F) as u16);
        Some((cp, 2))
    } else if (b0 & 0xF0) == 0xE0 {
        let b1 = r8s(c, buf.wrapping_add(pos + 1));
        let b2 = r8s(c, buf.wrapping_add(pos + 2));
        let cp = (((b0 & 0x0F) as u16) << 12) | (((b1 & 0x3F) as u16) << 6) | ((b2 & 0x3F) as u16);
        Some((cp, 3))
    } else {
        None
    }
}

/// Helper: select `(stream_buf, pos_ptr)` for `work` given `stream_id = [work + 0xCF0]`.
unsafe fn select_stream(c: *mut Cpu, work: u32, stream_id: u32) -> (u32, u32) {
    if stream_id == 0 {
        (work.wrapping_add(0xCF8), work.wrapping_add(0xCD8))
    } else {
        let buf = r32(c, work.wrapping_add(0x14FC).wrapping_add((stream_id - 1) << 2));
        (buf, work.wrapping_add(0xCDC))
    }
}

/// `0x02021394`: free existing canvas buffer and reinitialize text work with descriptor `r1`.
unsafe extern "C" fn text_reconfig_task(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = r32(c, (*c).r[0].wrapping_add(0x24));
    let desc = (*c).r[1];
    call(c, TEXT_WIN_FREE_BUF, 0x0202_13A1, [work, 0, 0, 0]);
    call(c, TEXT_WORK_REINIT, 0x0202_13A9, [work, desc, 0, 0]);
    ret(c, lr);
}

/// `0x020213AC`: open text window (show icon if enabled, set user=2, force update to open cb).
unsafe extern "C" fn text_open_window(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    let work = r32(c, task.wrapping_add(0x24));
    if r32(c, work.wrapping_add(0x1528)) != 0 {
        call(c, ICON_SHOW, 0x0202_13C1, [work.wrapping_add(0x48), 0, 0, 0]);
    }
    w32(c, task.wrapping_add(0x2C), 2);
    call(c, TASK_FORCE_UPDATE, 0x0202_13CD, [task, TEXT_CB_OPEN, 0, 0]);
    ret(c, lr);
}

/// `0x020213D8`: clear text window canvas and reset cursor y / timer.
unsafe extern "C" fn text_clear_window(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = r32(c, (*c).r[0].wrapping_add(0x24));
    call(c, TEXT_ALIGN_LINE, 0x0202_13E3, [work, 0, 0, 0]);
    w32(c, work.wrapping_add(0xCC4), 0);
    w32(c, work.wrapping_add(0xCD0), 0);
    call(c, TEXT_WIN_CLEAR_CANVAS, 0x0202_13F3, [work, 0, 0, 0]);
    ret(c, lr);
}

/// `0x020213F8`: close text window (clear, reset stream, hide icon, upload VRAM, force close cb).
unsafe extern "C" fn text_close_window(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    let work = r32(c, task.wrapping_add(0x24));
    call(c, TEXT_CLEAR_WINDOW, 0x0202_1403, [task, 0, 0, 0]);
    w32(c, work.wrapping_add(0xCD8), 0);
    w8(c, work.wrapping_add(0xCF8), 0);
    if r32(c, work.wrapping_add(0x1528)) != 0 {
        call(c, ICON_HIDE, 0x0202_141D, [work.wrapping_add(0x48), 0, 0, 0]);
    }
    w32(c, task.wrapping_add(0x2C), 5);
    call(c, TEXT_WIN_UPLOAD_VRAM, 0x0202_1427, [work, 0, 0, 0]);
    call(c, TASK_FORCE_UPDATE, 0x0202_142F, [task, TEXT_CB_CLOSE, 0, 0]);
    ret(c, lr);
}

/// `0x0202143C`: append string `r1` to text work buffer and start typing update.
unsafe extern "C" fn text_append_str(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    let src = (*c).r[1];
    let work = r32(c, task.wrapping_add(0x24));
    call(c, STRLEN, 0x0202_144B, [src, 0, 0, 0]);
    let cur_len = call(c, STRLEN, 0x0202_1453, [work.wrapping_add(0xCF8), 0, 0, 0]);
    call(c, STRCPY, 0x0202_145F, [work.wrapping_add(0xCF8).wrapping_add(cur_len), src, 0, 0]);
    w32(c, task.wrapping_add(0x2C), 4);
    call(c, TEXT_ALIGN_LINE, 0x0202_1469, [work, 0, 0, 0]);
    call(c, TASK_FORCE_UPDATE, 0x0202_1471, [task, TEXT_UPDATE_TYPING, 0, 0]);
    ret(c, lr);
}

/// `0x0202147C`: advance cursor to next line, scrolling canvas if needed, then re-align.
unsafe extern "C" fn text_newline(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let fh = call(c, TEXT_WIN_FONT_HEIGHT, 0x0202_1485, [work, 0, 0, 0]) as i32;
    let line_gap = r32(c, work.wrapping_add(0xCBC)) as i32;
    let step = line_gap.wrapping_add(fh);
    let y_new = (r32(c, work.wrapping_add(0xCC4)) as i32).wrapping_add(step);
    w32(c, work.wrapping_add(0xCC4), y_new as u32);
    let max_h = r32(c, work.wrapping_add(0xCA4)) as i32;
    if y_new.wrapping_add(step).wrapping_sub(line_gap) > max_h {
        w32(c, work.wrapping_add(0xCC4), y_new.wrapping_sub(step) as u32);
        call(c, TEXT_WIN_SCROLL_UP, 0x0202_14BD, [work, step as u32, 0, 0]);
    }
    call(c, TEXT_ALIGN_LINE, 0x0202_14C3, [work, 0, 0, 0]);
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x020214CC`: handle control byte `r0` (`1..12`) for text work `r1`.
unsafe extern "C" fn text_handle_ctrl(c: *mut Cpu) {
    let lr = (*c).r[14];
    let ctrl = (*c).r[0];
    let work = (*c).r[1];
    let stream_id = r32(c, work.wrapping_add(0xCF0));
    let (buf, pos_ptr) = if stream_id <= 4 { select_stream(c, work, stream_id) } else { (0, 0) };

    match ctrl {
        1 => {
            w32(c, work.wrapping_add(0x1520), 0);
            let task = call(c, TASK_CURRENT, 0x0202_1541, [0, 0, 0, 0]);
            call(c, TEXT_CLEAR_WINDOW, 0x0202_1545, [task, 0, 0, 0]);
        }
        2 => {
            let task = call(c, TASK_CURRENT, 0x0202_154B, [0, 0, 0, 0]);
            call(c, TEXT_CLOSE_WINDOW, 0x0202_154F, [task, 0, 0, 0]);
        }
        3 | 4 => {
            w32(c, work.wrapping_add(0x1520), 0);
            let pos = r32(c, pos_ptr);
            let wait_v = r8s(c, buf.wrapping_add(pos));
            w32(c, work.wrapping_add(0xCD4), if wait_v == 0 { 0xFFFF_FFFF } else { wait_v as u32 });
            w32(c, pos_ptr, pos.wrapping_add(1));
            let ret_a = if ctrl == 3 { 0x0202_1575 } else { 0x0202_159D };
            call(c, TASK_SET_UPDATE, ret_a, [TEXT_UPDATE_WAIT, 0, 0, 0]);
            (*c).r[0] = 0;
            ret(c, lr);
            return;
        }
        8 => {
            w32(c, work.wrapping_add(0xCF0), 1);
            w32(c, work.wrapping_add(0xCDC), 0);
        }
        9 => {
            w32(c, work.wrapping_add(0xCF0), 2);
            w32(c, work.wrapping_add(0xCDC), 0);
        }
        10 => {
            call(c, TEXT_NEWLINE, 0x0202_15E7, [work, 0, 0, 0]);
        }
        11 => {
            w32(c, work.wrapping_add(0xCF0), 3);
            w32(c, work.wrapping_add(0xCDC), 0);
        }
        12 => {
            w32(c, work.wrapping_add(0xCF0), 4);
            w32(c, work.wrapping_add(0xCDC), 0);
        }
        _ => {}
    }
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x020215FC`: pop next UTF-16 char from text work `r0` (0=end, 1=ctrl handled, else u16 char).
unsafe extern "C" fn text_next_char(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let stream_id = r32(c, work.wrapping_add(0xCF0));
    let (buf, pos_ptr) = if stream_id <= 4 { select_stream(c, work, stream_id) } else { (0, 0) };
    let pos = r32(c, pos_ptr);
    let b0 = r8s(c, buf.wrapping_add(pos));
    if b0 == 0 {
        if stream_id == 0 {
            (*c).r[0] = 0;
        } else {
            w32(c, work.wrapping_add(0xCF0), 0);
            (*c).r[0] = 1;
        }
        ret(c, lr);
        return;
    }
    if (1..0x20).contains(&b0) {
        w32(c, pos_ptr, pos.wrapping_add(1));
        let res = call(c, TEXT_HANDLE_CTRL, 0x0202_1669, [b0 as u32, work, 0, 0]);
        (*c).r[0] = res & 0xFFFF;
        ret(c, lr);
        return;
    }
    let ch = if let Some((cp, len)) = decode_utf8_unit(c, buf, pos) {
        w32(c, pos_ptr, pos.wrapping_add(len));
        cp as u32
    } else {
        (*c).r[6]
    };
    (*c).r[0] = ch;
    ret(c, lr);
}

/// `0x020216E8`: measure pixel width of remaining characters on the current line.
unsafe extern "C" fn text_measure_line(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let mut main_pos = r32(c, work.wrapping_add(0xCD8));
    let mut sub_pos = 0u32;
    let mut stream_id = r32(c, work.wrapping_add(0xCF0));
    let mut width = 0i32;

    let sp0 = (*c).r[13];
    let glyph_buf = sp0.wrapping_sub(8);
    (*c).r[13] = glyph_buf;

    loop {
        let (buf, is_main) = if stream_id == 0 { (work.wrapping_add(0xCF8), true) } else { (r32(c, work.wrapping_add(0x14F8).wrapping_add(stream_id << 2)), false) };
        let pos = if is_main { main_pos } else { sub_pos };
        let b0 = r8s(c, buf.wrapping_add(pos));
        if b0 == 0 {
            if stream_id == 0 {
                break;
            }
            stream_id = 0;
            crate::nativechar::spend(c, 1);
            continue;
        }
        if (1..0x20).contains(&b0) {
            match b0 {
                8 => {
                    sub_pos = 0;
                    stream_id = 1;
                }
                9 => {
                    sub_pos = 0;
                    stream_id = 2;
                }
                10 => break,
                11 => {
                    sub_pos = 0;
                    stream_id = 3;
                }
                12 => {
                    sub_pos = 0;
                    stream_id = 4;
                }
                _ => {}
            }
            if is_main {
                main_pos = main_pos.wrapping_add(1);
            } else {
                sub_pos = sub_pos.wrapping_add(1);
            }
            crate::nativechar::spend(c, 1);
            continue;
        }
        let ch = if let Some((cp, len)) = decode_utf8_unit(c, buf, pos) {
            if is_main {
                main_pos = main_pos.wrapping_add(len);
            } else {
                sub_pos = sub_pos.wrapping_add(len);
            }
            cp as u32
        } else {
            0
        };
        call(c, TEXT_WIN_GET_GLYPH, 0x0202_1817, [work, glyph_buf, ch, 0]);
        let adv = r8s(c, r32(c, glyph_buf).wrapping_add(2));
        let next_w = width.wrapping_add(adv);
        let max_w = r32(c, work.wrapping_add(0xCA0)) as i32;
        if next_w > max_w {
            break;
        }
        width = next_w;
        crate::nativechar::spend(c, 1);
    }
    (*c).r[13] = sp0;
    (*c).r[0] = width as u32;
    ret(c, lr);
}

/// `0x02021844`: set horizontal cursor `x` (`[work + 0xCC0]`) according to alignment (`[work + 0xCF4]`).
unsafe extern "C" fn text_align_line(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    match r32(c, work.wrapping_add(0xCF4)) {
        0 => w32(c, work.wrapping_add(0xCC0), 0),
        1 => {
            let lw = call(c, TEXT_MEASURE_LINE, 0x0202_1867, [work, 0, 0, 0]) as i32;
            let max_w = r32(c, work.wrapping_add(0xCA0)) as i32;
            w32(c, work.wrapping_add(0xCC0), ((max_w - lw) / 2) as u32);
        }
        2 => {
            let lw = call(c, TEXT_MEASURE_LINE, 0x0202_187F, [work, 0, 0, 0]) as i32;
            let max_w = r32(c, work.wrapping_add(0xCA0)) as i32;
            w32(c, work.wrapping_add(0xCC0), (max_w - lw) as u32);
        }
        _ => {}
    }
    ret(c, lr);
}

/// `0x02021890`: draw one character from stream onto text window canvas (returns 1 if drawn, 0 if stopped).
unsafe extern "C" fn text_draw_one_char(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let ch = loop {
        let v = call(c, TEXT_NEXT_CHAR, 0x0202_189D, [work, 0, 0, 0]);
        if v == 1 {
            crate::nativechar::spend(c, 1);
            continue;
        }
        break v;
    };
    if ch == 0 {
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }
    let sp0 = (*c).r[13];
    let sp_call = sp0.wrapping_sub(0x0C);
    (*c).r[13] = sp_call;
    let glyph_buf = sp_call.wrapping_add(4);
    call(c, TEXT_WIN_GET_GLYPH, 0x0202_18B1, [work, glyph_buf, ch, 0]);
    let adv = r8s(c, r32(c, glyph_buf).wrapping_add(2));
    let cur_x = r32(c, work.wrapping_add(0xCC0)) as i32;
    let max_w = r32(c, work.wrapping_add(0xCA0)) as i32;
    if cur_x.wrapping_add(adv) > max_w {
        (*c).r[13] = sp0;
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }
    w32(c, sp_call, ch);
    let draw_x = cur_x.wrapping_add(r32(c, work.wrapping_add(0xCA8)) as i32) as u32;
    let draw_y = (r32(c, work.wrapping_add(0xCC4)) as i32).wrapping_add(r32(c, work.wrapping_add(0xCB0)) as i32) as u32;
    let color = r32(c, work.wrapping_add(0xCC8));
    call(c, TEXT_WIN_DRAW_CHAR, 0x0202_18EF, [work, draw_x, draw_y, color]);
    let adv2 = r8s(c, r32(c, glyph_buf).wrapping_add(2));
    let h_space = r32(c, work.wrapping_add(0xCB8)) as i32;
    let cur_x2 = r32(c, work.wrapping_add(0xCC0)) as i32;
    w32(c, work.wrapping_add(0xCC0), cur_x2.wrapping_add(adv2.wrapping_add(h_space)) as u32);
    (*c).r[13] = sp0;
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021914`: advance typewriter speed accumulator and draw ready characters.
unsafe extern "C" fn text_step_typewriter(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let flag = call(c, TASK_MGR_FLAG, 0x0202_191D, [0, 0, 0, 0]);
    let thresh = if flag == 0 { 0x1Ei32 } else { 0x3Ci32 };
    let rate = if r32(c, work.wrapping_add(0x1520)) != 0 { 0x78i32 } else { r32(c, work.wrapping_add(0xCCC)) as i32 };
    let mut acc = (r32(c, work.wrapping_add(0xCD0)) as i32).wrapping_add(rate);
    w32(c, work.wrapping_add(0xCD0), acc as u32);
    let mut drew = 0u32;
    if acc >= thresh {
        loop {
            if call(c, TEXT_DRAW_ONE_CHAR, 0x0202_194F, [work, 0, 0, 0]) == 0 {
                w32(c, work.wrapping_add(0xCD0), 0);
                break;
            }
            drew = 1;
            acc = (r32(c, work.wrapping_add(0xCD0)) as i32).wrapping_sub(thresh);
            w32(c, work.wrapping_add(0xCD0), acc as u32);
            if acc >= thresh {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
    }
    (*c).r[0] = drew;
    ret(c, lr);
}

/// `0x0202197C`: return 1 if text work `r0` has more characters to output, else 0.
unsafe extern "C" fn text_has_more(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let stream_id = r32(c, work.wrapping_add(0xCF0));
    (*c).r[0] = match stream_id {
        0 => {
            let pos = r32(c, work.wrapping_add(0xCD8));
            u32::from(r8s(c, work.wrapping_add(0xCF8).wrapping_add(pos)) != 0)
        }
        1..=4 => 1,
        _ => 0,
    };
    ret(c, lr);
}

/// `0x020219BC`: task update callback while typing text.
unsafe extern "C" fn text_update_typing(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = call(c, TASK_CURRENT_WORK, 0x0202_19C3, [0, 0, 0, 0]);
    call(c, TEXT_TASK_TICK_COMMON, 0x0202_19C9, [work, 0, 0, 0]);
    if call(c, TEXT_HAS_MORE, 0x0202_19CF, [work, 0, 0, 0]) != 0 {
        call(c, TEXT_STEP_TYPEWRITER, 0x0202_19D9, [work, 0, 0, 0]);
    } else {
        w8(c, work.wrapping_add(0xCF8), 0);
        w32(c, work.wrapping_add(0xCD8), 0);
        w32(c, work.wrapping_add(0xCF0), 0);
        call(c, TASK_SET_USER, 0x0202_19F1, [3, 0, 0, 0]);
        call(c, TASK_SET_UPDATE, 0x0202_19F7, [TEXT_CB_IDLE, 0, 0, 0]);
    }
    if r32(c, work.wrapping_add(0xCE0)) != 0 {
        call(c, TEXT_UPDATE_CHOICE, 0x0202_1A07, [work, 0, 0, 0]);
    }
    if r32(c, work.wrapping_add(0x1528)) != 0 {
        call(c, ICON_UPDATE, 0x0202_1A17, [work.wrapping_add(0x48), 0, 0, 0]);
    }
    call(c, TEXT_WIN_UPLOAD_VRAM, 0x0202_1A1D, [work, 0, 0, 0]);
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021A2C`: task update callback while waiting for A/touch or timer.
unsafe extern "C" fn text_update_wait(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = call(c, TASK_CURRENT_WORK, 0x0202_1A33, [0, 0, 0, 0]);
    let mut done = false;
    call(c, TEXT_TASK_TICK_COMMON, 0x0202_1A3B, [work, 0, 0, 0]);
    let timer = r32(c, work.wrapping_add(0xCD4)) as i32;
    if timer > 0 {
        let next = timer - 1;
        w32(c, work.wrapping_add(0xCD4), next as u32);
        if next == 0 {
            done = true;
        }
    }
    if r16(c, KEY_TRG) & 0x83 != 0 || call(c, TEXT_TOUCH_ADVANCE, 0x0202_1A5F, [work, 0, 0, 0]) != 0 {
        done = true;
    }
    if done {
        if r32(c, work.wrapping_add(0x1528)) != 0 {
            call(c, ICON_SET_BLINK, 0x0202_1A7B, [work.wrapping_add(0x48), 0, 0, 0]);
        }
        w32(c, work.wrapping_add(0xCD0), 0);
        call(c, TASK_SET_UPDATE, 0x0202_1A89, [TEXT_UPDATE_TYPING, 0, 0, 0]);
    } else {
        let cnt = (r32(c, work.wrapping_add(0xCD0)) as i32).wrapping_add(1);
        w32(c, work.wrapping_add(0xCD0), cnt as u32);
        let phase = cnt / 8;
        let show = if phase >= 2 {
            w32(c, work.wrapping_add(0xCD0), 0);
            true
        } else {
            phase == 0
        };
        if r32(c, work.wrapping_add(0x1528)) != 0 {
            let ret_a = if show { 0x0202_1ABD } else { 0x0202_1AC9 };
            call(c, ICON_SET_BLINK, ret_a, [work.wrapping_add(0x48), u32::from(show), 0, 0]);
        }
    }
    if r32(c, work.wrapping_add(0xCE0)) != 0 {
        call(c, TEXT_UPDATE_CHOICE, 0x0202_1AD9, [work, 0, 0, 0]);
    }
    if r32(c, work.wrapping_add(0x1528)) != 0 {
        call(c, ICON_UPDATE, 0x0202_1AE9, [work.wrapping_add(0x48), 0, 0, 0]);
    }
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021AFC`: update choice cursor, D-pad/touch input, and confirmation flash.
unsafe extern "C" fn text_update_choice(c: *mut Cpu) {
    let lr = (*c).r[14];
    let work = (*c).r[0];
    let state = r32(c, work.wrapping_add(0xCE0));
    if state == 1 {
        if r32(c, work.wrapping_add(0x1514)) != 0 {
            let tx = r16(c, work.wrapping_add(0x1518));
            let ty = r16(c, work.wrapping_add(0x151A));
            let hit = call(c, CHOICE_HIT_TEST, 0x0202_1B23, [work.wrapping_add(0x48), tx, ty, 0]) as i32;
            if hit >= 0 {
                w32(c, work.wrapping_add(0xCE8), hit as u32);
                w32(c, work.wrapping_add(0xCE4), 0);
                w32(c, work.wrapping_add(0xCE0), 2);
            }
        } else {
            let keys = r16(c, KEY_TRG);
            if keys & 0x40 != 0 {
                let mut cur = (r32(c, work.wrapping_add(0xCEC)) as i32) - 1;
                if cur < 0 {
                    cur = (r32(c, work.wrapping_add(0x678)) as i32) - 1;
                }
                w32(c, work.wrapping_add(0xCEC), cur as u32);
                call(c, CHOICE_SET_CURSOR, 0x0202_1B73, [work.wrapping_add(0x48), cur as u32, 0, 0]);
            } else if keys & 0x80 != 0 {
                let mut cur = (r32(c, work.wrapping_add(0xCEC)) as i32) + 1;
                if cur >= r32(c, work.wrapping_add(0x678)) as i32 {
                    cur = 0;
                }
                w32(c, work.wrapping_add(0xCEC), cur as u32);
                call(c, CHOICE_SET_CURSOR, 0x0202_1BA9, [work.wrapping_add(0x48), cur as u32, 0, 0]);
            } else if keys & 0x01 != 0 {
                let cur = r32(c, work.wrapping_add(0xCEC));
                w32(c, work.wrapping_add(0xCE8), cur);
                w32(c, work.wrapping_add(0xCE4), 0);
                w32(c, work.wrapping_add(0xCE0), 2);
            } else if keys & 0x02 != 0 {
                let last = (r32(c, work.wrapping_add(0x678)) as i32) - 1;
                w32(c, work.wrapping_add(0xCE8), last as u32);
                w32(c, work.wrapping_add(0xCE4), 0);
                w32(c, work.wrapping_add(0xCE0), 2);
                let cur = r32(c, work.wrapping_add(0xCEC));
                call(c, CHOICE_SET_CURSOR, 0x0202_1BEF, [work.wrapping_add(0x48), cur, 0, 0]);
            }
        }
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }
    let frame = r32(c, work.wrapping_add(0xCE4));
    let q = call(c, SDIV, 0x0202_1BFB, [frame, 3, 0, 0]) as i32;
    let blink = u32::from(q % 2 != 0);
    let chosen = r32(c, work.wrapping_add(0xCE8));
    call(c, CHOICE_FLASH_ITEM, 0x0202_1C1B, [work.wrapping_add(0x48), chosen, blink, 0]);
    let next = (r32(c, work.wrapping_add(0xCE4)) as i32) + 1;
    w32(c, work.wrapping_add(0xCE4), next as u32);
    if next > 0x12 {
        call(c, CHOICE_FINISH, 0x0202_1C31, [work.wrapping_add(0x48), 0, 0, 0]);
        w32(c, work.wrapping_add(0xCE0), 0);
        (*c).r[0] = 1;
    } else {
        (*c).r[0] = 0;
    }
    ret(c, lr);
}

/// `0x02021C58`: load font file `r1` into font object `r0`.
unsafe extern "C" fn font_load_file(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let path = (*c).r[1];
    let data = call(c, FILE_LOAD_ALLOC, 0x0202_1C63, [path, 0, 0, 0]);
    w32(c, font + 8, data);
    call(c, FONT_INIT, 0x0202_1C6D, [font, data, 0, 0]);
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021C70`: unload font file buffer and compact heap.
unsafe extern "C" fn font_unload_file(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    call(c, HEAP_FREE, 0x0202_1C79, [r32(c, font + 8), 0, 0, 0]);
    let heap = r32(c, r32(c, HEAP_OBJ_PTR) + 4);
    call(c, HEAP_COMPACT, 0x0202_1C85, [heap, 4, 0, 0]);
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021C8C`: get BG screen base pointer for BG id `0..=7`.
unsafe extern "C" fn bg_get_scr_ptr(c: *mut Cpu) {
    let lr = (*c).r[14];
    let bg = (*c).r[0];
    let res = match bg {
        0 => {
            if r32(c, REG_DISPCNT_A) & 8 == 0 {
                call(c, G2_GET_BG0_SCR_PTR, 0x0202_1CC1, [0, 0, 0, 0])
            } else {
                0
            }
        }
        1 => call(c, G2_GET_BG1_SCR_PTR, 0x0202_1CC7, [0, 0, 0, 0]),
        2 => call(c, G2_GET_BG2_SCR_PTR, 0x0202_1CCD, [0, 0, 0, 0]),
        3 => call(c, G2_GET_BG3_SCR_PTR, 0x0202_1CD3, [0, 0, 0, 0]),
        4 => call(c, G2S_GET_BG0_SCR_PTR, 0x0202_1CD9, [0, 0, 0, 0]),
        5 => call(c, G2S_GET_BG1_SCR_PTR, 0x0202_1CDF, [0, 0, 0, 0]),
        6 => call(c, G2S_GET_BG2_SCR_PTR, 0x0202_1CE5, [0, 0, 0, 0]),
        7 => call(c, G2S_GET_BG3_SCR_PTR, 0x0202_1CEB, [0, 0, 0, 0]),
        _ => 0,
    };
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x02021CF0`: return glyph bpp (`font->res->cgly->bpp`).
unsafe extern "C" fn font_get_bpp(c: *mut Cpu) {
    let lr = (*c).r[14];
    let res = r32(c, (*c).r[0]);
    let cgly = r32(c, res + 8);
    (*c).r[0] = r8(c, cgly + 6);
    ret(c, lr);
}

/// `0x02021CF8`: generate 16-entry RGB555 grayscale font palette into `r1`.
unsafe extern "C" fn font_gen_palette(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let mut dst = (*c).r[1];
    let bpp = call(c, FONT_GET_BPP, 0x0202_1D01, [font, 0, 0, 0]) as i32;
    let mut count = 1i32;
    if bpp > 0 {
        for i in 0..bpp {
            count <<= 1;
            if i + 1 < bpp {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    let mut idx = 0i32;
    if count > 0 {
        let denom = (count - 1) as u32;
        let mut numer = 0u32;
        while idx < count {
            let mut v = call(c, SDIV, 0x0202_1D27, [numer, denom, 0, 0]) as i32;
            if v != 0 {
                v = (v + 4).min(31);
            }
            let rgb = (v as u32) | ((v as u32) << 5) | ((v as u32) << 10);
            w16(c, dst, rgb);
            idx += 1;
            numer = numer.wrapping_add(31);
            dst = dst.wrapping_add(2);
            if idx < count {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    while idx < 16 {
        w16(c, dst, 0);
        idx += 1;
        dst = dst.wrapping_add(2);
        if idx < 16 {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x02021D5C`: initialize text window CharCanvas (`r0=win, r1=bg, r2=font, r3=desc`).
unsafe extern "C" fn text_win_init_canvas(c: *mut Cpu) {
    let lr = (*c).r[14];
    let win = (*c).r[0];
    let bg = (*c).r[1];
    let font = (*c).r[2];
    let desc = (*c).r[3];

    w32(c, win, font);
    let mut scr_size = 0u32;
    let mut color_8bpp = 0u32;
    let bg_reg: Option<(u32, u32)> = match bg {
        0 => {
            if r32(c, REG_DISPCNT_A) & 8 == 0 {
                Some((0x04, REG_BG0CNT_A))
            } else {
                None
            }
        }
        1 => Some((0x05, REG_BG1CNT_A)),
        2 => Some((0x06, REG_BG2CNT_A)),
        3 => Some((0x07, REG_BG3CNT_A)),
        4 => Some((0x14, REG_BG0CNT_B)),
        5 => Some((0x15, REG_BG1CNT_B)),
        6 => Some((0x16, REG_BG2CNT_B)),
        7 => Some((0x17, REG_BG3CNT_B)),
        _ => None,
    };
    if let Some((vram_id, reg)) = bg_reg {
        w32(c, win + 0x30, vram_id);
        let cnt = r16(c, reg);
        scr_size = (cnt >> 14) & 3;
        color_8bpp = (cnt >> 7) & 1;
    }

    w32(c, win + 0x38, r32(c, desc + 0x10));
    let scr_w = if scr_size == 0 || scr_size == 2 { 0x20u32 } else { 0x40u32 };
    let scr_ptr = call(c, BG_GET_SCR_PTR, 0x0202_1E7B, [bg, 0, 0, 0]);

    let sp0 = (*c).r[13];
    let sp_call = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp_call;
    w32(c, sp_call, r32(c, desc + 4));
    w32(c, sp_call + 4, scr_w);
    w32(c, sp_call + 8, r32(c, desc + 0x10));
    w32(c, sp_call + 0x0C, r32(c, desc + 0x14));
    call(c, CANVAS_MAKE_TEXT_SCR, 0x0202_1E93, [scr_ptr, r32(c, desc + 8), r32(c, desc + 0x0C), r32(c, desc)]);

    let tile_bytes = if color_8bpp == 0 { 0x20u32 } else { 0x40u32 };
    w32(c, win + 0x44, tile_bytes);
    let w_tiles = r32(c, desc + 8);
    let h_tiles = r32(c, desc + 0x0C);
    w32(c, win + 0x3C, w_tiles);
    w32(c, win + 0x40, h_tiles);
    let buf_sz = tile_bytes.wrapping_mul(w_tiles).wrapping_mul(h_tiles);
    w32(c, win + 0x34, buf_sz);
    let buf = call(c, HEAP_ALLOC_DEFAULT, 0x0202_1EB7, [buf_sz, 0, 0, 0]);
    w32(c, win + 0x2C, buf);
    call(c, MI_CPU_FILL, 0x0202_1EC3, [0, buf, r32(c, win + 0x34), 0]);

    let bpp = if color_8bpp == 0 { 4u32 } else { 8u32 };
    w32(c, sp_call, bpp);
    call(c, CANVAS_INIT_BG, 0x0202_1EDB, [win + 4, r32(c, win + 0x2C), w_tiles, h_tiles]);
    (*c).r[13] = sp0;

    w32(c, win + 0x1C, win + 4);
    w32(c, win + 0x20, r32(c, win));
    w32(c, win + 0x24, r32(c, desc + 0x18));
    w32(c, win + 0x28, r32(c, desc + 0x1C));
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021F10`: free text window character buffer (`[r0 + 0x2C]`).
unsafe extern "C" fn text_win_free_buf(c: *mut Cpu) {
    let lr = (*c).r[14];
    call(c, HEAP_FREE, 0x0202_1F19, [r32(c, (*c).r[0] + 0x2C), 0, 0, 0]);
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x02021F1C`: upload text window character buffer to VRAM (`0x0203E26C`).
unsafe extern "C" fn text_win_upload_vram(c: *mut Cpu) {
    let lr = (*c).r[14];
    let win = (*c).r[0];
    let vram_id = r32(c, win + 0x30);
    let offset = r32(c, win + 0x44).wrapping_mul(r32(c, win + 0x38));
    let src = r32(c, win + 0x2C);
    let size = r32(c, win + 0x34);
    call(c, GX_LOAD_VRAM_WRAP, 0x0202_1F31, [vram_id, offset, src, size]);
    ret(c, lr);
}

/// `0x02021F34`: clear text window CharCanvas via virtual method `canvas->vtable[1]`.
unsafe extern "C" fn text_win_clear_canvas(c: *mut Cpu) {
    let lr = (*c).r[14];
    let win = (*c).r[0];
    let color = (*c).r[1];
    let clear_fn = r32(c, r32(c, win + 0x18) + 4);
    call(c, clear_fn, 0x0202_1F41, [win + 4, color, 0, 0]);
    ret(c, lr);
}

/// `0x02021F44`: draw text string on text screen with font orientation (`0x02034908`).
unsafe extern "C" fn text_win_draw_str(c: *mut Cpu) {
    let lr = (*c).r[14];
    let win = (*c).r[0];
    let x = (*c).r[1];
    let y = (*c).r[2];
    let color = (*c).r[3];
    let sp0 = (*c).r[13];
    let arg4 = r32(c, sp0);
    let arg5 = r32(c, sp0 + 4);

    let font = r32(c, win + 0x20);
    let orient = r8(c, r32(c, r32(c, font) + 8) + 7);
    let (dx, dy): (u8, u8) = match orient {
        0 | 7 => (1, 0),
        1 | 2 => (0, 1),
        3 | 4 => (0xFF, 0),
        5 | 6 => (0, 0xFF),
        _ => (0, 0),
    };

    let sp_call = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp_call;
    w32(c, sp_call, arg4);
    w32(c, sp_call + 4, arg5);
    w8(c, sp_call + 8, dx as u32);
    w8(c, sp_call + 9, dy as u32);
    call(c, TEXT_SCREEN_DRAW, 0x0202_1FB5, [win + 0x1C, x, y, color]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02021FB8`: draw single char onto text window canvas (`0x02034110`).
unsafe extern "C" fn text_win_draw_char(c: *mut Cpu) {
    let lr = (*c).r[14];
    let win = (*c).r[0];
    let x = (*c).r[1];
    let y = (*c).r[2];
    let color = (*c).r[3];
    let sp0 = (*c).r[13];
    let code = r16(c, sp0);

    let sp_call = sp0.wrapping_sub(8);
    (*c).r[13] = sp_call;
    w32(c, sp_call, color);
    w32(c, sp_call + 4, code);
    let adv = call(c, CANVAS_DRAW_CHAR, 0x0202_1FD7, [win + 4, r32(c, win), x, y]);
    (*c).r[13] = sp0;
    (*c).r[0] = adv;
    ret(c, lr);
}

/// `0x02021FDC`: return font cell height (`win->font->res->cgly->cell_h`).
unsafe extern "C" fn text_win_font_height(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = r32(c, (*c).r[0]);
    let res = r32(c, font);
    let cgly = r32(c, res + 8);
    (*c).r[0] = r8(c, cgly + 1);
    ret(c, lr);
}

/// `0x02021FE8`: populate glyph struct `r1` (`widths_ptr`, `bitmap_ptr`) for char code `r2`.
unsafe extern "C" fn text_win_get_glyph(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = r32(c, (*c).r[0]);
    let out = (*c).r[1];
    let code = (*c).r[2];
    let mut idx = call(c, FONT_FIND_GLYPH, 0x0202_1FF7, [font, code, 0, 0]);
    if idx == 0xFFFF {
        idx = r16(c, r32(c, font) + 2);
    }
    let cw = call(c, FONT_CHAR_WIDTHS, 0x0202_200B, [font, idx, 0, 0]);
    w32(c, out, cw);
    let cgly = r32(c, r32(c, font) + 8);
    let cell_sz = r16(c, cgly + 2);
    w32(c, out + 4, cgly.wrapping_add(8).wrapping_add(idx.wrapping_mul(cell_sz)));
    ret(c, lr);
}

/// `0x02022024`: scroll text window tile buffer up by `r1` pixels and clear bottom strip.
unsafe extern "C" fn text_win_scroll_up(c: *mut Cpu) {
    let lr = (*c).r[14];
    let win = (*c).r[0];
    let scroll_px = (*c).r[1] as i32;
    let tile_rows = scroll_px / 8;
    let rem_px = scroll_px % 8;

    if tile_rows > 0 {
        let tile_bytes = r32(c, win + 0x44);
        let w_tiles = r32(c, win + 0x3C);
        let shift_bytes = tile_bytes.wrapping_mul(w_tiles).wrapping_mul(tile_rows as u32);
        let dst = r32(c, win + 0x2C);
        let total = r32(c, win + 0x34);
        call(c, MI_CPU_COPY_FAST, 0x0202_205F, [dst.wrapping_add(shift_bytes), dst, total.wrapping_sub(shift_bytes), 0]);
    }
    let w_tiles = r32(c, win + 0x3C) as i32;
    let tile_bytes = r32(c, win + 0x44);
    let row_bytes = tile_bytes.wrapping_mul(w_tiles as u32);
    let line_shift = (rem_px as u32).wrapping_mul((tile_bytes as i32 / 8) as u32);
    let h_tiles = r32(c, win + 0x40) as i32;

    if h_tiles > 0 {
        let mut row_off = 0u32;
        let copy_len = row_bytes.wrapping_sub(line_shift);
        for ry in 0..h_tiles {
            let base = r32(c, win + 0x2C).wrapping_add(row_off);
            call(c, MI_CPU_COPY_FAST, 0x0202_2099, [base.wrapping_add(line_shift), base, copy_len, 0]);
            let mut next_tile = base.wrapping_add(row_bytes);
            let cur_w = r32(c, win + 0x3C) as i32;
            if cur_w > 0 {
                let mut tx = 0i32;
                loop {
                    let tb = r32(c, win + 0x44);
                    let dst_tail = next_tile.wrapping_sub(row_bytes).wrapping_add(tb).wrapping_sub(line_shift);
                    call(c, MI_CPU_COPY_32, 0x0202_20B7, [next_tile, dst_tail, line_shift, 0]);
                    tx += 1;
                    next_tile = next_tile.wrapping_add(r32(c, win + 0x44));
                    if tx < r32(c, win + 0x3C) as i32 {
                        crate::nativechar::spend(c, 1);
                    } else {
                        break;
                    }
                }
            }
            row_off = row_off.wrapping_add(row_bytes);
            if ry + 1 < r32(c, win + 0x40) as i32 {
                crate::nativechar::spend(c, 1);
            }
        }
    }

    let sp0 = (*c).r[13];
    let sp_call = sp0.wrapping_sub(8);
    (*c).r[13] = sp_call;
    let final_w = r32(c, win + 0x3C);
    let final_h = r32(c, win + 0x40);
    w32(c, sp_call, final_w << 3);
    w32(c, sp_call + 4, scroll_px as u32);
    let clear_area_fn = r32(c, r32(c, win + 0x18) + 8);
    let clear_y = (final_h << 3).wrapping_sub(scroll_px as u32);
    call(c, clear_area_fn, 0x0202_20F1, [win + 4, 0, 0, clear_y]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x020220F4`: convert NUL-terminated UTF-16 string `r0` to UTF-8 buffer `r1`.
unsafe extern "C" fn utf16_to_utf8(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mut src = (*c).r[0];
    let mut dst = (*c).r[1];
    let len = call(c, WCSLEN, 0x0202_20FF, [src, 0, 0, 0]) as i32;
    if len > 0 {
        for i in 0..len {
            let ch = r16(c, src);
            if (1..=0x7F).contains(&ch) {
                w8(c, dst, ch);
                dst = dst.wrapping_add(1);
            } else if ch > 0x7FF {
                w8(c, dst, 0xE0 | ((ch >> 12) & 0x0F));
                w8(c, dst + 1, 0x80 | ((ch >> 6) & 0x3F));
                w8(c, dst + 2, 0x80 | (ch & 0x3F));
                dst = dst.wrapping_add(3);
            } else {
                w8(c, dst, 0xC0 | ((ch >> 6) & 0x1F));
                w8(c, dst + 1, 0x80 | (ch & 0x3F));
                dst = dst.wrapping_add(2);
            }
            src = src.wrapping_add(2);
            if i + 1 < len {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    w8(c, dst, 0);
    ret(c, lr);
}

/// `0x0202216C`: convert NUL-terminated UTF-8 string `r0` to UTF-16 buffer `r1`.
unsafe extern "C" fn utf8_to_utf16(c: *mut Cpu) {
    let lr = (*c).r[14];
    let src = (*c).r[0];
    let mut dst = (*c).r[1];
    let len = call(c, STRLEN, 0x0202_2177, [src, 0, 0, 0]) as i32;
    if len > 0 {
        let mut i = 0i32;
        while i < len {
            let b0 = r8s(c, src.wrapping_add(i as u32));
            if (1..0x80).contains(&b0) {
                w16(c, dst, b0 as u32);
                i += 1;
            } else if (b0 & 0xE0) == 0xC0 {
                let b1 = r8s(c, src.wrapping_add(i as u32 + 1));
                let cp = (((b0 & 0x1F) as u32) << 6) | ((b1 & 0x3F) as u32);
                w16(c, dst, cp);
                i += 2;
            } else if (b0 & 0xF0) == 0xE0 {
                let b1 = r8s(c, src.wrapping_add(i as u32 + 1));
                let b2 = r8s(c, src.wrapping_add(i as u32 + 2));
                let cp = (((b0 & 0x0F) as u32) << 12) | (((b1 & 0x3F) as u32) << 6) | ((b2 & 0x3F) as u32);
                w16(c, dst, cp);
                i += 3;
            }
            dst = dst.wrapping_add(2);
            if i < len {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    w16(c, dst, 0);
    ret(c, lr);
}

/// `0x020221FC`: map language/region index `0..=7` to font/script table id.
unsafe extern "C" fn lang_to_font_id(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = lang_to_font_id_pure((*c).r[0]);
    ret(c, lr);
}

/// `0x02022240`: progress tier A from `[0x0209C9B4 + 0x68]`.
unsafe extern "C" fn progress_tier_a(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = progress_tier_a_pure(r32(c, PROGRESS_STATE + 0x68)) as u32;
    ret(c, lr);
}

/// `0x02022294`: progress tier B from `[0x0209C9B4 + 0x68]`.
unsafe extern "C" fn progress_tier_b(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = progress_tier_b_pure(r32(c, PROGRESS_STATE + 0x68)) as u32;
    ret(c, lr);
}

/// `0x020222C8`: reload portrait slot `*r0` for portrait index `r1 % 6`.
unsafe extern "C" fn portrait_load_slot(c: *mut Cpu) {
    let lr = (*c).r[14];
    let slot = (*c).r[0];
    let idx = (*c).r[1];
    let old = r32(c, slot);
    if old != 0 {
        call(c, HEAP_FREE, 0x0202_22DB, [old, 0, 0, 0]);
        w32(c, slot, 0);
    }
    call(c, SDIVMOD, 0x0202_22E7, [idx, 6, 0, 0]);
    let rem = (*c).r[1];
    let entry = r32(c, PORTRAIT_TABLE.wrapping_add(rem << 2));
    let sp0 = (*c).r[13];
    let sp_call = sp0.wrapping_sub(0x0C);
    (*c).r[13] = sp_call;
    let handle = call(c, PORTRAIT_LOAD, 0x0202_22F3, [sp_call, entry, 0, 0]);
    w32(c, slot, handle);
    call(c, PORTRAIT_BIND, 0x0202_2301, [5, r32(c, sp_call), r32(c, sp_call + 4), r32(c, sp_call + 8)]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02022308`: load font/palette and create text window task (`0x02061F18`).
unsafe extern "C" fn text_spawn_window(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let x = (*c).r[1];
    let y = (*c).r[2];
    let w = (*c).r[3];
    let sp0 = (*c).r[13];
    let h = r32(c, sp0);
    let align = r32(c, sp0 + 4);
    let tile_base = r32(c, sp0 + 8);
    let h_space = r32(c, sp0 + 0x0C);

    call(c, GX_LOAD_BG_PLTT, 0x0202_2321, [TEXT_PALETTE_SRC, 0x1A0, 0x20, 0]);
    call(c, FONT_LOAD_FILE, 0x0202_2329, [font, FONT_PATH_STR, 0, 0]);

    let sp_call = sp0.wrapping_sub(0x40);
    (*c).r[13] = sp_call;
    call(c, MEMSET, 0x0202_2333, [sp_call, 0, 0x40, 0]);
    w32(c, sp_call, font);
    w32(c, sp_call + 0x04, 3);
    w32(c, sp_call + 0x08, x);
    w32(c, sp_call + 0x0C, y);
    w32(c, sp_call + 0x10, w.wrapping_sub(2));
    w32(c, sp_call + 0x14, h);
    w32(c, sp_call + 0x18, 2);
    w32(c, sp_call + 0x1C, 0);
    w32(c, sp_call + 0x20, h_space);
    w32(c, sp_call + 0x24, 0);
    w32(c, sp_call + 0x28, tile_base);
    w32(c, sp_call + 0x2C, 0xFFFF_FFFF);
    w32(c, sp_call + 0x30, 1);
    w32(c, sp_call + 0x34, 0x0D);
    w32(c, sp_call + 0x38, 0x78);
    w32(c, sp_call + 0x3C, align);
    let task = call(c, TASK_CREATE, 0x0202_2379, [TEXT_TASK_DESC, sp_call, 0, 0]);
    (*c).r[13] = sp0;
    (*c).r[0] = task;
    ret(c, lr);
}

/// `0x02022388`: clear BG3 screen and reconfigure existing text window task `r0`.
unsafe extern "C" fn text_reconfig_window(c: *mut Cpu) {
    let lr = (*c).r[14];
    let task = (*c).r[0];
    let font = (*c).r[1];
    let x = (*c).r[2];
    let y = (*c).r[3];
    let sp0 = (*c).r[13];
    let w = r32(c, sp0);
    let h = r32(c, sp0 + 4);
    let align = r32(c, sp0 + 8);
    let tile_base = r32(c, sp0 + 0x0C);
    let speed = r32(c, sp0 + 0x10);
    let h_space = r32(c, sp0 + 0x14);

    let sp_call = sp0.wrapping_sub(0x40);
    (*c).r[13] = sp_call;
    w32(c, sp_call, font);
    w32(c, sp_call + 0x04, 3);
    w32(c, sp_call + 0x08, x);
    w32(c, sp_call + 0x0C, y);
    w32(c, sp_call + 0x10, w.wrapping_sub(2));
    w32(c, sp_call + 0x14, h);
    w32(c, sp_call + 0x18, 2);
    w32(c, sp_call + 0x1C, 0);
    w32(c, sp_call + 0x20, h_space);
    w32(c, sp_call + 0x24, 0);
    w32(c, sp_call + 0x28, tile_base);
    w32(c, sp_call + 0x2C, 0xFFFF_FFFF);
    w32(c, sp_call + 0x30, 1);
    w32(c, sp_call + 0x34, 0x0D);
    w32(c, sp_call + 0x38, speed);
    w32(c, sp_call + 0x3C, align);
    let scr_ptr = call(c, G2_GET_BG3_SCR_PTR, 0x0202_23D3, [0, 0, 0, 0]);
    call(c, MI_CPU_FILL, 0x0202_23DF, [0, scr_ptr, 0x600, 0]);
    call(c, TEXT_RECONFIG_TASK, 0x0202_23E7, [task, sp_call, 0, 0]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x020223EC`: unload font `r0` (if non-null) and destroy text task `r1`.
unsafe extern "C" fn text_destroy_window(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let task = (*c).r[1];
    if font != 0 {
        call(c, FONT_UNLOAD_FILE, 0x0202_23F9, [font, 0, 0, 0]);
    }
    call(c, TASK_DESTROY_WRAP, 0x0202_23FF, [task, 0, 0, 0]);
    ret(c, lr);
}

pub(crate) const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("text_reconfig_task", TEXT_RECONFIG_TASK, text_reconfig_task),
    ("text_open_window", TEXT_OPEN_WINDOW, text_open_window),
    ("text_clear_window", TEXT_CLEAR_WINDOW, text_clear_window),
    ("text_close_window", TEXT_CLOSE_WINDOW, text_close_window),
    ("text_append_str", TEXT_APPEND_STR, text_append_str),
    ("text_newline", TEXT_NEWLINE, text_newline),
    ("text_handle_ctrl", TEXT_HANDLE_CTRL, text_handle_ctrl),
    ("text_next_char", TEXT_NEXT_CHAR, text_next_char),
    ("text_measure_line", TEXT_MEASURE_LINE, text_measure_line),
    ("text_align_line", TEXT_ALIGN_LINE, text_align_line),
    ("text_draw_one_char", TEXT_DRAW_ONE_CHAR, text_draw_one_char),
    ("text_step_typewriter", TEXT_STEP_TYPEWRITER, text_step_typewriter),
    ("text_has_more", TEXT_HAS_MORE, text_has_more),
    ("text_update_typing", TEXT_UPDATE_TYPING, text_update_typing),
    ("text_update_wait", TEXT_UPDATE_WAIT, text_update_wait),
    ("text_update_choice", TEXT_UPDATE_CHOICE, text_update_choice),
    ("font_load_file", FONT_LOAD_FILE, font_load_file),
    ("font_unload_file", FONT_UNLOAD_FILE, font_unload_file),
    ("bg_get_scr_ptr", BG_GET_SCR_PTR, bg_get_scr_ptr),
    ("font_get_bpp", FONT_GET_BPP, font_get_bpp),
    ("font_gen_palette", FONT_GEN_PALETTE, font_gen_palette),
    ("text_win_init_canvas", TEXT_WIN_INIT_CANVAS, text_win_init_canvas),
    ("text_win_free_buf", TEXT_WIN_FREE_BUF, text_win_free_buf),
    ("text_win_upload_vram", TEXT_WIN_UPLOAD_VRAM, text_win_upload_vram),
    ("text_win_clear_canvas", TEXT_WIN_CLEAR_CANVAS, text_win_clear_canvas),
    ("text_win_draw_str", TEXT_WIN_DRAW_STR, text_win_draw_str),
    ("text_win_draw_char", TEXT_WIN_DRAW_CHAR, text_win_draw_char),
    ("text_win_font_height", TEXT_WIN_FONT_HEIGHT, text_win_font_height),
    ("text_win_get_glyph", TEXT_WIN_GET_GLYPH, text_win_get_glyph),
    ("text_win_scroll_up", TEXT_WIN_SCROLL_UP, text_win_scroll_up),
    ("utf16_to_utf8", UTF16_TO_UTF8, utf16_to_utf8),
    ("utf8_to_utf16", UTF8_TO_UTF16, utf8_to_utf16),
    ("lang_to_font_id", LANG_TO_FONT_ID, lang_to_font_id),
    ("progress_tier_a", PROGRESS_TIER_A, progress_tier_a),
    ("progress_tier_b", PROGRESS_TIER_B, progress_tier_b),
    ("portrait_load_slot", PORTRAIT_LOAD_SLOT, portrait_load_slot),
    ("text_spawn_window", TEXT_SPAWN_WINDOW, text_spawn_window),
    ("text_reconfig_window", TEXT_RECONFIG_WINDOW, text_reconfig_window),
    ("text_destroy_window", TEXT_DESTROY_WINDOW, text_destroy_window),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_to_font_id_matches_jump_table() {
        assert_eq!(lang_to_font_id_pure(0), 0x01);
        assert_eq!(lang_to_font_id_pure(1), 0x5D);
        assert_eq!(lang_to_font_id_pure(2), 0x62);
        assert_eq!(lang_to_font_id_pure(7), 0x5E);
        assert_eq!(lang_to_font_id_pure(8), 0);
    }

    #[test]
    fn progress_tiers_respect_flag_priority() {
        assert_eq!(progress_tier_a_pure(0), 0);
        assert_eq!(progress_tier_a_pure(0x11), -1);
        assert_eq!(progress_tier_a_pure(0x8001), 50);
        assert_eq!(progress_tier_a_pure(0x4001), 25);
        assert_eq!(progress_tier_a_pure(0x09), 20);
        assert_eq!(progress_tier_a_pure(0x05), 15);
        assert_eq!(progress_tier_a_pure(0x03), 10);
        assert_eq!(progress_tier_a_pure(0x01), 5);
        assert_eq!(progress_tier_b_pure(0), 100);
        assert_eq!(progress_tier_b_pure(0x11), -1);
        assert_eq!(progress_tier_b_pure(0x4001), 50);
        assert_eq!(progress_tier_b_pure(0x01), 100);
    }
}
