//! Native NNS_G2d font and CharCanvas library (`0x02033184..0x020343F4`, 24 ARM functions;
//! K-231, step Э8.4, `docs/NATIVE-UI.md`).
//! Installed by `nativeui::install()` under `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
use crate::abi::Cpu;
use crate::nativedraw::{self, GuestMem};
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

const G2D_ALLOC_CB: u32 = 0x0207_109C;
const VTABLE_CANVAS_BG: u32 = 0x0206_08C8;
const VTABLE_CANVAS_OBJ: u32 = 0x0206_08D4;
const OBJ_BLOCK_TABLE: u32 = 0x0206_08E0;
const OBJ_SHAPE_TABLE: u32 = 0x0206_0900;
const FONT_CHAR_CB_DEFAULT: u32 = 0x0203_4CBC;

// External ARM callees
const MI_CPU_FILL: u32 = 0x0200_9448;
const FONT_LOAD_RES: u32 = 0x0203_4A2C;

// Hooked ARM addresses (0x02033184..0x020343F4)
const G2D_SET_ALLOC_CB: u32 = 0x0203_3184;
const FONT_CMAP_FIND: u32 = 0x0203_3194;
const FONT_INIT: u32 = 0x0203_325C;
const FONT_FIND_GLYPH: u32 = 0x0203_3280;
const FONT_CHAR_WIDTHS: u32 = 0x0203_32C8;
const FONT_CALC_LINE_WIDTH: u32 = 0x0203_3314;
const FONT_CALC_TEXT_RECT: u32 = 0x0203_33C0;
const OBJ_CANVAS_TILE_IDX: u32 = 0x0203_3454;
const OBJ_SHAPE_ATTR: u32 = 0x0203_354C;
const CANVAS_CLEAR_TILE: u32 = 0x0203_3568;
const CANVAS_BLIT_TILE: u32 = 0x0203_36A0;
const CANVAS_DRAW_GLYPH_BG: u32 = 0x0203_38E0;
const CANVAS_DRAW_GLYPH_OBJ: u32 = 0x0203_3A78;
const CANVAS_CLEAR_ALL: u32 = 0x0203_3C88;
const CANVAS_CLEAR_ROWS: u32 = 0x0203_3CD8;
const CANVAS_CLEAR_AREA_BG: u32 = 0x0203_3D58;
const CANVAS_CLEAR_AREA_OBJ: u32 = 0x0203_3EF4;
const CANVAS_INIT_CORE: u32 = 0x0203_40E8;
const CANVAS_DRAW_CHAR: u32 = 0x0203_4110;
const CANVAS_INIT_BG: u32 = 0x0203_4234;
const CANVAS_INIT_OBJ: u32 = 0x0203_4260;
const CANVAS_MAKE_TEXT_SCR: u32 = 0x0203_42E8;
const CANVAS_FILL_SCR_RECT: u32 = 0x0203_4398;
const CANVAS_MAKE_OBJ_OAM: u32 = 0x0203_43F4;

#[inline]
fn arm_iw(x: u32) -> u32 {
    if x & 1 != 0 {
        x
    } else {
        x & !3
    }
}

#[inline]
fn arm_lsl(v: u32, s: u32) -> u32 {
    let s = s & 0xFF;
    if s >= 32 {
        0
    } else {
        v << s
    }
}

#[inline]
fn arm_lsr(v: u32, s: u32) -> u32 {
    let s = s & 0xFF;
    if s >= 32 {
        0
    } else {
        v >> s
    }
}

#[inline]
fn arm_asr(v: u32, s: u32) -> u32 {
    let s = s & 0xFF;
    if s >= 32 {
        if (v as i32) < 0 {
            0xFFFF_FFFF
        } else {
            0
        }
    } else {
        ((v as i32) >> s) as u32
    }
}

#[inline]
fn expand_color_word(color: u32, bpp: u32) -> u32 {
    let lo = if bpp == 4 {
        let a = color | (color << 4);
        a | (a << 8)
    } else {
        color | (color << 8)
    };
    lo | (lo << 16)
}

#[inline]
fn log2_clamped_3(v: u32) -> u32 {
    if (v as i32) >= 8 {
        3
    } else {
        31u32.wrapping_sub(if v != 0 { v.leading_zeros() } else { 32 })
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

/// Pure helper: compute 8x8 tile masks for 4bpp and 8bpp partial tile clear (`0x02033568`).
pub fn clear_tile_masks_8bpp(x: u32, w: u32) -> (u32, u32) {
    let sh_x = x << 3;
    let sh_r = 64u32.wrapping_sub(sh_x.wrapping_add(w << 3));
    let mut m_lo = arm_lsr(0xFFFF_FFFF, sh_x);
    if sh_r < 32 {
        m_lo = arm_lsl(m_lo, sh_x);
    } else {
        let d = sh_r.wrapping_sub(32);
        m_lo = arm_lsr(arm_lsl(m_lo, sh_x.wrapping_add(d)), d);
    }
    let tmp = arm_lsl(0xFFFF_FFFF, sh_r);
    let m_hi = if sh_x < 32 {
        arm_lsr(tmp, sh_r)
    } else {
        let d = sh_x.wrapping_sub(32);
        arm_lsl(arm_lsr(tmp, d.wrapping_add(sh_r)), d)
    };
    (m_lo, m_hi)
}

/// `0x02033184`: set NNS_G2d allocator callback pointer (`[0x0207109C] = r0`).
unsafe extern "C" fn g2d_set_alloc_cb(c: *mut Cpu) {
    let lr = (*c).r[14];
    w32(c, G2D_ALLOC_CB, (*c).r[0]);
    ret(c, lr);
}

/// `0x02033194`: search one CMAP block (`r0`) for character code `r1`.
unsafe extern "C" fn font_cmap_find(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmap = (*c).r[0];
    let code = (*c).r[1];
    let kind = r16(c, cmap + 4);
    let mut res = 0xFFFFu32;
    match kind {
        0 => {
            let first = r16(c, cmap);
            let base = r16(c, cmap + 0x0C);
            res = base.wrapping_add(code.wrapping_sub(first)) & 0xFFFF;
        }
        1 => {
            let first = r16(c, cmap);
            let idx = code.wrapping_sub(first);
            res = r16(c, cmap.wrapping_add(idx << 1).wrapping_add(0x0C));
        }
        2 => {
            let count = r16(c, cmap + 0x0C);
            let mut lo = cmap.wrapping_add(0x0E);
            let mut hi = lo.wrapping_add(count.wrapping_sub(1) << 2);
            while lo <= hi {
                let diff = hi.wrapping_sub(lo) as i32;
                let step = (diff / 4) / 2;
                let mid = lo.wrapping_add((step as u32) << 2);
                let mid_code = r16(c, mid);
                if mid_code < code {
                    lo = mid.wrapping_add(4);
                } else if code < mid_code {
                    hi = mid.wrapping_sub(4);
                } else {
                    res = r16(c, mid + 2);
                    break;
                }
                if lo <= hi {
                    crate::nativechar::spend(c, 1);
                }
            }
        }
        _ => {}
    }
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x0203325C`: initialize NNS_G2dFont (`r0 = font`, `r1 = nftr_data`).
unsafe extern "C" fn font_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let data = (*c).r[1];
    call(c, FONT_LOAD_RES, 0x0203_3270, [data, font, 0, 0]);
    w32(c, font + 4, FONT_CHAR_CB_DEFAULT);
    ret(c, lr);
}

/// `0x02033280`: find glyph index for char code `r1` in `font` (`r0`).
unsafe extern "C" fn font_find_glyph(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let code = (*c).r[1];
    let res_ptr = r32(c, font);
    let mut cmap = r32(c, res_ptr + 0x10);
    while cmap != 0 {
        let first = r16(c, cmap);
        if first <= code && code <= r16(c, cmap + 2) {
            let idx = call(c, FONT_CMAP_FIND, 0x0203_32AC, [cmap, code, 0, 0]);
            (*c).r[0] = idx;
            ret(c, lr);
            return;
        }
        cmap = r32(c, cmap + 8);
        if cmap != 0 {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[0] = 0xFFFF;
    ret(c, lr);
}

/// `0x020332C8`: get `NNSG2dCharWidths*` for glyph index `r1` in `font` (`r0`).
unsafe extern "C" fn font_char_widths(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let idx = (*c).r[1];
    let res_ptr = r32(c, font);
    let mut cwdh = r32(c, res_ptr + 0x0C);
    while cwdh != 0 {
        let first = r16(c, cwdh);
        if first <= idx && idx <= r16(c, cwdh + 2) {
            let off = idx.wrapping_sub(first).wrapping_mul(3);
            (*c).r[0] = cwdh.wrapping_add(8).wrapping_add(off);
            ret(c, lr);
            return;
        }
        cwdh = r32(c, cwdh + 4);
        if cwdh != 0 {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[0] = res_ptr.wrapping_add(4);
    ret(c, lr);
}

/// `0x02033314`: calculate pixel width of one text line (`r0=font, r1=h_space, r2=str, r3=out_next`).
unsafe extern "C" fn font_calc_line_width(c: *mut Cpu) {
    let lr = (*c).r[14];
    let font = (*c).r[0];
    let h_space = (*c).r[1] as i32;
    let str_init = (*c).r[2];
    let out_next = (*c).r[3];
    let cb = r32(c, font + 4);

    let sp0 = (*c).r[13];
    let str_slot = sp0.wrapping_sub(4);
    (*c).r[13] = str_slot;
    w32(c, str_slot, str_init);

    let mut width = 0i32;
    let mut ch = call(c, cb, 0x0203_333C, [str_slot, 0, 0, 0]);
    while ch != 0 && ch != 0x0A {
        let mut glyph = call(c, FONT_FIND_GLYPH, 0x0203_335C, [font, ch, 0, 0]);
        if glyph == 0xFFFF {
            let res_ptr = r32(c, font);
            glyph = r16(c, res_ptr + 2);
        }
        let cw_ptr = call(c, FONT_CHAR_WIDTHS, 0x0203_3374, [font, glyph, 0, 0]);
        let adv = r8s(c, cw_ptr + 2);
        width = width.wrapping_add(h_space.wrapping_add(adv));
        ch = call(c, cb, 0x0203_3388, [str_slot, 0, 0, 0]);
        if ch != 0 {
            crate::nativechar::spend(c, 1);
        }
    }
    if out_next != 0 {
        let next_ptr = if ch == 0x0A { r32(c, str_slot) } else { 0 };
        w32(c, out_next, next_ptr);
    }
    if width > 0 {
        width = width.wrapping_sub(h_space);
    }
    (*c).r[13] = sp0;
    (*c).r[0] = width as u32;
    ret(c, lr);
}

/// `0x020333C0`: calculate `(max_w, total_h)` of multi-line text into `out_rect` (`r0`).
unsafe extern "C" fn font_calc_text_rect(c: *mut Cpu) {
    let lr = (*c).r[14];
    let out_rect = (*c).r[0];
    let font = (*c).r[1];
    let h_space = (*c).r[2];
    let v_space = (*c).r[3] as i32;
    let sp0 = (*c).r[13];
    let str_init = r32(c, sp0);

    let str_slot = sp0.wrapping_sub(4);
    (*c).r[13] = str_slot;
    w32(c, str_slot, str_init);

    let mut max_w = 0i32;
    let mut lines = 1i32;
    let mut cur = str_init;
    while cur != 0 {
        let lw = call(c, FONT_CALC_LINE_WIDTH, 0x0203_340C, [font, h_space, cur, str_slot]) as i32;
        if lw > max_w {
            max_w = lw;
        }
        lines += 1;
        cur = r32(c, str_slot);
        if cur != 0 {
            crate::nativechar::spend(c, 1);
        }
    }
    let res_ptr = r32(c, font);
    let line_feed = r8s(c, res_ptr + 1);
    let total_h = (lines - 1).wrapping_mul(v_space.wrapping_add(line_feed)).wrapping_sub(v_space);
    w32(c, out_rect, max_w as u32);
    w32(c, out_rect + 4, total_h as u32);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02033454`: compute 1D OBJ CharCanvas tile index for tile `(x, y)` in `(w, h)` canvas.
unsafe extern "C" fn obj_canvas_tile_index(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mut x = (*c).r[0];
    let mut y = (*c).r[1];
    let mut w = (*c).r[2];
    let mut h = (*c).r[3];
    let sp = (*c).r[13];
    let mut bx = r32(c, sp);
    let mut by = r32(c, sp + 4);
    let mut acc = 0u32;

    loop {
        let h_al = h & arm_lsl(0xFFFF_FFFF, by);
        let w_al = w & arm_lsl(0xFFFF_FFFF, bx);
        if h_al <= y {
            acc = acc.wrapping_add(w.wrapping_mul(h_al));
            if w_al <= x {
                h = h.wrapping_sub(h_al);
                acc = acc.wrapping_add(w_al.wrapping_mul(h));
                x = x.wrapping_sub(w_al);
                y = y.wrapping_sub(h_al);
                w = w.wrapping_sub(w_al);
            } else {
                w = w_al;
                y = y.wrapping_sub(h_al);
                h = h.wrapping_sub(h_al);
            }
        } else if w_al <= x {
            acc = acc.wrapping_add(w_al.wrapping_mul(h_al));
            h = h_al;
            x = x.wrapping_sub(w_al);
            w = w.wrapping_sub(w_al);
        } else {
            let y_hi = y & arm_lsl(0xFFFF_FFFF, by);
            acc = acc.wrapping_add(w_al.wrapping_mul(y_hi));
            let x_hi = x & arm_lsl(0xFFFF_FFFF, bx);
            let y_lo = y & !arm_lsl(0xFFFF_FFFF, by);
            let x_lo = x & !arm_lsl(0xFFFF_FFFF, bx);
            let res = acc.wrapping_add(arm_lsl(x_hi, by)).wrapping_add(arm_lsl(y_lo, bx)).wrapping_add(x_lo);
            (*c).r[0] = res;
            ret(c, lr);
            return;
        }
        let ci = log2_clamped_3(w);
        let ri = log2_clamped_3(h);
        let entry = OBJ_BLOCK_TABLE.wrapping_add(ri << 3).wrapping_add(ci << 1);
        bx = r8(c, entry);
        by = r8(c, entry + 1);
        crate::nativechar::spend(c, 1);
    }
}

/// `0x0203354C`: look up OAM shape/size attribute word from `(u8 x_exp, u8 y_exp)` pair `r0`.
unsafe extern "C" fn obj_shape_attr(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = (*c).r[0];
    let xe = r8(c, p);
    let ye = r8(c, p + 1);
    (*c).r[0] = r32(c, OBJ_SHAPE_TABLE.wrapping_add(ye << 4).wrapping_add(xe << 2));
    ret(c, lr);
}

/// `0x02033568`: clear a pixel rectangle `(x, y, w, h)` inside a single 8x8 tile.
unsafe extern "C" fn canvas_clear_tile(c: *mut Cpu) {
    let lr = (*c).r[14];
    let dst = (*c).r[0];
    let x = (*c).r[1];
    let y = (*c).r[2];
    let w = (*c).r[3];
    let sp = (*c).r[13];
    let h = r32(c, sp);
    let color = r32(c, sp + 4);
    let bpp = r32(c, sp + 8);

    if w == 8 && h == 8 {
        call(c, MI_CPU_FILL, 0x0203_3594, [color, dst, bpp << 3, 0]);
        ret(c, lr);
        return;
    }
    if bpp == 4 {
        let sh_x = x << 2;
        let sh_r = 32u32.wrapping_sub(sh_x.wrapping_add(w << 2));
        let m0 = arm_lsl(arm_lsr(0xFFFF_FFFF, sh_x), sh_r.wrapping_add(sh_x));
        let mask = arm_lsr(m0, sh_r);
        let fill = color & mask;
        let keep = !mask;
        let mut cur = dst.wrapping_add(y << 2);
        let end = cur.wrapping_add(h << 2);
        while cur < end {
            w32(c, cur, (r32(c, cur) & keep) | fill);
            cur = cur.wrapping_add(4);
            if cur < end {
                crate::nativechar::spend(c, 1);
            }
        }
    } else {
        let (m_lo, m_hi) = clear_tile_masks_8bpp(x, w);
        let fill_lo = color & m_lo;
        let fill_hi = color & m_hi;
        let keep_lo = !m_lo;
        let keep_hi = !m_hi;
        let mut cur = dst.wrapping_add(y << 3);
        let end = cur.wrapping_add(h << 3);
        while cur < end {
            w32(c, cur, (r32(c, cur) & keep_lo) | fill_lo);
            w32(c, cur + 4, (r32(c, cur + 4) & keep_hi) | fill_hi);
            cur = cur.wrapping_add(8);
            if cur < end {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    ret(c, lr);
}

/// Bitstream reader matching `0x02034C5C` (`nativedraw::Bits`).
struct BitStream {
    ptr: u32,
    avail: i32,
    cur: u32,
}

impl BitStream {
    unsafe fn read(&mut self, c: *mut Cpu, n: i32) -> u32 {
        let r = if self.avail >= n {
            self.avail -= n;
            self.cur >> self.avail
        } else {
            let (need, old) = (n - self.avail, self.cur);
            self.cur = r8(c, self.ptr);
            self.ptr = self.ptr.wrapping_add(1);
            self.avail = 8;
            self.read(c, need) | old.wrapping_shl(need as u32)
        };
        r & (0xFFu32 >> (8 - n).clamp(0, 31))
    }
}

/// `0x020336A0`: blit one 8x8 tile of a glyph bitmap into 4bpp or 8bpp canvas tile.
unsafe extern "C" fn canvas_blit_tile(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = (*c).r[0];
    let dst = r32(c, p);
    let bits_ptr = r32(c, p + 0x04);
    let xoff = r32(c, p + 0x08) as i32;
    let yoff = r32(c, p + 0x0C) as i32;
    let gw = r32(c, p + 0x10) as i32;
    let gh = r32(c, p + 0x14) as i32;
    let rowbits = r32(c, p + 0x18) as i32;
    let fbpp = r32(c, p + 0x1C) as i32;
    let cbpp = r32(c, p + 0x20) as i32;
    let color = r32(c, p + 0x24);

    let colstart = xoff.max(0);
    let rowstart = yoff.max(0);
    let colend = (xoff + gw).min(8);
    let rowend = (yoff + gh).min(8);
    let skiprows = -yoff.min(0);
    let skipcols = -xoff.min(0);
    let startbits = colstart * cbpp;
    let endbits = colend * cbpp;
    let mut src = skiprows * rowbits + fbpp * skipcols;

    if cbpp == 4 {
        let mut cur = dst.wrapping_add((rowstart as u32) << 2);
        let end = dst.wrapping_add((rowend as u32) << 2);
        while cur < end {
            let mut bs = BitStream { ptr: bits_ptr.wrapping_add((src >> 3) as u32), avail: 0, cur: 0 };
            bs.read(c, src & 7);
            let mut w = r32(c, cur);
            let mut sh = startbits;
            while sh < endbits {
                let px = bs.read(c, fbpp);
                if px != 0 {
                    w = (w & !(0xFu32 << sh)) | color.wrapping_add(px).wrapping_shl(sh as u32);
                }
                sh += 4;
            }
            w32(c, cur, w);
            cur = cur.wrapping_add(4);
            src += rowbits;
        }
    } else {
        let mut cur = dst.wrapping_add((rowstart as u32) << 3);
        let end = dst.wrapping_add((rowend as u32) << 3);
        while cur < end {
            let mut bs = BitStream { ptr: bits_ptr.wrapping_add((src >> 3) as u32), avail: 0, cur: 0 };
            bs.read(c, src & 7);
            let mut lo = r32(c, cur);
            let mut hi = r32(c, cur + 4);
            let mut sh = startbits;
            while sh < endbits {
                let px = bs.read(c, fbpp);
                if px != 0 {
                    let v = color.wrapping_add(px);
                    if sh < 32 {
                        lo = (lo & !(0xFFu32 << sh)) | v.wrapping_shl(sh as u32);
                    } else {
                        let s = (sh - 32) as u32;
                        hi = (hi & !(0xFFu32 << s)) | v.wrapping_shl(s);
                    }
                }
                sh += 8;
            }
            w32(c, cur, lo);
            w32(c, cur + 4, hi);
            cur = cur.wrapping_add(8);
            src += rowbits;
        }
    }
    ret(c, lr);
}

/// `0x020338E0`: draw glyph onto BG CharCanvas (reuses verified `nativedraw::draw_glyph`).
unsafe extern "C" fn canvas_draw_glyph_bg(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp = (*c).r[13];
    let mut mem = GuestMem(c);
    let color = r32(c, sp);
    let glyph = r32(c, sp + 4);
    nativedraw::draw_glyph(&mut mem, (*c).r[0], (*c).r[1], (*c).r[2] as i32, (*c).r[3] as i32, color, glyph);
    ret(c, lr);
}

/// `0x02033A78`: draw glyph onto 1D OBJ CharCanvas.
unsafe extern "C" fn canvas_draw_glyph_obj(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let font = (*c).r[1];
    let x = (*c).r[2] as i32;
    let y = (*c).r[3] as i32;
    let sp0 = (*c).r[13];
    let color = r32(c, sp0);
    let glyph = r32(c, sp0 + 4);

    let cbpp = r8(c, canvas + 0x0C);
    let tile_bytes = (cbpp << 6) >> 3;
    let gw = r8(c, r32(c, glyph) + 1) as i32;
    if gw == 0 {
        ret(c, lr);
        return;
    }
    let font_res = r32(c, r32(c, font) + 8);
    let gh = r8(c, font_res + 1) as i32;
    if x + gw < 0 || y + gh < 0 {
        ret(c, lr);
        return;
    }
    let cw = r32(c, canvas + 4);
    let ch = r32(c, canvas + 8);
    let tx0 = if x <= 0 { 0u32 } else { (x as u32) >> 3 };
    let ty0 = if y <= 0 { 0u32 } else { (y as u32) >> 3 };
    let tx1 = (((x + gw + 7) as u32) >> 3).min(cw);
    let ty1 = (((y + gh + 7) as u32) >> 3).min(ch);
    let tw = tx1.wrapping_sub(tx0) as i32;
    let th = ty1.wrapping_sub(ty0) as i32;
    if tw < 0 || th < 0 {
        ret(c, lr);
        return;
    }

    let rx0 = if x >= 0 { x & 7 } else { x };
    let ry0 = if y >= 0 { y & 7 } else { y };
    let rx_end = rx0 - (tw << 3);
    let ry_end = ry0 - (th << 3);
    if ry0 <= ry_end {
        ret(c, lr);
        return;
    }

    let param = r32(c, canvas + 0x10);
    let bx = param & 0xFF;
    let by = (param >> 8) & 0xFF;
    let base_data = r32(c, canvas);
    let bits_ptr = r32(c, glyph + 4);
    let fbpp = r8(c, font_res + 6);
    let cell_w = r8(c, font_res);
    let rowbits = fbpp * cell_w;

    let sp_call = sp0.wrapping_sub(0x30);
    (*c).r[13] = sp_call;
    let tile_struct = sp_call.wrapping_add(0x08);
    w32(c, tile_struct + 0x04, bits_ptr);
    w32(c, tile_struct + 0x10, gw as u32);
    w32(c, tile_struct + 0x14, gh as u32);
    w32(c, tile_struct + 0x18, rowbits);
    w32(c, tile_struct + 0x1C, fbpp);
    w32(c, tile_struct + 0x20, cbpp);
    w32(c, tile_struct + 0x24, color.wrapping_sub(1));

    let mut ry = ry0;
    let mut ty = ty0;
    while ry > ry_end {
        w32(c, tile_struct + 0x0C, ry as u32);
        let mut rx = rx0;
        let mut tx = tx0;
        while rx > rx_end {
            w32(c, sp_call, bx);
            w32(c, sp_call + 4, by);
            let idx = call(c, OBJ_CANVAS_TILE_IDX, 0x0203_3C40, [tx, ty, cw, ch]);
            w32(c, tile_struct, base_data.wrapping_add(idx.wrapping_mul(tile_bytes)));
            w32(c, tile_struct + 0x08, rx as u32);
            call(c, CANVAS_BLIT_TILE, 0x0203_3C54, [tile_struct, 0, 0, 0]);
            rx -= 8;
            tx = tx.wrapping_add(1);
            if rx > rx_end {
                crate::nativechar::spend(c, 1);
            }
        }
        ry -= 8;
        ty = ty.wrapping_add(1);
        if ry > ry_end {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02033C88`: clear entire CharCanvas with solid color `r1`.
unsafe extern "C" fn canvas_clear_all(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let color = (*c).r[1];
    let bpp = r8(c, canvas + 0x0C);
    let w = r32(c, canvas + 4);
    let h = r32(c, canvas + 8);
    let word = expand_color_word(color, bpp);
    let tile_bytes = (bpp << 6) >> 3;
    let size = w.wrapping_mul(h).wrapping_mul(tile_bytes);
    call(c, MI_CPU_FILL, 0x0203_3CD4, [word, r32(c, canvas), size, 0]);
    ret(c, lr);
}

/// `0x02033CD8`: clear CharCanvas row by row using `canvas->stride`.
unsafe extern "C" fn canvas_clear_rows(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let color = (*c).r[1];
    let bpp = r8(c, canvas + 0x0C);
    let word = expand_color_word(color, bpp);
    let tile_bytes = (bpp << 6) >> 3;
    let stride_bytes = r32(c, canvas + 0x10).wrapping_mul(tile_bytes);
    let row_bytes = r32(c, canvas + 4).wrapping_mul(tile_bytes);
    let h = r32(c, canvas + 8) as i32;
    let mut dst = r32(c, canvas);
    let mut row = 0i32;
    while row < h {
        call(c, MI_CPU_FILL, 0x0203_3D40, [word, dst, row_bytes, 0]);
        row += 1;
        dst = dst.wrapping_add(stride_bytes);
        let cur_h = r32(c, canvas + 8) as i32;
        if row < cur_h {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x02033D58`: clear pixel rectangle `(x, y, w, h)` on BG CharCanvas.
unsafe extern "C" fn canvas_clear_area_bg(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let color = (*c).r[1];
    let x = (*c).r[2] as i32;
    let y = (*c).r[3] as i32;
    let sp0 = (*c).r[13];
    let w = r32(c, sp0) as i32;
    let h = r32(c, sp0 + 4) as i32;

    let bpp = r8(c, canvas + 0x0C);
    let word = expand_color_word(color, bpp);
    let tile_bytes = (bpp << 6) >> 3;
    let stride = r32(c, canvas + 0x10);
    let x_end = x + w;
    let y_end = y + h;
    let px0 = x & !7;
    let py0 = y & !7;
    let px1 = (x_end + 7) & !7;
    let py1 = (y_end + 7) & !7;
    if py0 >= py1 {
        ret(c, lr);
        return;
    }

    let row_step = stride.wrapping_mul(tile_bytes);
    let mut row_ptr = r32(c, canvas).wrapping_add(tile_bytes.wrapping_mul(((py0 / 8) as u32).wrapping_mul(stride).wrapping_add((px0 / 8) as u32)));
    let sp_call = sp0.wrapping_sub(0x0C);
    (*c).r[13] = sp_call;

    let mut py = py0;
    while py < py1 {
        let ty = if py < y { y - py } else { 0 };
        let th = (y_end - py).min(8) - ty;
        let mut cur = row_ptr;
        let mut px = px0;
        while px < px1 {
            let tx = if px < x { x - px } else { 0 };
            let tw = (x_end - px).min(8) - tx;
            w32(c, sp_call, th as u32);
            w32(c, sp_call + 4, word);
            w32(c, sp_call + 8, bpp);
            call(c, CANVAS_CLEAR_TILE, 0x0203_3EB0, [cur, tx as u32, ty as u32, tw as u32]);
            px += 8;
            cur = cur.wrapping_add(tile_bytes);
            if px < px1 {
                crate::nativechar::spend(c, 1);
            }
        }
        row_ptr = row_ptr.wrapping_add(row_step);
        py += 8;
        if py < py1 {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02033EF4`: clear pixel rectangle `(x, y, w, h)` on 1D OBJ CharCanvas.
unsafe extern "C" fn canvas_clear_area_obj(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let color = (*c).r[1];
    let x = (*c).r[2] as i32;
    let y = (*c).r[3] as i32;
    let sp0 = (*c).r[13];
    let w = r32(c, sp0) as i32;
    let h = r32(c, sp0 + 4) as i32;

    let bpp = r8(c, canvas + 0x0C);
    let word = expand_color_word(color, bpp);
    let tile_bytes = (bpp << 6) >> 3;
    let x_end = x + w;
    let y_end = y + h;
    let px0 = x & !7;
    let py0 = y & !7;
    let px1 = (x_end + 7) & !7;
    let py1 = (y_end + 7) & !7;
    if py0 >= py1 {
        ret(c, lr);
        return;
    }

    let cw = r32(c, canvas + 4);
    let ch = r32(c, canvas + 8);
    let base_data = r32(c, canvas);
    let param = r32(c, canvas + 0x10);
    let bx = param & 0xFF;
    let by = (param >> 8) & 0xFF;

    let sp_call = sp0.wrapping_sub(0x0C);
    (*c).r[13] = sp_call;

    let mut py = py0;
    let mut tile_y = (py0 / 8) as u32;
    while py < py1 {
        let ty = if py < y { y - py } else { 0 };
        let th = (y_end - py).min(8) - ty;
        let mut px = px0;
        let mut tile_x = (px0 / 8) as u32;
        while px < px1 {
            w32(c, sp_call, bx);
            w32(c, sp_call + 4, by);
            let idx = call(c, OBJ_CANVAS_TILE_IDX, 0x0203_4074, [tile_x, tile_y, cw, ch]);
            let tx = if px < x { x - px } else { 0 };
            let tw = (x_end - px).min(8) - tx;
            w32(c, sp_call, th as u32);
            w32(c, sp_call + 4, word);
            w32(c, sp_call + 8, bpp);
            let dst = base_data.wrapping_add(idx.wrapping_mul(tile_bytes));
            call(c, CANVAS_CLEAR_TILE, 0x0203_40B4, [dst, tx as u32, ty as u32, tw as u32]);
            px += 8;
            tile_x = tile_x.wrapping_add(1);
            if px < px1 {
                crate::nativechar::spend(c, 1);
            }
        }
        py += 8;
        tile_y = tile_y.wrapping_add(1);
        if py < py1 {
            crate::nativechar::spend(c, 1);
        }
    }
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x020340E8`: initialize CharCanvas struct fields (`r0=canvas, r1=data, r2=w, r3=h, [sp]=bpp, [sp+4]=vt, [sp+8]=param`).
unsafe extern "C" fn canvas_init_core(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let sp = (*c).r[13];
    w32(c, canvas, (*c).r[1]);
    w32(c, canvas + 4, (*c).r[2]);
    w32(c, canvas + 8, (*c).r[3]);
    w8(c, canvas + 0x0C, r32(c, sp));
    w32(c, canvas + 0x14, r32(c, sp + 4));
    w32(c, canvas + 0x10, r32(c, sp + 8));
    ret(c, lr);
}

/// `0x02034110`: draw one character onto CharCanvas and return its advance width.
unsafe extern "C" fn canvas_draw_char(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let font = (*c).r[1];
    let mut x = (*c).r[2] as i32;
    let mut y = (*c).r[3] as i32;
    let sp0 = (*c).r[13];
    let color = r32(c, sp0);
    let code = r16(c, sp0 + 4);

    let mut glyph_idx = call(c, FONT_FIND_GLYPH, 0x0203_4134, [font, code, 0, 0]);
    if glyph_idx == 0xFFFF {
        let res_ptr = r32(c, font);
        glyph_idx = r16(c, res_ptr + 2);
    }
    let cw_ptr = call(c, FONT_CHAR_WIDTHS, 0x0203_4154, [font, glyph_idx, 0, 0]);
    let font_res = r32(c, font);
    let cgly = r32(c, font_res + 8);
    let cell_size = r16(c, cgly + 2);
    let glyph_bits = cgly.wrapping_add(8).wrapping_add(glyph_idx.wrapping_mul(cell_size));

    let orient = r8(c, cgly + 7);
    match orient {
        0 | 7 => {
            x = x.wrapping_add(r8s(c, cw_ptr));
        }
        1 | 2 => {
            x = x.wrapping_sub(r8(c, cgly) as i32);
            y = y.wrapping_add(r8s(c, cw_ptr));
        }
        3 | 4 => {
            let left = r8s(c, cw_ptr);
            let gw = r8(c, cw_ptr + 1) as i32;
            let ch = r8(c, cgly + 1) as i32;
            x = x.wrapping_sub(left.wrapping_add(gw));
            y = y.wrapping_sub(ch);
        }
        5 | 6 => {
            let left = r8s(c, cw_ptr);
            let ch = r8(c, cgly + 1) as i32;
            y = y.wrapping_sub(left.wrapping_add(ch));
        }
        _ => {}
    }

    let sp_call = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp_call;
    let glyph_struct = sp_call.wrapping_add(8);
    w32(c, glyph_struct, cw_ptr);
    w32(c, glyph_struct + 4, glyph_bits);
    w32(c, sp_call, color);
    w32(c, sp_call + 4, glyph_struct);

    let draw_fn = r32(c, r32(c, canvas + 0x14));
    call(c, draw_fn, 0x0203_4220, [canvas, font, x as u32, y as u32]);
    let adv = r8s(c, r32(c, glyph_struct) + 2);
    (*c).r[13] = sp0;
    (*c).r[0] = adv as u32;
    ret(c, lr);
}

/// `0x02034234`: initialize BG CharCanvas (`vtable 0x020608C8`, `stride = w`).
unsafe extern "C" fn canvas_init_bg(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let bpp = r32(c, sp0);
    let sp_call = sp0.wrapping_sub(0x0C);
    (*c).r[13] = sp_call;
    w32(c, sp_call, bpp);
    w32(c, sp_call + 4, VTABLE_CANVAS_BG);
    w32(c, sp_call + 8, (*c).r[2]);
    call(c, CANVAS_INIT_CORE, 0x0203_4254, [(*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02034260`: initialize 1D OBJ CharCanvas (`vtable 0x020608D4`).
unsafe extern "C" fn canvas_init_obj(c: *mut Cpu) {
    let lr = (*c).r[14];
    let canvas = (*c).r[0];
    let data = (*c).r[1];
    let w = (*c).r[2];
    let h = (*c).r[3];
    let sp0 = (*c).r[13];
    let bpp = r32(c, sp0);

    let ci = log2_clamped_3(w);
    let ri = log2_clamped_3(h);
    let entry = OBJ_BLOCK_TABLE.wrapping_add(ri << 3).wrapping_add(ci << 1);
    let bx = r8(c, entry);
    let by = r8(c, entry + 1);
    let param = (by << 8) | bx;

    let sp_call = sp0.wrapping_sub(0x0C);
    (*c).r[13] = sp_call;
    w32(c, sp_call, bpp);
    w32(c, sp_call + 4, VTABLE_CANVAS_OBJ);
    w32(c, sp_call + 8, param);
    call(c, CANVAS_INIT_CORE, 0x0203_42D8, [canvas, data, w, h]);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x020342E8`: build BG text screen tilemap (`scr, w, h, x, [sp]=y, [sp+4]=scr_w, [sp+8]=base_tile, [sp+0xC]=pltt`).
unsafe extern "C" fn canvas_make_text_scr(c: *mut Cpu) {
    let lr = (*c).r[14];
    let scr = (*c).r[0];
    let w = (*c).r[1] as i32;
    let h = (*c).r[2] as i32;
    let x = (*c).r[3] as i32;
    let sp0 = (*c).r[13];
    let y = r32(c, sp0) as i32;
    let scr_w = r32(c, sp0 + 4) as i32;
    let mut tile = r32(c, sp0 + 8);
    let pltt = r32(c, sp0 + 0x0C);

    if scr_w <= 32 {
        let sp_call = sp0.wrapping_sub(8);
        (*c).r[13] = sp_call;
        w32(c, sp_call, tile);
        w32(c, sp_call + 4, pltt);
        let dst = scr.wrapping_add(((scr_w.wrapping_mul(y).wrapping_add(x)) as u32) << 1);
        call(c, CANVAS_FILL_SCR_RECT, 0x0203_431C, [dst, w as u32, h as u32, scr_w as u32]);
        (*c).r[13] = sp0;
        ret(c, lr);
        return;
    }

    let y_end = y + h;
    let x_end = x + w;
    let pltt_bits = (pltt & 0xF) << 12;
    let mut cy = y;
    while cy < y_end {
        let row_idx = if cy < 32 { cy } else { cy + 32 };
        let row_base = scr.wrapping_add((row_idx as u32) << 6);
        let mut cx = x;
        while cx < x_end {
            let col_idx = if cx < 32 { cx } else { cx + 0x3E0 };
            w16(c, row_base.wrapping_add((col_idx as u32) << 1), tile | pltt_bits);
            tile = tile.wrapping_add(1);
            cx += 1;
            if cx < x_end {
                crate::nativechar::spend(c, 1);
            }
        }
        cy += 1;
        if cy < y_end {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x02034398`: fill a `w x h` tilemap rectangle with sequential tile indices and palette.
unsafe extern "C" fn canvas_fill_scr_rect(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mut row_ptr = (*c).r[0];
    let w = (*c).r[1] as i32;
    let h = (*c).r[2] as i32;
    let stride = (*c).r[3];
    let sp = (*c).r[13];
    let mut tile = r32(c, sp);
    let pltt_bits = (r32(c, sp + 4) & 0xF) << 12;

    if h <= 0 {
        ret(c, lr);
        return;
    }
    for cy in 0..h {
        let mut cur = row_ptr;
        if w > 0 {
            for cx in 0..w {
                w16(c, cur, tile | pltt_bits);
                tile = tile.wrapping_add(1);
                cur = cur.wrapping_add(2);
                if cx + 1 < w {
                    crate::nativechar::spend(c, 1);
                }
            }
        }
        row_ptr = row_ptr.wrapping_add(stride << 1);
        if cy + 1 < h {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x020343F4`: build OAM entries for a 1D OBJ CharCanvas (recursive quadrant subdivision).
unsafe extern "C" fn canvas_make_obj_oam(c: *mut Cpu) {
    let lr = (*c).r[14];
    let mut oam = (*c).r[0];
    let w = (*c).r[1];
    let h = (*c).r[2];
    let x = (*c).r[3];
    let sp0 = (*c).r[13];
    let y = r32(c, sp0);
    let color_mode = r32(c, sp0 + 4);
    let mut base_char = r32(c, sp0 + 8);
    let vram_shift = r32(c, sp0 + 0x0C);

    let ci = log2_clamped_3(w);
    let ri = log2_clamped_3(h);
    let entry = OBJ_BLOCK_TABLE.wrapping_add(ri << 3).wrapping_add(ci << 1);
    let bx = r8(c, entry);
    let by = r8(c, entry + 1);
    let w_al = w & arm_lsl(0xFFFF_FFFF, bx);
    let h_al = h & arm_lsl(0xFFFF_FFFF, by);
    let bpp_mul = if color_mode == 0 { 1u32 } else { 2u32 };

    let shape = call(c, OBJ_SHAPE_ATTR, 0x0203_44A8, [entry, 0, 0, 0]);
    let nx = arm_asr(w, bx) as i32;
    let ny = arm_asr(h, by) as i32;
    let char_step = arm_asr(arm_lsl(arm_lsl(bpp_mul, bx), by), vram_shift);

    let mut count = 0u32;
    for iy in 0..ny {
        let oy = y.wrapping_add(arm_lsl(iy as u32, by) << 3) & 0xFF;
        for ix in 0..nx {
            let ox = x.wrapping_add(arm_lsl(ix as u32, bx) << 3);
            let a01 = r32(c, oam);
            let a01 = (a01 & 0xFE00_FF00) | oy | ((ox << 23) >> 7);
            let a01 = (a01 & 0x3FFF_3FFF) | shape;
            w32(c, oam, a01);
            let a2 = (r16(c, oam + 4) & 0xFC00) | base_char;
            w16(c, oam + 4, a2);
            let a01_b = (r32(c, oam) & !0x2000) | (color_mode << 13);
            w32(c, oam, a01_b);
            base_char = base_char.wrapping_add(char_step);
            oam = oam.wrapping_add(8);
            if ix + 1 < nx {
                crate::nativechar::spend(c, 1);
            }
        }
        if iy + 1 < ny {
            crate::nativechar::spend(c, 1);
        }
    }
    count = count.wrapping_add((nx as u32).wrapping_mul(ny as u32));

    let sp_call = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp_call;

    if w_al < w {
        let rem_w = w.wrapping_sub(w_al);
        w32(c, sp_call, y);
        w32(c, sp_call + 4, color_mode);
        w32(c, sp_call + 8, base_char);
        w32(c, sp_call + 0x0C, vram_shift);
        let sub = call(c, CANVAS_MAKE_OBJ_OAM, 0x0203_45D8, [oam, rem_w, h_al, x.wrapping_add(w_al << 3)]);
        oam = oam.wrapping_add(sub << 3);
        base_char = base_char.wrapping_add(arm_lsr(bpp_mul.wrapping_mul(rem_w).wrapping_mul(h_al), vram_shift));
        count = count.wrapping_add(sub);
    }
    if h_al < h {
        let rem_h = h.wrapping_sub(h_al);
        w32(c, sp_call, y.wrapping_add(h_al << 3));
        w32(c, sp_call + 4, color_mode);
        w32(c, sp_call + 8, base_char);
        w32(c, sp_call + 0x0C, vram_shift);
        let sub = call(c, CANVAS_MAKE_OBJ_OAM, 0x0203_4644, [oam, w_al, rem_h, x]);
        oam = oam.wrapping_add(sub << 3);
        base_char = base_char.wrapping_add(arm_lsr(bpp_mul.wrapping_mul(w_al).wrapping_mul(rem_h), vram_shift));
        count = count.wrapping_add(sub);
    }
    if w_al < w && h_al < h {
        let rem_w = w.wrapping_sub(w_al);
        let rem_h = h.wrapping_sub(h_al);
        w32(c, sp_call, y.wrapping_add(h_al << 3));
        w32(c, sp_call + 4, color_mode);
        w32(c, sp_call + 8, base_char);
        w32(c, sp_call + 0x0C, vram_shift);
        let sub = call(c, CANVAS_MAKE_OBJ_OAM, 0x0203_46C8, [oam, rem_w, rem_h, x.wrapping_add(w_al << 3)]);
        count = count.wrapping_add(sub);
    }

    (*c).r[13] = sp0;
    (*c).r[0] = count;
    ret(c, lr);
}

pub(crate) const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("g2d_set_alloc_cb", G2D_SET_ALLOC_CB, g2d_set_alloc_cb),
    ("font_cmap_find", FONT_CMAP_FIND, font_cmap_find),
    ("font_init", FONT_INIT, font_init),
    ("font_find_glyph", FONT_FIND_GLYPH, font_find_glyph),
    ("font_char_widths", FONT_CHAR_WIDTHS, font_char_widths),
    ("font_calc_line_width", FONT_CALC_LINE_WIDTH, font_calc_line_width),
    ("font_calc_text_rect", FONT_CALC_TEXT_RECT, font_calc_text_rect),
    ("obj_canvas_tile_index", OBJ_CANVAS_TILE_IDX, obj_canvas_tile_index),
    ("obj_shape_attr", OBJ_SHAPE_ATTR, obj_shape_attr),
    ("canvas_clear_tile", CANVAS_CLEAR_TILE, canvas_clear_tile),
    ("canvas_blit_tile", CANVAS_BLIT_TILE, canvas_blit_tile),
    ("canvas_draw_glyph_bg", CANVAS_DRAW_GLYPH_BG, canvas_draw_glyph_bg),
    ("canvas_draw_glyph_obj", CANVAS_DRAW_GLYPH_OBJ, canvas_draw_glyph_obj),
    ("canvas_clear_all", CANVAS_CLEAR_ALL, canvas_clear_all),
    ("canvas_clear_rows", CANVAS_CLEAR_ROWS, canvas_clear_rows),
    ("canvas_clear_area_bg", CANVAS_CLEAR_AREA_BG, canvas_clear_area_bg),
    ("canvas_clear_area_obj", CANVAS_CLEAR_AREA_OBJ, canvas_clear_area_obj),
    ("canvas_init_core", CANVAS_INIT_CORE, canvas_init_core),
    ("canvas_draw_char", CANVAS_DRAW_CHAR, canvas_draw_char),
    ("canvas_init_bg", CANVAS_INIT_BG, canvas_init_bg),
    ("canvas_init_obj", CANVAS_INIT_OBJ, canvas_init_obj),
    ("canvas_make_text_scr", CANVAS_MAKE_TEXT_SCR, canvas_make_text_scr),
    ("canvas_fill_scr_rect", CANVAS_FILL_SCR_RECT, canvas_fill_scr_rect),
    ("canvas_make_obj_oam", CANVAS_MAKE_OBJ_OAM, canvas_make_obj_oam),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_color_word_handles_4bpp_and_8bpp() {
        assert_eq!(expand_color_word(0x5, 4), 0x5555_5555);
        assert_eq!(expand_color_word(0xAB, 8), 0xABAB_ABAB);
    }

    #[test]
    fn clear_tile_masks_8bpp_matches_pixel_ranges() {
        assert_eq!(clear_tile_masks_8bpp(0, 8), (0xFFFF_FFFF, 0xFFFF_FFFF));
        assert_eq!(clear_tile_masks_8bpp(1, 2), (0x00FF_FF00, 0x0000_0000));
        assert_eq!(clear_tile_masks_8bpp(3, 3), (0xFF00_0000, 0x0000_FFFF));
        assert_eq!(clear_tile_masks_8bpp(5, 2), (0x0000_0000, 0x00FF_FF00));
    }
}
