//! Native suitcase/Catherine/puzzles/Guide Book/Lost & Found overlay `arm9_ov1`
//! (`0x020A0520..=0x020B0B18`, 440 Thumb functions; K-231, step Э8.7, `docs/NATIVE-UI.md`).
//!
//! `mode 3` entry `0x020B0B70`, 20-state FSM `0x020A089C` (`0..=0x13`; `0x13` -> `mode 2`).
//! Installed by `nativeui::install()` via `Machine::override_overlay_fn(9, 1, ...)` under
//! `SUNPETAL_NATIVE_UI=1` / `SUNPETAL_NATIVE=1`.
#![allow(clippy::all)]
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

mod part0;
mod part1;
mod part2;

/// Overlay ID in ARM9 ROM (`mode 3` in `0x02061E14`).
pub const OVERLAY_ID: i32 = 1;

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
fn arm_lsl_c(v: u32, n: u32, cy: &mut u32) -> u32 {
    if n == 0 {
        return v;
    }
    if n < 32 {
        *cy = (v >> (32 - n)) & 1;
        return v << n;
    }
    *cy = if n == 32 { v & 1 } else { 0 };
    0
}

#[inline]
fn arm_lsr_c(v: u32, n: u32, cy: &mut u32) -> u32 {
    if n == 0 {
        return v;
    }
    if n < 32 {
        *cy = (v >> (n - 1)) & 1;
        return v >> n;
    }
    *cy = if n == 32 { v >> 31 } else { 0 };
    0
}

#[inline]
fn arm_asr_c(v: u32, n: u32, cy: &mut u32) -> u32 {
    if n == 0 {
        return v;
    }
    if n < 32 {
        *cy = (v >> (n - 1)) & 1;
        return ((v as i32) >> n) as u32;
    }
    *cy = v >> 31;
    ((v as i32) >> 31) as u32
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

/// All 440 Thumb functions in `arm9_ov1`.
pub const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("ov1_020a0520", 0x020A0521, part0::fn_020a0520),
    ("ov1_020a074c", 0x020A074D, part0::fn_020a074c),
    ("ov1_020a075c", 0x020A075D, part0::fn_020a075c),
    ("ov1_020a0774", 0x020A0775, part0::fn_020a0774),
    ("ov1_020a0794", 0x020A0795, part0::fn_020a0794),
    ("ov1_020a089c", 0x020A089D, part0::fn_020a089c),
    ("ov1_020a0a50", 0x020A0A51, part0::fn_020a0a50),
    ("ov1_020a0ab0", 0x020A0AB1, part0::fn_020a0ab0),
    ("ov1_020a0b10", 0x020A0B11, part0::fn_020a0b10),
    ("ov1_020a0bc8", 0x020A0BC9, part0::fn_020a0bc8),
    ("ov1_020a0c4c", 0x020A0C4D, part0::fn_020a0c4c),
    ("ov1_020a0c74", 0x020A0C75, part0::fn_020a0c74),
    ("ov1_020a0ca8", 0x020A0CA9, part0::fn_020a0ca8),
    ("ov1_020a0cc0", 0x020A0CC1, part0::fn_020a0cc0),
    ("ov1_020a0ccc", 0x020A0CCD, part0::fn_020a0ccc),
    ("ov1_020a0ebc", 0x020A0EBD, part0::fn_020a0ebc),
    ("ov1_020a1010", 0x020A1011, part0::fn_020a1010),
    ("ov1_020a1164", 0x020A1165, part0::fn_020a1164),
    ("ov1_020a1318", 0x020A1319, part0::fn_020a1318),
    ("ov1_020a139c", 0x020A139D, part0::fn_020a139c),
    ("ov1_020a13ac", 0x020A13AD, part0::fn_020a13ac),
    ("ov1_020a13c8", 0x020A13C9, part0::fn_020a13c8),
    ("ov1_020a13f4", 0x020A13F5, part0::fn_020a13f4),
    ("ov1_020a1494", 0x020A1495, part0::fn_020a1494),
    ("ov1_020a1758", 0x020A1759, part0::fn_020a1758),
    ("ov1_020a1a3c", 0x020A1A3D, part0::fn_020a1a3c),
    ("ov1_020a1b2c", 0x020A1B2D, part0::fn_020a1b2c),
    ("ov1_020a1b74", 0x020A1B75, part0::fn_020a1b74),
    ("ov1_020a1bc8", 0x020A1BC9, part0::fn_020a1bc8),
    ("ov1_020a1e84", 0x020A1E85, part0::fn_020a1e84),
    ("ov1_020a2158", 0x020A2159, part0::fn_020a2158),
    ("ov1_020a23ac", 0x020A23AD, part0::fn_020a23ac),
    ("ov1_020a23bc", 0x020A23BD, part0::fn_020a23bc),
    ("ov1_020a2584", 0x020A2585, part0::fn_020a2584),
    ("ov1_020a27b0", 0x020A27B1, part0::fn_020a27b0),
    ("ov1_020a29fc", 0x020A29FD, part0::fn_020a29fc),
    ("ov1_020a2c08", 0x020A2C09, part0::fn_020a2c08),
    ("ov1_020a2dec", 0x020A2DED, part0::fn_020a2dec),
    ("ov1_020a2e18", 0x020A2E19, part0::fn_020a2e18),
    ("ov1_020a2ee8", 0x020A2EE9, part0::fn_020a2ee8),
    ("ov1_020a2efc", 0x020A2EFD, part0::fn_020a2efc),
    ("ov1_020a2f10", 0x020A2F11, part0::fn_020a2f10),
    ("ov1_020a2f24", 0x020A2F25, part0::fn_020a2f24),
    ("ov1_020a2f38", 0x020A2F39, part0::fn_020a2f38),
    ("ov1_020a2f4c", 0x020A2F4D, part0::fn_020a2f4c),
    ("ov1_020a2f60", 0x020A2F61, part0::fn_020a2f60),
    ("ov1_020a2f74", 0x020A2F75, part0::fn_020a2f74),
    ("ov1_020a2f88", 0x020A2F89, part0::fn_020a2f88),
    ("ov1_020a2fc8", 0x020A2FC9, part0::fn_020a2fc8),
    ("ov1_020a2ff4", 0x020A2FF5, part0::fn_020a2ff4),
    ("ov1_020a3028", 0x020A3029, part0::fn_020a3028),
    ("ov1_020a3364", 0x020A3365, part0::fn_020a3364),
    ("ov1_020a33f8", 0x020A33F9, part0::fn_020a33f8),
    ("ov1_020a3428", 0x020A3429, part0::fn_020a3428),
    ("ov1_020a34a8", 0x020A34A9, part0::fn_020a34a8),
    ("ov1_020a350c", 0x020A350D, part0::fn_020a350c),
    ("ov1_020a3514", 0x020A3515, part0::fn_020a3514),
    ("ov1_020a3550", 0x020A3551, part0::fn_020a3550),
    ("ov1_020a35cc", 0x020A35CD, part0::fn_020a35cc),
    ("ov1_020a35d8", 0x020A35D9, part0::fn_020a35d8),
    ("ov1_020a35e4", 0x020A35E5, part0::fn_020a35e4),
    ("ov1_020a3620", 0x020A3621, part0::fn_020a3620),
    ("ov1_020a367c", 0x020A367D, part0::fn_020a367c),
    ("ov1_020a3770", 0x020A3771, part0::fn_020a3770),
    ("ov1_020a37b8", 0x020A37B9, part0::fn_020a37b8),
    ("ov1_020a37d0", 0x020A37D1, part0::fn_020a37d0),
    ("ov1_020a37d4", 0x020A37D5, part0::fn_020a37d4),
    ("ov1_020a37e4", 0x020A37E5, part0::fn_020a37e4),
    ("ov1_020a37e8", 0x020A37E9, part0::fn_020a37e8),
    ("ov1_020a3824", 0x020A3825, part0::fn_020a3824),
    ("ov1_020a38ac", 0x020A38AD, part0::fn_020a38ac),
    ("ov1_020a38d0", 0x020A38D1, part0::fn_020a38d0),
    ("ov1_020a3990", 0x020A3991, part0::fn_020a3990),
    ("ov1_020a3aa4", 0x020A3AA5, part0::fn_020a3aa4),
    ("ov1_020a3b5c", 0x020A3B5D, part0::fn_020a3b5c),
    ("ov1_020a3bc8", 0x020A3BC9, part0::fn_020a3bc8),
    ("ov1_020a3bf4", 0x020A3BF5, part0::fn_020a3bf4),
    ("ov1_020a4000", 0x020A4001, part0::fn_020a4000),
    ("ov1_020a4010", 0x020A4011, part0::fn_020a4010),
    ("ov1_020a4020", 0x020A4021, part0::fn_020a4020),
    ("ov1_020a402c", 0x020A402D, part0::fn_020a402c),
    ("ov1_020a405c", 0x020A405D, part0::fn_020a405c),
    ("ov1_020a4070", 0x020A4071, part0::fn_020a4070),
    ("ov1_020a4098", 0x020A4099, part0::fn_020a4098),
    ("ov1_020a40b0", 0x020A40B1, part0::fn_020a40b0),
    ("ov1_020a40c8", 0x020A40C9, part0::fn_020a40c8),
    ("ov1_020a40d4", 0x020A40D5, part0::fn_020a40d4),
    ("ov1_020a40f4", 0x020A40F5, part0::fn_020a40f4),
    ("ov1_020a410c", 0x020A410D, part0::fn_020a410c),
    ("ov1_020a417c", 0x020A417D, part0::fn_020a417c),
    ("ov1_020a41d0", 0x020A41D1, part0::fn_020a41d0),
    ("ov1_020a4204", 0x020A4205, part0::fn_020a4204),
    ("ov1_020a42f4", 0x020A42F5, part0::fn_020a42f4),
    ("ov1_020a4300", 0x020A4301, part0::fn_020a4300),
    ("ov1_020a430c", 0x020A430D, part0::fn_020a430c),
    ("ov1_020a4384", 0x020A4385, part0::fn_020a4384),
    ("ov1_020a43dc", 0x020A43DD, part0::fn_020a43dc),
    ("ov1_020a43e8", 0x020A43E9, part0::fn_020a43e8),
    ("ov1_020a43ec", 0x020A43ED, part0::fn_020a43ec),
    ("ov1_020a4414", 0x020A4415, part0::fn_020a4414),
    ("ov1_020a4440", 0x020A4441, part0::fn_020a4440),
    ("ov1_020a4468", 0x020A4469, part0::fn_020a4468),
    ("ov1_020a4470", 0x020A4471, part0::fn_020a4470),
    ("ov1_020a4588", 0x020A4589, part0::fn_020a4588),
    ("ov1_020a4628", 0x020A4629, part0::fn_020a4628),
    ("ov1_020a464c", 0x020A464D, part0::fn_020a464c),
    ("ov1_020a4700", 0x020A4701, part0::fn_020a4700),
    ("ov1_020a4714", 0x020A4715, part0::fn_020a4714),
    ("ov1_020a4758", 0x020A4759, part0::fn_020a4758),
    ("ov1_020a477c", 0x020A477D, part0::fn_020a477c),
    ("ov1_020a47a4", 0x020A47A5, part0::fn_020a47a4),
    ("ov1_020a47f8", 0x020A47F9, part0::fn_020a47f8),
    ("ov1_020a48ac", 0x020A48AD, part0::fn_020a48ac),
    ("ov1_020a48dc", 0x020A48DD, part0::fn_020a48dc),
    ("ov1_020a4918", 0x020A4919, part0::fn_020a4918),
    ("ov1_020a4948", 0x020A4949, part0::fn_020a4948),
    ("ov1_020a4980", 0x020A4981, part0::fn_020a4980),
    ("ov1_020a49c0", 0x020A49C1, part0::fn_020a49c0),
    ("ov1_020a4a94", 0x020A4A95, part0::fn_020a4a94),
    ("ov1_020a4bc8", 0x020A4BC9, part0::fn_020a4bc8),
    ("ov1_020a4be8", 0x020A4BE9, part0::fn_020a4be8),
    ("ov1_020a4bfc", 0x020A4BFD, part0::fn_020a4bfc),
    ("ov1_020a4c1c", 0x020A4C1D, part0::fn_020a4c1c),
    ("ov1_020a4c3c", 0x020A4C3D, part0::fn_020a4c3c),
    ("ov1_020a4c50", 0x020A4C51, part0::fn_020a4c50),
    ("ov1_020a4c70", 0x020A4C71, part0::fn_020a4c70),
    ("ov1_020a4c90", 0x020A4C91, part0::fn_020a4c90),
    ("ov1_020a4ca4", 0x020A4CA5, part0::fn_020a4ca4),
    ("ov1_020a4cc4", 0x020A4CC5, part0::fn_020a4cc4),
    ("ov1_020a4ce4", 0x020A4CE5, part0::fn_020a4ce4),
    ("ov1_020a4cf8", 0x020A4CF9, part0::fn_020a4cf8),
    ("ov1_020a4d18", 0x020A4D19, part0::fn_020a4d18),
    ("ov1_020a4d38", 0x020A4D39, part0::fn_020a4d38),
    ("ov1_020a4d4c", 0x020A4D4D, part0::fn_020a4d4c),
    ("ov1_020a4d6c", 0x020A4D6D, part0::fn_020a4d6c),
    ("ov1_020a4d8c", 0x020A4D8D, part0::fn_020a4d8c),
    ("ov1_020a4da0", 0x020A4DA1, part0::fn_020a4da0),
    ("ov1_020a4dc0", 0x020A4DC1, part0::fn_020a4dc0),
    ("ov1_020a4de0", 0x020A4DE1, part0::fn_020a4de0),
    ("ov1_020a4df4", 0x020A4DF5, part0::fn_020a4df4),
    ("ov1_020a4e14", 0x020A4E15, part0::fn_020a4e14),
    ("ov1_020a4e34", 0x020A4E35, part0::fn_020a4e34),
    ("ov1_020a4e48", 0x020A4E49, part0::fn_020a4e48),
    ("ov1_020a4e68", 0x020A4E69, part0::fn_020a4e68),
    ("ov1_020a4f6c", 0x020A4F6D, part0::fn_020a4f6c),
    ("ov1_020a4f80", 0x020A4F81, part0::fn_020a4f80),
    ("ov1_020a4fa0", 0x020A4FA1, part0::fn_020a4fa0),
    ("ov1_020a4fc8", 0x020A4FC9, part0::fn_020a4fc8),
    ("ov1_020a4ff8", 0x020A4FF9, part0::fn_020a4ff8),
    ("ov1_020a5008", 0x020A5009, part0::fn_020a5008),
    ("ov1_020a500c", 0x020A500D, part0::fn_020a500c),
    ("ov1_020a503c", 0x020A503D, part0::fn_020a503c),
    ("ov1_020a5064", 0x020A5065, part0::fn_020a5064),
    ("ov1_020a509c", 0x020A509D, part0::fn_020a509c),
    ("ov1_020a50c4", 0x020A50C5, part0::fn_020a50c4),
    ("ov1_020a50d4", 0x020A50D5, part0::fn_020a50d4),
    ("ov1_020a50e8", 0x020A50E9, part0::fn_020a50e8),
    ("ov1_020a5138", 0x020A5139, part0::fn_020a5138),
    ("ov1_020a5144", 0x020A5145, part0::fn_020a5144),
    ("ov1_020a515c", 0x020A515D, part0::fn_020a515c),
    ("ov1_020a5174", 0x020A5175, part0::fn_020a5174),
    ("ov1_020a518c", 0x020A518D, part0::fn_020a518c),
    ("ov1_020a51a4", 0x020A51A5, part0::fn_020a51a4),
    ("ov1_020a51bc", 0x020A51BD, part0::fn_020a51bc),
    ("ov1_020a51d8", 0x020A51D9, part0::fn_020a51d8),
    ("ov1_020a51e8", 0x020A51E9, part0::fn_020a51e8),
    ("ov1_020a51fc", 0x020A51FD, part0::fn_020a51fc),
    ("ov1_020a5230", 0x020A5231, part0::fn_020a5230),
    ("ov1_020a5240", 0x020A5241, part0::fn_020a5240),
    ("ov1_020a5250", 0x020A5251, part0::fn_020a5250),
    ("ov1_020a5260", 0x020A5261, part0::fn_020a5260),
    ("ov1_020a52a8", 0x020A52A9, part0::fn_020a52a8),
    ("ov1_020a52c0", 0x020A52C1, part0::fn_020a52c0),
    ("ov1_020a52e0", 0x020A52E1, part0::fn_020a52e0),
    ("ov1_020a5378", 0x020A5379, part0::fn_020a5378),
    ("ov1_020a54d0", 0x020A54D1, part1::fn_020a54d0),
    ("ov1_020a54e4", 0x020A54E5, part1::fn_020a54e4),
    ("ov1_020a54f8", 0x020A54F9, part1::fn_020a54f8),
    ("ov1_020a5510", 0x020A5511, part1::fn_020a5510),
    ("ov1_020a5528", 0x020A5529, part1::fn_020a5528),
    ("ov1_020a55a8", 0x020A55A9, part1::fn_020a55a8),
    ("ov1_020a560c", 0x020A560D, part1::fn_020a560c),
    ("ov1_020a5634", 0x020A5635, part1::fn_020a5634),
    ("ov1_020a564c", 0x020A564D, part1::fn_020a564c),
    ("ov1_020a566c", 0x020A566D, part1::fn_020a566c),
    ("ov1_020a5698", 0x020A5699, part1::fn_020a5698),
    ("ov1_020a56c4", 0x020A56C5, part1::fn_020a56c4),
    ("ov1_020a56d0", 0x020A56D1, part1::fn_020a56d0),
    ("ov1_020a56e4", 0x020A56E5, part1::fn_020a56e4),
    ("ov1_020a56f8", 0x020A56F9, part1::fn_020a56f8),
    ("ov1_020a5704", 0x020A5705, part1::fn_020a5704),
    ("ov1_020a5760", 0x020A5761, part1::fn_020a5760),
    ("ov1_020a5798", 0x020A5799, part1::fn_020a5798),
    ("ov1_020a5800", 0x020A5801, part1::fn_020a5800),
    ("ov1_020a5814", 0x020A5815, part1::fn_020a5814),
    ("ov1_020a5968", 0x020A5969, part1::fn_020a5968),
    ("ov1_020a596c", 0x020A596D, part1::fn_020a596c),
    ("ov1_020a59e4", 0x020A59E5, part1::fn_020a59e4),
    ("ov1_020a5aa8", 0x020A5AA9, part1::fn_020a5aa8),
    ("ov1_020a5b04", 0x020A5B05, part1::fn_020a5b04),
    ("ov1_020a5b3c", 0x020A5B3D, part1::fn_020a5b3c),
    ("ov1_020a5bac", 0x020A5BAD, part1::fn_020a5bac),
    ("ov1_020a5bc0", 0x020A5BC1, part1::fn_020a5bc0),
    ("ov1_020a5ce4", 0x020A5CE5, part1::fn_020a5ce4),
    ("ov1_020a5ce8", 0x020A5CE9, part1::fn_020a5ce8),
    ("ov1_020a5d5c", 0x020A5D5D, part1::fn_020a5d5c),
    ("ov1_020a5e20", 0x020A5E21, part1::fn_020a5e20),
    ("ov1_020a5e28", 0x020A5E29, part1::fn_020a5e28),
    ("ov1_020a5eb0", 0x020A5EB1, part1::fn_020a5eb0),
    ("ov1_020a5f04", 0x020A5F05, part1::fn_020a5f04),
    ("ov1_020a5f74", 0x020A5F75, part1::fn_020a5f74),
    ("ov1_020a5fd4", 0x020A5FD5, part1::fn_020a5fd4),
    ("ov1_020a6154", 0x020A6155, part1::fn_020a6154),
    ("ov1_020a6194", 0x020A6195, part1::fn_020a6194),
    ("ov1_020a61dc", 0x020A61DD, part1::fn_020a61dc),
    ("ov1_020a61f0", 0x020A61F1, part1::fn_020a61f0),
    ("ov1_020a6204", 0x020A6205, part1::fn_020a6204),
    ("ov1_020a6218", 0x020A6219, part1::fn_020a6218),
    ("ov1_020a622c", 0x020A622D, part1::fn_020a622c),
    ("ov1_020a6240", 0x020A6241, part1::fn_020a6240),
    ("ov1_020a6254", 0x020A6255, part1::fn_020a6254),
    ("ov1_020a6268", 0x020A6269, part1::fn_020a6268),
    ("ov1_020a627c", 0x020A627D, part1::fn_020a627c),
    ("ov1_020a631c", 0x020A631D, part1::fn_020a631c),
    ("ov1_020a6324", 0x020A6325, part1::fn_020a6324),
    ("ov1_020a632c", 0x020A632D, part1::fn_020a632c),
    ("ov1_020a63b4", 0x020A63B5, part1::fn_020a63b4),
    ("ov1_020a6420", 0x020A6421, part1::fn_020a6420),
    ("ov1_020a64cc", 0x020A64CD, part1::fn_020a64cc),
    ("ov1_020a654c", 0x020A654D, part1::fn_020a654c),
    ("ov1_020a65dc", 0x020A65DD, part1::fn_020a65dc),
    ("ov1_020a687c", 0x020A687D, part1::fn_020a687c),
    ("ov1_020a68b8", 0x020A68B9, part1::fn_020a68b8),
    ("ov1_020a68d8", 0x020A68D9, part1::fn_020a68d8),
    ("ov1_020a6904", 0x020A6905, part1::fn_020a6904),
    ("ov1_020a6950", 0x020A6951, part1::fn_020a6950),
    ("ov1_020a6968", 0x020A6969, part1::fn_020a6968),
    ("ov1_020a6a68", 0x020A6A69, part1::fn_020a6a68),
    ("ov1_020a6b40", 0x020A6B41, part1::fn_020a6b40),
    ("ov1_020a6b50", 0x020A6B51, part1::fn_020a6b50),
    ("ov1_020a6b6c", 0x020A6B6D, part1::fn_020a6b6c),
    ("ov1_020a6b88", 0x020A6B89, part1::fn_020a6b88),
    ("ov1_020a6ba0", 0x020A6BA1, part1::fn_020a6ba0),
    ("ov1_020a6e7c", 0x020A6E7D, part1::fn_020a6e7c),
    ("ov1_020a6fcc", 0x020A6FCD, part1::fn_020a6fcc),
    ("ov1_020a706c", 0x020A706D, part1::fn_020a706c),
    ("ov1_020a71c8", 0x020A71C9, part1::fn_020a71c8),
    ("ov1_020a73ac", 0x020A73AD, part1::fn_020a73ac),
    ("ov1_020a7424", 0x020A7425, part1::fn_020a7424),
    ("ov1_020a74b0", 0x020A74B1, part1::fn_020a74b0),
    ("ov1_020a75cc", 0x020A75CD, part1::fn_020a75cc),
    ("ov1_020a76ac", 0x020A76AD, part1::fn_020a76ac),
    ("ov1_020a7750", 0x020A7751, part1::fn_020a7750),
    ("ov1_020a79ec", 0x020A79ED, part1::fn_020a79ec),
    ("ov1_020a7a0c", 0x020A7A0D, part1::fn_020a7a0c),
    ("ov1_020a7adc", 0x020A7ADD, part1::fn_020a7adc),
    ("ov1_020a7d40", 0x020A7D41, part1::fn_020a7d40),
    ("ov1_020a7d88", 0x020A7D89, part1::fn_020a7d88),
    ("ov1_020a7e40", 0x020A7E41, part1::fn_020a7e40),
    ("ov1_020a7f90", 0x020A7F91, part1::fn_020a7f90),
    ("ov1_020a8050", 0x020A8051, part1::fn_020a8050),
    ("ov1_020a8078", 0x020A8079, part1::fn_020a8078),
    ("ov1_020a8114", 0x020A8115, part1::fn_020a8114),
    ("ov1_020a81ac", 0x020A81AD, part1::fn_020a81ac),
    ("ov1_020a8288", 0x020A8289, part1::fn_020a8288),
    ("ov1_020a8480", 0x020A8481, part1::fn_020a8480),
    ("ov1_020a84b8", 0x020A84B9, part1::fn_020a84b8),
    ("ov1_020a85ec", 0x020A85ED, part1::fn_020a85ec),
    ("ov1_020a8618", 0x020A8619, part1::fn_020a8618),
    ("ov1_020a8658", 0x020A8659, part1::fn_020a8658),
    ("ov1_020a86a4", 0x020A86A5, part1::fn_020a86a4),
    ("ov1_020a86b0", 0x020A86B1, part1::fn_020a86b0),
    ("ov1_020a8724", 0x020A8725, part1::fn_020a8724),
    ("ov1_020a87a4", 0x020A87A5, part1::fn_020a87a4),
    ("ov1_020a882c", 0x020A882D, part1::fn_020a882c),
    ("ov1_020a88f0", 0x020A88F1, part1::fn_020a88f0),
    ("ov1_020a8950", 0x020A8951, part1::fn_020a8950),
    ("ov1_020a895c", 0x020A895D, part1::fn_020a895c),
    ("ov1_020a8968", 0x020A8969, part1::fn_020a8968),
    ("ov1_020a8978", 0x020A8979, part1::fn_020a8978),
    ("ov1_020a8998", 0x020A8999, part1::fn_020a8998),
    ("ov1_020a89b8", 0x020A89B9, part1::fn_020a89b8),
    ("ov1_020a89e8", 0x020A89E9, part1::fn_020a89e8),
    ("ov1_020a8a0c", 0x020A8A0D, part1::fn_020a8a0c),
    ("ov1_020a8b14", 0x020A8B15, part1::fn_020a8b14),
    ("ov1_020a8bdc", 0x020A8BDD, part1::fn_020a8bdc),
    ("ov1_020a8c18", 0x020A8C19, part1::fn_020a8c18),
    ("ov1_020a8c1c", 0x020A8C1D, part1::fn_020a8c1c),
    ("ov1_020a8cd8", 0x020A8CD9, part1::fn_020a8cd8),
    ("ov1_020a8d58", 0x020A8D59, part1::fn_020a8d58),
    ("ov1_020a8de8", 0x020A8DE9, part1::fn_020a8de8),
    ("ov1_020a8e58", 0x020A8E59, part1::fn_020a8e58),
    ("ov1_020a8e80", 0x020A8E81, part1::fn_020a8e80),
    ("ov1_020a8ef4", 0x020A8EF5, part1::fn_020a8ef4),
    ("ov1_020a8f58", 0x020A8F59, part1::fn_020a8f58),
    ("ov1_020a8fc0", 0x020A8FC1, part1::fn_020a8fc0),
    ("ov1_020a9050", 0x020A9051, part1::fn_020a9050),
    ("ov1_020a9090", 0x020A9091, part1::fn_020a9090),
    ("ov1_020a90d0", 0x020A90D1, part1::fn_020a90d0),
    ("ov1_020a9118", 0x020A9119, part1::fn_020a9118),
    ("ov1_020a91b4", 0x020A91B5, part1::fn_020a91b4),
    ("ov1_020a9200", 0x020A9201, part1::fn_020a9200),
    ("ov1_020a92f0", 0x020A92F1, part1::fn_020a92f0),
    ("ov1_020a932c", 0x020A932D, part1::fn_020a932c),
    ("ov1_020a93ec", 0x020A93ED, part1::fn_020a93ec),
    ("ov1_020a9400", 0x020A9401, part1::fn_020a9400),
    ("ov1_020a941c", 0x020A941D, part1::fn_020a941c),
    ("ov1_020a9500", 0x020A9501, part1::fn_020a9500),
    ("ov1_020a95a0", 0x020A95A1, part1::fn_020a95a0),
    ("ov1_020a961c", 0x020A961D, part1::fn_020a961c),
    ("ov1_020a9668", 0x020A9669, part1::fn_020a9668),
    ("ov1_020a9670", 0x020A9671, part1::fn_020a9670),
    ("ov1_020a9688", 0x020A9689, part1::fn_020a9688),
    ("ov1_020a969c", 0x020A969D, part1::fn_020a969c),
    ("ov1_020a96b0", 0x020A96B1, part1::fn_020a96b0),
    ("ov1_020a96b8", 0x020A96B9, part1::fn_020a96b8),
    ("ov1_020a96bc", 0x020A96BD, part1::fn_020a96bc),
    ("ov1_020a96c4", 0x020A96C5, part1::fn_020a96c4),
    ("ov1_020a96c8", 0x020A96C9, part1::fn_020a96c8),
    ("ov1_020a971c", 0x020A971D, part1::fn_020a971c),
    ("ov1_020a9758", 0x020A9759, part1::fn_020a9758),
    ("ov1_020a9804", 0x020A9805, part1::fn_020a9804),
    ("ov1_020a9820", 0x020A9821, part1::fn_020a9820),
    ("ov1_020a9874", 0x020A9875, part1::fn_020a9874),
    ("ov1_020a988c", 0x020A988D, part1::fn_020a988c),
    ("ov1_020a98f4", 0x020A98F5, part1::fn_020a98f4),
    ("ov1_020a990c", 0x020A990D, part1::fn_020a990c),
    ("ov1_020a9a0c", 0x020A9A0D, part1::fn_020a9a0c),
    ("ov1_020a9a1c", 0x020A9A1D, part1::fn_020a9a1c),
    ("ov1_020a9a5c", 0x020A9A5D, part1::fn_020a9a5c),
    ("ov1_020a9aa8", 0x020A9AA9, part1::fn_020a9aa8),
    ("ov1_020a9ab4", 0x020A9AB5, part1::fn_020a9ab4),
    ("ov1_020a9ac0", 0x020A9AC1, part1::fn_020a9ac0),
    ("ov1_020a9ad4", 0x020A9AD5, part1::fn_020a9ad4),
    ("ov1_020a9ae8", 0x020A9AE9, part1::fn_020a9ae8),
    ("ov1_020a9b04", 0x020A9B05, part1::fn_020a9b04),
    ("ov1_020a9b20", 0x020A9B21, part1::fn_020a9b20),
    ("ov1_020a9b60", 0x020A9B61, part1::fn_020a9b60),
    ("ov1_020a9b7c", 0x020A9B7D, part1::fn_020a9b7c),
    ("ov1_020a9c14", 0x020A9C15, part1::fn_020a9c14),
    ("ov1_020a9c24", 0x020A9C25, part1::fn_020a9c24),
    ("ov1_020a9c38", 0x020A9C39, part1::fn_020a9c38),
    ("ov1_020a9c54", 0x020A9C55, part1::fn_020a9c54),
    ("ov1_020a9c7c", 0x020A9C7D, part1::fn_020a9c7c),
    ("ov1_020a9c98", 0x020A9C99, part1::fn_020a9c98),
    ("ov1_020a9e94", 0x020A9E95, part2::fn_020a9e94),
    ("ov1_020a9ed0", 0x020A9ED1, part2::fn_020a9ed0),
    ("ov1_020a9efc", 0x020A9EFD, part2::fn_020a9efc),
    ("ov1_020a9f2c", 0x020A9F2D, part2::fn_020a9f2c),
    ("ov1_020a9f3c", 0x020A9F3D, part2::fn_020a9f3c),
    ("ov1_020a9f54", 0x020A9F55, part2::fn_020a9f54),
    ("ov1_020aa168", 0x020AA169, part2::fn_020aa168),
    ("ov1_020aa198", 0x020AA199, part2::fn_020aa198),
    ("ov1_020aa1b8", 0x020AA1B9, part2::fn_020aa1b8),
    ("ov1_020aa224", 0x020AA225, part2::fn_020aa224),
    ("ov1_020aa228", 0x020AA229, part2::fn_020aa228),
    ("ov1_020aa234", 0x020AA235, part2::fn_020aa234),
    ("ov1_020aa358", 0x020AA359, part2::fn_020aa358),
    ("ov1_020aa508", 0x020AA509, part2::fn_020aa508),
    ("ov1_020aa680", 0x020AA681, part2::fn_020aa680),
    ("ov1_020aa690", 0x020AA691, part2::fn_020aa690),
    ("ov1_020aa6a4", 0x020AA6A5, part2::fn_020aa6a4),
    ("ov1_020aa6c0", 0x020AA6C1, part2::fn_020aa6c0),
    ("ov1_020aa7f4", 0x020AA7F5, part2::fn_020aa7f4),
    ("ov1_020aa834", 0x020AA835, part2::fn_020aa834),
    ("ov1_020aa84c", 0x020AA84D, part2::fn_020aa84c),
    ("ov1_020aa894", 0x020AA895, part2::fn_020aa894),
    ("ov1_020aa8cc", 0x020AA8CD, part2::fn_020aa8cc),
    ("ov1_020aa91c", 0x020AA91D, part2::fn_020aa91c),
    ("ov1_020aa940", 0x020AA941, part2::fn_020aa940),
    ("ov1_020aa954", 0x020AA955, part2::fn_020aa954),
    ("ov1_020aa970", 0x020AA971, part2::fn_020aa970),
    ("ov1_020aaac0", 0x020AAAC1, part2::fn_020aaac0),
    ("ov1_020aab10", 0x020AAB11, part2::fn_020aab10),
    ("ov1_020aab5c", 0x020AAB5D, part2::fn_020aab5c),
    ("ov1_020aab88", 0x020AAB89, part2::fn_020aab88),
    ("ov1_020aab8c", 0x020AAB8D, part2::fn_020aab8c),
    ("ov1_020aab94", 0x020AAB95, part2::fn_020aab94),
    ("ov1_020aabac", 0x020AABAD, part2::fn_020aabac),
    ("ov1_020aabb0", 0x020AABB1, part2::fn_020aabb0),
    ("ov1_020aabdc", 0x020AABDD, part2::fn_020aabdc),
    ("ov1_020aabe0", 0x020AABE1, part2::fn_020aabe0),
    ("ov1_020aabf0", 0x020AABF1, part2::fn_020aabf0),
    ("ov1_020aac08", 0x020AAC09, part2::fn_020aac08),
    ("ov1_020aac0c", 0x020AAC0D, part2::fn_020aac0c),
    ("ov1_020aac18", 0x020AAC19, part2::fn_020aac18),
    ("ov1_020aac70", 0x020AAC71, part2::fn_020aac70),
    ("ov1_020aac98", 0x020AAC99, part2::fn_020aac98),
    ("ov1_020aacb0", 0x020AACB1, part2::fn_020aacb0),
    ("ov1_020aacc4", 0x020AACC5, part2::fn_020aacc4),
    ("ov1_020aace4", 0x020AACE5, part2::fn_020aace4),
    ("ov1_020aace8", 0x020AACE9, part2::fn_020aace8),
    ("ov1_020aad04", 0x020AAD05, part2::fn_020aad04),
    ("ov1_020aad08", 0x020AAD09, part2::fn_020aad08),
    ("ov1_020aad14", 0x020AAD15, part2::fn_020aad14),
    ("ov1_020aad28", 0x020AAD29, part2::fn_020aad28),
    ("ov1_020aad70", 0x020AAD71, part2::fn_020aad70),
    ("ov1_020aad88", 0x020AAD89, part2::fn_020aad88),
    ("ov1_020aada4", 0x020AADA5, part2::fn_020aada4),
    ("ov1_020aada8", 0x020AADA9, part2::fn_020aada8),
    ("ov1_020aadb4", 0x020AADB5, part2::fn_020aadb4),
    ("ov1_020aadc8", 0x020AADC9, part2::fn_020aadc8),
    ("ov1_020aae68", 0x020AAE69, part2::fn_020aae68),
    ("ov1_020aae74", 0x020AAE75, part2::fn_020aae74),
    ("ov1_020aae84", 0x020AAE85, part2::fn_020aae84),
    ("ov1_020aae8c", 0x020AAE8D, part2::fn_020aae8c),
    ("ov1_020aae94", 0x020AAE95, part2::fn_020aae94),
    ("ov1_020aae9c", 0x020AAE9D, part2::fn_020aae9c),
    ("ov1_020aaed4", 0x020AAED5, part2::fn_020aaed4),
    ("ov1_020aaf3c", 0x020AAF3D, part2::fn_020aaf3c),
    ("ov1_020aaf94", 0x020AAF95, part2::fn_020aaf94),
    ("ov1_020ab030", 0x020AB031, part2::fn_020ab030),
    ("ov1_020ab0cc", 0x020AB0CD, part2::fn_020ab0cc),
    ("ov1_020ab1f8", 0x020AB1F9, part2::fn_020ab1f8),
    ("ov1_020ab228", 0x020AB229, part2::fn_020ab228),
    ("ov1_020ab248", 0x020AB249, part2::fn_020ab248),
    ("ov1_020ab270", 0x020AB271, part2::fn_020ab270),
    ("ov1_020ab280", 0x020AB281, part2::fn_020ab280),
    ("ov1_020ab298", 0x020AB299, part2::fn_020ab298),
    ("ov1_020ab2a4", 0x020AB2A5, part2::fn_020ab2a4),
    ("ov1_020ab338", 0x020AB339, part2::fn_020ab338),
    ("ov1_020ab398", 0x020AB399, part2::fn_020ab398),
    ("ov1_020ab48c", 0x020AB48D, part2::fn_020ab48c),
    ("ov1_020ab568", 0x020AB569, part2::fn_020ab568),
    ("ov1_020ab574", 0x020AB575, part2::fn_020ab574),
    ("ov1_020ab79c", 0x020AB79D, part2::fn_020ab79c),
    ("ov1_020ab7a0", 0x020AB7A1, part2::fn_020ab7a0),
    ("ov1_020ab7d0", 0x020AB7D1, part2::fn_020ab7d0),
    ("ov1_020ab810", 0x020AB811, part2::fn_020ab810),
    ("ov1_020ab8f4", 0x020AB8F5, part2::fn_020ab8f4),
    ("ov1_020ab900", 0x020AB901, part2::fn_020ab900),
    ("ov1_020ab92c", 0x020AB92D, part2::fn_020ab92c),
    ("ov1_020ab980", 0x020AB981, part2::fn_020ab980),
    ("ov1_020ab9e4", 0x020AB9E5, part2::fn_020ab9e4),
    ("ov1_020aba04", 0x020ABA05, part2::fn_020aba04),
    ("ov1_020aba34", 0x020ABA35, part2::fn_020aba34),
    ("ov1_020abc54", 0x020ABC55, part2::fn_020abc54),
    ("ov1_020abc84", 0x020ABC85, part2::fn_020abc84),
    ("ov1_020abc88", 0x020ABC89, part2::fn_020abc88),
    ("ov1_020b0b18", 0x020B0B19, part2::fn_020b0b18),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ov1_hook_table_has_440_unique_thumb_entries() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate ov1 hook name: {name}");
            assert!(addrs.insert(addr), "duplicate ov1 hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
            assert!((0x020A_0520..=0x020B_0B18).contains(&(addr & !1)), "addr out of ov1 range: {addr:#x}");
        }
        assert_eq!(ALL.len(), 440);
    }

    #[test]
    fn shift_with_carry_helpers_match_arm_semantics() {
        let mut cy = 1;
        assert_eq!(arm_lsl_c(0x8000_0001, 0, &mut cy), 0x8000_0001);
        assert_eq!(cy, 1);
        assert_eq!(arm_lsl_c(0x8000_0001, 1, &mut cy), 2);
        assert_eq!(cy, 1);
        assert_eq!(arm_lsl_c(0x8000_0001, 32, &mut cy), 0);
        assert_eq!(cy, 1);
        assert_eq!(arm_lsl_c(0x8000_0001, 33, &mut cy), 0);
        assert_eq!(cy, 0);
        assert_eq!(arm_lsr_c(0x8000_0001, 1, &mut cy), 0x4000_0000);
        assert_eq!(cy, 1);
        assert_eq!(arm_lsr_c(0x8000_0001, 32, &mut cy), 0);
        assert_eq!(cy, 1);
        assert_eq!(arm_asr_c(0x8000_0000, 1, &mut cy), 0xC000_0000);
        assert_eq!(cy, 0);
        assert_eq!(arm_asr_c(0x8000_0000, 32, &mut cy), 0xFFFF_FFFF);
        assert_eq!(cy, 1);
    }
}
