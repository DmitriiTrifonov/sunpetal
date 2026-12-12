//! Native title/menu/Request overlay `arm9_ov3` (`0x020A0520..0x020A4778`, 142 Thumb functions;
//! K-231, step Э8.6, `docs/NATIVE-UI.md`).
//!
//! Title screen, main menu, Request chapter-select menu, save/load/copy/delete, and options
//! (`mode 7` entry `0x020A549C`, `mode 8` entry `0x020A6324`).
//! Installed by `nativeui::install()` via `Machine::override_overlay_fn(9, 3, ...)` under
//! `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
#![allow(clippy::all, unused_parens, unused_variables)]
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

/// Overlay ID in ARM9 ROM (`modes 7 and 8` in `0x02061E14`).
pub const OVERLAY_ID: i32 = 3;

#[inline]
fn arm_iw(x: u32) -> u32 {
    if x & 1 != 0 {
        x
    } else {
        x & !3
    }
}

#[inline]
fn arm_lsl(v: u32, n: u32) -> u32 {
    if n < 32 {
        v << n
    } else {
        0
    }
}

#[inline]
unsafe fn poll(c: *mut Cpu) {
    crate::nativechar::spend(c, 1);
}

#[inline]
unsafe fn ld8(c: *mut Cpu, a: u32) -> u32 {
    mem_read8(c, a)
}

#[inline]
unsafe fn ldrsb(c: *mut Cpu, a: u32) -> u32 {
    (mem_read8(c, a) as u8 as i8) as i32 as u32
}

#[inline]
unsafe fn ld32(c: *mut Cpu, a: u32) -> u32 {
    mem_read32(c, a)
}

#[inline]
unsafe fn ldr32(c: *mut Cpu, a: u32) -> u32 {
    let v = mem_read32(c, a & !3);
    v.rotate_right((a & 3) * 8)
}

#[inline]
unsafe fn ldrh(c: *mut Cpu, a: u32) -> u32 {
    mem_read16(c, a & !1)
}

#[inline]
unsafe fn ldrsh(c: *mut Cpu, a: u32) -> u32 {
    (mem_read16(c, a & !1) as u16 as i16) as i32 as u32
}

#[inline]
unsafe fn st8(c: *mut Cpu, a: u32, v: u32) {
    mem_write8(c, a, v);
}

#[inline]
unsafe fn st16(c: *mut Cpu, a: u32, v: u32) {
    mem_write16(c, a, v);
}

#[inline]
unsafe fn st32(c: *mut Cpu, a: u32, v: u32) {
    mem_write32(c, a, v);
}

#[inline]
unsafe fn call_fn(c: *mut Cpu, key: u32, ret_addr: u32) -> bool {
    (*c).r[14] = ret_addr;
    poll(c);
    crate::call(&mut *c, key);
    if (*c).pc != ret_addr {
        crate::services::arm_bad_return(c, ret_addr);
        return false;
    }
    true
}

unsafe extern "C" fn fn_020a0520(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x14u32);
                (*c).r[2] = 0xB110u32;
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E71u32, 0x020A052Fu32) {
                    return;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x020996A8u32;
                (*c).r[1] = (*c).r[4] << 2;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = 0x3368u32;
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = 0x0001FFFFu32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[2] = (*c).r[2] & ((*c).r[0]);
                (*c).r[1] = 0x1u32;
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[0] = arm_lsl((*c).r[0], ((*c).r[3] & 0xFFu32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                {
                    let a = (*c).r[3];
                    let b = 0x20u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x3338u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[4] = 0x0u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[1] = 0xFFu32;
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = !((*c).r[1]);
                (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[7] = (*c).r[7] & ((*c).r[1]);
                (*c).r[6] = (*c).r[6] & ((*c).r[4]);
                (*c).r[5] = (*c).r[4].wrapping_add(0x0u32);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020192BCu32, 0x020A0587u32) {
                    return;
                }
                (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2] & ((*c).r[1]);
                (*c).r[3] = (*c).r[3] & ((*c).r[0]);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[1] ^ ((*c).r[2]);
                (*c).r[0] = (*c).r[0] ^ ((*c).r[3]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                blk = 4;
            }
            4 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                {
                    let a = (*c).r[5];
                    let b = 0x40u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0xCDu32;
                (*c).r[1] = (*c).r[1] << 6;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[5] = 0x0u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[1] = 0x07FFFFFFu32;
                (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[7] = (*c).r[7] & ((*c).r[5]);
                (*c).r[6] = (*c).r[6] & ((*c).r[1]);
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020192BCu32, 0x020A05C7u32) {
                    return;
                }
                (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2] & ((*c).r[1]);
                (*c).r[3] = (*c).r[3] & ((*c).r[0]);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[1] ^ ((*c).r[2]);
                (*c).r[0] = (*c).r[0] ^ ((*c).r[3]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                blk = 6;
            }
            6 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                {
                    let a = (*c).r[5];
                    let b = 0x40u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 5;
                    continue;
                }
                (*c).r[1] = 0x334Cu32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[6] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[5] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 7;
            }
            7 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020192BCu32, 0x020A0601u32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[3] = 0x0u32;
                (*c).r[1] = (*c).r[1] & ((*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[13]);
                (*c).r[1] = (*c).r[1] ^ ((*c).r[3]);
                (*c).r[0] = (*c).r[0] & ((*c).r[2]);
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[0] ^ ((*c).r[2]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                blk = 8;
            }
            8 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                {
                    let a = (*c).r[5];
                    let b = 0x33u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 7;
                    continue;
                }
                (*c).r[0] = (*c).r[4] << 1;
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = 0xAu32;
                (*c).r[0] = (*c).r[2].wrapping_mul((*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[3] = (*c).r[2] << 2;
                (*c).r[2] = (*c).r[2].wrapping_add((*c).r[3]);
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x64u32;
                {
                    let r = (*c).r[1].wrapping_mul((*c).r[0]);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[1] = 0x1DFu32;
                if !call_fn(c, 0x020192ECu32, 0x020A063Du32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x14u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a0660(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x1Cu32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A066Bu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0xBFB8u32;
                if !call_fn(c, 0x0202BFA5u32, 0x020A0673u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x0204C379u32;
                (*c).r[3] = 0x0204C35Du32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201ADB4u32, 0x020A0689u32) {
                    return;
                }
                (*c).r[0] = 0xB0A0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204BE95u32, 0x020A0691u32) {
                    return;
                }
                (*c).r[0] = 0xB110u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D81u32, 0x020A0699u32) {
                    return;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2E51u32, 0x020A06A1u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A32D9u32, 0x020A06A9u32) {
                    return;
                }
                (*c).r[0] = 0x0205A601u32;
                (*c).r[3] = 0x0205A5C9u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xB9C0u32;
                (*c).r[1] = 0x5u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x90u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201ADB4u32, 0x020A06BBu32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E99u32, 0x020A06C3u32) {
                    return;
                }
                (*c).r[0] = 0xBCA4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AD9u32, 0x020A06CBu32) {
                    return;
                }
                (*c).r[0] = 0xBD58u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3749u32, 0x020A06D3u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0xBD90u32;
                st32(c, ((*c).r[6]) & !3u32, (*c).r[4]);
                (*c).r[1] = 0x0u32;
                st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x1Cu32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x20u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x18u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x10u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x14u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = 0xBF94u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x24u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[1]);
                (*c).r[2] = 0x1Eu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = (*c).r[2] << 4;
                    let cf = ((*c).r[2] >> 28 & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02011B84u32, 0x020A0719u32) {
                    return;
                }
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = 0x3u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3DC5u32, 0x020A0723u32) {
                    return;
                }
                (*c).r[1] = 0xB174u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_sub(0xACu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3359u32, 0x020A072Fu32) {
                    return;
                }
                (*c).r[2] = 0xBDA8u32;
                (*c).r[1] = 0x2u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[1] = (*c).r[1] << 12;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                if (*c).c != 0 {
                    blk = 8;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                blk = 10;
                continue;
            }
            2 => {
                (*c).r[1] = (*c).r[1] >> 1;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                blk = 10;
                continue;
            }
            3 => {
                (*c).r[2] = 0x3u32;
                (*c).r[2] = (*c).r[2] << 12;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 10;
                continue;
            }
            4 => {
                (*c).r[1] = (*c).r[2].wrapping_add(0x2u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = (*c).r[2].wrapping_add(0x1u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    blk = 10;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[1] = (*c).r[2].wrapping_add(0x2u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 10;
                continue;
            }
            5 => {
                (*c).r[0] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x14u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[0]);
                blk = 10;
                continue;
            }
            6 => {
                (*c).r[0] = 0x1u32;
                (*c).r[2] = (*c).r[2].wrapping_sub(0x14u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x020994ACu32;
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = ld8(c, (*c).r[1].wrapping_add(0x14u32));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E45u32, 0x020A0791u32) {
                    return;
                }
                (*c).r[1] = 0xB110u32;
                (*c).r[2] = 0x0207862Cu32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0xCu32));
                if !call_fn(c, 0x020A3E15u32, 0x020A07A1u32) {
                    return;
                }
                (*c).r[1] = 0x0207862Cu32;
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x22u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A07AFu32) {
                    return;
                }
                blk = 10;
                continue;
            }
            7 => {
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_sub(0x14u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x8u32;
                (*c).r[2] = (*c).r[2].wrapping_sub(0xCu32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x020994ACu32;
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = ld8(c, (*c).r[1].wrapping_add(0x14u32));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E45u32, 0x020A07CBu32) {
                    return;
                }
                (*c).r[1] = 0xB110u32;
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x020A3E15u32, 0x020A07D9u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x35u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A07E3u32) {
                    return;
                }
                blk = 10;
                continue;
            }
            8 => {
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_sub(0x14u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x4u32;
                (*c).r[2] = (*c).r[2].wrapping_sub(0xCu32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[2])) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x020994ACu32;
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = ld8(c, (*c).r[1].wrapping_add(0x14u32));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E45u32, 0x020A07FFu32) {
                    return;
                }
                (*c).r[1] = 0xB110u32;
                (*c).r[2] = 0x1u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x020A3E15u32, 0x020A080Du32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x36u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A0817u32) {
                    return;
                }
                blk = 10;
                continue;
            }
            9 => {
                (*c).r[1] = 0xBD94u32;
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = 0x20u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x14u32);
                (*c).r[0] = 0xB110u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = 0x3u32;
                (*c).r[1] = (*c).r[1] << 12;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E45u32, 0x020A0839u32) {
                    return;
                }
                (*c).r[1] = 0xB110u32;
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x020A3E15u32, 0x020A0847u32) {
                    return;
                }
                (*c).r[1] = 0xBDA8u32;
                (*c).r[0] = 0xB174u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = 0x2FC9u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A0857u32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                (*c).r[3] = 0x020A4778u32;
                (*c).r[2] = (*c).r[13].wrapping_add(0x4u32);
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                if !call_fn(c, 0x020225F9u32, 0x020A086Bu32) {
                    return;
                }
                (*c).r[0] = 0xBDA8u32;
                (*c).r[1] = 0x2u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[1] << 12;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                if (*c).c != 0 {
                    blk = 14;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 15;
                    continue;
                }
                blk = 16;
                continue;
            }
            11 => {
                (*c).r[1] = (*c).r[1] >> 1;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                blk = 16;
                continue;
            }
            12 => {
                (*c).r[2] = 0x3u32;
                (*c).r[2] = (*c).r[2] << 12;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                blk = 16;
                continue;
            }
            13 => {
                (*c).r[1] = (*c).r[2].wrapping_add(0x2u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[1] = (*c).r[2].wrapping_add(0x1u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    blk = 16;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[1] = (*c).r[2].wrapping_add(0x2u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                blk = 14;
            }
            14 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204F53Du32, 0x020A08B5u32) {
                    return;
                }
                blk = 16;
                continue;
            }
            15 => {
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204F53Du32, 0x020A08BDu32) {
                    return;
                }
                (*c).r[0] = 0x2u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                blk = 16;
            }
            16 => {
                (*c).r[0] = 0xBCA4u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2B59u32, 0x020A08CFu32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[0] = 0xBD94u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1B9Du32, 0x020A08E1u32) {
                    return;
                }
                blk = 17;
            }
            17 => {
                (*c).r[1] = 0xB124u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_sub(0x14u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2E9Du32, 0x020A08EDu32) {
                    return;
                }
                (*c).r[0] = 0xB124u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A08F9u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A08FFu32) {
                    return;
                }
                (*c).r[0] = 0xFu32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C611u32, 0x020A0907u32) {
                    return;
                }
                (*c).r[0] = 0x020A0C15u32;
                if !call_fn(c, 0x0202C8E9u32, 0x020A090Du32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x1Cu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a096c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A0973u32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0xB118u32;
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xBCA4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2BA9u32, 0x020A0981u32) {
                    return;
                }
                (*c).r[0] = 0xBD58u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3879u32, 0x020A0989u32) {
                    return;
                }
                (*c).r[0] = 0xFu32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A0991u32) {
                    return;
                }
                (*c).r[0] = 0xFu32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C611u32, 0x020A0999u32) {
                    return;
                }
                if !call_fn(c, 0x0202CA8Du32, 0x020A099Du32) {
                    return;
                }
                (*c).r[0] = 0xB0C8u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021F11u32, 0x020A09A5u32) {
                    return;
                }
                (*c).r[0] = 0xB0BCu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021C71u32, 0x020A09ADu32) {
                    return;
                }
                (*c).r[0] = 0x5864u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D425u32, 0x020A09B5u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x28u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D425u32, 0x020A09BDu32) {
                    return;
                }
                (*c).r[0] = 0xBD8Cu32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0204DC35u32, 0x020A09C5u32) {
                    return;
                }
                (*c).r[0] = 0xBD88u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0204DC51u32, 0x020A09CDu32) {
                    return;
                }
                if !call_fn(c, 0x0204DDC5u32, 0x020A09D1u32) {
                    return;
                }
                (*c).r[0] = 0xBDB0u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                blk = 9;
                continue;
            }
            1 => {
                (*c).r[0] = 0x020994ACu32;
                (*c).r[1] = 0x020996A8u32;
                st8(c, ((*c).r[0] + 0x14u32), (*c).r[5]);
                (*c).r[2] = (*c).r[5] << 2;
                (*c).r[3] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                blk = 6;
                continue;
            }
            2 => {
                (*c).r[5] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                st8(c, ((*c).r[3] + 0x1u32), (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[3] = 0x1u32;
                (*c).r[3] = ldrsb(c, (*c).r[0].wrapping_add((*c).r[3]));
                {
                    let a = (*c).r[3];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[3] = 0x12u32;
                st8(c, ((*c).r[0] + 0x1u32), (*c).r[3]);
                st32(c, ((*c).r[5].wrapping_add(0xCu32)) & !3u32, (*c).r[3]);
                blk = 3;
            }
            3 => {
                (*c).r[5] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[2] = 0x6u32;
                (*c).r[0] = ld8(c, (*c).r[5]);
                (*c).r[1] = 0x020996B4u32;
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                st8(c, (*c).r[1], (*c).r[0]);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[3] = 0x020996C0u32;
                (*c).r[6] = (*c).r[6].wrapping_add(0xCu32);
                st8(c, ((*c).r[1] + 0x1u32), (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[2] << 8;
                st32(c, ((*c).r[1].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldrh(c, (*c).r[5].wrapping_add(0x8u32));
                st16(c, ((*c).r[1].wrapping_add(0x8u32)) & !1u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x300Cu32;
                (*c).r[1] = 0x0209C6B4u32;
                (*c).r[2] = ld8(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[3] = 0x0209C6C4u32;
                st8(c, ((*c).r[1] + 0xCu32), (*c).r[2]);
                (*c).r[6] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x61u32;
                blk = 5;
            }
            5 => {
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0x3318u32;
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209C9CCu32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209C9D4u32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x10u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209C9DCu32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x18u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209C9E4u32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x20u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209C9ECu32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x28u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209C9F4u32;
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[6] = b0.wrapping_add(8);
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x30u32);
                (*c).r[2] = ld8(c, (*c).r[5].wrapping_add((*c).r[2]));
                st8(c, ((*c).r[1] + 0x8u32), (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x34u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209CA00u32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x3Cu32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209CA08u32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x44u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = 0x0209CA10u32;
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4Cu32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[2] = 0x0209C9B4u32;
                st32(c, ((*c).r[2].wrapping_add(0x64u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x50u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                st32(c, ((*c).r[2].wrapping_add(0x68u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x54u32);
                (*c).r[1] = ld8(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[2] = 0x0209CA14u32;
                st8(c, ((*c).r[2] + 0xCu32), (*c).r[1]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x55u32);
                (*c).r[1] = ld8(c, (*c).r[5].wrapping_add((*c).r[1]));
                st8(c, ((*c).r[2] + 0xDu32), (*c).r[1]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x56u32);
                (*c).r[1] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[0].wrapping_add(0x57u32);
                st8(c, ((*c).r[2] + 0xEu32), (*c).r[1]);
                (*c).r[0] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[0]));
                st8(c, ((*c).r[2] + 0xFu32), (*c).r[0]);
                (*c).r[0] = 0x020996B4u32;
                (*c).r[1] = ldrh(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = 0x0207866Cu32;
                st16(c, ((*c).r[0].wrapping_add(0x4u32)) & !1u32, (*c).r[1]);
                blk = 6;
            }
            6 => {
                (*c).r[6] = 0x0u32;
                (*c).r[5] = 0x020996A8u32;
                (*c).r[7] = (*c).r[6].wrapping_add(0x0u32);
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[5]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                if !call_fn(c, 0x0202BF71u32, 0x020A0AFFu32) {
                    return;
                }
                st32(c, ((*c).r[5]) & !3u32, (*c).r[7]);
                blk = 8;
            }
            8 => {
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[6];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 7;
                    continue;
                }
                blk = 9;
            }
            9 => {
                (*c).r[0] = 0xB110u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E01u32, 0x020A0B11u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A36A5u32, 0x020A0B19u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = 0xBD58u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A377Du32, 0x020A0B25u32) {
                    return;
                }
                (*c).r[0] = 0xBCA4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2B29u32, 0x020A0B2Du32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3EADu32, 0x020A0B35u32) {
                    return;
                }
                (*c).r[0] = 0xB9C0u32;
                (*c).r[3] = 0x0205A601u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x5u32;
                {
                    let b = 0x90u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201AEF4u32, 0x020A0B43u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A330Du32, 0x020A0B4Bu32) {
                    return;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2E8Du32, 0x020A0B53u32) {
                    return;
                }
                (*c).r[0] = 0xB110u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D95u32, 0x020A0B5Bu32) {
                    return;
                }
                (*c).r[0] = 0xB0A0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204BEBDu32, 0x020A0B63u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[3] = 0x0204C379u32;
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201AEF4u32, 0x020A0B71u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BFB5u32, 0x020A0B77u32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a0c14(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A0C1Du32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3089u32, 0x020A0C27u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A0C32u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A0C3Au32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A0C49u32 => {
                            blk = 1;
                            continue;
                        }
                        0x020A0C53u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A0C5Du32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A0C67u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020A0C7Bu32 => {
                            blk = 6;
                            continue;
                        }
                        0x020A0C71u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020A0C85u32 => {
                            blk = 7;
                            continue;
                        }
                        0x020A0C8Fu32 => {
                            blk = 8;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A0D31u32, 0x020A0C4Fu32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A0F45u32, 0x020A0C59u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            3 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A0F91u32, 0x020A0C63u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A10B1u32, 0x020A0C6Du32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            5 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1161u32, 0x020A0C77u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            6 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A12C5u32, 0x020A0C81u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            7 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1681u32, 0x020A0C8Bu32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 9;
                continue;
            }
            8 => {
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A0C97u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                if !call_fn(c, 0x0202C909u32, 0x020A0C9Fu32) {
                    return;
                }
                (*c).r[5] = 0x0u32;
                blk = 9;
            }
            9 => {
                (*c).r[0] = 0xB0C8u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021F35u32, 0x020A0CABu32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3411u32, 0x020A0CB3u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A34DDu32, 0x020A0CBBu32) {
                    return;
                }
                (*c).r[0] = 0xB0C8u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021F1Du32, 0x020A0CC3u32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4015u32, 0x020A0CCBu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = 0xBCA4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C4Du32, 0x020A0CD7u32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                (*c).r[0] = 0xB0A0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204BECDu32, 0x020A0CDFu32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3F49u32, 0x020A0CE7u32) {
                    return;
                }
                (*c).r[0] = 0xBCA4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C1Du32, 0x020A0CEFu32) {
                    return;
                }
                (*c).r[0] = 0xBD58u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A387Du32, 0x020A0CF7u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1A55u32, 0x020A0CFDu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x28u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D489u32, 0x020A0D05u32) {
                    return;
                }
                (*c).r[0] = 0x5864u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D489u32, 0x020A0D0Du32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a0d30(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204DC1Du32, 0x020A0D3Bu32) {
                    return;
                }
                (*c).r[1] = 0xBD88u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0204DC05u32, 0x020A0D43u32) {
                    return;
                }
                (*c).r[1] = 0xBD8Cu32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204DC6Du32, 0x020A0D4Du32) {
                    return;
                }
                (*c).r[0] = 0xBD94u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02056A51u32, 0x020A0D5Bu32) {
                    return;
                }
                blk = 2;
                continue;
            }
            1 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02056A51u32, 0x020A0D63u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                if !call_fn(c, 0x0204DDC5u32, 0x020A0D67u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A19BDu32, 0x020A0D6Du32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1EBDu32, 0x020A0D73u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2159u32, 0x020A0D79u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A28C1u32, 0x020A0D7Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = 0x1Fu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A298Du32, 0x020A0D89u32) {
                    return;
                }
                (*c).r[2] = 0xBD58u32;
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_sub(0xC8u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x28u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A37CDu32, 0x020A0D99u32) {
                    return;
                }
                (*c).r[0] = 0xB0BCu32;
                (*c).r[1] = 0x020A54D0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xFu32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021C59u32, 0x020A0DA5u32) {
                    return;
                }
                (*c).r[0] = 0xBD94u32;
                (*c).r[2] = 0xB0C8u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_sub(0xCu32);
                (*c).r[3] = 0x020A5468u32;
                (*c).r[1] = 0x5u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021D5Du32, 0x020A0DBDu32) {
                    return;
                }
                (*c).r[5] = 0x1Fu32;
                blk = 4;
                continue;
            }
            3 => {
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_sub(0xCu32);
                (*c).r[3] = 0x020A5468u32;
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021D5Du32, 0x020A0DCFu32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0xB0BCu32;
                (*c).r[1] = 0xBF98u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D98Du32, 0x020A0DDBu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A19A1u32, 0x020A0DE3u32) {
                    return;
                }
                (*c).r[1] = 0x1u32;
                (*c).r[1] = (*c).r[1] << 26;
                (*c).r[3] = 0x13u32;
                (*c).r[0] = ldr32(c, (*c).r[1]);
                (*c).r[2] = 0xFFFFE0FFu32;
                (*c).r[3] = (*c).r[3] << 8;
                (*c).r[0] = (*c).r[0] & ((*c).r[2]);
                (*c).r[0] = (*c).r[0] | ((*c).r[3]);
                st32(c, ((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x04001000u32;
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[5] = ldr32(c, (*c).r[0]);
                (*c).r[6] = (*c).r[6].wrapping_add(0xAu32);
                (*c).r[2] = (*c).r[2] & ((*c).r[5]);
                (*c).r[2] = (*c).r[2] | ((*c).r[3]);
                st32(c, ((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x8u32);
                (*c).r[5] = ldrh(c, (*c).r[2]);
                (*c).r[3] = 0x3u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[2]);
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[5]);
                (*c).r[2] = ldrh(c, (*c).r[6]);
                (*c).r[7] = 0x1u32;
                (*c).r[2] = (*c).r[2] & !((*c).r[3]);
                (*c).r[2] = (*c).r[2] | ((*c).r[7]);
                st16(c, ((*c).r[6]) & !1u32, (*c).r[2]);
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                (*c).r[5] = ldrh(c, (*c).r[2]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[2]);
                (*c).r[2] = 0x2u32;
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                (*c).r[5] = (*c).r[5] | ((*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0xEu32);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[5]);
                (*c).r[5] = ldrh(c, (*c).r[1]);
                (*c).r[2] = 0x3u32;
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                (*c).r[2] = (*c).r[2] | ((*c).r[5]);
                st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x8u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[2]);
                (*c).r[2] = ldrh(c, (*c).r[2]);
                (*c).r[2] = (*c).r[2] & !((*c).r[3]);
                (*c).r[5] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[5] | ((*c).r[7]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[5]);
                (*c).r[7] = (*c).r[7].wrapping_add(0xAu32);
                (*c).r[5] = ldrh(c, (*c).r[7]);
                (*c).r[2] = 0x2u32;
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                (*c).r[2] = (*c).r[2] | ((*c).r[5]);
                st16(c, ((*c).r[7]) & !1u32, (*c).r[2]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                (*c).r[5] = ldrh(c, (*c).r[2]);
                {
                    let a = (*c).r[0];
                    let b = 0xEu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[12] = (*c).r[2];
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[5]);
                (*c).r[5] = ldrh(c, (*c).r[0]);
                (*c).r[2] = 0x3u32;
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                (*c).r[2] = (*c).r[2] | ((*c).r[5]);
                st16(c, ((*c).r[0]) & !1u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[13]);
                (*c).r[3] = 0x40u32;
                (*c).r[5] = ldrh(c, (*c).r[2]);
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[5]);
                (*c).r[2] = ldrh(c, (*c).r[6]);
                (*c).r[2] = (*c).r[2] & !((*c).r[3]);
                st16(c, ((*c).r[6]) & !1u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[5] = ldrh(c, (*c).r[2]);
                (*c).r[5] = (*c).r[5] & !((*c).r[3]);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[5]);
                (*c).r[2] = ldrh(c, (*c).r[1]);
                (*c).r[2] = (*c).r[2] & !((*c).r[3]);
                st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[2] = ldrh(c, (*c).r[1]);
                (*c).r[2] = (*c).r[2] & !((*c).r[3]);
                st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[1] = ldrh(c, (*c).r[7]);
                (*c).r[1] = (*c).r[1] & !((*c).r[3]);
                st16(c, ((*c).r[7]) & !1u32, (*c).r[1]);
                (*c).r[1] = (*c).r[12];
                (*c).r[2] = ldrh(c, (*c).r[1]);
                (*c).r[1] = (*c).r[12];
                (*c).r[2] = (*c).r[2] & !((*c).r[3]);
                st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a & !b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st16(c, ((*c).r[0]) & !1u32, (*c).r[1]);
                if !call_fn(c, 0x0202CA61u32, 0x020A0EB7u32) {
                    return;
                }
                (*c).r[0] = 0xBDA8u32;
                (*c).r[5] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[5] << 13;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                if (*c).c != 0 {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                blk = 10;
                continue;
            }
            5 => {
                (*c).r[1] = (*c).r[5] << 12;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 10;
                continue;
            }
            6 => {
                (*c).r[2] = 0x3u32;
                (*c).r[2] = (*c).r[2] << 12;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 10;
                continue;
            }
            7 => {
                (*c).r[1] = (*c).r[2].wrapping_add(0x2u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = (*c).r[2].wrapping_add(0x1u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    blk = 10;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[1] = (*c).r[2].wrapping_add(0x2u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 10;
                continue;
            }
            8 => {
                (*c).r[5] = 0x2u32;
                blk = 10;
                continue;
            }
            9 => {
                (*c).r[5] = 0x4u32;
                blk = 10;
            }
            10 => {
                {
                    let a = (*c).r[5];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = 0xBD58u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D19u32, 0x020A0F0Fu32) {
                    return;
                }
                blk = 11;
            }
            11 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a0f44(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xBD58u32;
                (*c).r[4] = 0x1u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D71u32, 0x020A0F53u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0xBCA4u32;
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = 0x0u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A0F65u32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3FCCCCCDu32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A0F71u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                {
                    let b = 0x1Fu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A28F5u32, 0x020A0F7Bu32) {
                    return;
                }
                (*c).r[4] = 0x3u32;
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a0f90(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(12) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(12);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x3Cu32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02020D51u32, 0x020A0F9Du32) {
                    return;
                }
                (*c).r[0] = 0xC0u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x1Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x3Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                (*c).r[3] = 0xC8u32;
                st32(c, ((*c).r[13].wrapping_add(0x2Cu32)) & !3u32, (*c).r[3]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[3];
                    let b = 0x38u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02020E59u32, 0x020A0FC9u32) {
                    return;
                }
                (*c).r[0] = 0xBF94u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                blk = 4;
                continue;
            }
            1 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x30u32);
                st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
                (*c).r[0] = 0xBCA4u32;
                (*c).r[2] = 0x6u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A0FF1u32) {
                    return;
                }
                (*c).r[2] = 0x04000008u32;
                (*c).r[1] = 0x3u32;
                (*c).r[3] = ldrh(c, (*c).r[2]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = (*c).r[3] & !((*c).r[1]);
                (*c).r[0] = (*c).r[0] | ((*c).r[3]);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[0]);
                (*c).r[0] = ldrh(c, (*c).r[2].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st16(c, ((*c).r[2].wrapping_add(0x4u32)) & !1u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x30u32);
                if !call_fn(c, 0x0200EDA0u32, 0x020A100Bu32) {
                    return;
                }
                (*c).r[0] = 0xBDB4u32;
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[1]);
                (*c).r[2] = (*c).r[3].wrapping_add((*c).r[1]);
                (*c).r[1] = 0x2Au32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let r = (*c).r[2].wrapping_mul((*c).r[1]);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02055AEDu32, 0x020A1021u32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3F4CCCCDu32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x6u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A102Du32) {
                    return;
                }
                (*c).r[0] = 0xBF94u32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 4;
                continue;
            }
            2 => {
                (*c).r[1] = 0xBDA4u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, ((*c).r[5].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x10u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02055CF1u32, 0x020A1049u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3F4CCCCDu32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A1059u32) {
                    return;
                }
                (*c).r[0] = 0xBF94u32;
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 4;
                continue;
            }
            3 => {
                (*c).r[1] = 0xBDB4u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x10u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x02055CF1u32, 0x020A106Du32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A1075u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[2] = 0x04000008u32;
                (*c).r[0] = 0x3u32;
                (*c).r[1] = ldrh(c, (*c).r[2]);
                (*c).r[1] = (*c).r[1] & !((*c).r[0]);
                st16(c, ((*c).r[2]) & !1u32, (*c).r[1]);
                (*c).r[1] = ldrh(c, (*c).r[2].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1] & !((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st16(c, ((*c).r[2].wrapping_add(0x4u32)) & !1u32, (*c).r[0]);
                (*c).r[4] = 0x4u32;
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x3Cu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    let v = ld32(c, a.wrapping_add(8));
                    (*c).r[13] = b0.wrapping_add(12);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a10b0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1F2Du32, 0x020A10B9u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3011u32, 0x020A10C7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3011u32, 0x020A10D3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3709u32, 0x020A10DFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A10EBu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AB9u32, 0x020A10F5u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A1103u32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A1109u32) {
                    return;
                }
                blk = 3;
                continue;
            }
            1 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A1115u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A111Bu32) {
                    return;
                }
                blk = 3;
                continue;
            }
            2 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A1127u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A112Du32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0xBDA0u32;
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x5Au32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020569E9u32, 0x020A113Du32) {
                    return;
                }
                (*c).r[0] = 0xBDA0u32;
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 5;
                continue;
            }
            4 => {
                if (*c).n == (*c).v {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                blk = 6;
            }
            6 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[3] = ld32(c, a);
                (*c).r[4] = ld32(c, a.wrapping_add(4));
                (*c).r[5] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1160(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x30u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xBC90u32;
                (*c).r[6] = 0x5u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[6];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A1173u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x30u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            1 => {
                (*c).r[0] = 0xBD94u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[6] = 0x6u32;
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3011u32, 0x020A118Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                if (*c).n == (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 11;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 11;
                continue;
            }
            3 => {
                {
                    let a = (*c).r[0];
                    let b = 0x11u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                blk = 11;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[0];
                    let b = 0x2Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 5;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                blk = 11;
                continue;
            }
            5 => {
                {
                    let a = (*c).r[0];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                blk = 11;
                continue;
            }
            6 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A81u32, 0x020A11C3u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                blk = 12;
                continue;
            }
            7 => {
                (*c).r[1] = 0xB110u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x020A3E71u32, 0x020A11D3u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 12;
                continue;
            }
            8 => {
                (*c).r[1] = 0xB110u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x020A3E65u32, 0x020A11E3u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 12;
                continue;
            }
            9 => {
                (*c).r[4] = 0x0u32;
                blk = 12;
                continue;
            }
            10 => {
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3091u32, 0x020A11F3u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                blk = 12;
                continue;
            }
            11 => {
                (*c).r[6] = 0x6u32;
                blk = 12;
            }
            12 => {
                {
                    let a = (*c).r[4];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 13;
                    continue;
                }
                (*c).r[4] = 0x12u32;
                blk = 13;
            }
            13 => {
                {
                    let a = (*c).r[6];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x30u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            14 => {
                (*c).r[0] = 0xBD98u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0x5864u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D425u32, 0x020A1219u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x28u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D425u32, 0x020A1221u32) {
                    return;
                }
                (*c).r[3] = 0x020A47E8u32;
                (*c).r[2] = (*c).r[13].wrapping_add(0x10u32);
                (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x020A5440u32;
                (*c).r[1] = (*c).r[7].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x28u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D3C5u32, 0x020A1249u32) {
                    return;
                }
                (*c).r[0] = 0x5864u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x20u32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D3C5u32, 0x020A1253u32) {
                    return;
                }
                (*c).r[0] = 0xB0A0u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x28u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x5864u32;
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[4]);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x020A6074u32;
                if !call_fn(c, 0x0202C84Du32, 0x020A126Fu32) {
                    return;
                }
                (*c).r[1] = 0xBD98u32;
                st32(c, ((*c).r[5].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                {
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02056A21u32, 0x020A127Bu32) {
                    return;
                }
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0xBD98u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202CA51u32, 0x020A1283u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0xBD98u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202C96Du32, 0x020A128Fu32) {
                    return;
                }
                (*c).r[0] = 0xBD98u32;
                (*c).r[1] = 0x0u32;
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[6] = 0x6u32;
                blk = 16;
            }
            16 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x30u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a12c4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xBC90u32;
                (*c).r[5] = 0x4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A12D3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A81u32, 0x020A12E1u32) {
                    return;
                }
                (*c).r[1] = 0xBD90u32;
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[2];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                blk = 33;
                continue;
            }
            2 => {
                {
                    let a = (*c).r[2];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[2].wrapping_add(0x020A12F2u32);
                (*c).r[2] = ldrh(c, (*c).r[2].wrapping_add(0x6u32));
                (*c).r[2] = (*c).r[2] << 16;
                {
                    let b = ((*c).r[2] as i32 >> 16) as u32;
                    let cf = ((*c).r[2] >> 15 & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A12FAu32.wrapping_add((*c).r[2]) & !1u32) | 1u32;
                    match x {
                        0x020A1305u32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A13A7u32 => {
                            blk = 8;
                            continue;
                        }
                        0x020A13BBu32 => {
                            blk = 9;
                            continue;
                        }
                        0x020A1519u32 => {
                            blk = 20;
                            continue;
                        }
                        0x020A1533u32 => {
                            blk = 21;
                            continue;
                        }
                        0x020A15ADu32 => {
                            blk = 27;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            3 => {
                (*c).r[0] = 0x1u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020569E9u32, 0x020A130Du32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A6Du32, 0x020A1313u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xBCA4u32;
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x3u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A1325u32) {
                    return;
                }
                blk = 5;
                continue;
            }
            4 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x5u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A1333u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3FCCCCCDu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xEu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A133Fu32) {
                    return;
                }
                (*c).r[0] = 0xFu32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C611u32, 0x020A1347u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1Fu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A19A1u32, 0x020A134Fu32) {
                    return;
                }
                (*c).r[0] = 0xBD90u32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                (*c).r[1] = 0x3u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[1] << 12;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x1u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x2u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x3u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 7;
            }
            7 => {
                (*c).r[2] = 0x1u32;
                (*c).r[2] = (*c).r[2] << 26;
                (*c).r[0] = ldr32(c, (*c).r[2]);
                (*c).r[1] = 0xFFFFE0FFu32;
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x16u32;
                (*c).r[3] = (*c).r[3] & ((*c).r[1]);
                (*c).r[0] = (*c).r[0] << 8;
                (*c).r[0] = (*c).r[0] | ((*c).r[3]);
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                (*c).r[2] = 0x04001000u32;
                (*c).r[0] = ldr32(c, (*c).r[2]);
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = 0x12u32;
                (*c).r[0] = (*c).r[0] << 8;
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AA5u32, 0x020A139Bu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33F5u32, 0x020A13A5u32) {
                    return;
                }
                blk = 33;
                continue;
            }
            8 => {
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A13AFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = 0xBD90u32;
                (*c).r[1] = 0x2u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 33;
                continue;
            }
            9 => {
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3709u32, 0x020A13C3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[1] = 0xBDACu32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_sub(0x10u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_sub(0x4u32);
                (*c).r[1] = 0x3u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[1] << 12;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x1u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x2u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                blk = 10;
            }
            10 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A13FBu32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A1401u32) {
                    return;
                }
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[0] = 0xB0A8u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                blk = 11;
            }
            11 => {
                blk = 33;
                continue;
            }
            12 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x18u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A1425u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A142Bu32) {
                    return;
                }
                (*c).r[5] = 0x6u32;
                blk = 33;
                continue;
            }
            13 => {
                if !call_fn(c, 0x02008B70u32, 0x020A1433u32) {
                    return;
                }
                blk = 33;
                continue;
            }
            14 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A143Fu32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A1445u32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A144Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0xB0A8u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 22;
                    continue;
                }
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0xBD94u32;
                (*c).r[1] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = 0xB0C8u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021F11u32, 0x020A1477u32) {
                    return;
                }
                (*c).r[0] = 0xB0BCu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021C71u32, 0x020A147Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xFu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A19A1u32, 0x020A1487u32) {
                    return;
                }
                (*c).r[0] = 0xB0BCu32;
                (*c).r[1] = 0x020A54F4u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021C59u32, 0x020A1491u32) {
                    return;
                }
                (*c).r[2] = 0xB0C8u32;
                (*c).r[3] = 0x020A5468u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_sub(0xCu32);
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02021D5Du32, 0x020A14A1u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A14ABu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A14B1u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A29F1u32, 0x020A14B7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xBu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xB174u32;
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1Du32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A14C5u32) {
                    return;
                }
                blk = 17;
                continue;
            }
            16 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1Cu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A14CFu32) {
                    return;
                }
                blk = 17;
            }
            17 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AA5u32, 0x020A14D5u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33F5u32, 0x020A14DFu32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A6Du32, 0x020A14E5u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xBCA4u32;
                if (*c).z != 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x2u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A14F7u32) {
                    return;
                }
                blk = 19;
                continue;
            }
            18 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x4u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A1505u32) {
                    return;
                }
                blk = 19;
            }
            19 => {
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3FCCCCCDu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A1511u32) {
                    return;
                }
                (*c).r[0] = 0xBD90u32;
                (*c).r[1] = 0x3u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 33;
                continue;
            }
            20 => {
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3709u32, 0x020A1521u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1Cu32);
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 33;
                continue;
            }
            21 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x1Cu32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 23;
                    continue;
                }
                blk = 22;
            }
            22 => {
                blk = 33;
                continue;
            }
            23 => {
                (*c).r[1] = 0x0209C9F4u32;
                (*c).r[1] = ld8(c, (*c).r[1].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[3] = 0x04001000u32;
                (*c).r[1] = 0xFFFFE0FFu32;
                (*c).r[2] = ldr32(c, (*c).r[3]);
                (*c).r[2] = (*c).r[2] & ((*c).r[1]);
                {
                    let b = (*c).r[3] >> 14;
                    let cf = ((*c).r[3] >> 13 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[3]) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020A2A6Du32, 0x020A1557u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xBCA4u32;
                if (*c).z != 0 {
                    blk = 24;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x3u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A1569u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            24 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x5u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A1577u32) {
                    return;
                }
                blk = 25;
            }
            25 => {
                (*c).r[0] = 0xB124u32;
                (*c).r[1] = 0x3Au32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A1583u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2159u32, 0x020A1589u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2455u32, 0x020A158Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                {
                    let b = 0x1Fu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A28F5u32, 0x020A1599u32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3FCCCCCDu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A15A5u32) {
                    return;
                }
                blk = 26;
            }
            26 => {
                (*c).r[0] = 0xBD90u32;
                (*c).r[1] = 0x5u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 33;
                continue;
            }
            27 => {
                (*c).r[1] = 0x0209C9FCu32;
                (*c).r[0] = ld8(c, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 32;
                    continue;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3709u32, 0x020A15BDu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 28;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A15CBu32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A15D1u32) {
                    return;
                }
                blk = 29;
                continue;
            }
            28 => {
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A15DBu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 29;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A15E9u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A15EFu32) {
                    return;
                }
                blk = 29;
            }
            29 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1F2Du32, 0x020A15F5u32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 33;
                    continue;
                }
                (*c).r[0] = 0x0207862Cu32;
                blk = 30;
                continue;
            }
            30 => {
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                {
                    let a = (*c).r[1];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 31;
                    continue;
                }
                (*c).r[1] = 0x12u32;
                st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[1]);
                blk = 33;
                continue;
            }
            31 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[1]);
                blk = 33;
                continue;
            }
            32 => {
                (*c).r[0] = 0xB124u32;
                (*c).r[2] = 0x0u32;
                st8(c, (*c).r[1], (*c).r[2]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x3Bu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A166Du32) {
                    return;
                }
                (*c).r[0] = 0xBD90u32;
                (*c).r[5] = 0x6u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[5]);
                blk = 33;
            }
            33 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1680(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[1] = 0xBD9Cu32;
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = 0xB118u32;
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x7u32;
                {
                    let b = (*c).r[1] << 13;
                    let cf = ((*c).r[1] >> 19 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A169Du32) {
                    return;
                }
                blk = 22;
                continue;
            }
            1 => {
                (*c).r[6] = 0x2u32;
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let a = (*c).r[2];
                    let b = (*c).r[6];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x7u32;
                {
                    let b = (*c).r[6] << 11;
                    let cf = ((*c).r[6] >> 21 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A16AFu32) {
                    return;
                }
                blk = 22;
                continue;
            }
            2 => {
                (*c).r[2] = 0x20u32;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[3];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A16BFu32) {
                    return;
                }
                blk = 22;
                continue;
            }
            3 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0xCu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3011u32, 0x020A16C9u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 5;
                    continue;
                }
                if (*c).n != (*c).v {
                    blk = 4;
                    continue;
                }
                blk = 21;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (*c).r[1].wrapping_add(0x020A16DAu32);
                (*c).r[1] = ldrh(c, (*c).r[1].wrapping_add(0x6u32));
                (*c).r[1] = (*c).r[1] << 16;
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A16E2u32.wrapping_add((*c).r[1]) & !1u32) | 1u32;
                    match x {
                        0x020A18F3u32 => {
                            blk = 22;
                            continue;
                        }
                        0x020A1721u32 => {
                            blk = 10;
                            continue;
                        }
                        0x020A172Bu32 => {
                            blk = 11;
                            continue;
                        }
                        0x020A189Fu32 => {
                            blk = 20;
                            continue;
                        }
                        0x020A1735u32 => {
                            blk = 12;
                            continue;
                        }
                        0x020A186Du32 => {
                            blk = 18;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            5 => {
                {
                    let a = (*c).r[0];
                    let b = 0x3Bu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 7;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 6;
            }
            6 => {
                blk = 22;
                continue;
            }
            7 => {
                {
                    let a = (*c).r[0];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                blk = 18;
                continue;
            }
            8 => {
                blk = 22;
                continue;
            }
            9 => {
                (*c).r[0] = 0x1u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A171Fu32) {
                    return;
                }
                blk = 22;
                continue;
            }
            10 => {
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A1729u32) {
                    return;
                }
                blk = 22;
                continue;
            }
            11 => {
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A1733u32) {
                    return;
                }
                blk = 22;
                continue;
            }
            12 => {
                (*c).r[0] = 0x020996A8u32;
                (*c).r[7] = (*c).r[5] << 2;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[7]));
                (*c).r[0] = 0x300Cu32;
                (*c).r[0] = ld8(c, (*c).r[1].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                blk = 16;
                continue;
            }
            13 => {
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[2] = 0x6u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[3] = 0x020996C0u32;
                st8(c, ((*c).r[1] + 0x1u32), (*c).r[0]);
                (*c).r[0] = 0x020996A8u32;
                (*c).r[1] = 0x020996B4u32;
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add((*c).r[7]));
                (*c).r[2] = (*c).r[2] << 8;
                (*c).r[0] = ld8(c, (*c).r[5]);
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0xCu32);
                st8(c, (*c).r[1], (*c).r[0]);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[0]));
                st8(c, ((*c).r[1] + 0x1u32), (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, ((*c).r[1].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldrh(c, (*c).r[5].wrapping_add(0x8u32));
                st16(c, ((*c).r[1].wrapping_add(0x8u32)) & !1u32, (*c).r[0]);
                blk = 14;
            }
            14 => {
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 14;
                    continue;
                }
                (*c).r[0] = 0x300Cu32;
                (*c).r[1] = 0x0209C6B4u32;
                (*c).r[2] = ld8(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[3] = 0x0209C6C4u32;
                st8(c, ((*c).r[1] + 0xCu32), (*c).r[2]);
                (*c).r[6] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[2] = 0x61u32;
                blk = 15;
            }
            15 => {
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 15;
                    continue;
                }
                (*c).r[1] = 0x3318u32;
                (*c).r[6] = 0x0209C9F4u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209C9CCu32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209C9D4u32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x10u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209C9DCu32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209C9E4u32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x20u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209C9ECu32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x28u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x30u32);
                (*c).r[0] = ld8(c, (*c).r[5].wrapping_add((*c).r[0]));
                st8(c, ((*c).r[6] + 0x8u32), (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x34u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209CA00u32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x3Cu32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209CA08u32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x44u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = 0x0209CA10u32;
                {
                    let b0 = (*c).r[0];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[0] = b0.wrapping_add(8);
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4Cu32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[2] = 0x0209C9B4u32;
                st32(c, ((*c).r[2].wrapping_add(0x64u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x50u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                st32(c, ((*c).r[2].wrapping_add(0x68u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x54u32);
                (*c).r[0] = ld8(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[2] = 0x0209CA14u32;
                st8(c, ((*c).r[2] + 0xCu32), (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x55u32);
                (*c).r[0] = ld8(c, (*c).r[5].wrapping_add((*c).r[0]));
                st8(c, ((*c).r[2] + 0xDu32), (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x56u32);
                (*c).r[0] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x57u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, ((*c).r[2] + 0xEu32), (*c).r[0]);
                (*c).r[0] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[1]));
                st8(c, ((*c).r[2] + 0xFu32), (*c).r[0]);
                if !call_fn(c, 0x0203F76Du32, 0x020A1837u32) {
                    return;
                }
                (*c).r[1] = 0x0209C6C4u32;
                (*c).r[1] = ld8(c, (*c).r[1]);
                st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x0209C6C4u32;
                if !call_fn(c, 0x0204EE71u32, 0x020A1843u32) {
                    return;
                }
                if !call_fn(c, 0x0204EE39u32, 0x020A1847u32) {
                    return;
                }
                blk = 17;
                continue;
            }
            16 => {
                if !call_fn(c, 0x02046FC1u32, 0x020A184Du32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A29F1u32, 0x020A1853u32) {
                    return;
                }
                if !call_fn(c, 0x0204E72Du32, 0x020A1857u32) {
                    return;
                }
                blk = 17;
            }
            17 => {
                (*c).r[0] = 0xBDB0u32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x020996A8u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[7]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0207862Cu32;
                st32(c, ((*c).r[0].wrapping_add(0x7Cu32)) & !3u32, (*c).r[1]);
                blk = 22;
                continue;
            }
            18 => {
                (*c).r[6] = 0x020996A8u32;
                (*c).r[5] = (*c).r[5] << 2;
                (*c).r[2] = ldr32(c, (*c).r[6].wrapping_add((*c).r[5]));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[0] = 0x3348u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st8(c, ((*c).r[2] + (*c).r[0]), (*c).r[1]);
                blk = 19;
            }
            19 => {
                if !call_fn(c, 0x02046FC1u32, 0x020A1881u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A29F1u32, 0x020A1887u32) {
                    return;
                }
                if !call_fn(c, 0x0204E72Du32, 0x020A188Bu32) {
                    return;
                }
                (*c).r[0] = 0xBDB0u32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add((*c).r[5]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0207862Cu32;
                st32(c, ((*c).r[0].wrapping_add(0x7Cu32)) & !3u32, (*c).r[1]);
                blk = 22;
                continue;
            }
            20 => {
                if !call_fn(c, 0x02046FC1u32, 0x020A18A3u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204E72Du32, 0x020A18A9u32) {
                    return;
                }
                (*c).r[0] = 0xBDB0u32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x020996A8u32;
                (*c).r[1] = (*c).r[5] << 2;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0207862Cu32;
                st32(c, ((*c).r[0].wrapping_add(0x7Cu32)) & !3u32, (*c).r[1]);
                blk = 22;
                continue;
            }
            21 => {
                (*c).r[6] = 0x020996A8u32;
                (*c).r[5] = (*c).r[5] << 2;
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add((*c).r[5]));
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ldrsb(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x3348u32;
                st8(c, ((*c).r[0] + (*c).r[1]), (*c).r[2]);
                if !call_fn(c, 0x02046FC1u32, 0x020A18D5u32) {
                    return;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3091u32, 0x020A18DDu32) {
                    return;
                }
                if !call_fn(c, 0x0204E72Du32, 0x020A18E1u32) {
                    return;
                }
                (*c).r[0] = 0xBDB0u32;
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add((*c).r[5]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0207862Cu32;
                st32(c, ((*c).r[0].wrapping_add(0x7Cu32)) & !3u32, (*c).r[1]);
                blk = 22;
            }
            22 => {
                (*c).r[0] = 0xBDB0u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 23;
                    continue;
                }
                (*c).r[0] = 0x2u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A1903u32) {
                    return;
                }
                blk = 23;
            }
            23 => {
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3Fu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x1Du32;
                {
                    let b = (*c).r[2] << 24;
                    let cf = ((*c).r[2] >> 8 & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A1911u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                {
                    let b = 0x20u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02056A21u32, 0x020A1919u32) {
                    return;
                }
                {
                    let b = 0x7u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1980(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = 0xBD58u32;
    (*c).r[1] = 0x0u32;
    (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
    {
        let a = (*c).r[1];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020A3D25u32, 0x020A1991u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0xFu32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x020A19A1u32, 0x020A1999u32) {
        return;
    }
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a19a0(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[2] = 0xBF98u32;
    (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[1] = 0x1Eu32;
    {
        let a = (*c).r[3];
        let b = (*c).r[2];
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = (*c).r[1] << 4;
        let cf = ((*c).r[1] >> 28 & 1u32);
        let r = b;
        (*c).r[1] = r;
        (*c).c = cf;
    }
    {
        let b = 0x20u32;
        let r = b;
        (*c).r[3] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0203E26Cu32, 0x020A19B5u32) {
        return;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[3] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a19bc(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(12) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[5]);
        st32(c, a.wrapping_add(8), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(12);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x24u32);
    (*c).r[5] = 0x020A47C8u32;
    (*c).r[3] = (*c).r[13].wrapping_add(0x4u32);
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    (*c).r[0] = 0x020A5440u32;
    (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
    (*c).r[0] = ldr32(c, (*c).r[0]);
    st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
    st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x28u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0201D3C5u32, 0x020A19EBu32) {
        return;
    }
    (*c).r[0] = 0x5864u32;
    (*c).r[1] = (*c).r[13].wrapping_add(0x14u32);
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0201D3C5u32, 0x020A19F5u32) {
        return;
    }
    (*c).r[0] = 0x1u32;
    st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[3] = 0x020A4790u32;
    (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
    {
        let a = (*c).r[1];
        let b = 0x28u32;
        let r = a.wrapping_add(b);
        (*c).r[1] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C3A9u32, 0x020A1A09u32) {
        return;
    }
    (*c).r[0] = 0x1u32;
    (*c).r[1] = 0x5864u32;
    st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[3] = 0x020A47ACu32;
    (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
    {
        let a = (*c).r[4];
        let b = (*c).r[1];
        let r = a.wrapping_add(b);
        (*c).r[1] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C3A9u32, 0x020A1A1Du32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x8u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C505u32, 0x020A1A27u32) {
        return;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C295u32, 0x020A1A2Du32) {
        return;
    }
    (*c).r[4] = (*c).r[4].wrapping_add(0x18u32);
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C505u32, 0x020A1A37u32) {
        return;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C295u32, 0x020A1A3Du32) {
        return;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(0x24u32);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        (*c).r[5] = ld32(c, a.wrapping_add(4));
        let v = ld32(c, a.wrapping_add(8));
        (*c).r[13] = b0.wrapping_add(12);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a1a54(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[1] = 0xBDACu32;
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (*c).r[1].wrapping_add(0x020A1A66u32);
                (*c).r[1] = ldrh(c, (*c).r[1].wrapping_add(0x6u32));
                (*c).r[1] = (*c).r[1] << 16;
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A1A6Eu32.wrapping_add((*c).r[1]) & !1u32) | 1u32;
                    match x {
                        0x020A1A79u32 => {
                            blk = 1;
                            continue;
                        }
                        0x020A1A7Bu32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A1AAFu32 => {
                            blk = 6;
                            continue;
                        }
                        0x020A1A95u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020A1AC9u32 => {
                            blk = 8;
                            continue;
                        }
                        0x020A1AD9u32 => {
                            blk = 9;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            2 => {
                if !call_fn(c, 0x020A1DDDu32, 0x020A1A7Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0xBD9Cu32;
                (*c).r[0] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[0] | ((*c).r[2]);
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x4u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 10;
                continue;
            }
            4 => {
                if !call_fn(c, 0x020A1D99u32, 0x020A1A99u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = 0xBD9Cu32;
                (*c).r[0] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[0] | ((*c).r[2]);
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x4u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 10;
                continue;
            }
            6 => {
                if !call_fn(c, 0x020A1C21u32, 0x020A1AB3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[1] = 0xBD9Cu32;
                (*c).r[0] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[0] | ((*c).r[2]);
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                blk = 7;
            }
            7 => {
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x4u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 10;
                continue;
            }
            8 => {
                if !call_fn(c, 0x020A1E75u32, 0x020A1ACDu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x5u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 10;
                continue;
            }
            9 => {
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3709u32, 0x020A1AE1u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 10;
            }
            10 => {
                (*c).r[1] = 0xBD9Cu32;
                (*c).r[0] = 0x3u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = 0x6u32;
                {
                    let a = (*c).r[0];
                    let b = 0x10u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = 0x10u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AB9u32, 0x020A1B0Bu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = 0xBC90u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3FF1u32, 0x020A1B17u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3709u32, 0x020A1B23u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = 0x6u32;
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                (*c).r[1] = 0xBD9Cu32;
                (*c).r[0] = 0x10u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                blk = 11;
            }
            11 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1b48(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[2] = 0x020996A8u32;
                (*c).r[3] = (*c).r[1] << 2;
                (*c).r[3] = ldr32(c, (*c).r[2].wrapping_add((*c).r[3]));
                (*c).r[2] = ld8(c, (*c).r[3]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[2] = 0x300Cu32;
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[2] = ld8(c, (*c).r[3].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[2] = 0xB110u32;
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E39u32, 0x020A1B69u32) {
                    return;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            1 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E39u32, 0x020A1B73u32) {
                    return;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            2 => {
                (*c).r[2] = ld8(c, (*c).r[3].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[2] = 0xB110u32;
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E39u32, 0x020A1B85u32) {
                    return;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            3 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E39u32, 0x020A1B8Fu32) {
                    return;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1b9c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = 0x3u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3DC5u32, 0x020A1BABu32) {
                    return;
                }
                (*c).r[6] = 0x020996A8u32;
                (*c).r[7] = 0xB110u32;
                (*c).r[4] = 0x0u32;
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[4] << 24;
                {
                    let b = (*c).r[0] >> 24;
                    let cf = ((*c).r[0] >> 23 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02057D9Du32, 0x020A1BB9u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E2Du32, 0x020A1BC7u32) {
                    return;
                }
                (*c).r[3] = ldr32(c, (*c).r[6]);
                (*c).r[2] = 0x1u32;
                (*c).r[2] = ldrsb(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E15u32, 0x020A1BD5u32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[6]);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[7]);
                (*c).r[2] = ld8(c, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E21u32, 0x020A1BE3u32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[6]);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[7]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E4Du32, 0x020A1BEFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1B49u32, 0x020A1BF7u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E59u32, 0x020A1BFFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E2Du32, 0x020A1C0Du32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1c20(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xB118u32;
                (*c).r[7] = 0x6u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[2] = (*c).r[1] << 2;
                (*c).r[1] = 0x020996A8u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[6] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[0] << 2;
                (*c).r[5] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = ld8(c, (*c).r[6]);
                (*c).r[3] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                st8(c, (*c).r[5], (*c).r[0]);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ldrsb(c, (*c).r[6].wrapping_add((*c).r[0]));
                (*c).r[3] = (*c).r[3].wrapping_add(0xCu32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                st8(c, ((*c).r[5] + 0x1u32), (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x4u32));
                (*c).r[7] = (*c).r[7] << 8;
                st32(c, ((*c).r[5].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldrh(c, (*c).r[6].wrapping_add(0x8u32));
                st16(c, ((*c).r[5].wrapping_add(0x8u32)) & !1u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let a = (*c).r[7];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[7] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x300Cu32;
                (*c).r[7] = 0x61u32;
                (*c).r[1] = ld8(c, (*c).r[6].wrapping_add((*c).r[0]));
                st8(c, ((*c).r[5] + (*c).r[0]), (*c).r[1]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[3] = (*c).r[6].wrapping_add((*c).r[1]);
                (*c).r[2] = (*c).r[5].wrapping_add((*c).r[0]);
                blk = 2;
            }
            2 => {
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[3] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let a = (*c).r[7];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[7] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x3318u32;
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x10u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x10u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x18u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x18u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x20u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x20u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x28u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x28u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x30u32);
                (*c).r[2] = ld8(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x30u32);
                st8(c, ((*c).r[5] + (*c).r[1]), (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x34u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x34u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x3Cu32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x3Cu32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x44u32);
                (*c).r[1] = (*c).r[6].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    (*c).r[2] = ld32(c, a);
                    (*c).r[3] = ld32(c, a.wrapping_add(4));
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x44u32);
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[2]);
                    st32(c, a.wrapping_add(4), (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(8);
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4Cu32);
                (*c).r[2] = ldr32(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4Cu32);
                st32(c, ((*c).r[5].wrapping_add((*c).r[1])) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x50u32);
                (*c).r[2] = ldr32(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x50u32);
                st32(c, ((*c).r[5].wrapping_add((*c).r[1])) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x54u32);
                (*c).r[2] = ld8(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x54u32);
                st8(c, ((*c).r[5] + (*c).r[1]), (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x55u32);
                (*c).r[2] = ld8(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x55u32);
                st8(c, ((*c).r[5] + (*c).r[1]), (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x56u32);
                (*c).r[2] = ldrsb(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x56u32);
                st8(c, ((*c).r[5] + (*c).r[1]), (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x57u32);
                (*c).r[1] = ldrsb(c, (*c).r[6].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x57u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, ((*c).r[5] + (*c).r[0]), (*c).r[1]);
                (*c).r[0] = 0xB11Cu32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x020996A8u32;
                (*c).r[1] = (*c).r[2] << 2;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[2] << 24;
                {
                    let b = (*c).r[1] >> 24;
                    let cf = ((*c).r[1] >> 23 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02057A21u32, 0x020A1D67u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0xBD94u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1B9Du32, 0x020A1D7Du32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[13]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1d98(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0xB118u32;
                (*c).r[4] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = (*c).r[0] << 2;
                    let cf = ((*c).r[0] >> 30 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = 0x020996A8u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x02057D81u32, 0x020A1DADu32) {
                    return;
                }
                (*c).r[0] = 0xB118u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[0] << 24;
                {
                    let b = (*c).r[0] >> 24;
                    let cf = ((*c).r[0] >> 23 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020579F1u32, 0x020A1DB9u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[4] = 0x1u32;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0xBD94u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1B9Du32, 0x020A1DCDu32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1ddc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[6] = 0x0u32;
                (*c).r[2] = 0xC2u32;
                (*c).r[0] = 0x0209C6C4u32;
                (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2] << 2;
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02009568u32, 0x020A1DEFu32) {
                    return;
                }
                (*c).r[1] = 0x0209C6B4u32;
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                st8(c, ((*c).r[1] + 0xCu32), (*c).r[0]);
                (*c).r[1] = 0x0207866Cu32;
                (*c).r[5] = 0x0209C9FCu32;
                (*c).r[2] = ldrh(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[1] = 0x020996B4u32;
                st16(c, ((*c).r[1].wrapping_add(0x8u32)) & !1u32, (*c).r[2]);
                (*c).r[2] = ld8(c, (*c).r[5]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ldrsb(c, (*c).r[1].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                blk = 2;
                continue;
            }
            1 => {
                (*c).r[0] = 0x12u32;
                blk = 2;
            }
            2 => {
                st8(c, ((*c).r[1] + 0x1u32), (*c).r[0]);
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[2] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[0] = 0x020996B4u32;
                (*c).r[1] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                st8(c, (*c).r[0], (*c).r[2]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x020996B4u32;
                (*c).r[1] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x13u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                {
                    let b = 0x13u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st8(c, (*c).r[0], (*c).r[1]);
                blk = 5;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, ((*c).r[1] + 0x1u32), (*c).r[2]);
                st8(c, (*c).r[5], (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                blk = 5;
            }
            5 => {
                (*c).r[1] = 0x020994ACu32;
                (*c).r[0] = 0x020996B4u32;
                (*c).r[1] = ld8(c, (*c).r[1].wrapping_add(0x14u32));
                if !call_fn(c, 0x02057A21u32, 0x020A1E45u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[6] = 0x1u32;
                blk = 6;
            }
            6 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                st8(c, (*c).r[5], (*c).r[0]);
                blk = 7;
            }
            7 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1e74(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02057DC1u32, 0x020A1E7Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A1E88u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A1E90u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A1EA9u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A1E9Du32 => {
                            blk = 1;
                            continue;
                        }
                        0x020A1EB3u32 => {
                            blk = 3;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                if !call_fn(c, 0x02057BA1u32, 0x020A1EA1u32) {
                    return;
                }
                if !call_fn(c, 0x02057DC9u32, 0x020A1EA5u32) {
                    return;
                }
                (*c).r[5] = 0x1u32;
                blk = 3;
                continue;
            }
            2 => {
                (*c).r[0] = 0xBD9Cu32;
                (*c).r[5] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[1] | ((*c).r[5]);
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1ebc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB9C0u32;
                (*c).r[4] = 0x020A4808u32;
                (*c).r[6] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = 0x5864u32;
                (*c).r[7] = 0x0u32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x8u32));
                if !call_fn(c, arm_iw((*c).r[2]), 0x020A1ED9u32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A695u32, 0x020A1EE1u32) {
                    return;
                }
                (*c).r[0] = 0x8u32;
                (*c).r[1] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xBA24u32;
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                st16(c, ((*c).r[5].wrapping_add((*c).r[0])) & !1u32, (*c).r[1]);
                (*c).r[0] = 0xAu32;
                (*c).r[1] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xBA26u32;
                (*c).r[6] = (*c).r[6].wrapping_add(0x90u32);
                st16(c, ((*c).r[5].wrapping_add((*c).r[0])) & !1u32, (*c).r[1]);
                (*c).r[0] = 0x4u32;
                (*c).r[1] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xBA28u32;
                st16(c, ((*c).r[5].wrapping_add((*c).r[0])) & !1u32, (*c).r[1]);
                (*c).r[0] = 0x6u32;
                (*c).r[1] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xBA2Au32;
                (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
                st16(c, ((*c).r[5].wrapping_add((*c).r[0])) & !1u32, (*c).r[1]);
                (*c).r[5] = (*c).r[5].wrapping_add(0x90u32);
                {
                    let a = (*c).r[7];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a1f2c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[4]);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[13]) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020A2845u32, 0x020A1F3Fu32) {
                    return;
                }
                (*c).r[0] = 0xB9C0u32;
                (*c).r[7] = 0xB0A0u32;
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[4].wrapping_add((*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[7];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0xCu32));
                if !call_fn(c, arm_iw((*c).r[2]), 0x020A1F51u32) {
                    return;
                }
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x90u32);
                {
                    let a = (*c).r[6];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A1F64u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A1F6Cu32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A1F73u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A1FDDu32 => {
                            blk = 7;
                            continue;
                        }
                        0x020A2057u32 => {
                            blk = 12;
                            continue;
                        }
                        0x020A2089u32 => {
                            blk = 14;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            2 => {
                (*c).r[0] = 0xB0A8u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = 0xB9C0u32;
                (*c).r[7] = 0xB124u32;
                (*c).r[5] = 0x0u32;
                (*c).r[6] = (*c).r[4].wrapping_add((*c).r[0]);
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A92Du32, 0x020A1F91u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[7];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A306Du32, 0x020A1F9Bu32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3039u32, 0x020A1FA7u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[7];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A1FB1u32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A8DDu32, 0x020A1FB9u32) {
                    return;
                }
                blk = 5;
                continue;
            }
            4 => {
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3039u32, 0x020A1FC3u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[7];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3041u32, 0x020A1FCBu32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A8DDu32, 0x020A1FD3u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x90u32);
                {
                    let a = (*c).r[5];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 3;
                    continue;
                }
                blk = 6;
            }
            6 => {
                blk = 15;
                continue;
            }
            7 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AB9u32, 0x020A1FE3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3011u32, 0x020A1FF7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x34u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x36u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x38u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                blk = 11;
                continue;
            }
            8 => {
                (*c).r[0] = 0xB124u32;
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A2011u32) {
                    return;
                }
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                blk = 11;
                continue;
            }
            9 => {
                (*c).r[0] = 0xB124u32;
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A2023u32) {
                    return;
                }
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                blk = 11;
                continue;
            }
            10 => {
                (*c).r[0] = 0xB124u32;
                (*c).r[1] = 0xDu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A2035u32) {
                    return;
                }
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                blk = 11;
            }
            11 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2159u32, 0x020A203Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A28C1u32, 0x020A2045u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                {
                    let b = 0x1Fu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A28F5u32, 0x020A204Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2455u32, 0x020A2055u32) {
                    return;
                }
                blk = 15;
                continue;
            }
            12 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AB9u32, 0x020A205Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0xB9C0u32;
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[7] = 0x1u32;
                blk = 13;
            }
            13 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A8DDu32, 0x020A2071u32) {
                    return;
                }
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x90u32);
                {
                    let a = (*c).r[6];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 13;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020A2083u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 15;
                continue;
            }
            14 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AB9u32, 0x020A208Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                {
                    let b = 0x1Eu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02056A21u32, 0x020A20A3u32) {
                    return;
                }
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3F088889u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xDu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A20AFu32) {
                    return;
                }
                (*c).r[0] = 0x5u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A307Du32, 0x020A20BBu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A22F9u32, 0x020A20C5u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB124u32;
                (*c).r[5] = 0x1Fu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3085u32, 0x020A20D1u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                (*c).r[5] = (*c).r[5] & !((*c).r[0]);
                blk = 16;
            }
            16 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A298Du32, 0x020A20E3u32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 17;
            }
            17 => {
                (*c).r[0] = ldr32(c, (*c).r[13]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3099u32, 0x020A20F9u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020A2107u32) {
                    return;
                }
                blk = 19;
                continue;
            }
            18 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x2u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020A2113u32) {
                    return;
                }
                blk = 19;
            }
            19 => {
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3081u32, 0x020A211Bu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 20;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x4u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020A2129u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A28C1u32, 0x020A212Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2455u32, 0x020A2135u32) {
                    return;
                }
                blk = 20;
            }
            20 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2158(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB9C0u32;
                (*c).r[7] = 0xB124u32;
                (*c).r[5] = 0x0u32;
                (*c).r[4] = (*c).r[6].wrapping_add((*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[6].wrapping_add((*c).r[7]);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3039u32, 0x020A216Du32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[1].wrapping_add(0x1u32);
                {
                    let a = (*c).r[0];
                    let b = 0x3Du32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                blk = 24;
                continue;
            }
            2 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A217Cu32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2184u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A22D1u32 => {
                            blk = 24;
                            continue;
                        }
                        0x020A21FFu32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A2209u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020A2213u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020A2231u32 => {
                            blk = 8;
                            continue;
                        }
                        0x020A221Du32 => {
                            blk = 6;
                            continue;
                        }
                        0x020A2227u32 => {
                            blk = 7;
                            continue;
                        }
                        0x020A223Bu32 => {
                            blk = 9;
                            continue;
                        }
                        0x020A2245u32 => {
                            blk = 10;
                            continue;
                        }
                        0x020A224Fu32 => {
                            blk = 11;
                            continue;
                        }
                        0x020A2259u32 => {
                            blk = 12;
                            continue;
                        }
                        0x020A2263u32 => {
                            blk = 13;
                            continue;
                        }
                        0x020A226Du32 => {
                            blk = 14;
                            continue;
                        }
                        0x020A2277u32 => {
                            blk = 15;
                            continue;
                        }
                        0x020A2281u32 => {
                            blk = 16;
                            continue;
                        }
                        0x020A228Bu32 => {
                            blk = 17;
                            continue;
                        }
                        0x020A2295u32 => {
                            blk = 18;
                            continue;
                        }
                        0x020A229Fu32 => {
                            blk = 19;
                            continue;
                        }
                        0x020A22A9u32 => {
                            blk = 20;
                            continue;
                        }
                        0x020A22B3u32 => {
                            blk = 21;
                            continue;
                        }
                        0x020A22BDu32 => {
                            blk = 22;
                            continue;
                        }
                        0x020A22C7u32 => {
                            blk = 23;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            3 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2207u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2211u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            5 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x25u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A831u32, 0x020A221Bu32) {
                    return;
                }
                blk = 25;
                continue;
            }
            6 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2225u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            7 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A831u32, 0x020A222Fu32) {
                    return;
                }
                blk = 25;
                continue;
            }
            8 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x6u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2239u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            9 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x7u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2243u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            10 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A224Du32) {
                    return;
                }
                blk = 25;
                continue;
            }
            11 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2257u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            12 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2261u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            13 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x22u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A226Bu32) {
                    return;
                }
                blk = 25;
                continue;
            }
            14 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xDu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2275u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            15 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x24u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A227Fu32) {
                    return;
                }
                blk = 25;
                continue;
            }
            16 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x25u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2289u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            17 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x26u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A2293u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            18 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A831u32, 0x020A229Du32) {
                    return;
                }
                blk = 25;
                continue;
            }
            19 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xEu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A22A7u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            20 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A22B1u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            21 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xBu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A22BBu32) {
                    return;
                }
                blk = 25;
                continue;
            }
            22 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x2Fu32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A831u32, 0x020A22C5u32) {
                    return;
                }
                blk = 25;
                continue;
            }
            23 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x27u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A22CFu32) {
                    return;
                }
                blk = 25;
                continue;
            }
            24 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0205A831u32, 0x020A22D9u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x10u32));
                if !call_fn(c, arm_iw((*c).r[2]), 0x020A22E3u32) {
                    return;
                }
                blk = 25;
            }
            25 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x90u32);
                {
                    let a = (*c).r[5];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 {
                    blk = 26;
                    continue;
                }
                poll(c);
                blk = 1;
                continue;
            }
            26 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[3] = ld32(c, a);
                (*c).r[4] = ld32(c, a.wrapping_add(4));
                (*c).r[5] = ld32(c, a.wrapping_add(8));
                (*c).r[6] = ld32(c, a.wrapping_add(12));
                (*c).r[7] = ld32(c, a.wrapping_add(16));
                let v = ld32(c, a.wrapping_add(20));
                (*c).r[13] = b0.wrapping_add(24);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a22f8(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3011u32, 0x020A2305u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[5] = 0x0u32;
                {
                    let a = (*c).r[1];
                    let b = 0x33u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                if (*c).n == (*c).v {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x2Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                if (*c).n == (*c).v {
                    blk = 11;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A231Eu32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2326u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A2435u32 => {
                            blk = 18;
                            continue;
                        }
                        0x020A242Fu32 => {
                            blk = 17;
                            continue;
                        }
                        0x020A23B5u32 => {
                            blk = 11;
                            continue;
                        }
                        0x020A237Bu32 => {
                            blk = 8;
                            continue;
                        }
                        0x020A2393u32 => {
                            blk = 9;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                {
                    let a = (*c).r[1];
                    let b = 0x31u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                blk = 2;
            }
            2 => {
                blk = 18;
                continue;
            }
            3 => {
                {
                    let a = (*c).r[1];
                    let b = 0x32u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                blk = 18;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[1];
                    let b = 0x38u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                if (*c).n == (*c).v {
                    blk = 14;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x34u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 5;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                blk = 18;
                continue;
            }
            5 => {
                {
                    let a = (*c).r[1];
                    let b = 0x36u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                blk = 18;
                continue;
            }
            6 => {
                {
                    let a = (*c).r[1];
                    let b = 0x3Bu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 7;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                blk = 18;
                continue;
            }
            7 => {
                {
                    let a = (*c).r[1];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                blk = 18;
                continue;
            }
            8 => {
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = (*c).r[1].wrapping_sub(0x6u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E45u32, 0x020A2385u32) {
                    return;
                }
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E49u32, 0x020A238Fu32) {
                    return;
                }
                (*c).r[5] = 0x1u32;
                blk = 18;
                continue;
            }
            9 => {
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = (*c).r[1].wrapping_sub(0x9u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E45u32, 0x020A239Du32) {
                    return;
                }
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E49u32, 0x020A23A7u32) {
                    return;
                }
                blk = 18;
                continue;
            }
            10 => {
                (*c).r[0] = 0xB110u32;
                (*c).r[1] = (*c).r[1].wrapping_sub(0x31u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E49u32, 0x020A23B3u32) {
                    return;
                }
                blk = 18;
                continue;
            }
            11 => {
                (*c).r[5] = 0x1u32;
                blk = 18;
                continue;
            }
            12 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x1Bu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A23C3u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AA5u32, 0x020A23C9u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33F5u32, 0x020A23D3u32) {
                    return;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x3u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 18;
                continue;
            }
            13 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x1Bu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A23E5u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AA5u32, 0x020A23EBu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33F5u32, 0x020A23F5u32) {
                    return;
                }
                (*c).r[0] = 0xBDACu32;
                (*c).r[1] = 0x2u32;
                st32(c, ((*c).r[4].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 18;
                continue;
            }
            14 => {
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3095u32, 0x020A2405u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[6] = 0x1u32;
                blk = 16;
                continue;
            }
            15 => {
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                blk = 16;
            }
            16 => {
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[7] = 0x020996A8u32;
                st32(c, ((*c).r[0].wrapping_add(0x7Cu32)) & !3u32, (*c).r[6]);
                (*c).r[0] = 0xB118u32;
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[0].wrapping_sub(0x8u32);
                (*c).r[2] = (*c).r[3] << 2;
                (*c).r[1] = ldr32(c, (*c).r[7].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                st32(c, ((*c).r[1].wrapping_add(0x4u32)) & !3u32, (*c).r[6]);
                (*c).r[2] = ldr32(c, (*c).r[7].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                if !call_fn(c, 0x020A3E4Du32, 0x020A242Du32) {
                    return;
                }
                blk = 18;
                continue;
            }
            17 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1981u32, 0x020A2435u32) {
                    return;
                }
                blk = 18;
            }
            18 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2454(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3069u32, 0x020A2461u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = (*c).r[1];
                    let r = !b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3725u32, 0x020A246Fu32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = (*c).r[1];
                    let r = !b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3729u32, 0x020A247Bu32) {
                    return;
                }
                (*c).r[5] = 0x1u32;
                {
                    let a = (*c).r[6];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                blk = 46;
                continue;
            }
            1 => {
                {
                    let a = (*c).r[6];
                    let b = (*c).r[6];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A2488u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2490u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A26FFu32 => {
                            blk = 33;
                            continue;
                        }
                        0x020A2509u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A250Du32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A2521u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020A2549u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020A255Du32 => {
                            blk = 6;
                            continue;
                        }
                        0x020A256Fu32 => {
                            blk = 7;
                            continue;
                        }
                        0x020A257Du32 => {
                            blk = 8;
                            continue;
                        }
                        0x020A25A9u32 => {
                            blk = 10;
                            continue;
                        }
                        0x020A25B7u32 => {
                            blk = 11;
                            continue;
                        }
                        0x020A25D3u32 => {
                            blk = 13;
                            continue;
                        }
                        0x020A25C5u32 => {
                            blk = 12;
                            continue;
                        }
                        0x020A25E5u32 => {
                            blk = 14;
                            continue;
                        }
                        0x020A25F3u32 => {
                            blk = 15;
                            continue;
                        }
                        0x020A2613u32 => {
                            blk = 17;
                            continue;
                        }
                        0x020A2621u32 => {
                            blk = 18;
                            continue;
                        }
                        0x020A2601u32 => {
                            blk = 16;
                            continue;
                        }
                        0x020A26B1u32 => {
                            blk = 28;
                            continue;
                        }
                        0x020A26DDu32 => {
                            blk = 31;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            2 => {
                (*c).r[5] = 0x0u32;
                blk = 34;
                continue;
            }
            3 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A2517u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33A9u32, 0x020A251Fu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            4 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A252Bu32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33A9u32, 0x020A2533u32) {
                    return;
                }
                (*c).r[6] = (*c).r[6].wrapping_sub(0x9u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A0521u32, 0x020A253Du32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3729u32, 0x020A2547u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            5 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A2553u32) {
                    return;
                }
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33A9u32, 0x020A255Bu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            6 => {
                (*c).r[1] = 0xB174u32;
                (*c).r[5] = 0x2u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_sub(0x5Cu32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A256Du32) {
                    return;
                }
                blk = 34;
                continue;
            }
            7 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x1Eu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A257Bu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            8 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x1Fu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A2589u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A29F1u32, 0x020A258Fu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0xB174u32;
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3725u32, 0x020A259Du32) {
                    return;
                }
                blk = 34;
                continue;
            }
            9 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x12u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3725u32, 0x020A25A7u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            10 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x20u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A25B5u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            11 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x21u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A25C3u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            12 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x18u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A25D1u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            13 => {
                (*c).r[1] = 0xB174u32;
                (*c).r[5] = 0x2u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_sub(0x5Cu32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A25E3u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            14 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x13u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A25F1u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            15 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x13u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A25FFu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            16 => {
                (*c).r[1] = 0xB174u32;
                (*c).r[5] = 0x2u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_sub(0x5Cu32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0xCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A2611u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            17 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x5u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A261Fu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            18 => {
                (*c).r[1] = 0xB118u32;
                (*c).r[5] = 0x2u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 25;
                    continue;
                }
                blk = 34;
                continue;
            }
            19 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 34;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 20;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 21;
                    continue;
                }
                blk = 34;
                continue;
            }
            20 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x5Cu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x6u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A2651u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            21 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x5Cu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x7u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A265Du32) {
                    return;
                }
                blk = 34;
                continue;
            }
            22 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 23;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 34;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 24;
                    continue;
                }
                blk = 34;
                continue;
            }
            23 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x5Cu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A267Bu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            24 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x5Cu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A2687u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            25 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 27;
                    continue;
                }
                blk = 34;
                continue;
            }
            26 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x5Cu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A26A3u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            27 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x5Cu32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xBu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A26AFu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            28 => {
                (*c).r[0] = 0xB124u32;
                (*c).r[5] = 0x2u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3095u32, 0x020A26BBu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 29;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 30;
                    continue;
                }
                blk = 34;
                continue;
            }
            29 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x19u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A26CFu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            30 => {
                (*c).r[0] = 0xB174u32;
                (*c).r[1] = 0x1Au32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3369u32, 0x020A26DBu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            31 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A29F1u32, 0x020A26E5u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xBu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xB174u32;
                if (*c).z == 0 {
                    blk = 32;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x15u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A26F3u32) {
                    return;
                }
                blk = 34;
                continue;
            }
            32 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x14u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3369u32, 0x020A26FDu32) {
                    return;
                }
                blk = 34;
                continue;
            }
            33 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                (*c).r[5] = ld32(c, a.wrapping_add(4));
                (*c).r[6] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            34 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AA5u32, 0x020A2707u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB174u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A33F5u32, 0x020A2711u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 35;
                    continue;
                }
                blk = 45;
                continue;
            }
            35 => {
                {
                    let a = (*c).r[5];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A271Cu32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2724u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A272Bu32 => {
                            blk = 36;
                            continue;
                        }
                        0x020A2757u32 => {
                            blk = 37;
                            continue;
                        }
                        0x020A2779u32 => {
                            blk = 38;
                            continue;
                        }
                        0x020A27D7u32 => {
                            blk = 42;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            36 => {
                (*c).r[0] = 0xBCA4u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A2739u32) {
                    return;
                }
                (*c).r[2] = 0x1u32;
                (*c).r[2] = (*c).r[2] << 26;
                (*c).r[1] = ldr32(c, (*c).r[2]);
                (*c).r[0] = 0xFFFFE0FFu32;
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = (*c).r[2] >> 14;
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xBD58u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3D25u32, 0x020A2755u32) {
                    return;
                }
                blk = 45;
                continue;
            }
            37 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1981u32, 0x020A275Du32) {
                    return;
                }
                (*c).r[0] = 0xBCA4u32;
                (*c).r[2] = 0x2u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A276Bu32) {
                    return;
                }
                (*c).r[0] = 0xBD58u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D25u32, 0x020A2777u32) {
                    return;
                }
                blk = 45;
                continue;
            }
            38 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A81u32, 0x020A277Fu32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1981u32, 0x020A2787u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A15u32, 0x020A278Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xBCA4u32;
                blk = 39;
                continue;
            }
            39 => {
                if (*c).z != 0 {
                    blk = 40;
                    continue;
                }
                (*c).r[2] = 0x2u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A27BBu32) {
                    return;
                }
                blk = 41;
                continue;
            }
            40 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[2] = 0x4u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A27C9u32) {
                    return;
                }
                blk = 41;
            }
            41 => {
                (*c).r[0] = 0xBD58u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D25u32, 0x020A27D5u32) {
                    return;
                }
                blk = 45;
                continue;
            }
            42 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A81u32, 0x020A27DDu32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A1981u32, 0x020A27E5u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2A6Du32, 0x020A27EBu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0xBCA4u32;
                if (*c).z != 0 {
                    blk = 43;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[2] = 0x3u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A27FDu32) {
                    return;
                }
                blk = 44;
                continue;
            }
            43 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[2] = 0x5u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A2C05u32, 0x020A280Bu32) {
                    return;
                }
                blk = 44;
            }
            44 => {
                (*c).r[0] = 0xBD58u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3D25u32, 0x020A2817u32) {
                    return;
                }
                blk = 45;
            }
            45 => {
                (*c).r[0] = 0xBCA4u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C6Du32, 0x020A2821u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 46;
                    continue;
                }
                (*c).r[0] = 0xBC90u32;
                (*c).r[2] = 0x3FCCCCCDu32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x6u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A2831u32) {
                    return;
                }
                blk = 46;
            }
            46 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                (*c).r[5] = ld32(c, a.wrapping_add(4));
                (*c).r[6] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2844(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2AB9u32, 0x020A284Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x40u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2EF1u32, 0x020A2863u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x80u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2EB9u32, 0x020A2875u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3071u32, 0x020A288Du32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB124u32;
                (*c).r[2] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A2899u32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x2u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0xB124u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3015u32, 0x020A28ABu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB124u32;
                (*c).r[2] = 0x1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2F25u32, 0x020A28B7u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a28c0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0xB9C0u32;
                (*c).r[7] = 0xB124u32;
                (*c).r[4] = 0x0u32;
                (*c).r[5] = (*c).r[6].wrapping_add((*c).r[0]);
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[6];
                    let b = (*c).r[7];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A306Du32, 0x020A28D3u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                blk = 3;
                continue;
            }
            2 => {
                (*c).r[1] = 0x0u32;
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0205A8BDu32, 0x020A28E3u32) {
                    return;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x90u32);
                {
                    let a = (*c).r[4];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a28f4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0xB9C0u32;
                (*c).r[6] = 0x020A4808u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[2]);
                (*c).r[4] = 0x0u32;
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[0].wrapping_add((*c).r[1]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[1] = arm_lsl((*c).r[1], ((*c).r[4] & 0xFFu32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0xB9C4u32;
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                blk = 2;
            }
            2 => {
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[0] = 0xB124u32;
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3039u32, 0x020A292Fu32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x14u32));
                if !call_fn(c, arm_iw((*c).r[2]), 0x020A2941u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[6]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0x41900000u32;
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C785u32, 0x020A2951u32) {
                    return;
                }
                blk = 4;
                continue;
            }
            3 => {
                (*c).r[1] = 0xC1900000u32;
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C785u32, 0x020A295Du32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[7] = (*c).r[7].wrapping_add(0x90u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x90u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0xCu32);
                {
                    let a = (*c).r[4];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a298c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0xB9C0u32;
                (*c).r[5] = 0x020A4808u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[6] = 0x0u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = arm_lsl((*c).r[0], ((*c).r[6] & 0xFFu32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[7];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x10u32));
                if !call_fn(c, arm_iw((*c).r[2]), 0x020A29B1u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0xC1900000u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C785u32, 0x020A29C1u32) {
                    return;
                }
                blk = 3;
                continue;
            }
            2 => {
                (*c).r[1] = 0x41900000u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C785u32, 0x020A29CDu32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x90u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0xCu32);
                {
                    let a = (*c).r[6];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a29f0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0xB118u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[0] << 2;
                (*c).r[0] = 0x020996A8u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2a14(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[2] = 0xB118u32;
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                (*c).r[6] = 0x020996A8u32;
                (*c).r[4] = (*c).r[1] << 2;
                (*c).r[3] = ldr32(c, (*c).r[6].wrapping_add((*c).r[4]));
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[2] = (*c).r[2].wrapping_sub(0x8u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E59u32, 0x020A2A2Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                blk = 1;
            }
            1 => {
                (*c).r[2] = ldr32(c, (*c).r[6].wrapping_add((*c).r[4]));
                (*c).r[0] = 0x3132u32;
                (*c).r[1] = ld8(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0xFu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x2u32);
                (*c).r[0] = ldrsh(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            2 => {
                {
                    let a = (*c).r[5];
                    let b = 0xFu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            3 => {
                {
                    let a = (*c).r[5];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            4 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2a6c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let a = (*c).r[0];
                    let b = 0xFu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            2 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2a80(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[1] = 0xB110u32;
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[2].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add((*c).r[1]));
                if !call_fn(c, 0x020A3E65u32, 0x020A2A91u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x12u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                blk = 2;
            }
            2 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[3] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2aa4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0xBD94u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2ab8(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0xB9C4u32;
                (*c).r[3] = 0x0u32;
                blk = 1;
            }
            1 => {
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[2];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            2 => {
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                {
                    let a = (*c).r[3];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2ad8(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[1] = 0x020A5520u32;
                (*c).r[3] = 0x0u32;
                st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[1] = (*c).r[3].wrapping_sub(0x1u32);
                (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                st32(c, ((*c).r[2]) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[2].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[2].wrapping_add(0x8u32)) & !3u32, (*c).r[4]);
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                {
                    let a = (*c).r[3];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                blk = 2;
            }
            2 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                st32(c, ((*c).r[1].wrapping_add(0x2Cu32)) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x9Cu32);
                st32(c, ((*c).r[1]) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA0u32);
                st32(c, ((*c).r[1]) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x4u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA4u32);
                st32(c, ((*c).r[1]) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x5u32;
                {
                    let a = (*c).r[1];
                    let b = 0xA8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[1]) & !3u32, (*c).r[2]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2b28(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A5520u32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A2BA9u32, 0x020A2B35u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a2b3c(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A5520u32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A2BA9u32, 0x020A2B49u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0202BFB5u32, 0x020A2B4Fu32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a2b58(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020A2BA9u32, 0x020A2B65u32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[13]);
                (*c).r[6] = 0x020A4844u32;
                (*c).r[5] = ldr32(c, (*c).r[13]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[4].wrapping_add(0x48u32);
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[6]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BB59u32, 0x020A2B77u32) {
                    return;
                }
                st32(c, ((*c).r[5].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x8u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[7];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x18u32;
                blk = 2;
            }
            2 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[2] = ld8(c, (*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13]);
                st8(c, (*c).r[1], (*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 2;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2ba8(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x1Cu32);
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                st8(c, (*c).r[1], (*c).r[6]);
                st8(c, ((*c).r[1] + 0x1u32), (*c).r[6]);
                st8(c, ((*c).r[1] + 0x2u32), (*c).r[6]);
                st8(c, ((*c).r[1] + 0x3u32), (*c).r[6]);
                st8(c, ((*c).r[1] + 0x4u32), (*c).r[6]);
                st8(c, ((*c).r[1] + 0x5u32), (*c).r[6]);
                st8(c, ((*c).r[1] + 0x6u32), (*c).r[6]);
                st8(c, ((*c).r[1] + 0x7u32), (*c).r[6]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x48u32);
                (*c).r[7] = 0x0u32;
                blk = 2;
            }
            2 => {
                st8(c, (*c).r[4], (*c).r[7]);
                st8(c, ((*c).r[4] + 0x1u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x2u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x3u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x4u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x5u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x6u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x7u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x8u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0x9u32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0xAu32), (*c).r[7]);
                st8(c, ((*c).r[4] + 0xBu32), (*c).r[7]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                if !call_fn(c, 0x0202BF71u32, 0x020A2BF5u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[5].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[6];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2c04(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[4] = 0xCu32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[4] = (*c).r[1].wrapping_mul((*c).r[4]);
                (*c).r[4] = (*c).r[5].wrapping_add((*c).r[4]);
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[3]);
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                if !call_fn(c, 0x020A2C85u32, 0x020A2C1Bu32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[3] = ld32(c, a);
                (*c).r[4] = ld32(c, a.wrapping_add(4));
                (*c).r[5] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2c1c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[6].wrapping_add(0x4u32);
                (*c).r[5] = 0x0u32;
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C85u32, 0x020A2C33u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2DE5u32, 0x020A2C41u32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
                {
                    let a = (*c).r[5];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2c4c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[6].wrapping_add(0x4u32);
                (*c).r[5] = 0x0u32;
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A2C85u32, 0x020A2C63u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
                {
                    let a = (*c).r[5];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2c6c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[2] = 0xCu32;
                (*c).r[2] = (*c).r[1].wrapping_mul((*c).r[2]);
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2c84(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = 0xCu32;
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[4].wrapping_add(0x4u32);
                (*c).r[2] = (*c).r[1].wrapping_mul((*c).r[2]);
                (*c).r[0] = (*c).r[3].wrapping_add((*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let a = (*c).r[3];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                st32(c, ((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_sub(0xDu32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                blk = 1;
            }
            1 => {
                blk = 21;
                continue;
            }
            2 => {
                {
                    let a = (*c).r[5];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA4u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                blk = 4;
                continue;
            }
            3 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x9Cu32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (*c).r[1].wrapping_add(0x020A2CDCu32);
                (*c).r[1] = ldrh(c, (*c).r[1].wrapping_add(0x6u32));
                (*c).r[1] = (*c).r[1] << 16;
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2CE4u32.wrapping_add((*c).r[1]) & !1u32) | 1u32;
                    match x {
                        0x020A2CF1u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020A2D27u32 => {
                            blk = 7;
                            continue;
                        }
                        0x020A2D0Bu32 => {
                            blk = 6;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x54u32));
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x58u32));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x5Cu32));
                if !call_fn(c, 0x0202BAEDu32, 0x020A2CFDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x48u32));
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4Cu32));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x50u32));
                if !call_fn(c, 0x0202BAEDu32, 0x020A2D09u32) {
                    return;
                }
                blk = 7;
                continue;
            }
            6 => {
                (*c).r[1] = 0xCu32;
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[2] = (*c).r[0] << 3;
                (*c).r[0] = 0x020A4848u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add(0x48u32));
                {
                    let b = (*c).r[0] << 2;
                    let cf = ((*c).r[0] >> 30 & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add(0x4Cu32));
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x50u32));
                if !call_fn(c, 0x0202BAEDu32, 0x020A2D27u32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                {
                    let a = (*c).r[5];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0xACu32);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                (*c).r[1] = 0x0u32;
                (*c).r[2] = (*c).r[13].wrapping_add(0x0u32);
                (*c).r[7] = 0x8u32;
                (*c).r[3] = 0x4u32;
                (*c).r[4] = 0x2u32;
                (*c).r[5] = 0x1u32;
                blk = 8;
            }
            8 => {
                (*c).r[6] = ldr32(c, (*c).r[2]);
                {
                    let a = (*c).r[6];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                {
                    let a = (*c).r[6];
                    let b = (*c).r[6];
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[6] = (*c).r[6].wrapping_add(0x020A2D46u32);
                (*c).r[6] = ldrh(c, (*c).r[6].wrapping_add(0x6u32));
                (*c).r[6] = (*c).r[6] << 16;
                {
                    let b = ((*c).r[6] as i32 >> 16) as u32;
                    let cf = ((*c).r[6] >> 15 & 1u32);
                    let r = b;
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2D4Eu32.wrapping_add((*c).r[6]) & !1u32) | 1u32;
                    match x {
                        0x020A2D6Bu32 => {
                            blk = 13;
                            continue;
                        }
                        0x020A2D5Du32 => {
                            blk = 9;
                            continue;
                        }
                        0x020A2D61u32 => {
                            blk = 10;
                            continue;
                        }
                        0x020A2D65u32 => {
                            blk = 11;
                            continue;
                        }
                        0x020A2D69u32 => {
                            blk = 12;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            9 => {
                (*c).r[0] = (*c).r[0] | ((*c).r[5]);
                blk = 13;
                continue;
            }
            10 => {
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                blk = 13;
                continue;
            }
            11 => {
                (*c).r[0] = (*c).r[0] | ((*c).r[3]);
                blk = 13;
                continue;
            }
            12 => {
                (*c).r[0] = (*c).r[0] | ((*c).r[7]);
                blk = 13;
            }
            13 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x4u32);
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 8;
                    continue;
                }
                (*c).r[3] = 0x04001000u32;
                (*c).r[1] = 0xFFFFE0FFu32;
                (*c).r[2] = ldr32(c, (*c).r[3]);
                {
                    let b = (*c).r[0] << 8;
                    let cf = ((*c).r[0] >> 24 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[1] = (*c).r[1] & ((*c).r[2]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[3]) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            14 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0xB0u32);
                (*c).r[2] = ldr32(c, (*c).r[4]);
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x0u32);
                (*c).r[7] = 0x8u32;
                (*c).r[3] = 0x4u32;
                (*c).r[4] = 0x2u32;
                (*c).r[5] = 0x1u32;
                blk = 15;
            }
            15 => {
                (*c).r[6] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[6];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 20;
                    continue;
                }
                {
                    let a = (*c).r[6];
                    let b = (*c).r[6];
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[6] = (*c).r[6].wrapping_add(0x020A2DA0u32);
                (*c).r[6] = ldrh(c, (*c).r[6].wrapping_add(0x6u32));
                (*c).r[6] = (*c).r[6] << 16;
                {
                    let b = ((*c).r[6] as i32 >> 16) as u32;
                    let cf = ((*c).r[6] >> 15 & 1u32);
                    let r = b;
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2DA8u32.wrapping_add((*c).r[6]) & !1u32) | 1u32;
                    match x {
                        0x020A2DAFu32 => {
                            blk = 16;
                            continue;
                        }
                        0x020A2DB3u32 => {
                            blk = 17;
                            continue;
                        }
                        0x020A2DB7u32 => {
                            blk = 18;
                            continue;
                        }
                        0x020A2DBBu32 => {
                            blk = 19;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            16 => {
                (*c).r[2] = (*c).r[2] | ((*c).r[5]);
                blk = 20;
                continue;
            }
            17 => {
                (*c).r[2] = (*c).r[2] | ((*c).r[4]);
                blk = 20;
                continue;
            }
            18 => {
                (*c).r[2] = (*c).r[2] | ((*c).r[3]);
                blk = 20;
                continue;
            }
            19 => {
                (*c).r[2] = (*c).r[2] | ((*c).r[7]);
                blk = 20;
            }
            20 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 15;
                    continue;
                }
                (*c).r[3] = 0x1u32;
                (*c).r[3] = (*c).r[3] << 26;
                (*c).r[1] = ldr32(c, (*c).r[3]);
                (*c).r[0] = 0xFFFFE0FFu32;
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                {
                    let b = (*c).r[2] << 8;
                    let cf = ((*c).r[2] >> 24 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[3]) & !3u32, (*c).r[0]);
                blk = 21;
            }
            21 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2de4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0x1Cu32);
                (*c).r[3] = (*c).r[1] << 3;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[3]));
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[3]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                st32(c, ((*c).r[0].wrapping_add((*c).r[3])) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[3]));
                (*c).r[0] = 0xFFF7u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[0].wrapping_add(0x5u32);
                (*c).r[0] = 0xFFFAu32;
                st32(c, ((*c).r[2].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[2].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                (*c).r[0] = ((*c).r[0] as i32 >> 4) as u32;
                (*c).r[1] = (*c).r[0] << 2;
                (*c).r[0] = 0x0205B1B8u32;
                (*c).r[2] = ((*c).r[2] as i32 >> 4) as u32;
                (*c).r[1] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[2] = (*c).r[2] << 2;
                (*c).r[0] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[2]));
                (*c).r[1] = 0x0u32.wrapping_sub((*c).r[1]);
                (*c).r[1] = (*c).r[1] << 16;
                {
                    let a = 0x0u32;
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0] << 16;
                (*c).r[0] = ((*c).r[0] as i32 >> 16) as u32;
                (*c).r[3] = 0x1FFu32;
                (*c).r[1] = ((*c).r[1] as i32 >> 16) as u32;
                (*c).r[2] = (*c).r[0] << 16;
                {
                    let b = (*c).r[3] << 16;
                    let cf = ((*c).r[3] >> 16 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[1] = (*c).r[1] & ((*c).r[3]);
                (*c).r[0] = (*c).r[0] & ((*c).r[2]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a | b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = 0x04001010u32;
                st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2e50(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0x020A55CCu32;
                (*c).r[3] = 0x0u32;
                st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[3]);
                (*c).r[1] = 0x1u32;
                st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[3]);
                st32(c, ((*c).r[0].wrapping_add(0x10u32)) & !3u32, (*c).r[3]);
                (*c).r[2] = 0x2u32;
                st32(c, ((*c).r[0].wrapping_add(0x14u32)) & !3u32, (*c).r[3]);
                st32(c, ((*c).r[0].wrapping_add(0x18u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[0].wrapping_add(0x3Cu32)) & !3u32, (*c).r[3]);
                st32(c, ((*c).r[0].wrapping_add(0x40u32)) & !3u32, (*c).r[3]);
                st32(c, ((*c).r[0].wrapping_add(0x44u32)) & !3u32, (*c).r[3]);
                st32(c, ((*c).r[0].wrapping_add(0x48u32)) & !3u32, (*c).r[3]);
                st32(c, ((*c).r[0].wrapping_add(0x4Cu32)) & !3u32, (*c).r[3]);
                (*c).r[1] = (*c).r[2].wrapping_sub(0x3u32);
                st32(c, ((*c).r[0].wrapping_add(0x1Cu32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0x24u32)) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                st32(c, ((*c).r[2].wrapping_add(0x28u32)) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x4u32);
                {
                    let a = (*c).r[3];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2e8c(c: *mut Cpu) {
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a2e90(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0202BFB5u32, 0x020A2E99u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a2e9c(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[2]);
    st32(c, ((*c).r[4].wrapping_add(0x3Cu32)) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A30C1u32, 0x020A2EABu32) {
        return;
    }
    (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
    st32(c, ((*c).r[4].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[0] << 2;
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
    st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a2eb8(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[3] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[3].wrapping_sub(0x1u32);
                blk = 1;
            }
            1 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                {
                    let a = (*c).r[4];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[2] = !((*c).r[2]);
                blk = 4;
                continue;
            }
            3 => {
                (*c).r[2] = (*c).r[4] << 2;
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x28u32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[5];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                st32(c, ((*c).r[0].wrapping_add(0x18u32)) & !3u32, (*c).r[4]);
                st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[2]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[0].wrapping_add(0x44u32)) & !3u32, (*c).r[1]);
                blk = 5;
            }
            5 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2ef0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[3] = 0x4u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[3].wrapping_sub(0x5u32);
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[2] = !((*c).r[2]);
                blk = 4;
                continue;
            }
            3 => {
                (*c).r[2] = (*c).r[4] << 2;
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x28u32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[5];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                st32(c, ((*c).r[0].wrapping_add(0x18u32)) & !3u32, (*c).r[4]);
                st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[2]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[0].wrapping_add(0x44u32)) & !3u32, (*c).r[1]);
                blk = 5;
            }
            5 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a2f24(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[3] = 0x0u32;
                (*c).r[3] = !((*c).r[3]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[4].wrapping_add(0x48u32)) & !3u32, (*c).r[2]);
                (*c).r[2] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x4Cu32)) & !3u32, (*c).r[2]);
                {
                    let a = (*c).r[1];
                    let b = 0x30u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (*c).r[1].wrapping_add(0x020A2F42u32);
                (*c).r[1] = ldrh(c, (*c).r[1].wrapping_add(0x6u32));
                (*c).r[1] = (*c).r[1] << 16;
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A2F4Au32.wrapping_add((*c).r[1]) & !1u32) | 1u32;
                    match x {
                        0x020A2FC7u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020A2FB5u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A2FBBu32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A2FC1u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020A2FABu32 => {
                            blk = 1;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x4Cu32)) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020A309Du32, 0x020A2FB3u32) {
                    return;
                }
                blk = 5;
                continue;
            }
            2 => {
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add(0x48u32)) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            3 => {
                st32(c, ((*c).r[4].wrapping_add(0xCu32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[2]);
                blk = 5;
                continue;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[0].wrapping_sub(0x19u32);
                st32(c, ((*c).r[4].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A30C1u32, 0x020A2FCDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
                st32(c, ((*c).r[4].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3019u32, 0x020A2FD7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020A30C1u32, 0x020A2FEDu32) {
                    return;
                }
                blk = 6;
            }
            6 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                (*c).r[0] = (*c).r[0] << 2;
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
                st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x16u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x17u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add(0x14u32)) & !3u32, (*c).r[0]);
                blk = 8;
                continue;
            }
            7 => {
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x14u32)) & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x40u32)) & !3u32, (*c).r[0]);
                blk = 9;
            }
            9 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3010(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3014(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3018(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[3] = 0x0u32;
                (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1Cu32);
                (*c).r[1] = (*c).r[3].wrapping_sub(0x1u32);
                blk = 1;
            }
            1 => {
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                blk = 2;
            }
            2 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3038(c: *mut Cpu) {
    (*c).r[1] = (*c).r[1] << 2;
    {
        let a = (*c).r[0];
        let b = (*c).r[1];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3040(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[2] = 0x0u32;
                (*c).r[2] = !((*c).r[2]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[4] = 0x0u32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                blk = 1;
            }
            1 => {
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x28u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                st32(c, ((*c).r[0].wrapping_add(0x44u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[0].wrapping_add(0x18u32)) & !3u32, (*c).r[4]);
                blk = 2;
            }
            2 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 3;
            }
            3 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3068(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a306c(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3070(c: *mut Cpu) {
    (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
    (*c).r[1] = (*c).r[1] << 2;
    {
        let a = (*c).r[0];
        let b = (*c).r[1];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a307c(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x40u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3080(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x44u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3084(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4Cu32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3088(c: *mut Cpu) {
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, ((*c).r[0].wrapping_add(0x40u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0x44u32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3090(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3094(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3098(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x48u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a309c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                if !call_fn(c, 0x020A3E71u32, 0x020A30A9u32) {
                    return;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020A30AFu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a30c0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[2] = 0x020A487Cu32;
                (*c).r[1] = (*c).r[1] << 5;
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x1Cu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x20u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02011B18u32, 0x020A30D5u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0xEu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                blk = 21;
                continue;
            }
            1 => {
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                blk = 2;
            }
            2 => {
                blk = 27;
                continue;
            }
            3 => {
                {
                    let a = (*c).r[0];
                    let b = 0xDu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 18;
                    continue;
                }
                blk = 27;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x13u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 5;
                    continue;
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                blk = 25;
                continue;
            }
            5 => {
                blk = 27;
                continue;
            }
            6 => {
                {
                    let a = (*c).r[0];
                    let b = 0x3Au32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                blk = 24;
                continue;
            }
            7 => {
                blk = 27;
                continue;
            }
            8 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                if !call_fn(c, 0x020A3E89u32, 0x020A3119u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[5] = 0x0u32;
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 11;
                    continue;
                }
                blk = 9;
            }
            9 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E7Du32, 0x020A3129u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x9u32);
                {
                    let a = (*c).r[5];
                    let b = 0x6u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A3139u32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[6];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 9;
                    continue;
                }
                blk = 11;
            }
            11 => {
                blk = 27;
                continue;
            }
            12 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A32A9u32, 0x020A3147u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[1] = 0x4u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A3155u32) {
                    return;
                }
                blk = 27;
                continue;
            }
            13 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                if !call_fn(c, 0x020A3E71u32, 0x020A315Fu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[1] << 1;
                (*c).r[5] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[6] = 0x0u32;
                blk = 14;
            }
            14 => {
                {
                    let a = (*c).r[5];
                    let b = (*c).r[7];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 15;
                    continue;
                }
                (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x19u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = (*c).r[2];
                    let r = !b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A317Bu32) {
                    return;
                }
                blk = 16;
                continue;
            }
            15 => {
                (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x19u32);
                {
                    let a = (*c).r[2];
                    let b = 0x19u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A318Bu32) {
                    return;
                }
                blk = 16;
            }
            16 => {
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                {
                    let a = (*c).r[6];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 14;
                    continue;
                }
                blk = 17;
            }
            17 => {
                blk = 27;
                continue;
            }
            18 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                if !call_fn(c, 0x020A3E59u32, 0x020A319Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 27;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A31A6u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A31AEu32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A325Bu32 => {
                            blk = 27;
                            continue;
                        }
                        0x020A31D7u32 => {
                            blk = 20;
                            continue;
                        }
                        0x020A31B5u32 => {
                            blk = 19;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            19 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x11u32;
                {
                    let b = 0x12u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A31BFu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x12u32;
                {
                    let b = 0x13u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A31C9u32) {
                    return;
                }
                (*c).r[1] = 0x13u32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x14u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A31D5u32) {
                    return;
                }
                blk = 27;
                continue;
            }
            20 => {
                (*c).r[1] = 0x13u32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x14u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A31E3u32) {
                    return;
                }
                blk = 27;
                continue;
            }
            21 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 23;
                    continue;
                }
                blk = 27;
                continue;
            }
            22 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x31u32;
                {
                    let b = 0x32u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A31FFu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x32u32;
                {
                    let b = 0x33u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A3209u32) {
                    return;
                }
                blk = 27;
                continue;
            }
            23 => {
                (*c).r[1] = 0x31u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A3215u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x32u32;
                {
                    let b = 0x33u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A321Fu32) {
                    return;
                }
                blk = 27;
                continue;
            }
            24 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                if !call_fn(c, 0x020A3E65u32, 0x020A3229u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 27;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x3Cu32;
                {
                    let b = 0x3Bu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A327Du32, 0x020A3237u32) {
                    return;
                }
                (*c).r[1] = 0x3Bu32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A327Du32, 0x020A3243u32) {
                    return;
                }
                blk = 27;
                continue;
            }
            25 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                if !call_fn(c, 0x020A3E8Du32, 0x020A324Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                st32(c, ((*c).r[4].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                blk = 27;
                continue;
            }
            26 => {
                (*c).r[0] = 0x2u32;
                st32(c, ((*c).r[4].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                blk = 27;
            }
            27 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x9u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 28;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x9u32);
                st32(c, ((*c).r[4].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                blk = 28;
            }
            28 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x20u32));
                {
                    let a = (*c).r[0];
                    let b = 0x9u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 29;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = 0x9u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[4].wrapping_add(0x20u32)) & !3u32, (*c).r[0]);
                blk = 29;
            }
            29 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[3] = ld32(c, a);
                (*c).r[4] = ld32(c, a.wrapping_add(4));
                (*c).r[5] = ld32(c, a.wrapping_add(8));
                (*c).r[6] = ld32(c, a.wrapping_add(12));
                (*c).r[7] = ld32(c, a.wrapping_add(16));
                let v = ld32(c, a.wrapping_add(20));
                (*c).r[13] = b0.wrapping_add(24);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a327c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[4] = 0x020A487Cu32;
                (*c).r[3] = (*c).r[3] << 5;
                (*c).r[5] = 0x0u32;
                (*c).r[4] = (*c).r[4].wrapping_add((*c).r[3]);
                blk = 1;
            }
            1 => {
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = (*c).r[5] << 2;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[0].wrapping_add(0x28u32)) & !3u32, (*c).r[2]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            2 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x4u32);
                {
                    let a = (*c).r[5];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a32a8(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x3Cu32));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[7] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3E89u32, 0x020A32B5u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[7].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 3;
                    continue;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x3Cu32));
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E65u32, 0x020A32C5u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[7] = 0x1u32;
                blk = 3;
                continue;
            }
            2 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a32d8(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = 0x020A55F4u32;
    st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D53Du32, 0x020A32E7u32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x14u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D53Du32, 0x020A32EFu32) {
        return;
    }
    (*c).r[1] = 0x0u32;
    st32(c, ((*c).r[4].wrapping_add(0x24u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[4].wrapping_add(0x30u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[1]);
    (*c).r[0] = (*c).r[1].wrapping_sub(0x1u32);
    st32(c, ((*c).r[4].wrapping_add(0x3Cu32)) & !3u32, (*c).r[0]);
    st32(c, ((*c).r[4].wrapping_add(0x40u32)) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x3Au32;
    st32(c, ((*c).r[4].wrapping_add(0x44u32)) & !3u32, (*c).r[0]);
    st32(c, ((*c).r[4].wrapping_add(0x48u32)) & !3u32, (*c).r[1]);
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a330c(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A55F4u32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A36A5u32, 0x020A3319u32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x14u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D559u32, 0x020A3321u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D559u32, 0x020A3327u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3330(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A55F4u32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A36A5u32, 0x020A333Du32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x14u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D559u32, 0x020A3345u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D559u32, 0x020A334Bu32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0202BFB5u32, 0x020A3351u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3358(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(16) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[4]);
        st32(c, a.wrapping_add(8), (*c).r[5]);
        st32(c, a.wrapping_add(12), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(16);
    }
    (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
    {
        let a = (*c).r[1];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020A36A5u32, 0x020A3363u32) {
        return;
    }
    st32(c, ((*c).r[5].wrapping_add(0x48u32)) & !3u32, (*c).r[4]);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[3] = ld32(c, a);
        (*c).r[4] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = ld32(c, a.wrapping_add(8));
        let v = ld32(c, a.wrapping_add(12));
        (*c).r[13] = b0.wrapping_add(16);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3368(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x44u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                st32(c, ((*c).r[5].wrapping_add(0x44u32)) & !3u32, (*c).r[4]);
                if !call_fn(c, 0x020A36A5u32, 0x020A337Bu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x3Au32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x020A5614u32;
                (*c).r[2] = (*c).r[4] << 2;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[5];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D589u32, 0x020A338Fu32) {
                    return;
                }
                st32(c, ((*c).r[5].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = 0x020A5EF0u32;
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D589u32, 0x020A339Bu32) {
                    return;
                }
                st32(c, ((*c).r[5].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[3] = ld32(c, a);
                (*c).r[4] = ld32(c, a.wrapping_add(4));
                (*c).r[5] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a33a8(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[1] = 0x0u32;
    st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[1]);
    (*c).r[2] = 0x2u32;
    st32(c, ((*c).r[4].wrapping_add(0x30u32)) & !3u32, (*c).r[1]);
    {
        let a = (*c).r[0];
        let b = 0x4Cu32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = (*c).r[2] << 8;
        let cf = ((*c).r[2] >> 24 & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    st32(c, ((*c).r[4].wrapping_add(0x34u32)) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x02011B84u32, 0x020A33BFu32) {
        return;
    }
    (*c).r[2] = 0x93u32;
    (*c).r[2] = (*c).r[2] << 2;
    (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
    (*c).r[1] = 0x0u32;
    {
        let a = (*c).r[2];
        let b = 0x4Cu32;
        let r = a.wrapping_sub(b);
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(a >= b);
        (*c).v = ((a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A33CDu32) {
        return;
    }
    (*c).r[0] = 0x44Cu32;
    (*c).r[2] = 0x2u32;
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = 0x0u32;
    {
        let b = (*c).r[2] << 8;
        let cf = ((*c).r[2] >> 24 & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A33DBu32) {
        return;
    }
    (*c).r[0] = 0x64Cu32;
    (*c).r[2] = 0x2u32;
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = 0x0u32;
    {
        let b = (*c).r[2] << 8;
        let cf = ((*c).r[2] >> 24 & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A33E9u32) {
        return;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a33f4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x38u32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = 0x1u32;
                st32(c, ((*c).r[0].wrapping_add(0x38u32)) & !3u32, (*c).r[2]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[0].wrapping_add(0x30u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[0].wrapping_add(0x34u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[0].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
                blk = 1;
            }
            1 => {
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3410(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x38u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020168B4u32, 0x020A342Bu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                blk = 7;
                continue;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = (*c).r[1] << 1;
                (*c).r[2] = ldrh(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4Cu32);
                st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[2] = (*c).r[3].wrapping_add(0x1u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                (*c).r[0] = (*c).r[3] << 1;
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[1] = ldrh(c, (*c).r[0].wrapping_add(0x2u32));
                (*c).r[0] = (*c).r[2] << 1;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4Cu32);
                st16(c, ((*c).r[0]) & !1u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x2u32);
                st32(c, ((*c).r[5].wrapping_add(0x30u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            3 => {
                (*c).r[0] = 0x2u32;
                st32(c, ((*c).r[5].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            4 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                (*c).r[1] = (*c).r[1] << 1;
                (*c).r[2] = ldrh(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4Cu32);
                st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[2] = (*c).r[3].wrapping_add(0x1u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                (*c).r[0] = (*c).r[3] << 1;
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[1] = ldrh(c, (*c).r[0].wrapping_add(0x2u32));
                (*c).r[0] = (*c).r[2] << 1;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4Cu32);
                st16(c, ((*c).r[0]) & !1u32, (*c).r[1]);
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x2u32);
                st32(c, ((*c).r[5].wrapping_add(0x30u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            6 => {
                (*c).r[0] = 0x2u32;
                st32(c, ((*c).r[5].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x38u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x40u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 9;
                    continue;
                }
                (*c).r[6] = ldr32(c, (*c).r[5].wrapping_add(0x28u32));
                (*c).r[4] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020168B4u32, 0x020A34B7u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[0] = (*c).r[4] << 1;
                (*c).r[2] = ldrh(c, (*c).r[6].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = 0x44Cu32;
                st16(c, ((*c).r[1].wrapping_add((*c).r[0])) & !1u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[5].wrapping_add(0x34u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            8 => {
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[5].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            9 => {
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[5].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                blk = 10;
            }
            10 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                (*c).r[5] = ld32(c, a.wrapping_add(4));
                (*c).r[6] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a34dc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x24u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x14u32);
                (*c).r[0] = 0x0u32;
                st16(c, ((*c).r[1]) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0x2u32)) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0x4u32)) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0x6u32)) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0x8u32)) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0xAu32)) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0xCu32)) & !1u32, (*c).r[0]);
                st16(c, ((*c).r[1].wrapping_add(0xEu32)) & !1u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x38u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                blk = 19;
                continue;
            }
            1 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x4Cu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0202BDA5u32, 0x020A350Bu32) {
                    return;
                }
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                blk = 13;
                continue;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[4] = 0x6Eu32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[7] = 0x4Au32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0] << 2;
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[1];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[4] = 0x6Eu32;
                (*c).r[7] = (*c).r[7].wrapping_add(0xDu32);
                blk = 6;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[1];
                    let b = 0xBDu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[13]) & !3u32, (*c).r[1]);
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021FB9u32, 0x020A3547u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 6;
                continue;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021FB9u32, 0x020A3559u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 6;
            }
            6 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x3Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                (*c).r[6] = 0x020A55FCu32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[2] = 0x020A5F14u32;
                (*c).r[3] = ldr32(c, (*c).r[6].wrapping_add((*c).r[3]));
                (*c).r[0] = (*c).r[13].wrapping_add(0x14u32);
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02016790u32, 0x020A3575u32) {
                    return;
                }
                if !call_fn(c, 0x0202BDA5u32, 0x020A3579u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0] << 3;
                (*c).r[0] = 0x020A5080u32;
                (*c).r[3] = 0x020A5080u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x14u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add((*c).r[1]));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021F45u32, 0x020A3595u32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x2u32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 3;
                    continue;
                }
                blk = 13;
                continue;
            }
            8 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[4] = 0x18u32;
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[6] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[6].wrapping_sub(0x1Fu32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                blk = 9;
            }
            9 => {
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[4] = 0x18u32;
                (*c).r[6] = (*c).r[6].wrapping_add(0xDu32);
                blk = 12;
                continue;
            }
            10 => {
                {
                    let a = (*c).r[0];
                    let b = 0xBDu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021FB9u32, 0x020A35CDu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 12;
                continue;
            }
            11 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021FB9u32, 0x020A35DFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 12;
            }
            12 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x2u32);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldrh(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 9;
                    continue;
                }
                blk = 13;
            }
            13 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A372Du32, 0x020A35F5u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x28u32));
                if !call_fn(c, 0x020168B4u32, 0x020A35FFu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[2] = 0x020A5F24u32;
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x40u32));
                (*c).r[0] = (*c).r[13].wrapping_add(0x14u32);
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02016790u32, 0x020A3611u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = 0x020A5020u32;
                {
                    let b = (*c).r[0] << 3;
                    let cf = ((*c).r[0] >> 29 & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x14u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[3] = 0x020A5024u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021F45u32, 0x020A362Du32) {
                    return;
                }
                blk = 14;
            }
            14 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[0] << 3;
                (*c).r[0] = 0x020A5050u32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = 0x020A5054u32;
                (*c).r[6] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = 0x44Cu32;
                (*c).r[7] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = ldrh(c, (*c).r[7]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                blk = 15;
            }
            15 => {
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[4] = 0x6Eu32;
                (*c).r[6] = (*c).r[6].wrapping_add(0xDu32);
                blk = 18;
                continue;
            }
            16 => {
                {
                    let a = (*c).r[0];
                    let b = 0xBDu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021FB9u32, 0x020A365Fu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 18;
                continue;
            }
            17 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x48u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021FB9u32, 0x020A3671u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[0].wrapping_add(0x1u32);
                blk = 18;
            }
            18 => {
                (*c).r[7] = (*c).r[7].wrapping_add(0x2u32);
                (*c).r[0] = ldrh(c, (*c).r[7]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 15;
                    continue;
                }
                blk = 19;
            }
            19 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x24u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a36a4(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D5F5u32, 0x020A36AFu32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x14u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D5F5u32, 0x020A36B7u32) {
        return;
    }
    (*c).r[1] = 0x0u32;
    st32(c, ((*c).r[4].wrapping_add(0x24u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[4].wrapping_add(0x30u32)) & !3u32, (*c).r[1]);
    (*c).r[2] = 0x2u32;
    st32(c, ((*c).r[4].wrapping_add(0x34u32)) & !3u32, (*c).r[1]);
    (*c).r[0] = (*c).r[1].wrapping_sub(0x1u32);
    st32(c, ((*c).r[4].wrapping_add(0x3Cu32)) & !3u32, (*c).r[0]);
    st32(c, ((*c).r[4].wrapping_add(0x40u32)) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x4Cu32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = (*c).r[2] << 8;
        let cf = ((*c).r[2] >> 24 & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A36D5u32) {
        return;
    }
    (*c).r[2] = 0x93u32;
    (*c).r[2] = (*c).r[2] << 2;
    (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
    (*c).r[1] = 0x0u32;
    {
        let a = (*c).r[2];
        let b = 0x4Cu32;
        let r = a.wrapping_sub(b);
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(a >= b);
        (*c).v = ((a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A36E3u32) {
        return;
    }
    (*c).r[0] = 0x44Cu32;
    (*c).r[2] = 0x2u32;
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = 0x0u32;
    {
        let b = (*c).r[2] << 8;
        let cf = ((*c).r[2] >> 24 & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A36F1u32) {
        return;
    }
    (*c).r[0] = 0x64Cu32;
    (*c).r[2] = 0x2u32;
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = 0x0u32;
    {
        let b = (*c).r[2] << 8;
        let cf = ((*c).r[2] >> 24 & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02011B84u32, 0x020A36FFu32) {
        return;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3708(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x38u32));
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            2 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3724(c: *mut Cpu) {
    st32(c, ((*c).r[0].wrapping_add(0x3Cu32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3728(c: *mut Cpu) {
    st32(c, ((*c).r[0].wrapping_add(0x40u32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a372c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x38u32));
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x40u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            2 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3748(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(12) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[4]);
        st32(c, a.wrapping_add(8), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(12);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x4u32);
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = 0x020A5F3Cu32;
    (*c).r[3] = 0x0204C35Du32;
    st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x0204C379u32;
    (*c).r[1] = 0x2u32;
    st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x10u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0201ADB4u32, 0x020A3763u32) {
        return;
    }
    (*c).r[0] = 0x0u32;
    st32(c, ((*c).r[4].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
    st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
    st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(0x4u32);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[3] = ld32(c, a);
        (*c).r[4] = ld32(c, a.wrapping_add(4));
        let v = ld32(c, a.wrapping_add(8));
        (*c).r[13] = b0.wrapping_add(12);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a377c(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A5F3Cu32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A3879u32, 0x020A3789u32) {
        return;
    }
    (*c).r[3] = 0x0204C379u32;
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = 0x2u32;
    {
        let b = 0x10u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0201AEF4u32, 0x020A3795u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a37a0(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A5F3Cu32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A3879u32, 0x020A37ADu32) {
        return;
    }
    (*c).r[3] = 0x0204C379u32;
    {
        let a = (*c).r[4];
        let b = 0x4u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = 0x2u32;
    {
        let b = 0x10u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0201AEF4u32, 0x020A37B9u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0202BFB5u32, 0x020A37BFu32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a37cc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x8u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[3] = 0x020A50B0u32;
                (*c).r[0] = (*c).r[5].wrapping_add(0x4u32);
                (*c).r[2] = 0x0u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C3A9u32, 0x020A37E5u32) {
                    return;
                }
                (*c).r[0] = 0x4u32;
                (*c).r[1] = 0x583Cu32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[3] = 0x020A5190u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x14u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C3A9u32, 0x020A37F9u32) {
                    return;
                }
                (*c).r[4] = 0x0u32;
                (*c).r[6] = 0x1u32;
                (*c).r[7] = (*c).r[4].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3807u32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C295u32, 0x020A380Du32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3815u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3823u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0] << 16;
                (*c).r[4] = ((*c).r[0] as i32 >> 16) as u32;
                {
                    let a = (*c).r[4];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = 0x8u32;
                (*c).r[6] = (*c).r[6].wrapping_add(0x14u32);
                (*c).r[7] = 0x1u32;
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A383Du32) {
                    return;
                }
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C295u32, 0x020A3843u32) {
                    return;
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A384Bu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3859u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0] << 16;
                (*c).r[4] = ((*c).r[0] as i32 >> 16) as u32;
                {
                    let a = (*c).r[4];
                    let b = 0xCu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                st32(c, ((*c).r[5].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3878(c: *mut Cpu) {
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a387c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A388Bu32) {
                    return;
                }
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3897u32) {
                    return;
                }
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A38A3u32) {
                    return;
                }
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x14u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xBu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A38AFu32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                blk = 29;
                continue;
            }
            1 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A38BEu32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A38C6u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A3D0Du32 => {
                            blk = 29;
                            continue;
                        }
                        0x020A38D7u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A397Bu32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A3A21u32 => {
                            blk = 9;
                            continue;
                        }
                        0x020A3A67u32 => {
                            blk = 10;
                            continue;
                        }
                        0x020A3B0Bu32 => {
                            blk = 15;
                            continue;
                        }
                        0x020A3B51u32 => {
                            blk = 16;
                            continue;
                        }
                        0x020A3C1Fu32 => {
                            blk = 23;
                            continue;
                        }
                        0x020A3C35u32 => {
                            blk = 24;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
                (*c).r[2] = 0x3F4CCCCDu32;
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A38E1u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A38E9u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A38F7u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A38FFu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A390Du32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3915u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3923u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A392Bu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3939u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3941u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A394Fu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3957u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3965u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x3u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020A396Fu32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            3 => {
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018668u32, 0x020A3985u32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A398Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3999u32) {
                    return;
                }
                blk = 5;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A39A1u32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A39A9u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02018668u32, 0x020A39B3u32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A39BDu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A39C7u32) {
                    return;
                }
                blk = 7;
                continue;
            }
            6 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A39CFu32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A39D7u32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                if !call_fn(c, 0x02018BB4u32, 0x020A39DBu32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018BB4u32, 0x020A39E3u32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A39F3u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x3DCCCCCDu32;
                if !call_fn(c, 0x020182C0u32, 0x020A39FBu32) {
                    return;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = (*c).r[1] << 30;
                    let cf = ((*c).r[1] >> 2 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02018668u32, 0x020A3A05u32) {
                    return;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                blk = 29;
                continue;
            }
            8 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[2] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3A19u32) {
                    return;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            9 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
                (*c).r[2] = 0x3F4CCCCDu32;
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A3A2Bu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3A33u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3A43u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3A4Bu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3A5Bu32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            10 => {
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018668u32, 0x020A3A71u32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3A7Bu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3A85u32) {
                    return;
                }
                blk = 12;
                continue;
            }
            11 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3A8Du32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A3A95u32) {
                    return;
                }
                blk = 12;
            }
            12 => {
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02018668u32, 0x020A3A9Fu32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3AA9u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3AB3u32) {
                    return;
                }
                blk = 14;
                continue;
            }
            13 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3ABBu32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A3AC3u32) {
                    return;
                }
                blk = 14;
            }
            14 => {
                if !call_fn(c, 0x02018BB4u32, 0x020A3AC7u32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018BB4u32, 0x020A3ACFu32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3ADFu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x3DCCCCCDu32;
                if !call_fn(c, 0x020182C0u32, 0x020A3AE7u32) {
                    return;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = (*c).r[1] << 30;
                    let cf = ((*c).r[1] >> 2 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02018668u32, 0x020A3AF1u32) {
                    return;
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[2] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3B03u32) {
                    return;
                }
                {
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            15 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
                (*c).r[2] = 0x3F4CCCCDu32;
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A3B15u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3B1Du32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3B2Du32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3B35u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3B45u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                {
                    let b = 0x6u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            16 => {
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018668u32, 0x020A3B5Bu32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 17;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3B65u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3B6Fu32) {
                    return;
                }
                blk = 18;
                continue;
            }
            17 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3B77u32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A3B7Fu32) {
                    return;
                }
                blk = 18;
            }
            18 => {
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02018668u32, 0x020A3B89u32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3B93u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3B9Du32) {
                    return;
                }
                blk = 20;
                continue;
            }
            19 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3BA5u32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A3BADu32) {
                    return;
                }
                blk = 20;
            }
            20 => {
                if !call_fn(c, 0x02018BB4u32, 0x020A3BB1u32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018BB4u32, 0x020A3BB9u32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[7].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3BC5u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x3DCCCCCDu32;
                if !call_fn(c, 0x020182C0u32, 0x020A3BCDu32) {
                    return;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = (*c).r[1] << 30;
                    let cf = ((*c).r[1] >> 2 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02018668u32, 0x020A3BD7u32) {
                    return;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 22;
                    continue;
                }
                blk = 21;
            }
            21 => {
                blk = 29;
                continue;
            }
            22 => {
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3BE3u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3BF3u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3BFBu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3C0Bu32) {
                    return;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[7].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3C17u32) {
                    return;
                }
                {
                    let b = 0x7u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            23 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
                (*c).r[2] = 0x3EDA740Eu32;
                {
                    let b = 0x9u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A3EBDu32, 0x020A3C29u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                {
                    let b = 0x8u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            24 => {
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018668u32, 0x020A3C3Fu32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 25;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3C49u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3C53u32) {
                    return;
                }
                blk = 26;
                continue;
            }
            25 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3C6Bu32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A3C73u32) {
                    return;
                }
                blk = 26;
            }
            26 => {
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02018668u32, 0x020A3C7Du32) {
                    return;
                }
                (*c).r[0] = 0x45800000u32;
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 27;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3C87u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x3Fu32;
                {
                    let b = (*c).r[0] << 24;
                    let cf = ((*c).r[0] >> 8 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A3C91u32) {
                    return;
                }
                blk = 28;
                continue;
            }
            27 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018C30u32, 0x020A3C99u32) {
                    return;
                }
                (*c).r[1] = 0x3Fu32;
                {
                    let b = (*c).r[1] << 24;
                    let cf = ((*c).r[1] >> 8 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A3CA1u32) {
                    return;
                }
                blk = 28;
            }
            28 => {
                if !call_fn(c, 0x02018BB4u32, 0x020A3CA5u32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02018BB4u32, 0x020A3CADu32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[6].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3CB9u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[1] = 0x3D23D70Au32;
                if !call_fn(c, 0x020182C0u32, 0x020A3CC1u32) {
                    return;
                }
                (*c).r[1] = 0xFFu32;
                {
                    let b = (*c).r[1] << 22;
                    let cf = ((*c).r[1] >> 10 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, ((*c).r[4].wrapping_add(0x2Cu32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02018668u32, 0x020A3CCBu32) {
                    return;
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 29;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x6u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3CD5u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3CE5u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x7u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3CEDu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[2] << 12;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3CFDu32) {
                    return;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[6].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D641u32, 0x020A3D09u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                blk = 29;
            }
            29 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3d18(c: *mut Cpu) {
    (*c).r[1] = 0x1u32;
    st32(c, ((*c).r[0].wrapping_add(0x28u32)) & !3u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, ((*c).r[0].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3d24(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            1 => {
                (*c).r[5] = 0x0u32;
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x4u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3D3Fu32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C295u32, 0x020A3D45u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0] << 16;
                (*c).r[5] = ((*c).r[0] as i32 >> 16) as u32;
                {
                    let a = (*c).r[5];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            3 => {
                (*c).r[5] = 0x8u32;
                (*c).r[4] = (*c).r[4].wrapping_add(0x14u32);
                blk = 4;
            }
            4 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A3D5Du32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C295u32, 0x020A3D63u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0] << 16;
                (*c).r[5] = ((*c).r[0] as i32 >> 16) as u32;
                {
                    let a = (*c).r[5];
                    let b = 0xCu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 4;
                    continue;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3d70(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3d80(c: *mut Cpu) {
    (*c).r[1] = 0x020A600Cu32;
    st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0x10u32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3d94(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A600Cu32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A3E01u32, 0x020A3DA1u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3da8(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020A600Cu32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
    if !call_fn(c, 0x020A3E01u32, 0x020A3DB5u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0202BFB5u32, 0x020A3DBBu32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3dc4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A3E01u32, 0x020A3DCFu32) {
                    return;
                }
                st32(c, ((*c).r[5].wrapping_add(0x4u32)) & !3u32, (*c).r[4]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x14u32;
                {
                    let r = (*c).r[4].wrapping_mul((*c).r[0]);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BFADu32, 0x020A3DDDu32) {
                    return;
                }
                (*c).r[3] = 0x0u32;
                st32(c, ((*c).r[5].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[6] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[3].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x10u32));
                (*c).r[2] = (*c).r[1].wrapping_add((*c).r[6]);
                (*c).r[1] = 0x14u32;
                blk = 2;
            }
            2 => {
                st8(c, (*c).r[2], (*c).r[0]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 2;
                    continue;
                }
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x14u32);
                {
                    let a = (*c).r[3];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 3;
            }
            3 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                (*c).r[5] = ld32(c, a.wrapping_add(4));
                (*c).r[6] = ld32(c, a.wrapping_add(8));
                let v = ld32(c, a.wrapping_add(12));
                (*c).r[13] = b0.wrapping_add(16);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3e00(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                if !call_fn(c, 0x0202BFC1u32, 0x020A3E0Fu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3e14(c: *mut Cpu) {
    (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    {
        let r = (*c).r[1].wrapping_mul((*c).r[0]);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, ((*c).r[3].wrapping_add((*c).r[0])) & !3u32, (*c).r[2]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e20(c: *mut Cpu) {
    (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[3];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[2]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e2c(c: *mut Cpu) {
    (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[3];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[2]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e38(c: *mut Cpu) {
    (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[3];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[0].wrapping_add(0x10u32)) & !3u32, (*c).r[2]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e44(c: *mut Cpu) {
    st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e48(c: *mut Cpu) {
    st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e4c(c: *mut Cpu) {
    (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[3];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[2]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e58(c: *mut Cpu) {
    (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e64(c: *mut Cpu) {
    (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    {
        let r = (*c).r[1].wrapping_mul((*c).r[0]);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e70(c: *mut Cpu) {
    (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e7c(c: *mut Cpu) {
    (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e88(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e8c(c: *mut Cpu) {
    (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
    (*c).r[0] = 0x14u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3e98(c: *mut Cpu) {
    (*c).r[1] = 0x020A601Cu32;
    st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, ((*c).r[0].wrapping_add(0x4u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0xCu32)) & !3u32, (*c).r[1]);
    st32(c, ((*c).r[0].wrapping_add(0x10u32)) & !3u32, (*c).r[1]);
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3eac(c: *mut Cpu) {
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a3eb0(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0202BFB5u32, 0x020A3EB9u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a3ebc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[4].wrapping_add(0xCu32)) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x10u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x4u32;
                (*c).r[1] = (*c).r[1] & ((*c).r[3]);
                (*c).r[1] = !((*c).r[1]);
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = 0x8u32;
                (*c).r[0] = (*c).r[0] & ((*c).r[3]);
                (*c).r[0] = !((*c).r[0]);
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                blk = 4;
                continue;
            }
            2 => {
                (*c).r[1] = 0x10u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0x4u32;
                (*c).r[1] = (*c).r[1] & ((*c).r[3]);
                (*c).r[1] = !((*c).r[1]);
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = 0x8u32;
                (*c).r[0] = (*c).r[0] & ((*c).r[3]);
                (*c).r[0] = !((*c).r[0]);
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x4u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xC1800000u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x4u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A3F2Bu32) {
                    return;
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A3F2Fu32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A3F3Du32) {
                    return;
                }
                if !call_fn(c, 0x0202C611u32, 0x020A3F41u32) {
                    return;
                }
                blk = 6;
            }
            6 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3f48(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A3F58u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A3F60u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A3FC5u32 => {
                            blk = 6;
                            continue;
                        }
                        0x020A3F6Bu32 => {
                            blk = 1;
                            continue;
                        }
                        0x020A3F75u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A3F9Fu32 => {
                            blk = 4;
                            continue;
                        }
                        0x020A3FA9u32 => {
                            blk = 5;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                (*c).r[0] = 0x2u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                if !call_fn(c, 0x02018E1Cu32, 0x020A3F7Du32) {
                    return;
                }
                (*c).r[1] = 0xC1800000u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x020186C4u32, 0x020A3F85u32) {
                    return;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[0] = 0xC1800000u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x2u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x4u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            3 => {
                (*c).r[0] = 0x3u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            4 => {
                (*c).r[0] = 0x5u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xC1800000u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                if !call_fn(c, 0x020182C0u32, 0x020A3FB1u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0201860Cu32, 0x020A3FB9u32) {
                    return;
                }
                if (*c).c == 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[4].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x6u32;
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                blk = 7;
                continue;
            }
            6 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            7 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x4u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A3FD5u32) {
                    return;
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A3FD9u32) {
                    return;
                }
                blk = 8;
            }
            8 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A3FE7u32) {
                    return;
                }
                if !call_fn(c, 0x0202C611u32, 0x020A3FEBu32) {
                    return;
                }
                blk = 9;
            }
            9 => {
                let b0 = (*c).r[13];
                let a = b0 & !3u32;
                (*c).r[4] = ld32(c, a);
                let v = ld32(c, a.wrapping_add(4));
                (*c).r[13] = b0.wrapping_add(8);
                (*c).pc = arm_iw(v);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a3ff0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[3] = 0x0u32;
                {
                    let a = (*c).r[0];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[2] = arm_lsl((*c).r[2], ((*c).r[0] & 0xFFu32));
                (*c).r[0] = 0x49u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            2 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4014(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            1 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    (*c).pc = arm_iw((*c).r[14]);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4024(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x3Cu32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02020D51u32, 0x020A402Fu32) {
                    return;
                }
                {
                    let b = (*c).r[6] << 8;
                    let cf = ((*c).r[6] >> 24 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0x3Cu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020A4037u32) {
                    return;
                }
                st32(c, ((*c).r[13].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xC0u32;
                (*c).r[0] = (*c).r[6].wrapping_mul((*c).r[0]);
                {
                    let b = 0x3Cu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020A4043u32) {
                    return;
                }
                st32(c, ((*c).r[13].wrapping_add(0x34u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[1] = (*c).r[1] << 8;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                st32(c, ((*c).r[13].wrapping_add(0x38u32)) & !3u32, (*c).r[1]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                {
                    let a = (*c).r[0];
                    let b = 0xC0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0xC0u32;
                st32(c, ((*c).r[13].wrapping_add(0x34u32)) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[5] = 0x020A6024u32;
                (*c).r[4] = 0x0u32;
                (*c).r[7] = 0x3Cu32;
                blk = 3;
            }
            3 => {
                (*c).r[1] = ldrh(c, (*c).r[5]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[7].wrapping_mul((*c).r[0]);
                {
                    let b = 0xF0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020A406Du32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x020A6026u32;
                (*c).r[1] = (*c).r[4] << 2;
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, ((*c).r[13].wrapping_add(0x30u32)) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            4 => {
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x14u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 3;
                    continue;
                }
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[6];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[0] = (*c).r[0] << 8;
                st32(c, ((*c).r[13].wrapping_add(0x30u32)) & !3u32, (*c).r[0]);
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x10u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[2] = 0x1Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[13].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                st32(c, ((*c).r[13].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x3Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x28u32)) & !3u32, (*c).r[2]);
                (*c).r[1] = 0x14u32;
                (*c).r[3] = (*c).r[3] << 16;
                st32(c, ((*c).r[13].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = 0x6Cu32;
                {
                    let b = ((*c).r[3] as i32 >> 16) as u32;
                    let cf = ((*c).r[3] >> 15 & 1u32);
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02020E59u32, 0x020A40BDu32) {
                    return;
                }
                (*c).r[0] = 0x3u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x1Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                (*c).r[3] = (*c).r[3] << 16;
                st32(c, ((*c).r[13].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x3Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x14u32;
                st32(c, ((*c).r[13].wrapping_add(0x28u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = 0x7Eu32;
                {
                    let b = ((*c).r[3] as i32 >> 16) as u32;
                    let cf = ((*c).r[3] >> 15 & 1u32);
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02020E59u32, 0x020A40EDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                (*c).r[2] = 0x1Fu32;
                (*c).r[0] = (*c).r[0] << 16;
                (*c).r[0] = ((*c).r[0] as i32 >> 16) as u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[2]);
                st32(c, ((*c).r[13].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x3Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[2] << 10;
                st32(c, ((*c).r[13].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x28u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x32u32;
                st32(c, ((*c).r[13].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0xE8u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02020E59u32, 0x020A411Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                (*c).r[3] = 0x3u32;
                (*c).r[1] = (*c).r[0] << 1;
                (*c).r[1] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = ((*c).r[1] as i32 >> 1) as u32;
                (*c).r[0] = (*c).r[0] >> 30;
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[0] << 14;
                (*c).r[0] = ((*c).r[0] as i32 >> 16) as u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x1Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x3Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x5u32;
                st32(c, ((*c).r[13].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[1] << 12;
                st32(c, ((*c).r[13].wrapping_add(0x28u32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x32u32;
                st32(c, ((*c).r[13].wrapping_add(0x2Cu32)) & !3u32, (*c).r[1]);
                (*c).r[1] = 0xF6u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02020E59u32, 0x020A415Du32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x3Cu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x3Cu32);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            7 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x3Cu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4174(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x4u32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A417Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x44u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BFA5u32, 0x020A4187u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x0204C379u32;
                (*c).r[3] = 0x0204C35Du32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x10u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201ADB4u32, 0x020A419Du32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                st32(c, ((*c).r[6]) & !3u32, (*c).r[4]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5]);
                st32(c, ((*c).r[4].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, ((*c).r[4].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                st32(c, ((*c).r[4].wrapping_add(0x30u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xC1800000u32;
                st32(c, ((*c).r[4].wrapping_add(0x34u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[4].wrapping_add(0x3Cu32)) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x020A41FDu32;
                st32(c, ((*c).r[4].wrapping_add(0x40u32)) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x0202C8E9u32, 0x020A41BFu32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x4u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a41d4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A41DBu32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[3] = 0x0204C379u32;
                {
                    let a = (*c).r[0];
                    let b = 0x10u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201AEF4u32, 0x020A41EFu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BFB5u32, 0x020A41F5u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a41fc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(8) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(8);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A4203u32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A4210u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A4218u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A421Fu32 => {
                            blk = 1;
                            continue;
                        }
                        0x020A4229u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A4233u32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A423Du32 => {
                            blk = 4;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4249u32, 0x020A4225u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A42B5u32, 0x020A422Fu32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            3 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4335u32, 0x020A4239u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            4 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020A4243u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4248(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(16) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[4]);
        st32(c, a.wrapping_add(8), (*c).r[5]);
        st32(c, a.wrapping_add(12), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(16);
    }
    if !call_fn(c, 0x020A4339u32, 0x020A424Fu32) {
        return;
    }
    (*c).r[1] = 0x1u32;
    (*c).r[1] = (*c).r[1] << 26;
    (*c).r[0] = ldr32(c, (*c).r[1]);
    (*c).r[2] = 0xFFFFE0FFu32;
    (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = 0x11u32;
    (*c).r[3] = (*c).r[3] & ((*c).r[2]);
    (*c).r[0] = (*c).r[0] << 8;
    (*c).r[0] = (*c).r[0] | ((*c).r[3]);
    (*c).r[3] = 0x04001000u32;
    st32(c, ((*c).r[1]) & !3u32, (*c).r[0]);
    (*c).r[0] = ldr32(c, (*c).r[3]);
    (*c).r[0] = (*c).r[0] & ((*c).r[2]);
    st32(c, ((*c).r[3]) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
    (*c).r[2] = ldrh(c, (*c).r[0]);
    (*c).r[3] = 0x3u32;
    (*c).r[2] = (*c).r[2] & !((*c).r[3]);
    st16(c, ((*c).r[0]) & !1u32, (*c).r[2]);
    (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0xAu32);
    (*c).r[4] = ldrh(c, (*c).r[2]);
    (*c).r[0] = 0x1u32;
    (*c).r[4] = (*c).r[4] & !((*c).r[3]);
    (*c).r[4] = (*c).r[4] | ((*c).r[0]);
    st16(c, ((*c).r[2]) & !1u32, (*c).r[4]);
    (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
    (*c).r[5] = ldrh(c, (*c).r[4]);
    (*c).r[2] = 0x2u32;
    (*c).r[1] = (*c).r[1].wrapping_add(0xEu32);
    (*c).r[5] = (*c).r[5] & !((*c).r[3]);
    (*c).r[2] = (*c).r[2] | ((*c).r[5]);
    st16(c, ((*c).r[4]) & !1u32, (*c).r[2]);
    (*c).r[4] = ldrh(c, (*c).r[1]);
    (*c).r[2] = 0x3u32;
    (*c).r[4] = (*c).r[4] & !((*c).r[3]);
    (*c).r[2] = (*c).r[2] | ((*c).r[4]);
    st16(c, ((*c).r[1]) & !1u32, (*c).r[2]);
    (*c).r[1] = 0x0u32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x02003488u32, 0x020A42A7u32) {
        return;
    }
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[3] = ld32(c, a);
        (*c).r[4] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = ld32(c, a.wrapping_add(8));
        let v = ld32(c, a.wrapping_add(12));
        (*c).r[13] = b0.wrapping_add(16);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a42b4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x30u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x3Cu32));
                (*c).r[4] = 0x1u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                if !call_fn(c, 0x020A43B5u32, 0x020A42C7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[5].wrapping_add(0x3Cu32)) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                if !call_fn(c, 0x02020D51u32, 0x020A42D3u32) {
                    return;
                }
                (*c).r[0] = 0xC0u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x8u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0xCu32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x10u32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x1Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x14u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x18u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x1Cu32)) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x3Fu32;
                st32(c, ((*c).r[13].wrapping_add(0x20u32)) & !3u32, (*c).r[1]);
                st32(c, ((*c).r[13].wrapping_add(0x24u32)) & !3u32, (*c).r[0]);
                st32(c, ((*c).r[13].wrapping_add(0x28u32)) & !3u32, (*c).r[0]);
                (*c).r[3] = 0xC8u32;
                st32(c, ((*c).r[13].wrapping_add(0x2Cu32)) & !3u32, (*c).r[3]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[3];
                    let b = 0x38u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02020E59u32, 0x020A42FFu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
                if !call_fn(c, 0x020A4025u32, 0x020A4305u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                st32(c, ((*c).r[5].wrapping_add(0x40u32)) & !3u32, (*c).r[0]);
                blk = 3;
                continue;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, ((*c).r[5].wrapping_add(0x34u32)) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x40u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A43EDu32, 0x020A4321u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020A432Bu32) {
                    return;
                }
                (*c).r[4] = 0x2u32;
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x30u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4334(c: *mut Cpu) {
    {
        let b = 0x3u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a4338(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(24) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[6]);
                    st32(c, a.wrapping_add(16), (*c).r[7]);
                    st32(c, a.wrapping_add(20), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(24);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                st32(c, ((*c).r[13].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x13u32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[3] = 0x020A5200u32;
                {
                    let a = (*c).r[0];
                    let b = 0x10u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C3A9u32, 0x020A4353u32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[5] = 0x0u32;
                (*c).r[4] = (*c).r[4].wrapping_add(0x10u32);
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[7] = 0x3u32;
                blk = 1;
            }
            1 => {
                (*c).r[1] = (*c).r[5] << 16;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A4367u32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C295u32, 0x020A436Du32) {
                    return;
                }
                (*c).r[1] = (*c).r[5] << 16;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A4377u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D561u32, 0x020A4383u32) {
                    return;
                }
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                {
                    let a = (*c).r[5];
                    let b = 0x13u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x30u32));
                {
                    let a = (*c).r[0];
                    let b = 0x10u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (*c).r[1] << 16;
                {
                    let b = ((*c).r[1] as i32 >> 16) as u32;
                    let cf = ((*c).r[1] >> 15 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0204C505u32, 0x020A4399u32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020A439Fu32) {
                    return;
                }
                (*c).r[0] = 0x04000050u32;
                (*c).r[1] = 0x10u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02004B4Cu32, 0x020A43A9u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    let v = ld32(c, a.wrapping_add(20));
                    (*c).r[13] = b0.wrapping_add(24);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a43b4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0xFEu32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[5] = 0x0u32;
                {
                    let b = (*c).r[1] << 22;
                    let cf = ((*c).r[1] >> 10 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020182C0u32, 0x020A43C5u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0201860Cu32, 0x020A43CDu32) {
                    return;
                }
                if (*c).c == 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A43DBu32) {
                    return;
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A43DFu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A43E5u32) {
                    return;
                }
                if !call_fn(c, 0x0202C611u32, 0x020A43E9u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a43ec(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0xFEu32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                {
                    let b = (*c).r[1] << 22;
                    let cf = ((*c).r[1] >> 10 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A43FDu32) {
                    return;
                }
                (*c).r[1] = 0xC1800000u32;
                st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x020186C4u32, 0x020A4405u32) {
                    return;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0xC1800000u32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[4].wrapping_add(0x38u32)) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A4413u32) {
                    return;
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A4417u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                if !call_fn(c, 0x02018BB4u32, 0x020A441Du32) {
                    return;
                }
                if !call_fn(c, 0x0202C611u32, 0x020A4421u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4428(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A442Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0xB0C0u32;
                if !call_fn(c, 0x0202BFA5u32, 0x020A4437u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x0204C379u32;
                (*c).r[3] = 0x0204C35Du32;
                st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201ADB4u32, 0x020A444Du32) {
                    return;
                }
                (*c).r[0] = 0xB0A0u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204BE95u32, 0x020A4455u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                st32(c, ((*c).r[4]) & !3u32, (*c).r[5]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[5]) & !3u32, (*c).r[0]);
                (*c).r[1] = 0xC1800000u32;
                (*c).r[0] = 0xB0BCu32;
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020225F9u32, 0x020A4465u32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204F53Du32, 0x020A446Bu32) {
                    return;
                }
                if !call_fn(c, 0x02003440u32, 0x020A446Fu32) {
                    return;
                }
                (*c).r[2] = 0x04001000u32;
                (*c).r[0] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[2]);
                {
                    let b = (*c).r[0] << 16;
                    let cf = ((*c).r[0] >> 16 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xFu32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A4483u32) {
                    return;
                }
                (*c).r[0] = 0xFu32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202C611u32, 0x020A448Bu32) {
                    return;
                }
                (*c).r[0] = 0x020A4515u32;
                if !call_fn(c, 0x0202C8E9u32, 0x020A4491u32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a44b4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A44BBu32) {
                    return;
                }
                (*c).r[6] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x0202CA8Du32, 0x020A44C1u32) {
                    return;
                }
                (*c).r[4] = 0x0u32;
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                if !call_fn(c, 0x0202BF71u32, 0x020A44CBu32) {
                    return;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x28u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D425u32, 0x020A44DBu32) {
                    return;
                }
                (*c).r[0] = 0x5864u32;
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D425u32, 0x020A44E3u32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0xB0A0u32;
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204BEBDu32, 0x020A44EFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[3] = 0x0204C379u32;
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201AEF4u32, 0x020A44FDu32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BFB5u32, 0x020A4503u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4514(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA39u32, 0x020A451Du32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020A452Au32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = (*c).r[0] << 16;
                {
                    let b = ((*c).r[0] as i32 >> 16) as u32;
                    let cf = ((*c).r[0] >> 15 & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020A4532u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020A453Du32 => {
                            blk = 1;
                            continue;
                        }
                        0x020A4547u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020A4573u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020A4551u32 => {
                            blk = 3;
                            continue;
                        }
                        0x020A455Bu32 => {
                            blk = 4;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A45B1u32, 0x020A4543u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A45EDu32, 0x020A454Du32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            3 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4641u32, 0x020A4557u32) {
                    return;
                }
                st32(c, ((*c).r[4]) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
            }
            4 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A46A1u32, 0x020A4561u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0x7u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201C5B1u32, 0x020A456Du32) {
                    return;
                }
                if !call_fn(c, 0x0202C909u32, 0x020A4571u32) {
                    return;
                }
                (*c).r[5] = 0x0u32;
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0xB0A0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204BECDu32, 0x020A457Bu32) {
                    return;
                }
                (*c).r[1] = 0xB0A0u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C461u32, 0x020A4587u32) {
                    return;
                }
                (*c).r[1] = 0xB0A0u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C461u32, 0x020A4593u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x28u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D489u32, 0x020A459Bu32) {
                    return;
                }
                (*c).r[0] = 0x5864u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201D489u32, 0x020A45A3u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a45b0(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020A4725u32, 0x020A45B9u32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020A46EDu32, 0x020A45BFu32) {
        return;
    }
    if !call_fn(c, 0x0202CA61u32, 0x020A45C3u32) {
        return;
    }
    (*c).r[2] = 0x1u32;
    (*c).r[2] = (*c).r[2] << 26;
    (*c).r[0] = ldr32(c, (*c).r[2]);
    (*c).r[1] = 0xFFFFE0FFu32;
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[3] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[3] = (*c).r[3] & ((*c).r[1]);
    (*c).r[0] = (*c).r[2] >> 16;
    (*c).r[0] = (*c).r[0] | ((*c).r[3]);
    st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
    (*c).r[2] = 0x04001000u32;
    (*c).r[0] = ldr32(c, (*c).r[2]);
    (*c).r[1] = (*c).r[1] & ((*c).r[0]);
    {
        let b = (*c).r[2] >> 14;
        let cf = ((*c).r[2] >> 13 & 1u32);
        let r = b;
        (*c).r[0] = r;
        (*c).c = cf;
    }
    (*c).r[0] = (*c).r[0] | ((*c).r[1]);
    st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

unsafe extern "C" fn fn_020a45ec(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A4659u32, 0x020A45F7u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4645u32, 0x020A45FDu32) {
                    return;
                }
                (*c).r[2] = 0x020A6380u32;
                (*c).r[1] = 0xB0A8u32;
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_sub(0x4u32);
                (*c).r[0] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x30u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xD0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_sub(0x2u32);
                (*c).r[0] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x50u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x70u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, ((*c).r[2]) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x020A6380u32;
                (*c).r[1] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                st32(c, ((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[4] = 0x4u32;
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4640(c: *mut Cpu) {
    {
        let b = 0x5u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    {
        (*c).pc = arm_iw((*c).r[14]);
        return;
    }
}

unsafe extern "C" fn fn_020a4644(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0x0206CA72u32;
                (*c).r[0] = 0x0u32;
                (*c).r[2] = ldrh(c, (*c).r[1]);
                (*c).r[1] = 0x8u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                blk = 1;
            }
            1 => {
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4658(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0xB0BCu32;
                (*c).r[1] = 0xFEu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = (*c).r[1] << 22;
                    let cf = ((*c).r[1] >> 10 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020182C0u32, 0x020A466Bu32) {
                    return;
                }
                (*c).r[1] = 0xB0BCu32;
                st32(c, ((*c).r[5].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201860Cu32, 0x020A4677u32) {
                    return;
                }
                if (*c).c == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0xB0BCu32;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0xB0BCu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02018BB4u32, 0x020A4689u32) {
                    return;
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A468Du32) {
                    return;
                }
                (*c).r[0] = 0xB0BCu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02018BB4u32, 0x020A4695u32) {
                    return;
                }
                if !call_fn(c, 0x0202C611u32, 0x020A4699u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a46a0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[5]);
                    st32(c, a.wrapping_add(12), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0xB0BCu32;
                (*c).r[1] = 0xFEu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = (*c).r[1] << 22;
                    let cf = ((*c).r[1] >> 10 & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02018E1Cu32, 0x020A46B3u32) {
                    return;
                }
                (*c).r[1] = 0xB0BCu32;
                st32(c, ((*c).r[5].wrapping_add((*c).r[1])) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[1] = 0xC1800000u32;
                if !call_fn(c, 0x020186C4u32, 0x020A46BFu32) {
                    return;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0xC1800000u32;
                (*c).r[0] = 0xB0BCu32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, ((*c).r[5].wrapping_add((*c).r[0])) & !3u32, (*c).r[1]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0xB0BCu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02018BB4u32, 0x020A46D1u32) {
                    return;
                }
                if !call_fn(c, 0x0202C5F9u32, 0x020A46D5u32) {
                    return;
                }
                (*c).r[0] = 0xB0BCu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02018BB4u32, 0x020A46DDu32) {
                    return;
                }
                if !call_fn(c, 0x0202C611u32, 0x020A46E1u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    let v = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a46ec(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(20) & !3u32;
                    st32(c, a, (*c).r[4]);
                    st32(c, a.wrapping_add(4), (*c).r[5]);
                    st32(c, a.wrapping_add(8), (*c).r[6]);
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    st32(c, a.wrapping_add(16), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(20);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
                (*c).r[4] = 0x020A62E8u32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[7] = 0x0u32;
                (*c).r[6] = (*c).r[13].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BB59u32, 0x020A4701u32) {
                    return;
                }
                st32(c, ((*c).r[5].wrapping_add(0x4u32)) & !3u32, (*c).r[0]);
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x4u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0xCu32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[7];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BAEDu32, 0x020A471Bu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}

unsafe extern "C" fn fn_020a4724(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(12) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[5]);
        st32(c, a.wrapping_add(8), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(12);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x24u32);
    (*c).r[5] = 0x020A5414u32;
    (*c).r[3] = (*c).r[13].wrapping_add(0x4u32);
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[5];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[5] = b0.wrapping_add(8);
    }
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[3] = b0.wrapping_add(8);
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[0].wrapping_add(0x28u32);
    {
        let a = (*c).r[2];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0201D3C5u32, 0x020A474Bu32) {
        return;
    }
    (*c).r[0] = 0x5864u32;
    (*c).r[1] = (*c).r[13].wrapping_add(0x14u32);
    {
        let a = (*c).r[4];
        let b = (*c).r[0];
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0201D3C5u32, 0x020A4755u32) {
        return;
    }
    (*c).r[0] = 0x1u32;
    (*c).r[1] = 0x5864u32;
    st32(c, ((*c).r[13]) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[3] = 0x020A62F4u32;
    (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
    {
        let a = (*c).r[4];
        let b = (*c).r[1];
        let r = a.wrapping_add(b);
        (*c).r[1] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C3A9u32, 0x020A4769u32) {
        return;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(0x24u32);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[4] = ld32(c, a);
        (*c).r[5] = ld32(c, a.wrapping_add(4));
        let v = ld32(c, a.wrapping_add(8));
        (*c).r[13] = b0.wrapping_add(12);
        (*c).pc = arm_iw(v);
        return;
    }
}

pub const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("ov3_020a0520", 0x020A0521, fn_020a0520),
    ("ov3_020a0660", 0x020A0661, fn_020a0660),
    ("ov3_020a096c", 0x020A096D, fn_020a096c),
    ("ov3_020a0c14", 0x020A0C15, fn_020a0c14),
    ("ov3_020a0d30", 0x020A0D31, fn_020a0d30),
    ("ov3_020a0f44", 0x020A0F45, fn_020a0f44),
    ("ov3_020a0f90", 0x020A0F91, fn_020a0f90),
    ("ov3_020a10b0", 0x020A10B1, fn_020a10b0),
    ("ov3_020a1160", 0x020A1161, fn_020a1160),
    ("ov3_020a12c4", 0x020A12C5, fn_020a12c4),
    ("ov3_020a1680", 0x020A1681, fn_020a1680),
    ("ov3_020a1980", 0x020A1981, fn_020a1980),
    ("ov3_020a19a0", 0x020A19A1, fn_020a19a0),
    ("ov3_020a19bc", 0x020A19BD, fn_020a19bc),
    ("ov3_020a1a54", 0x020A1A55, fn_020a1a54),
    ("ov3_020a1b48", 0x020A1B49, fn_020a1b48),
    ("ov3_020a1b9c", 0x020A1B9D, fn_020a1b9c),
    ("ov3_020a1c20", 0x020A1C21, fn_020a1c20),
    ("ov3_020a1d98", 0x020A1D99, fn_020a1d98),
    ("ov3_020a1ddc", 0x020A1DDD, fn_020a1ddc),
    ("ov3_020a1e74", 0x020A1E75, fn_020a1e74),
    ("ov3_020a1ebc", 0x020A1EBD, fn_020a1ebc),
    ("ov3_020a1f2c", 0x020A1F2D, fn_020a1f2c),
    ("ov3_020a2158", 0x020A2159, fn_020a2158),
    ("ov3_020a22f8", 0x020A22F9, fn_020a22f8),
    ("ov3_020a2454", 0x020A2455, fn_020a2454),
    ("ov3_020a2844", 0x020A2845, fn_020a2844),
    ("ov3_020a28c0", 0x020A28C1, fn_020a28c0),
    ("ov3_020a28f4", 0x020A28F5, fn_020a28f4),
    ("ov3_020a298c", 0x020A298D, fn_020a298c),
    ("ov3_020a29f0", 0x020A29F1, fn_020a29f0),
    ("ov3_020a2a14", 0x020A2A15, fn_020a2a14),
    ("ov3_020a2a6c", 0x020A2A6D, fn_020a2a6c),
    ("ov3_020a2a80", 0x020A2A81, fn_020a2a80),
    ("ov3_020a2aa4", 0x020A2AA5, fn_020a2aa4),
    ("ov3_020a2ab8", 0x020A2AB9, fn_020a2ab8),
    ("ov3_020a2ad8", 0x020A2AD9, fn_020a2ad8),
    ("ov3_020a2b28", 0x020A2B29, fn_020a2b28),
    ("ov3_020a2b3c", 0x020A2B3D, fn_020a2b3c),
    ("ov3_020a2b58", 0x020A2B59, fn_020a2b58),
    ("ov3_020a2ba8", 0x020A2BA9, fn_020a2ba8),
    ("ov3_020a2c04", 0x020A2C05, fn_020a2c04),
    ("ov3_020a2c1c", 0x020A2C1D, fn_020a2c1c),
    ("ov3_020a2c4c", 0x020A2C4D, fn_020a2c4c),
    ("ov3_020a2c6c", 0x020A2C6D, fn_020a2c6c),
    ("ov3_020a2c84", 0x020A2C85, fn_020a2c84),
    ("ov3_020a2de4", 0x020A2DE5, fn_020a2de4),
    ("ov3_020a2e50", 0x020A2E51, fn_020a2e50),
    ("ov3_020a2e8c", 0x020A2E8D, fn_020a2e8c),
    ("ov3_020a2e90", 0x020A2E91, fn_020a2e90),
    ("ov3_020a2e9c", 0x020A2E9D, fn_020a2e9c),
    ("ov3_020a2eb8", 0x020A2EB9, fn_020a2eb8),
    ("ov3_020a2ef0", 0x020A2EF1, fn_020a2ef0),
    ("ov3_020a2f24", 0x020A2F25, fn_020a2f24),
    ("ov3_020a3010", 0x020A3011, fn_020a3010),
    ("ov3_020a3014", 0x020A3015, fn_020a3014),
    ("ov3_020a3018", 0x020A3019, fn_020a3018),
    ("ov3_020a3038", 0x020A3039, fn_020a3038),
    ("ov3_020a3040", 0x020A3041, fn_020a3040),
    ("ov3_020a3068", 0x020A3069, fn_020a3068),
    ("ov3_020a306c", 0x020A306D, fn_020a306c),
    ("ov3_020a3070", 0x020A3071, fn_020a3070),
    ("ov3_020a307c", 0x020A307D, fn_020a307c),
    ("ov3_020a3080", 0x020A3081, fn_020a3080),
    ("ov3_020a3084", 0x020A3085, fn_020a3084),
    ("ov3_020a3088", 0x020A3089, fn_020a3088),
    ("ov3_020a3090", 0x020A3091, fn_020a3090),
    ("ov3_020a3094", 0x020A3095, fn_020a3094),
    ("ov3_020a3098", 0x020A3099, fn_020a3098),
    ("ov3_020a309c", 0x020A309D, fn_020a309c),
    ("ov3_020a30c0", 0x020A30C1, fn_020a30c0),
    ("ov3_020a327c", 0x020A327D, fn_020a327c),
    ("ov3_020a32a8", 0x020A32A9, fn_020a32a8),
    ("ov3_020a32d8", 0x020A32D9, fn_020a32d8),
    ("ov3_020a330c", 0x020A330D, fn_020a330c),
    ("ov3_020a3330", 0x020A3331, fn_020a3330),
    ("ov3_020a3358", 0x020A3359, fn_020a3358),
    ("ov3_020a3368", 0x020A3369, fn_020a3368),
    ("ov3_020a33a8", 0x020A33A9, fn_020a33a8),
    ("ov3_020a33f4", 0x020A33F5, fn_020a33f4),
    ("ov3_020a3410", 0x020A3411, fn_020a3410),
    ("ov3_020a34dc", 0x020A34DD, fn_020a34dc),
    ("ov3_020a36a4", 0x020A36A5, fn_020a36a4),
    ("ov3_020a3708", 0x020A3709, fn_020a3708),
    ("ov3_020a3724", 0x020A3725, fn_020a3724),
    ("ov3_020a3728", 0x020A3729, fn_020a3728),
    ("ov3_020a372c", 0x020A372D, fn_020a372c),
    ("ov3_020a3748", 0x020A3749, fn_020a3748),
    ("ov3_020a377c", 0x020A377D, fn_020a377c),
    ("ov3_020a37a0", 0x020A37A1, fn_020a37a0),
    ("ov3_020a37cc", 0x020A37CD, fn_020a37cc),
    ("ov3_020a3878", 0x020A3879, fn_020a3878),
    ("ov3_020a387c", 0x020A387D, fn_020a387c),
    ("ov3_020a3d18", 0x020A3D19, fn_020a3d18),
    ("ov3_020a3d24", 0x020A3D25, fn_020a3d24),
    ("ov3_020a3d70", 0x020A3D71, fn_020a3d70),
    ("ov3_020a3d80", 0x020A3D81, fn_020a3d80),
    ("ov3_020a3d94", 0x020A3D95, fn_020a3d94),
    ("ov3_020a3da8", 0x020A3DA9, fn_020a3da8),
    ("ov3_020a3dc4", 0x020A3DC5, fn_020a3dc4),
    ("ov3_020a3e00", 0x020A3E01, fn_020a3e00),
    ("ov3_020a3e14", 0x020A3E15, fn_020a3e14),
    ("ov3_020a3e20", 0x020A3E21, fn_020a3e20),
    ("ov3_020a3e2c", 0x020A3E2D, fn_020a3e2c),
    ("ov3_020a3e38", 0x020A3E39, fn_020a3e38),
    ("ov3_020a3e44", 0x020A3E45, fn_020a3e44),
    ("ov3_020a3e48", 0x020A3E49, fn_020a3e48),
    ("ov3_020a3e4c", 0x020A3E4D, fn_020a3e4c),
    ("ov3_020a3e58", 0x020A3E59, fn_020a3e58),
    ("ov3_020a3e64", 0x020A3E65, fn_020a3e64),
    ("ov3_020a3e70", 0x020A3E71, fn_020a3e70),
    ("ov3_020a3e7c", 0x020A3E7D, fn_020a3e7c),
    ("ov3_020a3e88", 0x020A3E89, fn_020a3e88),
    ("ov3_020a3e8c", 0x020A3E8D, fn_020a3e8c),
    ("ov3_020a3e98", 0x020A3E99, fn_020a3e98),
    ("ov3_020a3eac", 0x020A3EAD, fn_020a3eac),
    ("ov3_020a3eb0", 0x020A3EB1, fn_020a3eb0),
    ("ov3_020a3ebc", 0x020A3EBD, fn_020a3ebc),
    ("ov3_020a3f48", 0x020A3F49, fn_020a3f48),
    ("ov3_020a3ff0", 0x020A3FF1, fn_020a3ff0),
    ("ov3_020a4014", 0x020A4015, fn_020a4014),
    ("ov3_020a4024", 0x020A4025, fn_020a4024),
    ("ov3_020a4174", 0x020A4175, fn_020a4174),
    ("ov3_020a41d4", 0x020A41D5, fn_020a41d4),
    ("ov3_020a41fc", 0x020A41FD, fn_020a41fc),
    ("ov3_020a4248", 0x020A4249, fn_020a4248),
    ("ov3_020a42b4", 0x020A42B5, fn_020a42b4),
    ("ov3_020a4334", 0x020A4335, fn_020a4334),
    ("ov3_020a4338", 0x020A4339, fn_020a4338),
    ("ov3_020a43b4", 0x020A43B5, fn_020a43b4),
    ("ov3_020a43ec", 0x020A43ED, fn_020a43ec),
    ("ov3_020a4428", 0x020A4429, fn_020a4428),
    ("ov3_020a44b4", 0x020A44B5, fn_020a44b4),
    ("ov3_020a4514", 0x020A4515, fn_020a4514),
    ("ov3_020a45b0", 0x020A45B1, fn_020a45b0),
    ("ov3_020a45ec", 0x020A45ED, fn_020a45ec),
    ("ov3_020a4640", 0x020A4641, fn_020a4640),
    ("ov3_020a4644", 0x020A4645, fn_020a4644),
    ("ov3_020a4658", 0x020A4659, fn_020a4658),
    ("ov3_020a46a0", 0x020A46A1, fn_020a46a0),
    ("ov3_020a46ec", 0x020A46ED, fn_020a46ec),
    ("ov3_020a4724", 0x020A4725, fn_020a4724),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ov3_hook_table_has_142_unique_thumb_entries() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate ov3 hook name: {name}");
            assert!(addrs.insert(addr), "duplicate ov3 hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
            assert!((0x020A_0520..0x020A_4778).contains(&(addr & !1)), "addr out of ov3 range: {addr:#x}");
        }
        assert_eq!(ALL.len(), 142);
    }
}
