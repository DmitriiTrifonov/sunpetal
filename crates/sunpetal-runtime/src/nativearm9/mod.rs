//! Remaining native game Thumb functions in main `arm9` (`0x0201C5BC..=0x0205AD04`, 212 functions;
//! K-231, step Э9.2, `docs/NATIVE-EFINAL.md`).
//!
//! Covers all remaining game-code Thumb functions executed across `dialog`, `walk`, `menu`,
//! `device`, `title`, and `boot_req` under `SUNPETAL_NATIVE=1` (world/character core, script
//! step/dialogue controller, 2D `.pbg`/`.pobj`/OAM layer, 3D GX wrappers). Behind
//! `SUNPETAL_NATIVE_GAME=1` (included in `SUNPETAL_NATIVE=1`; comma-separated keys for bisection).
#![allow(clippy::all)]
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};

mod part0;
mod part1;

#[inline]
fn arm_iw(x: u32) -> u32 {
    if x & 1 != 0 {
        x
    } else {
        x & !3
    }
}

#[inline]
fn arm_lsr(v: u32, n: u32) -> u32 {
    if n < 32 {
        v >> n
    } else {
        0
    }
}

#[inline]
fn arm_ror(v: u32, n: u32) -> u32 {
    v.rotate_right(n & 31)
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

/// All 212 remaining game Thumb functions in main `arm9`.
pub const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("arm9_0201c5bc", 0x0201C5BD, part0::fn_0201c5bc),
    ("arm9_0201c694", 0x0201C695, part0::fn_0201c694),
    ("arm9_0201c810", 0x0201C811, part0::fn_0201c810),
    ("arm9_0201c900", 0x0201C901, part0::fn_0201c900),
    ("arm9_0201c950", 0x0201C951, part0::fn_0201c950),
    ("arm9_0201ca44", 0x0201CA45, part0::fn_0201ca44),
    ("arm9_0201ca7c", 0x0201CA7D, part0::fn_0201ca7c),
    ("arm9_0201ca9c", 0x0201CA9D, part0::fn_0201ca9c),
    ("arm9_0201cdcc", 0x0201CDCD, part0::fn_0201cdcc),
    ("arm9_0201cfc8", 0x0201CFC9, part0::fn_0201cfc8),
    ("arm9_0201d050", 0x0201D051, part0::fn_0201d050),
    ("arm9_0201d1b4", 0x0201D1B5, part0::fn_0201d1b4),
    ("arm9_0201d2d4", 0x0201D2D5, part0::fn_0201d2d4),
    ("arm9_0201d438", 0x0201D439, part0::fn_0201d438),
    ("arm9_0201d488", 0x0201D489, part0::fn_0201d488),
    ("arm9_0201d498", 0x0201D499, part0::fn_0201d498),
    ("arm9_0201d51c", 0x0201D51D, part0::fn_0201d51c),
    ("arm9_0201d530", 0x0201D531, part0::fn_0201d530),
    ("arm9_0201d54c", 0x0201D54D, part0::fn_0201d54c),
    ("arm9_0201d5a8", 0x0201D5A9, part0::fn_0201d5a8),
    ("arm9_0201d5f4", 0x0201D5F5, part0::fn_0201d5f4),
    ("arm9_0201d660", 0x0201D661, part0::fn_0201d660),
    ("arm9_0201d6f0", 0x0201D6F1, part0::fn_0201d6f0),
    ("arm9_0201d724", 0x0201D725, part0::fn_0201d724),
    ("arm9_0201d778", 0x0201D779, part0::fn_0201d778),
    ("arm9_0201d7a4", 0x0201D7A5, part0::fn_0201d7a4),
    ("arm9_0201d828", 0x0201D829, part0::fn_0201d828),
    ("arm9_0201d868", 0x0201D869, part0::fn_0201d868),
    ("arm9_0201ddd4", 0x0201DDD5, part0::fn_0201ddd4),
    ("arm9_0201e9b0", 0x0201E9B1, part0::fn_0201e9b0),
    ("arm9_0201f228", 0x0201F229, part0::fn_0201f228),
    ("arm9_0201f3a0", 0x0201F3A1, part0::fn_0201f3a0),
    ("arm9_0201f49c", 0x0201F49D, part0::fn_0201f49c),
    ("arm9_0201f6fc", 0x0201F6FD, part0::fn_0201f6fc),
    ("arm9_0201f834", 0x0201F835, part0::fn_0201f834),
    ("arm9_0201f8ac", 0x0201F8AD, part0::fn_0201f8ac),
    ("arm9_0201f8ec", 0x0201F8ED, part0::fn_0201f8ec),
    ("arm9_0201fdc4", 0x0201FDC5, part0::fn_0201fdc4),
    ("arm9_0201fdd8", 0x0201FDD9, part0::fn_0201fdd8),
    ("arm9_0201fe8c", 0x0201FE8D, part0::fn_0201fe8c),
    ("arm9_0201fe94", 0x0201FE95, part0::fn_0201fe94),
    ("arm9_0201ff80", 0x0201FF81, part0::fn_0201ff80),
    ("arm9_0201ffac", 0x0201FFAD, part0::fn_0201ffac),
    ("arm9_0202026c", 0x0202026D, part0::fn_0202026c),
    ("arm9_0202027c", 0x0202027D, part0::fn_0202027c),
    ("arm9_020202e8", 0x020202E9, part0::fn_020202e8),
    ("arm9_020202f8", 0x020202F9, part0::fn_020202f8),
    ("arm9_02020310", 0x02020311, part0::fn_02020310),
    ("arm9_020204c0", 0x020204C1, part0::fn_020204c0),
    ("arm9_020204ec", 0x020204ED, part0::fn_020204ec),
    ("arm9_02020508", 0x02020509, part0::fn_02020508),
    ("arm9_02020538", 0x02020539, part0::fn_02020538),
    ("arm9_0202056c", 0x0202056D, part0::fn_0202056c),
    ("arm9_020205a8", 0x020205A9, part0::fn_020205a8),
    ("arm9_02020aa0", 0x02020AA1, part0::fn_02020aa0),
    ("arm9_02020d50", 0x02020D51, part0::fn_02020d50),
    ("arm9_02020e58", 0x02020E59, part0::fn_02020e58),
    ("arm9_020211ac", 0x020211AD, part0::fn_020211ac),
    ("arm9_020225f8", 0x020225F9, part0::fn_020225f8),
    ("arm9_02022604", 0x02022605, part0::fn_02022604),
    ("arm9_02023744", 0x02023745, part0::fn_02023744),
    ("arm9_020245a4", 0x020245A5, part0::fn_020245a4),
    ("arm9_02024660", 0x02024661, part0::fn_02024660),
    ("arm9_02024a0c", 0x02024A0D, part0::fn_02024a0c),
    ("arm9_02024ad0", 0x02024AD1, part0::fn_02024ad0),
    ("arm9_0202558c", 0x0202558D, part0::fn_0202558c),
    ("arm9_0202561c", 0x0202561D, part0::fn_0202561c),
    ("arm9_02025668", 0x02025669, part0::fn_02025668),
    ("arm9_0202588c", 0x0202588D, part0::fn_0202588c),
    ("arm9_02025e40", 0x02025E41, part0::fn_02025e40),
    ("arm9_02026014", 0x02026015, part0::fn_02026014),
    ("arm9_02026088", 0x02026089, part0::fn_02026088),
    ("arm9_02026214", 0x02026215, part0::fn_02026214),
    ("arm9_02026238", 0x02026239, part0::fn_02026238),
    ("arm9_0202632c", 0x0202632D, part0::fn_0202632c),
    ("arm9_020263dc", 0x020263DD, part0::fn_020263dc),
    ("arm9_02026440", 0x02026441, part0::fn_02026440),
    ("arm9_02026504", 0x02026505, part0::fn_02026504),
    ("arm9_02026c8c", 0x02026C8D, part0::fn_02026c8c),
    ("arm9_02027390", 0x02027391, part0::fn_02027390),
    ("arm9_02027740", 0x02027741, part0::fn_02027740),
    ("arm9_0202854c", 0x0202854D, part0::fn_0202854c),
    ("arm9_020285b4", 0x020285B5, part0::fn_020285b4),
    ("arm9_02028604", 0x02028605, part0::fn_02028604),
    ("arm9_02028680", 0x02028681, part0::fn_02028680),
    ("arm9_02028704", 0x02028705, part0::fn_02028704),
    ("arm9_02028dd4", 0x02028DD5, part0::fn_02028dd4),
    ("arm9_02028f90", 0x02028F91, part0::fn_02028f90),
    ("arm9_020290d4", 0x020290D5, part0::fn_020290d4),
    ("arm9_020292a0", 0x020292A1, part0::fn_020292a0),
    ("arm9_020295c8", 0x020295C9, part0::fn_020295c8),
    ("arm9_02029654", 0x02029655, part0::fn_02029654),
    ("arm9_0202a030", 0x0202A031, part0::fn_0202a030),
    ("arm9_0202b598", 0x0202B599, part0::fn_0202b598),
    ("arm9_0202b5fc", 0x0202B5FD, part0::fn_0202b5fc),
    ("arm9_0202ba20", 0x0202BA21, part0::fn_0202ba20),
    ("arm9_0202ba3c", 0x0202BA3D, part0::fn_0202ba3c),
    ("arm9_0202ba98", 0x0202BA99, part0::fn_0202ba98),
    ("arm9_0202bac0", 0x0202BAC1, part0::fn_0202bac0),
    ("arm9_0202baec", 0x0202BAED, part0::fn_0202baec),
    ("arm9_0202bb58", 0x0202BB59, part0::fn_0202bb58),
    ("arm9_0202bbc4", 0x0202BBC5, part0::fn_0202bbc4),
    ("arm9_0202bc04", 0x0202BC05, part0::fn_0202bc04),
    ("arm9_0202bcc8", 0x0202BCC9, part0::fn_0202bcc8),
    ("arm9_0202bd10", 0x0202BD11, part0::fn_0202bd10),
    ("arm9_0202bd1c", 0x0202BD1D, part0::fn_0202bd1c),
    ("arm9_0202bd90", 0x0202BD91, part1::fn_0202bd90),
    ("arm9_0202bda4", 0x0202BDA5, part1::fn_0202bda4),
    ("arm9_0202bdb0", 0x0202BDB1, part1::fn_0202bdb0),
    ("arm9_0202be3c", 0x0202BE3D, part1::fn_0202be3c),
    ("arm9_0202bf44", 0x0202BF45, part1::fn_0202bf44),
    ("arm9_0202bf70", 0x0202BF71, part1::fn_0202bf70),
    ("arm9_0202bf84", 0x0202BF85, part1::fn_0202bf84),
    ("arm9_0202bf94", 0x0202BF95, part1::fn_0202bf94),
    ("arm9_0202bfa4", 0x0202BFA5, part1::fn_0202bfa4),
    ("arm9_0202bfac", 0x0202BFAD, part1::fn_0202bfac),
    ("arm9_0202bfb4", 0x0202BFB5, part1::fn_0202bfb4),
    ("arm9_0202bfcc", 0x0202BFCD, part1::fn_0202bfcc),
    ("arm9_0202c028", 0x0202C029, part1::fn_0202c028),
    ("arm9_0202c054", 0x0202C055, part1::fn_0202c054),
    ("arm9_0202c084", 0x0202C085, part1::fn_0202c084),
    ("arm9_0202c16c", 0x0202C16D, part1::fn_0202c16c),
    ("arm9_0202c234", 0x0202C235, part1::fn_0202c234),
    ("arm9_0202c314", 0x0202C315, part1::fn_0202c314),
    ("arm9_0202c3c8", 0x0202C3C9, part1::fn_0202c3c8),
    ("arm9_0202c3e4", 0x0202C3E5, part1::fn_0202c3e4),
    ("arm9_0202c454", 0x0202C455, part1::fn_0202c454),
    ("arm9_0202ca60", 0x0202CA61, part1::fn_0202ca60),
    ("arm9_0202caac", 0x0202CAAD, part1::fn_0202caac),
    ("arm9_0203f76c", 0x0203F76D, part1::fn_0203f76c),
    ("arm9_02045bc4", 0x02045BC5, part1::fn_02045bc4),
    ("arm9_02046914", 0x02046915, part1::fn_02046914),
    ("arm9_0204695c", 0x0204695D, part1::fn_0204695c),
    ("arm9_02046fd4", 0x02046FD5, part1::fn_02046fd4),
    ("arm9_0204ad40", 0x0204AD41, part1::fn_0204ad40),
    ("arm9_0204afec", 0x0204AFED, part1::fn_0204afec),
    ("arm9_0204c504", 0x0204C505, part1::fn_0204c504),
    ("arm9_0204c5fc", 0x0204C5FD, part1::fn_0204c5fc),
    ("arm9_0204c684", 0x0204C685, part1::fn_0204c684),
    ("arm9_0204c704", 0x0204C705, part1::fn_0204c704),
    ("arm9_0204c960", 0x0204C961, part1::fn_0204c960),
    ("arm9_0204ca10", 0x0204CA11, part1::fn_0204ca10),
    ("arm9_0204cbcc", 0x0204CBCD, part1::fn_0204cbcc),
    ("arm9_0204cc5c", 0x0204CC5D, part1::fn_0204cc5c),
    ("arm9_0204dae8", 0x0204DAE9, part1::fn_0204dae8),
    ("arm9_0204dbb0", 0x0204DBB1, part1::fn_0204dbb0),
    ("arm9_0204dc8c", 0x0204DC8D, part1::fn_0204dc8c),
    ("arm9_0204dcd4", 0x0204DCD5, part1::fn_0204dcd4),
    ("arm9_0204dd00", 0x0204DD01, part1::fn_0204dd00),
    ("arm9_0204dd54", 0x0204DD55, part1::fn_0204dd54),
    ("arm9_0204dd60", 0x0204DD61, part1::fn_0204dd60),
    ("arm9_0204dd7c", 0x0204DD7D, part1::fn_0204dd7c),
    ("arm9_0204dd94", 0x0204DD95, part1::fn_0204dd94),
    ("arm9_0204dda0", 0x0204DDA1, part1::fn_0204dda0),
    ("arm9_0204ddc8", 0x0204DDC9, part1::fn_0204ddc8),
    ("arm9_0204de20", 0x0204DE21, part1::fn_0204de20),
    ("arm9_0204de30", 0x0204DE31, part1::fn_0204de30),
    ("arm9_0204de38", 0x0204DE39, part1::fn_0204de38),
    ("arm9_0204de54", 0x0204DE55, part1::fn_0204de54),
    ("arm9_0204e2e0", 0x0204E2E1, part1::fn_0204e2e0),
    ("arm9_0204e34c", 0x0204E34D, part1::fn_0204e34c),
    ("arm9_0204e3fc", 0x0204E3FD, part1::fn_0204e3fc),
    ("arm9_0204e408", 0x0204E409, part1::fn_0204e408),
    ("arm9_0204e5e8", 0x0204E5E9, part1::fn_0204e5e8),
    ("arm9_0204f7e0", 0x0204F7E1, part1::fn_0204f7e0),
    ("arm9_0204f7f0", 0x0204F7F1, part1::fn_0204f7f0),
    ("arm9_020503e0", 0x020503E1, part1::fn_020503e0),
    ("arm9_020504cc", 0x020504CD, part1::fn_020504cc),
    ("arm9_020504d8", 0x020504D9, part1::fn_020504d8),
    ("arm9_02050528", 0x02050529, part1::fn_02050528),
    ("arm9_02050580", 0x02050581, part1::fn_02050580),
    ("arm9_020505a0", 0x020505A1, part1::fn_020505a0),
    ("arm9_020506d0", 0x020506D1, part1::fn_020506d0),
    ("arm9_020506f4", 0x020506F5, part1::fn_020506f4),
    ("arm9_02050704", 0x02050705, part1::fn_02050704),
    ("arm9_02050720", 0x02050721, part1::fn_02050720),
    ("arm9_020507cc", 0x020507CD, part1::fn_020507cc),
    ("arm9_02050804", 0x02050805, part1::fn_02050804),
    ("arm9_020508a0", 0x020508A1, part1::fn_020508a0),
    ("arm9_02050a10", 0x02050A11, part1::fn_02050a10),
    ("arm9_02050ca4", 0x02050CA5, part1::fn_02050ca4),
    ("arm9_02050e6c", 0x02050E6D, part1::fn_02050e6c),
    ("arm9_020510ec", 0x020510ED, part1::fn_020510ec),
    ("arm9_02053104", 0x02053105, part1::fn_02053104),
    ("arm9_020532b0", 0x020532B1, part1::fn_020532b0),
    ("arm9_020532c0", 0x020532C1, part1::fn_020532c0),
    ("arm9_020541d0", 0x020541D1, part1::fn_020541d0),
    ("arm9_02054348", 0x02054349, part1::fn_02054348),
    ("arm9_02054608", 0x02054609, part1::fn_02054608),
    ("arm9_02055aec", 0x02055AED, part1::fn_02055aec),
    ("arm9_020578f8", 0x020578F9, part1::fn_020578f8),
    ("arm9_02057910", 0x02057911, part1::fn_02057910),
    ("arm9_02057bd0", 0x02057BD1, part1::fn_02057bd0),
    ("arm9_02057c10", 0x02057C11, part1::fn_02057c10),
    ("arm9_02057d80", 0x02057D81, part1::fn_02057d80),
    ("arm9_02057dc0", 0x02057DC1, part1::fn_02057dc0),
    ("arm9_02057dc8", 0x02057DC9, part1::fn_02057dc8),
    ("arm9_02057de0", 0x02057DE1, part1::fn_02057de0),
    ("arm9_02057df0", 0x02057DF1, part1::fn_02057df0),
    ("arm9_02057e18", 0x02057E19, part1::fn_02057e18),
    ("arm9_02057e30", 0x02057E31, part1::fn_02057e30),
    ("arm9_02059e04", 0x02059E05, part1::fn_02059e04),
    ("arm9_0205a5c0", 0x0205A5C1, part1::fn_0205a5c0),
    ("arm9_0205a6c4", 0x0205A6C5, part1::fn_0205a6c4),
    ("arm9_0205a970", 0x0205A971, part1::fn_0205a970),
    ("arm9_0205a9c4", 0x0205A9C5, part1::fn_0205a9c4),
    ("arm9_0205ac20", 0x0205AC21, part1::fn_0205ac20),
    ("arm9_0205ac38", 0x0205AC39, part1::fn_0205ac38),
    ("arm9_0205ac4c", 0x0205AC4D, part1::fn_0205ac4c),
    ("arm9_0205ac80", 0x0205AC81, part1::fn_0205ac80),
    ("arm9_0205accc", 0x0205ACCD, part1::fn_0205accc),
    ("arm9_0205ad04", 0x0205AD05, part1::fn_0205ad04),
];

/// Whether `SUNPETAL_NATIVE_GAME` (or the `SUNPETAL_NATIVE` umbrella) requests these hooks.
pub fn enabled() -> bool {
    match std::env::var("SUNPETAL_NATIVE_GAME") {
        Ok(v) if v == "0" || v.is_empty() => false,
        Ok(_) => true,
        Err(_) => crate::nativeflag::all(),
    }
}

/// Installs the selected main-`arm9` game hooks (`SUNPETAL_NATIVE_GAME=1` or comma-separated keys).
pub fn install() -> usize {
    let raw = std::env::var("SUNPETAL_NATIVE_GAME").ok();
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
    fn arm9_game_hook_table_has_212_unique_thumb_entries() {
        use std::collections::HashSet;
        let mut names = HashSet::new();
        let mut addrs = HashSet::new();
        for &(name, addr, _) in ALL {
            assert!(names.insert(name), "duplicate arm9 hook name: {name}");
            assert!(addrs.insert(addr), "duplicate arm9 hook addr: {addr:#x}");
            assert_eq!(addr & 1, 1, "expected Thumb key for {name}: {addr:#x}");
            let a = addr & !1;
            assert!((0x0201_C520..0x0203_3180).contains(&a) || (0x0203_F020..0x0206_0000).contains(&a), "addr out of arm9 game ranges: {addr:#x}");
        }
        assert_eq!(ALL.len(), 212);
    }

    #[test]
    fn shift_and_rotate_helpers_match_arm_semantics() {
        assert_eq!(arm_lsr(0x8000_0001, 1), 0x4000_0000);
        assert_eq!(arm_lsr(0x8000_0001, 32), 0);
        assert_eq!(arm_ror(0x8000_0001, 1), 0xC000_0000);
        assert_eq!(arm_ror(0x1234_5678, 32), 0x1234_5678);
    }
}
