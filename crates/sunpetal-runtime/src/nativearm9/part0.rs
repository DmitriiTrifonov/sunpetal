//! Part 0 of remaining native game code in main `arm9` (106 Thumb functions).
#![allow(clippy::all, unused_parens, unused_variables, unreachable_code)]
use super::*;

pub(super) unsafe extern "C" fn fn_0201c5bc(c: *mut Cpu) {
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
                (*c).r[0] = 0x04000006u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x02069B70u32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                {
                    let a = (*c).r[1];
                    let b = 0xC8u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x105u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x02061E64u32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                if !call_fn(c, 0x0203E20Cu32, 0x0201C5E1u32) {
                    return;
                }
                (*c).r[0] = 0x02061E64u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x02061E64u32;
                (*c).r[1] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                (*c).r[3] = 0x027E0000u32;
                (*c).r[1] = 0x3FF8u32;
                (*c).r[0] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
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

pub(super) unsafe extern "C" fn fn_0201c694(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = 0x02069B8Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 1;
            }
            1 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201c810(c: *mut Cpu) {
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
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[5]);
                (*c).r[1] = 0x3u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
                (*c).r[2] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 8);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[2] = ((*c).r[2] << 8);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ((*c).r[1] << 20);
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[4] = (*c).r[4] | ((*c).r[1]);
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 8);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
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
                (*c).r[1] = ((*c).r[1] << 1);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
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
                (*c).r[1] = 0x3u32;
                (*c).r[1] = ((*c).r[1] << 8);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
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
                (*c).r[1] = 0x01FF0000u32;
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[7] = ((*c).r[0] >> 24);
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x78u32));
                (*c).r[1] = ((*c).r[1] >> 16);
                (*c).r[0] = ((*c).r[0] << 26);
                (*c).r[0] = ((*c).r[0] >> 31);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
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
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0xCu32));
                (*c).r[0] = (((*c).r[0] as i32) >> 12) as u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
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
                if !call_fn(c, 0x0201C779u32, 0x0201C86Fu32) {
                    return;
                }
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 28);
                (*c).r[4] = (*c).r[4] | ((*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[2].wrapping_sub((*c).r[1]);
                (*c).r[1] = 0x0u32;
                (*c).r[1] = !((*c).r[1]);
                (*c).r[1] = (*c).r[2].wrapping_mul((*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_sub((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x78u32));
                (*c).r[0] = ((*c).r[0] << 25);
                (*c).r[0] = ((*c).r[0] >> 31);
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
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x10u32));
                (*c).r[6] = (((*c).r[0] as i32) >> 12) as u32;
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
                if !call_fn(c, 0x0201C6E1u32, 0x0201C89Du32) {
                    return;
                }
                (*c).r[1] = 0x2u32;
                (*c).r[1] = ((*c).r[1] << 28);
                (*c).r[4] = (*c).r[4] | ((*c).r[1]);
                (*c).r[1] = 0x0u32;
                (*c).r[2] = (*c).r[7].wrapping_sub((*c).r[6]);
                (*c).r[1] = !((*c).r[1]);
                (*c).r[1] = (*c).r[2].wrapping_mul((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[6]);
                (*c).r[7] = (*c).r[1].wrapping_sub((*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 8);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                (*c).r[0] = ((*c).r[0] << 8);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5]);
                (*c).r[0] = 0xC1FFFCFFu32;
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 5;
                continue;
                blk = 4;
            }
            4 => {
                (*c).r[2] = ldr32(c, (*c).r[5]);
                (*c).r[1] = 0xC1FFFCFFu32;
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = (*c).r[1] & ((*c).r[2]);
                (*c).r[0] = ((*c).r[0] << 25);
                (*c).r[1] = (*c).r[1] | ((*c).r[4]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 5;
            }
            5 => {
                (*c).r[2] = ldr32(c, (*c).r[5]);
                (*c).r[1] = 0xFE00FF00u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[2] & ((*c).r[1]);
                (*c).r[1] = ((*c).r[7] << 24);
                (*c).r[0] = ((*c).r[0] << 23);
                (*c).r[1] = ((*c).r[1] >> 24);
                {
                    let b = ((*c).r[0] >> 7);
                    let cf = (((*c).r[0] >> 6) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[1] = (*c).r[1] | ((*c).r[2]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 6;
            }
            6 => {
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

pub(super) unsafe extern "C" fn fn_0201c900(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[2] = 0x4844u32;
                (*c).r[3] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[2] = 0x5Cu32;
                (*c).r[2] = (*c).r[1].wrapping_mul((*c).r[2]);
                (*c).r[1] = (*c).r[3].wrapping_add((*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[3] = (((*c).r[2] as i32) >> 20) as u32;
                (*c).r[2] = 0x3u32;
                (*c).r[2] = (*c).r[2] & ((*c).r[3]);
                {
                    let a = (*c).r[2];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[2];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[2].wrapping_add(0x0201C91Cu32);
                (*c).r[2] = ldrh(c, (*c).r[2].wrapping_add(0x6u32));
                (*c).r[2] = ((*c).r[2] << 16);
                {
                    let b = (((*c).r[2] as i32) >> 16) as u32;
                    let cf = (((*c).r[2] >> 15) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x0201C924u32.wrapping_add((*c).r[2]) & !1u32) | 1u32;
                    match x {
                        0x0201C92Bu32 => {
                            blk = 1;
                            continue;
                        }
                        0x0201C933u32 => {
                            blk = 2;
                            continue;
                        }
                        0x0201C93Bu32 => {
                            blk = 3;
                            continue;
                        }
                        0x0201C943u32 => {
                            blk = 4;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x1Fu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[0] >> 5);
                    let cf = (((*c).r[0] >> 4) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x3Fu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[0] >> 6);
                    let cf = (((*c).r[0] >> 5) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x7Fu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[0] >> 7);
                    let cf = (((*c).r[0] >> 6) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0xFFu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[0] >> 8);
                    let cf = (((*c).r[0] >> 7) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                blk = 5;
            }
            5 => {
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201c950(c: *mut Cpu) {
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
                (*c).r[1] = 0x542Cu32;
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[1].wrapping_sub(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                (*c).r[2] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = ((*c).r[0] << 3);
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[1]);
                (*c).r[3] = 0x2u32;
                (*c).r[2] = 0xFFFFFCFFu32;
                (*c).r[5] = 0x5428u32;
                (*c).r[3] = ((*c).r[3] << 8);
                blk = 1;
            }
            1 => {
                (*c).r[6] = ldr32(c, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] | ((*c).r[3]);
                st32(c, (*c).r[1] & !3u32, (*c).r[6]);
                (*c).r[6] = ldr32(c, (*c).r[4].wrapping_add((*c).r[5]));
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                {
                    let a = (*c).r[0];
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x542Cu32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[1] = 0x1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[1] << 10);
                    let cf = (((*c).r[1] >> 22) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02007874u32, 0x0201C995u32) {
                    return;
                }
                (*c).r[3] = 0x5434u32;
                (*c).r[0] = 0x4808u32;
                (*c).r[2] = (*c).r[4].wrapping_add((*c).r[3]);
                {
                    let a = (*c).r[3];
                    let b = 0xCu32;
                    let r = a.wrapping_sub(b);
                    (*c).r[3] = r;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[3]));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = 0x0u32;
                {
                    let b = ((*c).r[3] << 3);
                    let cf = (((*c).r[3] >> 29) & 1u32);
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0203E26Cu32, 0x0201C9A9u32) {
                    return;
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

pub(super) unsafe extern "C" fn fn_0201ca44(c: *mut Cpu) {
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
                (*c).r[3] = 0x542Cu32;
                (*c).r[5] = 0x0u32;
                (*c).r[2] = (*c).r[3].wrapping_sub(0x4u32);
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add((*c).r[3]));
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ((*c).r[4] << 3);
                (*c).r[4] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[5] = ldr32(c, (*c).r[1]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x8u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[2]) & !3u32, (*c).r[5]);
                (*c).r[2] = ldrh(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xCu32);
                st16(c, (*c).r[4].wrapping_add((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[3]));
                (*c).r[5] = 0x1u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, (*c).r[0].wrapping_add((*c).r[3]) & !3u32, (*c).r[1]);
                blk = 1;
            }
            1 => {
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
                    (*c).r[13] = b0.wrapping_add(8);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201ca7c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x7Cu32);
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 31);
                {
                    let b = ((*c).r[1] >> 31);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                {
                    let a = (*c).r[2];
                    let b = 0x80u32;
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
                (*c).r[0] = 0x0u32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201ca9c(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[3];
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
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ((*c).r[3] << 16);
                {
                    let b = ((*c).r[1] >> 16);
                    let cf = (((*c).r[1] >> 15) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02031C18u32, 0x0201CAB1u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020329CCu32, 0x0201CABBu32) {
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

pub(super) unsafe extern "C" fn fn_0201cdcc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[2] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[2];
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
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 4;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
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
                blk = 2;
            }
            2 => {
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 2;
                    continue;
                }
                blk = 3;
            }
            3 => {
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                st32(c, (*c).r[2].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                blk = 4;
            }
            4 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201cfc8(c: *mut Cpu) {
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
                    st32(c, a.wrapping_add(12), (*c).r[7]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
                (*c).r[12] = (*c).r[3];
                (*c).r[3] = ldr32(c, (*c).r[1]);
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = ((*c).r[3] << 16);
                (*c).r[4] = ((*c).r[4] >> 30);
                (*c).r[0] = ((*c).r[3] >> 30);
                (*c).r[4] = ((*c).r[4] << 2);
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[4]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[7].wrapping_add(0xCu32));
                (*c).r[5] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[6] = (((*c).r[2] as i32) >> 12) as u32;
                (*c).r[2] = 0xFE00FFFFu32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[2] = ((*c).r[3] << 7);
                (*c).r[2] = ((*c).r[2] >> 23);
                (*c).r[4] = (*c).r[2].wrapping_sub((*c).r[6]);
                (*c).r[2] = 0x020604C4u32;
                (*c).r[3] = ((*c).r[0] << 3);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add((*c).r[3]));
                (*c).r[3] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[2] = 0x0u32.wrapping_sub((*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_add((*c).r[6]);
                (*c).r[2] = ((*c).r[2] << 23);
                (*c).r[2] = ((*c).r[2] >> 7);
                (*c).r[3] = (*c).r[3] | ((*c).r[2]);
                (*c).r[2] = 0x1u32;
                (*c).r[2] = ((*c).r[2] << 28);
                (*c).r[2] = (*c).r[2] | ((*c).r[3]);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                blk = 1;
            }
            1 => {
                (*c).r[2] = (*c).r[12];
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
                    blk = 2;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[7].wrapping_add(0x10u32));
                (*c).r[5] = ldr32(c, (*c).r[1]);
                (*c).r[3] = (((*c).r[2] as i32) >> 12) as u32;
                (*c).r[4] = 0xFFu32;
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2] & !((*c).r[4]);
                (*c).r[4] = ((*c).r[5] << 24);
                (*c).r[4] = ((*c).r[4] >> 24);
                (*c).r[5] = (*c).r[4].wrapping_sub((*c).r[3]);
                (*c).r[4] = ((*c).r[0] << 3);
                (*c).r[0] = 0x020604C8u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[4]));
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[3];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[0] = ((*c).r[0] >> 24);
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[0] = ((*c).r[0] >> 24);
                (*c).r[2] = (*c).r[2] | ((*c).r[0]);
                (*c).r[0] = 0x2u32;
                {
                    let b = ((*c).r[0] << 28);
                    let cf = (((*c).r[0] >> 4) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[5] = ld32(c, a.wrapping_add(4));
                    (*c).r[6] = ld32(c, a.wrapping_add(8));
                    (*c).r[7] = ld32(c, a.wrapping_add(12));
                    (*c).r[13] = b0.wrapping_add(16);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201d050(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[2] = 0x02060488u32;
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[2] = b0.wrapping_add(8);
                }
                (*c).r[3] = (*c).r[13].wrapping_add(0x18u32);
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                (*c).r[0] = ldr32(c, (*c).r[2]);
                (*c).r[7] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x4844u32;
                (*c).r[0] = (*c).r[6].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x5Cu32;
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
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
                if !call_fn(c, 0x0201C901u32, 0x0201D083u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                (*c).r[0] = ((*c).r[0] << 28);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13]);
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
                    blk = 15;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x20u32);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).r[1] = 0x4804u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[6].wrapping_add((*c).r[1]));
                (*c).r[2] = ((*c).r[1] << 2);
                (*c).r[1] = (*c).r[13].wrapping_add(0x18u32);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[2]);
                {
                    let a = (*c).r[1];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[1]);
                if !call_fn(c, 0x020324DCu32, 0x0201D0C9u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0xFFFFFC00u32;
                (*c).r[1] = ((*c).r[1] >> 6);
                (*c).r[0] = (*c).r[0] & ((*c).r[2]);
                (*c).r[2] = ((*c).r[2] << 22);
                (*c).r[2] = ((*c).r[2] >> 22);
                (*c).r[2] = (*c).r[2].wrapping_add((*c).r[1]);
                (*c).r[1] = 0x3FFu32;
                (*c).r[1] = (*c).r[1] & ((*c).r[2]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x3u32;
                (*c).r[1] = ldr32(c, (*c).r[4]);
                (*c).r[0] = ((*c).r[0] << 10);
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                (*c).r[0] = ((*c).r[0] >> 10);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                blk = 7;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x2u32;
                blk = 8;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x3u32;
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                blk = 8;
            }
            8 => {
                (*c).r[1] = 0x0u32;
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[3];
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
                blk = 9;
            }
            9 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = ((*c).r[1] << 16);
                (*c).r[3] = ((*c).r[1] >> 28);
                blk = 10;
            }
            10 => {
                (*c).r[2] = ldr32(c, (*c).r[4]);
                (*c).r[1] = 0xFFFFF3FFu32;
                (*c).r[0] = ((*c).r[0] << 10);
                (*c).r[1] = (*c).r[1] & ((*c).r[2]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                (*c).r[1] = ldrh(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0xFFFF0FFFu32;
                (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = ((*c).r[3] << 12);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st16(c, (*c).r[4].wrapping_add(0x4u32) & !1u32, (*c).r[0]);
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
                if !call_fn(c, 0x0201C811u32, 0x0201D133u32) {
                    return;
                }
                (*c).r[1] = ldrh(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0xFFFFF3FFu32;
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x70u32));
                (*c).r[0] = ((*c).r[0] << 10);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st16(c, (*c).r[4].wrapping_add(0x4u32) & !1u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                (*c).r[1] = ((*c).r[0] << 23);
                {
                    let b = ((*c).r[1] >> 31);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = ((*c).r[0] << 22);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                blk = 11;
            }
            11 => {
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[3] = ((*c).r[3] << 22);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[3] >> 31);
                    let cf = (((*c).r[3] >> 30) & 1u32);
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201CFC9u32, 0x0201D15Du32) {
                    return;
                }
                blk = 12;
            }
            12 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                (*c).r[1] = ldr32(c, (*c).r[4]);
                (*c).r[0] = ((*c).r[0] << 21);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 12);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                blk = 14;
                continue;
                blk = 13;
            }
            13 => {
                (*c).r[0] = 0xFFFFEFFFu32;
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                blk = 14;
            }
            14 => {
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x0201CA45u32, 0x0201D17Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[4] = (*c).r[4].wrapping_add(0x8u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[13]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 3;
                    continue;
                }
                blk = 15;
            }
            15 => {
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

pub(super) unsafe extern "C" fn fn_0201d1b4(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_sub(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_sub(0x38u32);
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x84u32);
                (*c).r[6] = ldr32(c, (*c).r[1]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x88u32);
                (*c).r[4] = ldr32(c, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[7] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = ((*c).r[1] << 31);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                {
                    let b = ((*c).r[1] >> 31);
                    let cf = (((*c).r[1] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[6];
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
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[1];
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
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 4;
                    continue;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                (*c).r[1] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x7Cu32));
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x80u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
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
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                blk = 6;
            }
            6 => {
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x80u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x20u32);
                if !call_fn(c, 0x02000DC5u32, 0x0201D225u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x20u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x10u32);
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x0201D22Fu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x20u32);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02000DD0u32, 0x0201D23Bu32) {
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
                if !call_fn(c, 0x0200294Cu32, 0x0201D241u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x0200294Cu32, 0x0201D249u32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[13].wrapping_add(0x10u32);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02000DD0u32, 0x0201D255u32) {
                    return;
                }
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
                (*c).r[1] = (*c).r[13].wrapping_add(0x10u32);
                if !call_fn(c, 0x0201C9F5u32, 0x0201D25Du32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[13].wrapping_add(0x20u32);
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[6] = 0x0u32;
                (*c).r[4] = (*c).r[6].wrapping_add(0x0u32);
                blk = 8;
            }
            8 => {
                (*c).r[0] = (*c).r[7].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x0201D779u32, 0x0201D26Fu32) {
                    return;
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x4804u32;
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[3] = 0x0u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x30u32);
                {
                    let b = 0x80u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[3]);
                if !call_fn(c, 0x02032A9Cu32, 0x0201D289u32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[7].wrapping_add(0x0u32);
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
                (*c).r[2] = (*c).r[13].wrapping_add(0x30u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[4]);
                if !call_fn(c, 0x0201CDF5u32, 0x0201D297u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_add(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_add(0x38u32);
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
                blk = 9;
            }
            9 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ((*c).r[6] << 16);
                (*c).r[0] = ((*c).r[0] >> 16);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[1] = 0x80u32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x30u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02032A9Cu32, 0x0201D2B9u32) {
                    return;
                }
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[7].wrapping_add(0x0u32);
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
                (*c).r[2] = (*c).r[13].wrapping_add(0x30u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[6]);
                if !call_fn(c, 0x0201D051u32, 0x0201D2C7u32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_add(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_add(0x38u32);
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

pub(super) unsafe extern "C" fn fn_0201d2d4(c: *mut Cpu) {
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
    st32(c, (*c).r[13] & !3u32, (*c).r[1]);
    (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
    {
        let a = (*c).r[3];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[6] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0201CA7Du32, 0x0201D2E5u32) {
        return;
    }
    (*c).r[1] = 0x90u32;
    (*c).r[2] = (*c).r[5].wrapping_add(0x4u32);
    (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
    (*c).r[4] = (*c).r[2].wrapping_add((*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x78u32));
    (*c).r[0] = 0x1u32;
    (*c).r[1] = (*c).r[1] & !((*c).r[0]);
    (*c).r[0] = 0x1u32;
    (*c).r[1] = (*c).r[1] | ((*c).r[0]);
    (*c).r[0] = 0x2u32;
    (*c).r[0] = (*c).r[0] | ((*c).r[1]);
    (*c).r[1] = 0x4u32;
    (*c).r[0] = (*c).r[0] | ((*c).r[1]);
    (*c).r[2] = 0x8u32;
    (*c).r[0] = (*c).r[0] & !((*c).r[2]);
    (*c).r[2] = 0x20u32;
    (*c).r[0] = (*c).r[0] & !((*c).r[2]);
    (*c).r[2] = 0x40u32;
    (*c).r[0] = (*c).r[0] & !((*c).r[2]);
    (*c).r[2] = 0x10u32;
    (*c).r[0] = (*c).r[0] & !((*c).r[2]);
    (*c).r[2] = ((*c).r[7] << 31);
    (*c).r[2] = ((*c).r[2] >> 27);
    (*c).r[0] = (*c).r[0] | ((*c).r[2]);
    st32(c, (*c).r[4].wrapping_add(0x78u32) & !3u32, (*c).r[0]);
    (*c).r[1] = ((*c).r[1] << 10);
    (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
    st32(c, (*c).r[4].wrapping_add(0x7Cu32) & !3u32, (*c).r[1]);
    (*c).r[0] = 0x0u32;
    (*c).r[2] = (*c).r[2].wrapping_add(0x80u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[0]);
    (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x84u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x88u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[1] = (*c).r[0].wrapping_sub(0x1u32);
    st32(c, (*c).r[4].wrapping_add(0x6Cu32) & !3u32, (*c).r[1]);
    (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
    st32(c, (*c).r[4].wrapping_add(0x70u32) & !3u32, (*c).r[0]);
    (*c).r[1] = (*c).r[1].wrapping_add(0x8Cu32);
    st32(c, (*c).r[1] & !3u32, (*c).r[6]);
    (*c).r[1] = 0x4844u32;
    st8(c, (*c).r[4].wrapping_add(0xCu32), (*c).r[0]);
    (*c).r[2] = (*c).r[5].wrapping_add((*c).r[1]);
    (*c).r[1] = 0x5Cu32;
    (*c).r[1] = (*c).r[6].wrapping_mul((*c).r[1]);
    (*c).r[2] = (*c).r[2].wrapping_add((*c).r[1]);
    (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = (*c).r[1].wrapping_add(0xCu32);
    st8(c, (*c).r[1].wrapping_add(0x1u32), (*c).r[0]);
    st8(c, (*c).r[1].wrapping_add(0x2u32), (*c).r[0]);
    st8(c, (*c).r[1].wrapping_add(0x3u32), (*c).r[0]);
    st8(c, (*c).r[1].wrapping_add(0x4u32), (*c).r[0]);
    st8(c, (*c).r[1].wrapping_add(0x5u32), (*c).r[0]);
    st8(c, (*c).r[1].wrapping_add(0x6u32), (*c).r[0]);
    st8(c, (*c).r[1].wrapping_add(0x7u32), (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add(0x10u32));
    (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0xCu32));
    (*c).r[3] = ldr32(c, (*c).r[13]);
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
    if !call_fn(c, 0x0201CA9Du32, 0x0201D369u32) {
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
    if !call_fn(c, 0x0201CDCDu32, 0x0201D371u32) {
        return;
    }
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

pub(super) unsafe extern "C" fn fn_0201d438(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    {
        let a = (*c).r[2];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[3] = r;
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
    if !call_fn(c, 0x0201D2D5u32, 0x0201D443u32) {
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

pub(super) unsafe extern "C" fn fn_0201d488(c: *mut Cpu) {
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
    if !call_fn(c, 0x0201D499u32, 0x0201D491u32) {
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
    if !call_fn(c, 0x0201D51Du32, 0x0201D497u32) {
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

pub(super) unsafe extern "C" fn fn_0201d498(c: *mut Cpu) {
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
                (*c).r[1] = 0x5420u32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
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
                (*c).r[0] = 0x4804u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x10u32;
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 8);
                (*c).r[1] = (*c).r[1] | ((*c).r[0]);
                (*c).r[0] = 0x04001052u32;
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x10u32;
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 8);
                (*c).r[1] = (*c).r[1] | ((*c).r[0]);
                (*c).r[0] = 0x04000052u32;
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                (*c).r[4] = ldr32(c, (*c).r[5]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[6] = 0x1u32;
                (*c).r[6] = ((*c).r[6] << 12);
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x78u32));
                (*c).r[0] = ((*c).r[0] << 29);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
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
                if !call_fn(c, 0x0201D1B5u32, 0x0201D4E9u32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x78u32));
                (*c).r[0] = ((*c).r[0] << 30);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x14u32);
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
                if !call_fn(c, 0x02032A5Cu32, 0x0201D4FBu32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[4] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 3;
                    continue;
                }
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x5430u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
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

pub(super) unsafe extern "C" fn fn_0201d51c(c: *mut Cpu) {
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
                (*c).r[1] = 0x4804u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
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
                    blk = 1;
                    continue;
                }
                if !call_fn(c, 0x0201C951u32, 0x0201D52Bu32) {
                    return;
                }
                blk = 1;
            }
            1 => {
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

pub(super) unsafe extern "C" fn fn_0201d530(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[3] = 0x90u32;
                (*c).r[3] = (*c).r[1].wrapping_mul((*c).r[3]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x10u32);
                (*c).r[3] = (*c).r[0].wrapping_add((*c).r[3]);
                (*c).r[1] = 0x8u32;
                blk = 1;
            }
            1 => {
                (*c).r[0] = ld8(c, (*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                st8(c, (*c).r[3], (*c).r[0]);
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 2;
            }
            2 => {
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201d54c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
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
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 1;
            }
            1 => {
                (*c).r[2] = 0x90u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x10u32);
                (*c).r[2] = (*c).r[1].wrapping_mul((*c).r[2]);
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201d5a8(c: *mut Cpu) {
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
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x90u32;
                (*c).r[4] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[0].wrapping_mul((*c).r[4]);
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[5].wrapping_add((*c).r[4]);
                (*c).r[0] = 0x4844u32;
                (*c).r[2] = (*c).r[2].wrapping_add(0x90u32);
                (*c).r[7] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[3] = ldr32(c, (*c).r[2]);
                (*c).r[2] = 0x5Cu32;
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[2] = (*c).r[3].wrapping_mul((*c).r[2]);
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[2]);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = ((*c).r[1] << 16);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
                {
                    let b = ((*c).r[1] >> 16);
                    let cf = (((*c).r[1] >> 15) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02031C18u32, 0x0201D5D7u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[5] = (*c).r[5].wrapping_add(0x18u32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[4];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02032A08u32, 0x0201D5E5u32) {
                    return;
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
                blk = 1;
            }
            1 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x18u32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[4];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02032A20u32, 0x0201D5EFu32) {
                    return;
                }
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_0201d5f4(c: *mut Cpu) {
    (*c).r[2] = (*c).r[0].wrapping_add(0x4u32);
    (*c).r[0] = 0x90u32;
    (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
    (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
    (*c).r[3] = 0x02032A7Cu32;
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
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_0201d660(c: *mut Cpu) {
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
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[4] = 0x1u32;
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[4] = 0x0u32;
                blk = 2;
            }
            2 => {
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = 0x90u32;
                {
                    let a = (*c).r[0];
                    let b = 0x7Cu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = (*c).r[2].wrapping_mul((*c).r[3]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add((*c).r[3]));
                (*c).r[1] = 0x4u32;
                (*c).r[2] = (*c).r[2] & !((*c).r[1]);
                (*c).r[1] = ((*c).r[4] << 31);
                {
                    let b = ((*c).r[1] >> 29);
                    let cf = (((*c).r[1] >> 28) & 1u32);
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
                st32(c, (*c).r[0].wrapping_add((*c).r[3]) & !3u32, (*c).r[1]);
                blk = 3;
            }
            3 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201d6f0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[3] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[0] = 0x90u32;
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                (*c).r[3] = (*c).r[3].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = 0x1u32;
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[2] = 0x0u32;
                blk = 2;
            }
            2 => {
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add(0x78u32));
                (*c).r[0] = 0x80u32;
                (*c).r[1] = (*c).r[1] & !((*c).r[0]);
                (*c).r[0] = ((*c).r[2] << 31);
                {
                    let b = ((*c).r[0] >> 24);
                    let cf = (((*c).r[0] >> 23) & 1u32);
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
                st32(c, (*c).r[3].wrapping_add(0x78u32) & !3u32, (*c).r[0]);
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201d724(c: *mut Cpu) {
    (*c).r[3] = 0x90u32;
    (*c).r[3] = (*c).r[1].wrapping_mul((*c).r[3]);
    (*c).r[0] = (*c).r[0].wrapping_add((*c).r[3]);
    {
        let a = (*c).r[0];
        let b = 0x78u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st16(c, (*c).r[0] & !1u32, (*c).r[2]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_0201d778(c: *mut Cpu) {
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
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x78u32));
                (*c).r[2] = ((*c).r[2] << 24);
                {
                    let b = ((*c).r[2] >> 31);
                    let cf = (((*c).r[2] >> 30) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x8Cu32);
                (*c).r[3] = ldr32(c, (*c).r[2]);
                (*c).r[2] = 0x5Cu32;
                (*c).r[2] = (*c).r[3].wrapping_mul((*c).r[2]);
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[2]);
                (*c).r[0] = 0x4850u32;
                {
                    let a = (*c).r[1];
                    let b = 0x74u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldrh(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02031C9Cu32, 0x0201D79Bu32) {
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
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x44u32));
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

pub(super) unsafe extern "C" fn fn_0201d7a4(c: *mut Cpu) {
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
                (*c).r[1] = ldr32(c, (*c).r[5]);
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = 0x4850414Bu32;
                (*c).r[4] = (*c).r[4].wrapping_add(0x58u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[6] = 0x0u32;
                (*c).r[7] = (*c).r[6].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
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
                st32(c, (*c).r[5].wrapping_add(0x38u32) & !3u32, (*c).r[4]);
                {
                    let a = (*c).r[6];
                    let b = 0x6u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 2;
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
                if !call_fn(c, 0x0201D985u32, 0x0201D7CBu32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                (*c).r[4] = (*c).r[4].wrapping_add((*c).r[0]);
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                st32(c, (*c).r[5].wrapping_add(0x38u32) & !3u32, (*c).r[7]);
                blk = 4;
            }
            4 => {
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[6];
                    let b = 0x8u32;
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
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x504B3244u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                blk = 6;
            }
            6 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                st32(c, (*c).r[5].wrapping_add(0x38u32) & !3u32, (*c).r[4]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                (*c).r[4] = (*c).r[4].wrapping_add((*c).r[1]);
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                st32(c, (*c).r[5].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x4u32);
                {
                    let a = (*c).r[2];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 6;
                    continue;
                }
                blk = 9;
            }
            9 => {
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

pub(super) unsafe extern "C" fn fn_0201d828(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[2] = 0x13u32;
    (*c).r[0] = 0x0206A000u32;
    (*c).r[1] = 0x0u32;
    {
        let b = ((*c).r[2] << 8);
        let cf = (((*c).r[2] >> 24) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009568u32, 0x0201D837u32) {
        return;
    }
    (*c).r[0] = 0x02069BB4u32;
    if !call_fn(c, 0x0200C1FCu32, 0x0201D83Du32) {
        return;
    }
    (*c).r[0] = 0x02069BA0u32;
    (*c).r[2] = 0x0u32;
    (*c).r[1] = 0x0201D809u32;
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    (*c).r[1] = 0x0201D819u32;
    st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
    st8(c, (*c).r[0], (*c).r[2]);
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
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

pub(super) unsafe extern "C" fn fn_0201d868(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x20u32);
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
                if !call_fn(c, 0x02014058u32, 0x0201D873u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x0202BDB1u32, 0x0201D87Bu32) {
                    return;
                }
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
                (*c).r[0] = 0x02069BB4u32;
                if !call_fn(c, 0x0200C4DCu32, 0x0201D883u32) {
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
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x20u32);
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
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[4].wrapping_sub(0x2u32);
                (*c).r[0] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x2Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_sub(0x1u32);
                (*c).r[1] = ldrsb(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x80u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                blk = 2;
            }
            2 => {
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
                (*c).r[0] = 0x0205FF38u32;
                (*c).r[1] = ld8(c, (*c).r[0].wrapping_add((*c).r[1]));
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[1];
                    let b = 0x5Au32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[4] = 0x02069C00u32;
                (*c).r[0] = 0x02069BB4u32;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0200C678u32, 0x0201D8BDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let b = ((*c).r[0] >> 8);
                    let cf = (((*c).r[0] >> 7) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0202BF45u32, 0x0201D8C7u32) {
                    return;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x10u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02009830u32, 0x0201D8D3u32) {
                    return;
                }
                (*c).r[4] = 0x0u32;
                (*c).r[2] = 0x02069C00u32;
                (*c).r[1] = ((*c).r[4] << 9);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = 0x7Fu32;
                (*c).r[0] = 0x02069BB4u32;
                {
                    let b = ((*c).r[2] << 2);
                    let cf = (((*c).r[2] >> 30) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[4]);
                if !call_fn(c, 0x0200C668u32, 0x0201D8EBu32) {
                    return;
                }
                (*c).r[1] = ((*c).r[4] << 2);
                (*c).r[6] = (*c).r[13].wrapping_add(0x8u32);
                (*c).r[7] = 0x02069C00u32;
                st32(c, (*c).r[6].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = (*c).r[0] ^ ((*c).r[4]);
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[4] = ((*c).r[0] >> 24);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = (*c).r[0] ^ ((*c).r[5]);
                (*c).r[0] = ((*c).r[0] << 24);
                {
                    let b = ((*c).r[0] >> 24);
                    let cf = (((*c).r[0] >> 23) & 1u32);
                    let r = b;
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = 0x02069BB4u32;
                if !call_fn(c, 0x0200C560u32, 0x0201D909u32) {
                    return;
                }
                (*c).r[1] = ((*c).r[4] << 9);
                (*c).r[2] = 0x2u32;
                (*c).r[0] = 0x02069BB4u32;
                {
                    let a = (*c).r[7];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[2] << 8);
                    let cf = (((*c).r[2] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0200C668u32, 0x0201D917u32) {
                    return;
                }
                (*c).r[1] = ((*c).r[4] << 2);
                st32(c, (*c).r[6].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[0] = ((*c).r[5] << 2);
                (*c).r[1] = ldr32(c, (*c).r[6].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                if !call_fn(c, 0x02008B60u32, 0x0201D92Fu32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[2] = ((*c).r[5] << 2);
                (*c).r[1] = ((*c).r[5] << 9);
                (*c).r[2] = ldr32(c, (*c).r[6].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[13].wrapping_add(0x10u32);
                {
                    let a = (*c).r[7];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02009860u32, 0x0201D93Du32) {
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
                    poll(c);
                    blk = 4;
                    continue;
                }
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x02069BA0u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x38u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0202BF45u32, 0x0201D951u32) {
                    return;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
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
                    blk = 7;
                    continue;
                }
                (*c).r[0] = 0x02069BB4u32;
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                if !call_fn(c, 0x0200C678u32, 0x0201D961u32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                (*c).r[0] = 0x02069BB4u32;
                if !call_fn(c, 0x0200C524u32, 0x0201D967u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                if !call_fn(c, 0x02007874u32, 0x0201D96Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[13] = (*c).r[13].wrapping_add(0x20u32);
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

pub(super) unsafe extern "C" fn fn_0201ddd4(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCCu32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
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
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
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
                (*c).r[13] = (*c).r[13].wrapping_add(0xCCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0x90u32);
                st32(c, (*c).r[13].wrapping_add(0xC0u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0xC4u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                st32(c, (*c).r[13].wrapping_add(0xC8u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x10u32));
                st32(c, (*c).r[13].wrapping_add(0xB8u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0xB4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                st32(c, (*c).r[13].wrapping_add(0xBCu32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x1Cu32));
                st32(c, (*c).r[13].wrapping_add(0xACu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0xA8u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                st32(c, (*c).r[13].wrapping_add(0xB0u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x9Cu32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xA0u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0xC0u32);
                st32(c, (*c).r[13].wrapping_add(0xA4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x9Cu32);
                if !call_fn(c, 0x0201FDC5u32, 0x0201DE21u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0xB4u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xC0u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x84u32);
                if !call_fn(c, 0x0201FDC5u32, 0x0201DE2Bu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x9Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xB4u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x78u32);
                if !call_fn(c, 0x0201FDC5u32, 0x0201DE35u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0xA8u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xB4u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x6Cu32);
                if !call_fn(c, 0x0201FDC5u32, 0x0201DE3Fu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x9Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xA8u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x60u32);
                if !call_fn(c, 0x0201FDC5u32, 0x0201DE49u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0xC0u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xA8u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x54u32);
                if !call_fn(c, 0x0201FDC5u32, 0x0201DE53u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x90u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x20u32);
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x98u32));
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x84u32));
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8Cu32));
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                if !call_fn(c, 0x0201FE95u32, 0x0201DE6Bu32) {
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
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x78u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x10u32);
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x80u32));
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x6Cu32));
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x74u32));
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x18u32);
                if !call_fn(c, 0x0201FE95u32, 0x0201DE8Du32) {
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
                if (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x68u32));
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x54u32));
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x5Cu32));
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x8u32);
                if !call_fn(c, 0x0201FE95u32, 0x0201DEAFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 5;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[6];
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
                (*c).r[0] = ldr32(c, (*c).r[4]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x3Cu32);
                st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x48u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[3] = (*c).r[13].wrapping_add(0x30u32);
                st32(c, (*c).r[13].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x50u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0x1CCDu32;
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x4Cu32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[1].wrapping_sub((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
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
                (*c).r[1] = (*c).r[13].wrapping_add(0x48u32);
                if !call_fn(c, 0x0201E381u32, 0x0201DEE3u32) {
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
                    blk = 6;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                st32(c, (*c).r[6] & !3u32, (*c).r[0]);
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0xCCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 7;
            }
            7 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCCu32);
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

pub(super) unsafe extern "C" fn fn_0201e9b0(c: *mut Cpu) {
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
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[7] = 0x0u32;
                st32(c, (*c).r[6].wrapping_add(0x4u32) & !3u32, (*c).r[7]);
                st32(c, (*c).r[6].wrapping_add(0x8u32) & !3u32, (*c).r[7]);
                st32(c, (*c).r[6].wrapping_add(0xCu32) & !3u32, (*c).r[7]);
                st32(c, (*c).r[6].wrapping_add(0x10u32) & !3u32, (*c).r[7]);
                st32(c, (*c).r[6].wrapping_add(0x14u32) & !3u32, (*c).r[7]);
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[6].wrapping_add(0x18u32) & !3u32, (*c).r[7]);
                (*c).r[0] = ((*c).r[0] << 12);
                st32(c, (*c).r[6].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[6].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[6].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[7].wrapping_sub(0x1u32);
                st32(c, (*c).r[6].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[6].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[6].wrapping_add(0x0u32);
                st32(c, (*c).r[6].wrapping_add(0x38u32) & !3u32, (*c).r[7]);
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xB8u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[4] = (*c).r[4].wrapping_add(0xC0u32);
                (*c).r[5] = (*c).r[6].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x02001654u32, 0x0201E9EBu32) {
                    return;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                (*c).r[0] = 0x0u32;
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[4] = (*c).r[4].wrapping_add(0x34u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x34u32);
                {
                    let a = (*c).r[7];
                    let b = 0x1Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[1] = (*c).r[0].wrapping_sub(0x1u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA4u32);
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[2].wrapping_add(0xACu32);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xB0u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xA8u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                st32(c, (*c).r[6].wrapping_add(0x48u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[2].wrapping_add(0xB4u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x6D4u32;
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[6].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[3] = (*c).r[0].wrapping_add(0x4u32);
                st32(c, (*c).r[6].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x8u32);
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x10u32);
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x14u32);
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xA0u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x18u32);
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x1Cu32);
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x20u32);
                st32(c, (*c).r[6].wrapping_add((*c).r[2]) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x24u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, (*c).r[6].wrapping_add((*c).r[0]), (*c).r[1]);
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_0201f228(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0xACu32);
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
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                    blk = 2;
                    continue;
                }
                blk = 1;
            }
            1 => {
                blk = 9;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x14u32));
                (*c).r[3] = 0x0205B1B8u32;
                (*c).r[0] = (((*c).r[0] as i32) >> 4) as u32;
                (*c).r[2] = ((*c).r[0] << 1);
                (*c).r[1] = ((*c).r[2] << 1);
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[2] << 1);
                    let cf = (((*c).r[2] >> 31) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[1] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[1]));
                (*c).r[2] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[13].wrapping_add(0x88u32);
                if !call_fn(c, 0x02000F55u32, 0x0201F253u32) {
                    return;
                }
                (*c).r[0] = 0x6ECu32;
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x1Cu32));
                (*c).r[1] = 0x0206B300u32;
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[1].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x20u32));
                (*c).r[3] = 0x28BEu32;
                st32(c, (*c).r[1].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                st32(c, (*c).r[1].wrapping_add(0x14u32) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[2] = 0x60DB9391u32;
                {
                    let b = (((*c).r[0] as i32) >> 31) as u32;
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201929Cu32, 0x0201F277u32) {
                    return;
                }
                (*c).r[0] = 0x800u32;
                (*c).r[2] = 0x60DB9391u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let s = (a as u64) + (b as u64) + ((*c).c as u64);
                    let r = s as u32;
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ((*c).r[1] << 4);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = 0x0206B300u32;
                (*c).r[3] = 0x28BEu32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = 0x6F4u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = (((*c).r[0] as i32) >> 31) as u32;
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201929Cu32, 0x0201F291u32) {
                    return;
                }
                (*c).r[0] = 0x800u32;
                (*c).r[2] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]).wrapping_add((*c).c);
                (*c).r[0] = ((*c).r[1] << 4);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = 0x0206B300u32;
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x0206B318u32;
                {
                    let b = 0x11u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009568u32, 0x0201F2A9u32) {
                    return;
                }
                (*c).r[1] = 0x6F8u32;
                (*c).r[0] = 0x0206B318u32;
                {
                    let a = (*c).r[5];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02014074u32, 0x0201F2B3u32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x1Cu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02035D0Cu32, 0x0201F2BBu32) {
                    return;
                }
                (*c).r[1] = 0x02071178u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x88u32);
                if !call_fn(c, 0x020094FCu32, 0x0201F2C3u32) {
                    return;
                }
                (*c).r[1] = 0x0207113Cu32;
                (*c).r[0] = 0xA4u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
                (*c).r[2] = (*c).r[2] & !((*c).r[0]);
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
                st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
                if !call_fn(c, 0x02035CDCu32, 0x0201F2D3u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xACu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                    blk = 5;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x44u32));
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[3];
                    let b = (*c).r[1];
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
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xB4u32);
                (*c).r[2] = ldr32(c, (*c).r[1]);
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
                    blk = 5;
                    continue;
                }
                (*c).r[1] = ((*c).r[3] << 2);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add((*c).r[1]));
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
                    blk = 4;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x40u32));
                st32(c, (*c).r[2].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                blk = 4;
            }
            4 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x3Cu32));
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                blk = 5;
            }
            5 => {
                if !call_fn(c, 0x02035B84u32, 0x0201F305u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x02036648u32, 0x0201F30Du32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x50u32));
                (*c).r[7] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x41u32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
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
                    blk = 9;
                    continue;
                }
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0xC0u32);
                blk = 6;
            }
            6 => {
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
                (*c).r[2] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[3] = (*c).r[13].wrapping_add(0x34u32);
                if !call_fn(c, 0x0201F3A1u32, 0x0201F32Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x34u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x4u32);
                if !call_fn(c, 0x02000E4Cu32, 0x0201F341u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x7Cu32));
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
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x80u32));
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x84u32));
                st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x4u32);
                if !call_fn(c, 0x02009518u32, 0x0201F355u32) {
                    return;
                }
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x34u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x34u32);
                {
                    let a = (*c).r[7];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 6;
                    continue;
                }
                blk = 9;
            }
            9 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0xACu32);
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

pub(super) unsafe extern "C" fn fn_0201f3a0(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x54u32);
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0x4Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x24u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02039038u32, 0x0201F3C1u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x020094FCu32, 0x0201F3CFu32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x24u32);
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
                if !call_fn(c, 0x02009518u32, 0x0201F3DBu32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 4;
            }
            4 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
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

pub(super) unsafe extern "C" fn fn_0201f49c(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x3Cu32);
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[3] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[5]);
                {
                    let a = (*c).r[2];
                    let b = 0xCDu32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x16u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5]);
                {
                    let b = ((*c).r[1] << 10);
                    let cf = (((*c).r[1] >> 22) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0200293Cu32, 0x0201F4CFu32) {
                    return;
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x5u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0200293Cu32, 0x0201F4DBu32) {
                    return;
                }
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x16u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                {
                    let b = ((*c).r[1] << 10);
                    let cf = (((*c).r[1] >> 22) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0200293Cu32, 0x0201F4E7u32) {
                    return;
                }
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x18u32);
                if !call_fn(c, 0x02000E28u32, 0x0201F4EFu32) {
                    return;
                }
                (*c).r[1] = 0x02071178u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x18u32);
                if !call_fn(c, 0x020094FCu32, 0x0201F4F7u32) {
                    return;
                }
                (*c).r[1] = 0x0207113Cu32;
                (*c).r[0] = 0xA4u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a & !b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0xCu32);
                st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
                if !call_fn(c, 0x02035D0Cu32, 0x0201F507u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x02035CDCu32, 0x0201F50Du32) {
                    return;
                }
                if !call_fn(c, 0x02035B48u32, 0x0201F511u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x02035CDCu32, 0x0201F51Bu32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x02039644u32, 0x0201F529u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x020397ACu32, 0x0201F533u32) {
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
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039734u32, 0x0201F53Du32) {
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
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039824u32, 0x0201F547u32) {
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
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020396BCu32, 0x0201F551u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x02038AD0u32, 0x0201F55Du32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x02039644u32, 0x0201F567u32) {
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
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020397ACu32, 0x0201F571u32) {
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
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039734u32, 0x0201F57Bu32) {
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
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039824u32, 0x0201F585u32) {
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
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020396BCu32, 0x0201F58Fu32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x02038AD0u32, 0x0201F59Bu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x3Cu32);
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
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x02039644u32, 0x0201F5A9u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x020397ACu32, 0x0201F5B3u32) {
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
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039734u32, 0x0201F5BDu32) {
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
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039824u32, 0x0201F5C7u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x020396BCu32, 0x0201F5D1u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x02038AD0u32, 0x0201F5DDu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x3Cu32);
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

pub(super) unsafe extern "C" fn fn_0201f6fc(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x108u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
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
                (*c).r[0] = (*c).r[0].wrapping_add(0x40u32);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x0u32;
                blk = 2;
            }
            2 => {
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
                (*c).r[1] = 0x0206B318u32;
                if !call_fn(c, 0x02039A9Cu32, 0x0201F71Bu32) {
                    return;
                }
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                blk = 4;
            }
            4 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[2] = 0x10u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xAEu32);
                (*c).r[2] = ld8(c, (*c).r[1]);
                blk = 6;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[2] = (*c).r[2].wrapping_sub(0x11u32);
                blk = 6;
            }
            6 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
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
                (*c).r[0] = (*c).r[13].wrapping_add(0xB4u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xE4u32);
                if !call_fn(c, 0x02038FACu32, 0x0201F73Fu32) {
                    return;
                }
                (*c).r[0] = 0x0206B300u32;
                (*c).r[3] = 0x0205B1B8u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = (((*c).r[0] as i32) >> 4) as u32;
                (*c).r[2] = ((*c).r[0] << 1);
                (*c).r[1] = ((*c).r[2] << 1);
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[2] << 1);
                    let cf = (((*c).r[2] >> 31) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[1] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[1]));
                (*c).r[2] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[13].wrapping_add(0x6Cu32);
                if !call_fn(c, 0x02000F55u32, 0x0201F759u32) {
                    return;
                }
                (*c).r[0] = 0x0206B300u32;
                (*c).r[3] = 0x0205B1B8u32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (((*c).r[0] as i32) >> 4) as u32;
                (*c).r[2] = ((*c).r[0] << 1);
                (*c).r[1] = ((*c).r[2] << 1);
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[2] << 1);
                    let cf = (((*c).r[2] >> 31) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[1] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[1]));
                (*c).r[2] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[13].wrapping_add(0x90u32);
                if !call_fn(c, 0x02000F39u32, 0x0201F773u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x6Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x90u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x3Cu32);
                if !call_fn(c, 0x020013B8u32, 0x0201F77Du32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x3Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xE4u32);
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
                if !call_fn(c, 0x020013B8u32, 0x0201F787u32) {
                    return;
                }
                (*c).r[3] = 0x0206B300u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0xCu32);
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add(0xCu32));
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add(0x10u32));
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x14u32));
                if !call_fn(c, 0x020016B1u32, 0x0201F795u32) {
                    return;
                }
                (*c).r[0] = 0x2u32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x10u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x8u32);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x0201F7A3u32) {
                    return;
                }
                (*c).r[0] = 0x17u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x3Cu32);
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x0201F7ADu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x3Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xCu32);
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
                if !call_fn(c, 0x02001AA8u32, 0x0201F7B7u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xD8u32));
                (*c).r[2] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x60u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xDCu32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xE0u32));
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x68u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x0201F7CFu32) {
                    return;
                }
                (*c).r[0] = 0x17u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x3Cu32);
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x0201F7D9u32) {
                    return;
                }
                (*c).r[0] = 0x2u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x10u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x0u32);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x0201F7E7u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x92u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, (*c).r[4], (*c).r[0]);
                blk = 7;
            }
            7 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x108u32);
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

pub(super) unsafe extern "C" fn fn_0201f834(c: *mut Cpu) {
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
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add(0x48u32));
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
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[3] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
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
                    (*c).r[3] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[3]);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[1].wrapping_add(0x48u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                st8(c, (*c).r[1], (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4Cu32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xA0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[2]);
                if !call_fn(c, 0x02034DD0u32, 0x0201F867u32) {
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

pub(super) unsafe extern "C" fn fn_0201f8ac(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[4]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[0] = 0x04000130u32;
    (*c).r[1] = ldrh(c, (*c).r[0]);
    (*c).r[0] = 0x027FFFA8u32;
    (*c).r[0] = ldrh(c, (*c).r[0]);
    (*c).r[1] = (*c).r[1] | ((*c).r[0]);
    (*c).r[0] = 0x2FFFu32;
    (*c).r[1] = (*c).r[1] ^ ((*c).r[0]);
    (*c).r[0] = (*c).r[0] & ((*c).r[1]);
    (*c).r[0] = ((*c).r[0] << 16);
    (*c).r[4] = ((*c).r[0] >> 16);
    (*c).r[0] = 0x0206B340u32;
    (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = ldrh(c, (*c).r[0].wrapping_add(0x8u32));
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[3] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[2] = (*c).r[2] ^ ((*c).r[1]);
    (*c).r[3] = (*c).r[3] & ((*c).r[2]);
    st16(c, (*c).r[0].wrapping_add(0x4u32) & !1u32, (*c).r[3]);
    {
        let a = (*c).r[1];
        let b = (*c).r[2];
        let r = a & b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st16(c, (*c).r[0].wrapping_add(0x6u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x8u32) & !1u32, (*c).r[4]);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        (*c).r[3] = ld32(c, a);
        (*c).r[4] = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
    }
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_0201f8ec(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(4) & !3u32;
        st32(c, a, (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(4);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x3Cu32);
    (*c).r[0] = 0x0u32;
    st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x1u32;
    {
        let b = ((*c).r[0] << 12);
        let cf = (((*c).r[0] >> 20) & 1u32);
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
    if !call_fn(c, 0x02000E28u32, 0x0201F909u32) {
        return;
    }
    (*c).r[0] = (*c).r[13].wrapping_add(0x24u32);
    if !call_fn(c, 0x02035D0Cu32, 0x0201F90Fu32) {
        return;
    }
    (*c).r[1] = 0x02071178u32;
    (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
    if !call_fn(c, 0x020094FCu32, 0x0201F917u32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0xA4u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a & !b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).r[0] = (*c).r[13].wrapping_add(0x30u32);
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
    if !call_fn(c, 0x02035CDCu32, 0x0201F927u32) {
        return;
    }
    if !call_fn(c, 0x02035B84u32, 0x0201F92Bu32) {
        return;
    }
    if !call_fn(c, 0x02038D94u32, 0x0201F92Fu32) {
        return;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(0x3Cu32);
    {
        let b0 = (*c).r[13];
        let a = b0 & !3u32;
        let v = ld32(c, a);
        (*c).r[13] = b0.wrapping_add(4);
        (*c).pc = arm_iw(v);
        return;
    }
}

pub(super) unsafe extern "C" fn fn_0201fdc4(c: *mut Cpu) {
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
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x02002AE0u32, 0x0201FDD7u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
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

pub(super) unsafe extern "C" fn fn_0201fdd8(c: *mut Cpu) {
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
                    let a = (*c).r[1];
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
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[1]);
                (*c).r[3] = (*c).r[4].wrapping_add((*c).r[3]);
                st32(c, (*c).r[2] & !3u32, (*c).r[3]);
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[3] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[3] = (*c).r[4].wrapping_add((*c).r[3]);
                st32(c, (*c).r[2].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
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
                st32(c, (*c).r[2].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0201fe8c(c: *mut Cpu) {
    (*c).r[3] = 0x02002BB8u32;
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_0201fe94(c: *mut Cpu) {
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
    {
        let a = (*c).r[1];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[6] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[5]);
    (*c).r[2] = ldr32(c, (*c).r[6].wrapping_add(0x4u32));
    (*c).r[1] = (((*c).r[0] as i32) >> 31) as u32;
    {
        let b = (((*c).r[2] as i32) >> 31) as u32;
        let cf = (((*c).r[2] >> 30) & 1u32);
        let r = b;
        (*c).r[3] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x0201929Cu32, 0x0201FEA7u32) {
        return;
    }
    (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = ldr32(c, (*c).r[6]);
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
    {
        let a = (*c).r[1];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = (((*c).r[0] as i32) >> 31) as u32;
    {
        let b = (((*c).r[2] as i32) >> 31) as u32;
        let cf = (((*c).r[2] >> 30) & 1u32);
        let r = b;
        (*c).r[3] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x0201929Cu32, 0x0201FEB7u32) {
        return;
    }
    (*c).r[5] = 0x2u32;
    (*c).r[6] = 0x0u32;
    (*c).r[5] = ((*c).r[5] << 10);
    {
        let a = (*c).r[7];
        let b = (*c).r[5];
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).c = u32::from(r < a);
    }
    (*c).r[4] = (*c).r[4].wrapping_add((*c).r[6]).wrapping_add((*c).c);
    (*c).r[3] = ((*c).r[4] << 20);
    (*c).r[2] = ((*c).r[2] >> 12);
    (*c).r[2] = (*c).r[2] | ((*c).r[3]);
    {
        let a = (*c).r[0];
        let b = (*c).r[5];
        let r = a.wrapping_add(b);
        (*c).r[3] = r;
        (*c).c = u32::from(r < a);
    }
    (*c).r[1] = (*c).r[1].wrapping_add((*c).r[6]).wrapping_add((*c).c);
    (*c).r[0] = ((*c).r[1] << 20);
    (*c).r[1] = ((*c).r[3] >> 12);
    (*c).r[1] = (*c).r[1] | ((*c).r[0]);
    {
        let a = (*c).r[2];
        let b = (*c).r[1];
        let r = a.wrapping_sub(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(a >= b);
        (*c).v = ((a ^ b) & (a ^ r)) >> 31;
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

pub(super) unsafe extern "C" fn fn_0201ff80(c: *mut Cpu) {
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
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = (((*c).r[2] as i32) >> 31) as u32;
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = (((*c).r[2] as i32) >> 31) as u32;
                    let cf = (((*c).r[2] >> 30) & 1u32);
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201929Cu32, 0x0201FF97u32) {
                    return;
                }
                (*c).r[2] = 0x2u32;
                (*c).r[3] = 0x0u32;
                (*c).r[2] = ((*c).r[2] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[3]).wrapping_add((*c).c);
                (*c).r[0] = ((*c).r[1] << 20);
                (*c).r[1] = ((*c).r[2] >> 12);
                (*c).r[1] = (*c).r[1] | ((*c).r[0]);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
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

pub(super) unsafe extern "C" fn fn_0201ffac(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                {
                    let a = (*c).r[5];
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
                (*c).r[0] = ldr32(c, (*c).r[5]);
                (*c).r[1] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201FF81u32, 0x0201FFC9u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201FF81u32, 0x0201FFD5u32) {
                    return;
                }
                (*c).r[6] = (*c).r[6].wrapping_add(0x8u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201FF81u32, 0x0201FFE3u32) {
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

pub(super) unsafe extern "C" fn fn_0202026c(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    if !call_fn(c, 0x020081D0u32, 0x02020273u32) {
        return;
    }
    if !call_fn(c, 0x020083ECu32, 0x02020277u32) {
        return;
    }
    if !call_fn(c, 0x02009D30u32, 0x0202027Bu32) {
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

pub(super) unsafe extern "C" fn fn_0202027c(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    if !call_fn(c, 0x020044F0u32, 0x02020283u32) {
        return;
    }
    if !call_fn(c, 0x0200454Cu32, 0x02020287u32) {
        return;
    }
    if !call_fn(c, 0x020044DCu32, 0x0202028Bu32) {
        return;
    }
    {
        let b = 0x3u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x020040BCu32, 0x02020291u32) {
        return;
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
    if !call_fn(c, 0x02003488u32, 0x0202029Bu32) {
        return;
    }
    (*c).r[1] = 0x1Au32;
    (*c).r[2] = 0x29u32;
    (*c).r[0] = 0x0u32;
    (*c).r[1] = ((*c).r[1] << 22);
    {
        let b = ((*c).r[2] << 14);
        let cf = (((*c).r[2] >> 18) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009448u32, 0x020202A9u32) {
        return;
    }
    (*c).r[1] = 0x7u32;
    (*c).r[2] = 0x1u32;
    (*c).r[0] = 0xC0u32;
    (*c).r[1] = ((*c).r[1] << 24);
    {
        let b = ((*c).r[2] << 10);
        let cf = (((*c).r[2] >> 22) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009448u32, 0x020202B7u32) {
        return;
    }
    (*c).r[1] = 0x5u32;
    (*c).r[2] = 0x1u32;
    (*c).r[0] = 0x0u32;
    (*c).r[1] = ((*c).r[1] << 24);
    {
        let b = ((*c).r[2] << 10);
        let cf = (((*c).r[2] >> 22) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009448u32, 0x020202C5u32) {
        return;
    }
    (*c).r[2] = 0x1u32;
    (*c).r[1] = 0x07000400u32;
    (*c).r[0] = 0xC0u32;
    {
        let b = ((*c).r[2] << 10);
        let cf = (((*c).r[2] >> 22) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009448u32, 0x020202D1u32) {
        return;
    }
    (*c).r[2] = 0x1u32;
    (*c).r[1] = 0x05000400u32;
    (*c).r[0] = 0x0u32;
    {
        let b = ((*c).r[2] << 10);
        let cf = (((*c).r[2] >> 22) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009448u32, 0x020202DDu32) {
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

pub(super) unsafe extern "C" fn fn_020202e8(c: *mut Cpu) {
    (*c).r[3] = 0x0202BF45u32;
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_020202f8(c: *mut Cpu) {
    (*c).r[1] = 0x0206B43Cu32;
    (*c).r[0] = 0x0u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x18u32));
    (*c).r[3] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
    {
        let a = (*c).r[2];
        let b = 0x1u32;
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).c = u32::from(r < a);
    }
    {
        let a = (*c).r[3];
        let b = (*c).r[0];
        let s = (a as u64) + (b as u64) + ((*c).c as u64);
        let r = s as u32;
        (*c).r[3] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = (s >> 32) as u32;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, (*c).r[1].wrapping_add(0x18u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[1].wrapping_add(0x1Cu32) & !3u32, (*c).r[3]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_02020310(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x18u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = ld8(c, (*c).r[0]);
                (*c).r[0] = 0x0206B43Cu32;
                st8(c, (*c).r[0], (*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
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
                blk = 8;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                (*c).r[0] = 0x0u32;
                {
                    let b = ((*c).r[2] << 8);
                    let cf = (((*c).r[2] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020093DCu32, 0x0202033Du32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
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
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x7Cu32));
                (*c).r[0] = 0x0u32;
                {
                    let b = ((*c).r[2] << 8);
                    let cf = (((*c).r[2] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020093DCu32, 0x02020357u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[7] = 0x0206B43Cu32;
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x70u32);
                (*c).r[1] = ldr32(c, (*c).r[7].wrapping_add(0x18u32));
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x70u32));
                (*c).r[3] = ldr32(c, (*c).r[6].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(a >= b);
                }
                (*c).r[3] = (*c).r[3].wrapping_sub((*c).r[0]).wrapping_sub(u32::from((*c).c == 0));
                st32(c, (*c).r[5].wrapping_add(0x70u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[6].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[7].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[7].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x70u32));
                (*c).r[1] = ((*c).r[0] << 7);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = 0x00FFB0FFu32;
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
                if !call_fn(c, 0x020194F8u32, 0x02020385u32) {
                    return;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
                (*c).r[1] = ((*c).r[1] << 8);
                {
                    let b = ((*c).r[4] << 2);
                    let cf = (((*c).r[4] >> 30) & 1u32);
                    let r = b;
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02007858u32, 0x02020397u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x7Cu32));
                {
                    let b = ((*c).r[1] << 8);
                    let cf = (((*c).r[1] >> 24) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02007858u32, 0x020203AFu32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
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
                    let b = 0x5u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CBFCu32, 0x020203BFu32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x84u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[1] = ((*c).r[1] << 7);
                (*c).r[1] = ((*c).r[1] >> 1);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x7Fu32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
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
                if !call_fn(c, 0x02009BA8u32, 0x020203E3u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x84u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[1] = ((*c).r[1] << 7);
                (*c).r[1] = ((*c).r[1] >> 1);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x7Fu32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x7Cu32));
                (*c).r[0] = 0x2u32;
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
                if !call_fn(c, 0x02009BA8u32, 0x02020409u32) {
                    return;
                }
                blk = 5;
                continue;
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CBFCu32, 0x02020415u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x84u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[1] = ((*c).r[1] << 7);
                (*c).r[1] = ((*c).r[1] >> 1);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x7Fu32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[4]);
                (*c).r[1] = 0x3Fu32;
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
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
                if !call_fn(c, 0x02009BA8u32, 0x0202043Bu32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[3] = 0x020202F9u32;
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02009AE0u32, 0x02020449u32) {
                    return;
                }
                (*c).r[5] = (*c).r[5].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[5]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[1] = 0x0u32;
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x02009A54u32, 0x0202045Du32) {
                    return;
                }
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x5u32;
                (*c).r[2] = 0x1u32;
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
                if !call_fn(c, 0x02009A54u32, 0x0202046Bu32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0200A034u32, 0x02020471u32) {
                    return;
                }
                blk = 8;
            }
            8 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x18u32);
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

pub(super) unsafe extern "C" fn fn_020204c0(c: *mut Cpu) {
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
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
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
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x02020509u32, 0x020204D3u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[3] = 0x027E0000u32;
                (*c).r[1] = 0x3FF8u32;
                (*c).r[0] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_020204ec(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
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
                (*c).r[0] = 0x06820000u32;
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1Au32;
                {
                    let b = ((*c).r[0] << 22);
                    let cf = (((*c).r[0] >> 10) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_02020508(c: *mut Cpu) {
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
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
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
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6u32;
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
                if !call_fn(c, 0x02003488u32, 0x0202051Du32) {
                    return;
                }
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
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
                if !call_fn(c, 0x02003488u32, 0x02020529u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x0206B43Cu32;
                (*c).r[0] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a ^ b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_02020538(c: *mut Cpu) {
    (*c).r[0] = 0x0206B43Cu32;
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_0202056c(c: *mut Cpu) {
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
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xCCu32);
                (*c).r[1] = ld8(c, (*c).r[1]);
                {
                    let a = (*c).r[1];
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
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x02020545u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xD8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xDCu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0xD8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0200EC78u32, 0x0202058Du32) {
                    return;
                }
                blk = 1;
            }
            1 => {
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

pub(super) unsafe extern "C" fn fn_020205a8(c: *mut Cpu) {
    crate::ultvideo::note_start(c);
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x0u32;
                {
                    let b = 0xE8u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020093DCu32, 0x020205BBu32) {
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
                if !call_fn(c, 0x0200C1FCu32, 0x020205C1u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x4u32);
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
                if !call_fn(c, 0x0200C4DCu32, 0x020205C9u32) {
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
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x4u32;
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
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x4Cu32) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x0201B390u32, 0x020205DFu32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
                    let a = (*c).r[4];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0200C524u32, 0x020205EBu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xCDu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, (*c).r[0], (*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B4C0u32, 0x020205FDu32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xCCu32);
                st8(c, (*c).r[1], (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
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
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0x4Cu32) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[4].wrapping_add(0x60u32) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x88u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x50u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x54u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x58u32) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B520u32, 0x0202062Du32) {
                    return;
                }
                st32(c, (*c).r[4].wrapping_add(0x5Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B4A8u32, 0x02020635u32) {
                    return;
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
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B4D8u32, 0x0202063Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ((*c).r[5] << 16);
                {
                    let b = ((*c).r[1] << 7);
                    let cf = (((*c).r[1] >> 25) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020194F8u32, 0x02020647u32) {
                    return;
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[4].wrapping_add(0x64u32) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4Cu32));
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x84u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let b = ((*c).r[0] << 8);
                    let cf = (((*c).r[0] >> 24) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BF45u32, 0x02020665u32) {
                    return;
                }
                st32(c, (*c).r[4].wrapping_add(0x78u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x78u32));
                (*c).r[0] = 0x0u32;
                {
                    let b = ((*c).r[2] << 8);
                    let cf = (((*c).r[2] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020093DCu32, 0x02020677u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let b = ((*c).r[0] << 8);
                    let cf = (((*c).r[0] >> 24) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BF45u32, 0x0202068Du32) {
                    return;
                }
                st32(c, (*c).r[4].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x84u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x7Cu32));
                (*c).r[0] = 0x0u32;
                {
                    let b = ((*c).r[2] << 8);
                    let cf = (((*c).r[2] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020093DCu32, 0x0202069Fu32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x70u32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[4].wrapping_add(0x74u32) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0x90u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0200842Cu32, 0x020206B9u32) {
                    return;
                }
                if !call_fn(c, 0x020082B0u32, 0x020206BDu32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201B4D8u32, 0x020206C7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x42400000u32;
                (*c).r[1] = 0xFu32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020190A4u32, 0x020206D3u32) {
                    return;
                }
                (*c).r[2] = 0x82EAu32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201929Cu32, 0x020206DBu32) {
                    return;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ((*c).r[2] << 26);
                (*c).r[0] = ((*c).r[0] >> 6);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                (*c).r[1] = ((*c).r[2] >> 6);
                (*c).r[2] = 0xFAu32;
                {
                    let b = ((*c).r[2] << 2);
                    let cf = (((*c).r[2] >> 30) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02019254u32, 0x020206EFu32) {
                    return;
                }
                (*c).r[1] = 0x02020539u32;
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                {
                    let a = (*c).r[6];
                    let b = 0x5u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[5] = (*c).r[5].wrapping_add((*c).r[2]).wrapping_add((*c).c);
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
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
                if !call_fn(c, 0x020085D4u32, 0x02020709u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B4F0u32, 0x0202070Fu32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xC8u32);
                st16(c, (*c).r[1] & !1u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B508u32, 0x02020727u32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xCAu32);
                st16(c, (*c).r[1] & !1u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCAu32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC6u32);
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCDu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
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
                blk = 16;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldrh(c, (*c).r[1]);
                (*c).r[0] = 0x1u32;
                {
                    let b = ((*c).r[0] << 8);
                    let cf = (((*c).r[0] >> 24) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020194F8u32, 0x02020753u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x0202075Cu32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = (((*c).r[0] as i32) >> 16) as u32;
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x02020764u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x02020779u32 => {
                            blk = 6;
                            continue;
                        }
                        0x0202078Du32 => {
                            blk = 7;
                            continue;
                        }
                        0x0202079Fu32 => {
                            blk = 8;
                            continue;
                        }
                        0x020207B1u32 => {
                            blk = 9;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 6;
            }
            6 => {
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ((*c).r[1] << 8);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x5u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 10;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x80u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x4u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 10;
                continue;
                blk = 8;
            }
            8 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x40u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x3u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 10;
                continue;
                blk = 9;
            }
            9 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x20u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x2u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 10;
            }
            10 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xCAu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldrh(c, (*c).r[1]);
                (*c).r[0] = 0x1u32;
                {
                    let b = ((*c).r[0] << 8);
                    let cf = (((*c).r[0] >> 24) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020194F8u32, 0x020207CFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020207D8u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = (((*c).r[0] as i32) >> 16) as u32;
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x020207E0u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020207F5u32 => {
                            blk = 11;
                            continue;
                        }
                        0x020207FFu32 => {
                            blk = 12;
                            continue;
                        }
                        0x02020809u32 => {
                            blk = 13;
                            continue;
                        }
                        0x02020813u32 => {
                            blk = 14;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 11;
            }
            11 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x5u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 15;
                continue;
                blk = 12;
            }
            12 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x4u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 15;
                continue;
                blk = 13;
            }
            13 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x3u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 15;
                continue;
                blk = 14;
            }
            14 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x2u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xD4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 15;
            }
            15 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCAu32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                {
                    let b = ((*c).r[0] << 1);
                    let cf = (((*c).r[0] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BF45u32, 0x0202082Fu32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCAu32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                {
                    let b = ((*c).r[0] << 1);
                    let cf = (((*c).r[0] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BF45u32, 0x02020849u32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xC0u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                blk = 16;
            }
            16 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCDu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ((*c).r[1] << 8);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                st16(c, (*c).r[0] & !1u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCAu32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                {
                    let b = ((*c).r[0] << 1);
                    let cf = (((*c).r[0] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BF45u32, 0x02020877u32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCAu32);
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                {
                    let b = ((*c).r[0] << 1);
                    let cf = (((*c).r[0] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BF45u32, 0x02020891u32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xC0u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                blk = 17;
            }
            17 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCDu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCAu32);
                (*c).r[3] = ldrh(c, (*c).r[2]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xC8u32);
                (*c).r[2] = ldrh(c, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[3].wrapping_mul((*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[0] = 0x0u32;
                {
                    let b = ((*c).r[2] << 1);
                    let cf = (((*c).r[2] >> 31) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020093DCu32, 0x020208BDu32) {
                    return;
                }
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCAu32);
                (*c).r[3] = ldrh(c, (*c).r[2]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xC8u32);
                (*c).r[2] = ldrh(c, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xC0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[3].wrapping_mul((*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[0] = 0x0u32;
                {
                    let b = ((*c).r[2] << 1);
                    let cf = (((*c).r[2] >> 31) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x020093DCu32, 0x020208D9u32) {
                    return;
                }
                blk = 18;
            }
            18 => {
                (*c).r[1] = 0x0206B43Cu32;
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[1].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xCDu32);
                (*c).r[1] = ld8(c, (*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[1] = 0x02061F00u32;
                (*c).r[2] = 0x020204C1u32;
                if !call_fn(c, 0x0202BC05u32, 0x020208F5u32) {
                    return;
                }
                if !call_fn(c, 0x0202027Du32, 0x020208F9u32) {
                    return;
                }
                blk = 19;
            }
            19 => {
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
                if !call_fn(c, 0x0202056Du32, 0x020208FFu32) {
                    return;
                }
                (*c).r[1] = 0x0206B43Cu32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[1].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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

pub(super) unsafe extern "C" fn fn_02020aa0(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x14u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x60u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x14u32);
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
                    let v = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B538u32, 0x02020AC1u32) {
                    return;
                }
                if !call_fn(c, 0x0201C695u32, 0x02020AC5u32) {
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
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x027FFFA8u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 14);
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                (*c).r[0] = (((*c).r[0] as i32) >> 15) as u32;
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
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
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                if !call_fn(c, 0x02020481u32, 0x02020AE7u32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0xCu32;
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
                if !call_fn(c, 0x0200E838u32, 0x02020AF1u32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B580u32, 0x02020AF7u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x50u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[4].wrapping_add(0x50u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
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
                    blk = 5;
                    continue;
                }
                if !call_fn(c, 0x0200755Cu32, 0x02020B0Bu32) {
                    return;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = ((*c).r[1] << 30);
                    let cf = (((*c).r[1] >> 2) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                if !call_fn(c, 0x0200755Cu32, 0x02020B17u32) {
                    return;
                }
                (*c).r[1] = 0x2u32;
                {
                    let b = ((*c).r[1] << 30);
                    let cf = (((*c).r[1] >> 2) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                blk = 5;
            }
            5 => {
                blk = 13;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B5ECu32, 0x02020B27u32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[2] = 0x0u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(a >= b);
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let s = (a as u64) + ((!b) as u64) + ((*c).c as u64);
                    let r = s as u32;
                    (*c).r[2] = r;
                    (*c).c = (s >> 32) as u32;
                }
                if (*c).c != 0 {
                    blk = 12;
                    continue;
                }
                blk = 7;
            }
            7 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x70u32));
                (*c).r[3] = 0x0u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x84u32);
                (*c).r[5] = ldr32(c, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[1] = 0x0206B43Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[2] = ldr32(c, (*c).r[13]);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(a >= b);
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[12] = (*c).r[3];
                (*c).r[6] = (*c).r[12];
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]).wrapping_sub(u32::from((*c).c == 0));
                {
                    let a = (*c).r[5];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(a >= b);
                }
                (*c).r[6] = (*c).r[6].wrapping_sub((*c).r[0]).wrapping_sub(u32::from((*c).c == 0));
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[1] ^ ((*c).r[6]);
                (*c).r[0] = (*c).r[0] ^ ((*c).r[2]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    poll(c);
                    blk = 8;
                    continue;
                }
                blk = 9;
            }
            9 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x80u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x78u32));
                (*c).r[1] = ((*c).r[1] << 1);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201B604u32, 0x02020B8Bu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x78u32));
                (*c).r[0] = ((*c).r[0] << 1);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = ((*c).r[1] << 8);
                    let cf = (((*c).r[1] >> 24) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02007858u32, 0x02020B9Fu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCCu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x80u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x7Cu32));
                (*c).r[1] = ((*c).r[1] << 1);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201B604u32, 0x02020BBBu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x7Cu32));
                (*c).r[0] = ((*c).r[0] << 1);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = ((*c).r[1] << 8);
                    let cf = (((*c).r[1] >> 24) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02007858u32, 0x02020BCFu32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x80u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x84u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ((*c).r[0] << 7);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x80u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 11;
            }
            11 => {
                (*c).r[3] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[3].wrapping_add(0x70u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x70u32));
                (*c).r[0] = 0x0u32;
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[2] = (*c).r[2].wrapping_add((*c).r[0]).wrapping_add((*c).c);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                st32(c, (*c).r[4].wrapping_add(0x70u32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[3].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (((*c).r[0] as i32) >> 31) as u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(a >= b);
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let s = (a as u64) + ((!b) as u64) + ((*c).c as u64);
                    let r = s as u32;
                    (*c).r[2] = r;
                    (*c).c = (s >> 32) as u32;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 7;
                    continue;
                }
                blk = 12;
            }
            12 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x50u32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B4A8u32, 0x02020C35u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x02020311u32, 0x02020C3Du32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 13;
            }
            13 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x50u32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x70u32));
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
                (*c).r[2] = (*c).r[3].wrapping_sub((*c).r[2]);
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
                    blk = 14;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x64u32));
                (*c).r[0] = ((*c).r[1] << 1);
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                blk = 14;
            }
            14 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B5C8u32, 0x02020C77u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 21;
                continue;
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0x0206B43Cu32;
                blk = 16;
            }
            16 => {
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    poll(c);
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0x0206B43Cu32;
                blk = 17;
            }
            17 => {
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 17;
                    continue;
                }
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCDu32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCAu32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xC8u32);
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[2] = 0xC0u32;
                (*c).r[1] = ldrh(c, (*c).r[1]);
                (*c).r[0] = (*c).r[2].wrapping_sub((*c).r[0]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x40u32);
                (*c).r[2] = (*c).r[2].wrapping_sub((*c).r[1]);
                (*c).r[1] = ((*c).r[2] >> 31);
                (*c).r[0] = ((*c).r[0] >> 1);
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 8);
                (*c).r[1] = (((*c).r[1] as i32) >> 1) as u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020204EDu32, 0x02020CC5u32) {
                    return;
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ((*c).r[5] << 1);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let b = ((*c).r[2] << 8);
                    let cf = (((*c).r[2] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201B5A4u32, 0x02020CD5u32) {
                    return;
                }
                blk = 20;
                continue;
                blk = 18;
            }
            18 => {
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 20;
                    continue;
                }
                blk = 19;
            }
            19 => {
                (*c).r[1] = 0x0206B43Cu32;
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[2].wrapping_add(0xC8u32);
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldrh(c, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                if !call_fn(c, 0x0201B5A4u32, 0x02020CF7u32) {
                    return;
                }
                blk = 20;
            }
            20 => {
                (*c).r[0] = 0x0206B43Cu32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 21;
            }
            21 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x58u32));
                (*c).r[1] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[4].wrapping_add(0x58u32) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 23;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x54u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 22;
                    continue;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x58u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4]);
                if !call_fn(c, 0x0201B55Cu32, 0x02020D1Fu32) {
                    return;
                }
                blk = 23;
                continue;
                blk = 22;
            }
            22 => {
                if !call_fn(c, 0x02020481u32, 0x02020D25u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[0];
                    let b = 0x88u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[4].wrapping_add(0x60u32) & !3u32, (*c).r[0]);
                blk = 23;
            }
            23 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x14u32);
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

pub(super) unsafe extern "C" fn fn_02020d50(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x68u32);
    (*c).r[2] = 0xBFFF0000u32;
    (*c).r[1] = 0x04000580u32;
    (*c).r[0] = 0x0u32;
    st32(c, (*c).r[1] & !3u32, (*c).r[2]);
    st32(c, (*c).r[13] & !3u32, (*c).r[0]);
    (*c).r[0] = ((*c).r[1] >> 13);
    st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
    (*c).r[0] = ((*c).r[1] >> 14);
    st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x020710C4u32;
    (*c).r[3] = 0x2u32;
    st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x6u32;
    (*c).r[1] = 0xFFFA0000u32;
    (*c).r[0] = ((*c).r[0] << 16);
    (*c).r[2] = ((*c).r[2] << 3);
    {
        let b = ((*c).r[3] << 18);
        let cf = (((*c).r[3] >> 14) & 1u32);
        let r = b;
        (*c).r[3] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02002734u32, 0x02020D7Bu32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0x50u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    (*c).r[2] = (*c).r[2] & !((*c).r[0]);
    (*c).r[0] = 0x1u32;
    (*c).r[0] = ((*c).r[0] << 18);
    st32(c, (*c).r[13].wrapping_add(0x60u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x5Cu32) & !3u32, (*c).r[0]);
    {
        let b = ((*c).r[0] >> 6);
        let cf = (((*c).r[0] >> 5) & 1u32);
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x5Cu32);
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
    if !call_fn(c, 0x02035D0Cu32, 0x02020D97u32) {
        return;
    }
    (*c).r[0] = (*c).r[13].wrapping_add(0x14u32);
    if !call_fn(c, 0x02000E28u32, 0x02020D9Du32) {
        return;
    }
    (*c).r[1] = 0x02071178u32;
    (*c).r[0] = (*c).r[13].wrapping_add(0x14u32);
    if !call_fn(c, 0x020094FCu32, 0x02020DA5u32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0xA4u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    (*c).r[2] = (*c).r[2] & !((*c).r[0]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x60u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[13].wrapping_add(0x5Cu32) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x5Cu32);
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
    if !call_fn(c, 0x02035CDCu32, 0x02020DBDu32) {
        return;
    }
    (*c).r[1] = 0x0u32;
    (*c).r[0] = 0xAu32;
    {
        let b = ((*c).r[0] << 12);
        let cf = (((*c).r[0] >> 20) & 1u32);
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    st32(c, (*c).r[13].wrapping_add(0x4Cu32) & !3u32, (*c).r[0]);
    (*c).r[0] = 0xFFFFF000u32;
    (*c).r[3] = (*c).r[13].wrapping_add(0x50u32);
    st32(c, (*c).r[13].wrapping_add(0x54u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x50u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x58u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x44u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x40u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
    (*c).r[2] = 0x020712FCu32;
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
    (*c).r[0] = ldr32(c, (*c).r[3]);
    (*c).r[3] = (*c).r[13].wrapping_add(0x38u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[0]);
    (*c).r[2] = 0x02071308u32;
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
    (*c).r[0] = ldr32(c, (*c).r[3]);
    (*c).r[3] = (*c).r[13].wrapping_add(0x44u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[0]);
    (*c).r[2] = 0x02071314u32;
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
    (*c).r[0] = ldr32(c, (*c).r[3]);
    (*c).r[3] = 0x02071108u32;
    st32(c, (*c).r[2] & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x50u32);
    (*c).r[1] = (*c).r[13].wrapping_add(0x38u32);
    (*c).r[2] = (*c).r[13].wrapping_add(0x44u32);
    if !call_fn(c, 0x02001E1Cu32, 0x02020E07u32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0xE8u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a & !b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
    if !call_fn(c, 0x02035BFCu32, 0x02020E15u32) {
        return;
    }
    (*c).r[0] = 0x7FFFu32;
    (*c).r[1] = (*c).r[13].wrapping_add(0x10u32);
    st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x20u32;
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x02038EC8u32, 0x02020E23u32) {
        return;
    }
    (*c).r[13] = (*c).r[13].wrapping_add(0x68u32);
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

pub(super) unsafe extern "C" fn fn_02020e58(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x54u32);
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x8Cu32));
                (*c).r[4] = (*c).r[2].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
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
                (*c).r[6] = 0x7u32;
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[6] = 0x0u32;
                blk = 2;
            }
            2 => {
                (*c).r[1] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[2] = ldrh(c, (*c).r[1].wrapping_add(0x38u32));
                (*c).r[7] = 0x2u32;
                (*c).r[7] = ((*c).r[7] << 14);
                (*c).r[1] = ((*c).r[2] << 16);
                (*c).r[1] = (*c).r[1] | ((*c).r[2]);
                (*c).r[3] = 0x040004C0u32;
                (*c).r[1] = (*c).r[1] | ((*c).r[7]);
                st32(c, (*c).r[3] & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x84u32));
                (*c).r[0] = ((*c).r[0] >> 3);
                (*c).r[2] = ((*c).r[1] << 23);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x80u32));
                (*c).r[6] = ((*c).r[6] << 26);
                (*c).r[6] = (*c).r[6] | ((*c).r[0]);
                (*c).r[0] = ((*c).r[7] << 15);
                (*c).r[1] = ((*c).r[1] << 20);
                (*c).r[0] = (*c).r[0] | ((*c).r[6]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1] | ((*c).r[0]);
                (*c).r[0] = ((*c).r[7] << 14);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                (*c).r[3] = (*c).r[3].wrapping_sub(0x18u32);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                (*c).r[1] = 0x24u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[0] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0x3u32;
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[1] = 0x0u32;
                blk = 4;
            }
            4 => {
                (*c).r[3] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[2] = 0x30u32;
                (*c).r[0] = 0x24u32;
                (*c).r[2] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[0]));
                (*c).r[1] = ((*c).r[1] << 6);
                (*c).r[2] = ((*c).r[2] << 24);
                (*c).r[1] = (*c).r[1] | ((*c).r[2]);
                {
                    let b = ((*c).r[0] << 16);
                    let cf = (((*c).r[0] >> 16) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x50u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x29u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x50u32);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x02020ED1u32) {
                    return;
                }
                (*c).r[2] = 0x1u32;
                {
                    let b = 0x40u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x4Cu32);
                st32(c, (*c).r[13].wrapping_add(0x4Cu32) & !3u32, (*c).r[2]);
                if !call_fn(c, 0x02038EC8u32, 0x02020EDDu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[1] = 0x18u32;
                (*c).r[1] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[2] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ((*c).r[1] << 20);
                (*c).r[1] = (((*c).r[1] as i32) >> 16) as u32;
                (*c).r[1] = ((*c).r[1] << 16);
                (*c).r[1] = ((*c).r[1] >> 16);
                (*c).r[6] = ((*c).r[1] << 16);
                (*c).r[1] = 0x14u32;
                (*c).r[0] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[13].wrapping_add(0x48u32);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ((*c).r[0] << 20);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = ((*c).r[0] >> 16);
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0] | ((*c).r[6]);
                st32(c, (*c).r[13].wrapping_add(0x48u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x22u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x02020F0Du32) {
                    return;
                }
                (*c).r[4] = (*c).r[4].wrapping_sub(0x60u32);
                (*c).r[0] = ((*c).r[4] << 16);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ((*c).r[0] << 22);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[0] = ((*c).r[0] >> 16);
                {
                    let a = (*c).r[5];
                    let b = 0x80u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[5] = r;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[4] = ((*c).r[0] << 16);
                (*c).r[0] = ((*c).r[5] << 16);
                (*c).r[7] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[7] << 22);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = ((*c).r[0] >> 16);
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[5] = ldrh(c, (*c).r[0].wrapping_add(0x3Cu32));
                (*c).r[0] = 0x23u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x40u32);
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x44u32) & !3u32, (*c).r[5]);
                if !call_fn(c, 0x02038EC8u32, 0x02020F43u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[0] = 0x1Cu32;
                (*c).r[1] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[2] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ((*c).r[0] << 20);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = ((*c).r[0] >> 16);
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0] | ((*c).r[6]);
                st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
                {
                    let b = 0x22u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x3Cu32);
                if !call_fn(c, 0x02038EC8u32, 0x02020F65u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = (*c).r[13].wrapping_add(0x34u32);
                (*c).r[0] = (*c).r[7].wrapping_add((*c).r[0]);
                (*c).r[0] = ((*c).r[0] << 22);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[7] = ((*c).r[0] >> 16);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x23u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[5]);
                if !call_fn(c, 0x02038EC8u32, 0x02020F83u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[0] = 0x20u32;
                (*c).r[1] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[2] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ((*c).r[0] << 20);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[0] = ((*c).r[0] >> 16);
                {
                    let b = ((*c).r[0] << 16);
                    let cf = (((*c).r[0] >> 16) & 1u32);
                    let r = b;
                    (*c).r[6] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x30u32);
                (*c).r[0] = (*c).r[0] | ((*c).r[6]);
                st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x22u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x02020FA7u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x58u32);
                (*c).r[0] = 0x10u32;
                (*c).r[1] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[2] = 0x2u32;
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 22);
                (*c).r[0] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[0] = ((*c).r[0] >> 16);
                (*c).r[4] = ((*c).r[0] << 16);
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x23u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x28u32);
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[5]);
                if !call_fn(c, 0x02038EC8u32, 0x02020FCDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x24u32);
                (*c).r[0] = (*c).r[0] | ((*c).r[6]);
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x22u32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02038EC8u32, 0x02020FDDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x1Cu32);
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x23u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[5]);
                if !call_fn(c, 0x02038EC8u32, 0x02020FEFu32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x41u32;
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
                if !call_fn(c, 0x02038EC8u32, 0x02020FF9u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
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

pub(super) unsafe extern "C" fn fn_020211ac(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020211B3u32) {
                    return;
                }
                (*c).r[1] = 0xCEu32;
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ((*c).r[1] << 4);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x02021AFDu32, 0x020211C3u32) {
                    return;
                }
                (*c).r[0] = 0x1528u32;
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
                (*c).r[4] = (*c).r[4].wrapping_add(0x48u32);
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
                if !call_fn(c, 0x0203EF55u32, 0x020211D3u32) {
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

pub(super) unsafe extern "C" fn fn_020225f8(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    if !call_fn(c, 0x02022605u32, 0x020225FFu32) {
        return;
    }
    if !call_fn(c, 0x0202C455u32, 0x02022603u32) {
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

pub(super) unsafe extern "C" fn fn_02022604(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    if !call_fn(c, 0x0200454Cu32, 0x0202260Bu32) {
        return;
    }
    if !call_fn(c, 0x02004560u32, 0x0202260Fu32) {
        return;
    }
    if !call_fn(c, 0x020044DCu32, 0x02022613u32) {
        return;
    }
    if !call_fn(c, 0x02004504u32, 0x02022617u32) {
        return;
    }
    if !call_fn(c, 0x020044F0u32, 0x0202261Bu32) {
        return;
    }
    if !call_fn(c, 0x02004528u32, 0x0202261Fu32) {
        return;
    }
    if !call_fn(c, 0x02004588u32, 0x02022623u32) {
        return;
    }
    if !call_fn(c, 0x020045B0u32, 0x02022627u32) {
        return;
    }
    if !call_fn(c, 0x0200459Cu32, 0x0202262Bu32) {
        return;
    }
    if !call_fn(c, 0x020045D8u32, 0x0202262Fu32) {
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

pub(super) unsafe extern "C" fn fn_02023744(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x1C0u32);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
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
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x7FFFFFFFu32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0201F8ADu32, 0x0202375Bu32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E808u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02026089u32, 0x02023767u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC44u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020295C9u32, 0x02023773u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC44u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02029655u32, 0x0202377Fu32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E808u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02026089u32, 0x0202378Bu32) {
                    return;
                }
                if !call_fn(c, 0x02046915u32, 0x0202378Fu32) {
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
                if !call_fn(c, 0x02045BC5u32, 0x02023797u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x18u32));
                (*c).r[1] = 0x0207862Cu32;
                st32(c, (*c).r[1].wrapping_add(0x1Cu32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x1Cu32));
                st32(c, (*c).r[1].wrapping_add(0x20u32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x20u32));
                st32(c, (*c).r[1].wrapping_add(0x24u32) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4Cu32));
                st32(c, (*c).r[1].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                blk = 55;
                continue;
                blk = 1;
            }
            1 => {
                if !call_fn(c, 0x0203F76Du32, 0x020237BBu32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC24u32;
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add((*c).r[0]));
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x28u32));
                (*c).r[1] = 0x0u32;
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_sub(0x10u32);
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x68u32;
                (*c).r[0] = (*c).r[2].wrapping_mul((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x38u32));
                (*c).r[1] = 0x2u32;
                (*c).r[1] = ((*c).r[1] << 10);
                (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x0207862Cu32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x48u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0].wrapping_add(0x30u32) & !3u32, (*c).r[1]);
                blk = 4;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[1] = ((*c).r[1] << 2);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0x0207862Cu32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x48u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0].wrapping_add(0x30u32) & !3u32, (*c).r[1]);
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0].wrapping_add(0x30u32) & !3u32, (*c).r[1]);
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC24u32;
                (*c).r[2] = !((*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                st32(c, (*c).r[0].wrapping_add(0x28u32) & !3u32, (*c).r[2]);
                blk = 5;
            }
            5 => {
                (*c).r[1] = 0x0206B45Cu32;
                (*c).r[0] = 0x0001EC24u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[3] = ldr32(c, (*c).r[6]);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[3]);
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[0] = 0x0207862Cu32;
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x1Cu32));
                st32(c, (*c).r[0].wrapping_add(0x20u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x20u32));
                st32(c, (*c).r[0].wrapping_add(0x24u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x4Cu32));
                st32(c, (*c).r[0].wrapping_add(0x28u32) & !3u32, (*c).r[3]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x10u32));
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
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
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
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0xCu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[2]);
                (*c).r[1] = 0x10u32;
                {
                    let a = (*c).r[2];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02029A55u32, 0x0202385Fu32) {
                    return;
                }
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = 0x0001E80Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[7] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 7;
                    continue;
                }
                blk = 34;
                continue;
                blk = 7;
            }
            7 => {
                st32(c, (*c).r[13] & !3u32, (*c).r[7]);
                blk = 8;
            }
            8 => {
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[1] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = 0x0001E810u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x64u32);
                st8(c, (*c).r[1], (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[1] = 0x020623B8u32;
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
                if !call_fn(c, 0x02014310u32, 0x02023893u32) {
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
                blk = 9;
            }
            9 => {
                blk = 33;
                continue;
                blk = 10;
            }
            10 => {
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[2] = (*c).r[2].wrapping_add(0x20u32);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[2] = b0.wrapping_add(8);
                }
                (*c).r[3] = (*c).r[13].wrapping_add(0x34u32);
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                (*c).r[0] = ldr32(c, (*c).r[2]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                (*c).r[12] = (*c).r[1];
                (*c).r[1] = 0xFFFFF060u32;
                (*c).r[0] = (*c).r[3].wrapping_sub((*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 11;
                    continue;
                }
                (*c).r[1] = 0xFAu32;
                (*c).r[1] = ((*c).r[1] << 4);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 11;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[0] = (*c).r[12];
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
                (*c).r[1] = 0xFFFFF060u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 11;
                    continue;
                }
                (*c).r[1] = 0xFAu32;
                (*c).r[1] = ((*c).r[1] << 4);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x3Cu32));
                (*c).r[1] = 0xFFFFF060u32;
                (*c).r[0] = (*c).r[2].wrapping_sub((*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 11;
                    continue;
                }
                (*c).r[1] = 0xFAu32;
                (*c).r[1] = ((*c).r[1] << 4);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 11;
                    continue;
                }
                (*c).r[5] = 0x1u32;
                blk = 11;
            }
            11 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                (*c).r[1] = (*c).r[12];
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[3]);
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x3Cu32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[0] = 0x80u32;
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
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[1] = 0x0001EC84u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[7];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                {
                    let b = (*c).r[2];
                    let r = !b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
                if !call_fn(c, 0x02023FE9u32, 0x0202392Fu32) {
                    return;
                }
                blk = 13;
                continue;
                blk = 12;
            }
            12 => {
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                blk = 13;
            }
            13 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[0] = 0x4u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC24u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x34u32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 20;
                    continue;
                }
                blk = 14;
            }
            14 => {
                (*c).r[0] = 0x20u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC24u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x44u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 20;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x48u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 20;
                    continue;
                }
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 8);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 20;
                    continue;
                }
                blk = 16;
            }
            16 => {
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 18;
                    continue;
                }
                blk = 17;
            }
            17 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x30u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 20;
                    continue;
                }
                blk = 18;
            }
            18 => {
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 8);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[0] = 0x10u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 20;
                    continue;
                }
                blk = 19;
            }
            19 => {
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x28u32));
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 21;
                    continue;
                }
                blk = 20;
            }
            20 => {
                blk = 33;
                continue;
                blk = 21;
            }
            21 => {
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[0] = 0xAu32;
                st32(c, (*c).r[6].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                blk = 33;
                continue;
                blk = 22;
            }
            22 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 24;
                    continue;
                }
                (*c).r[0] = 0x10u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 23;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 33;
                    continue;
                }
                blk = 23;
            }
            23 => {
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x28u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 33;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 24;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 24;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[6].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                blk = 33;
                continue;
                blk = 24;
            }
            24 => {
                (*c).r[0] = 0x1u32;
                {
                    let b = ((*c).r[0] << 12);
                    let cf = (((*c).r[0] >> 20) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 25;
                    continue;
                }
                if !call_fn(c, 0x02024EB9u32, 0x02023A3Du32) {
                    return;
                }
                st32(c, (*c).r[6].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 33;
                    continue;
                }
                (*c).r[5] = 0x1u32;
                blk = 25;
            }
            25 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                {
                    let b = ((*c).r[0] << 14);
                    let cf = (((*c).r[0] >> 18) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                if !call_fn(c, 0x020251A5u32, 0x02023A53u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 33;
                    continue;
                }
                blk = 26;
            }
            26 => {
                (*c).r[0] = 0x2u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                {
                    let b = ((*c).r[0] << 14);
                    let cf = (((*c).r[0] >> 18) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 27;
                    continue;
                }
                if !call_fn(c, 0x020251A5u32, 0x02023A65u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 33;
                    continue;
                }
                blk = 27;
            }
            27 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                {
                    let b = ((*c).r[0] << 16);
                    let cf = (((*c).r[0] >> 16) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 28;
                    continue;
                }
                if !call_fn(c, 0x02024C4Du32, 0x02023A77u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 33;
                    continue;
                }
                blk = 28;
            }
            28 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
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
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[7]);
                blk = 34;
                continue;
                blk = 29;
            }
            29 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[1] = 0x8u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 30;
                    continue;
                }
                (*c).r[1] = 0x2u32;
                (*c).r[1] = ((*c).r[1] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 30;
                    continue;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x64u32);
                (*c).r[0] = 0x1u32;
                st8(c, (*c).r[4], (*c).r[0]);
                blk = 30;
            }
            30 => {
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 33;
                    continue;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                if !call_fn(c, 0x02002C3Cu32, 0x02023AA5u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                if (*c).n == (*c).v {
                    blk = 31;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x02023AAFu32) {
                    return;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 32;
                continue;
                blk = 31;
            }
            31 => {
                if !call_fn(c, 0x02002C3Cu32, 0x02023AB7u32) {
                    return;
                }
                blk = 32;
            }
            32 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 33;
                    continue;
                }
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[7]);
                blk = 33;
            }
            33 => {
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = 0x0001E80Cu32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[7];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 34;
                    continue;
                }
                poll(c);
                blk = 8;
                continue;
                blk = 34;
            }
            34 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 35;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = 0x0001E810u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                blk = 36;
                continue;
                blk = 35;
            }
            35 => {
                (*c).r[4] = 0x0u32;
                blk = 36;
            }
            36 => {
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 39;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E804u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xFE8u32;
                (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x1Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 37;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_sub(0xB0u32);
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
                if !call_fn(c, 0x0205461Du32, 0x02023B13u32) {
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
                    blk = 37;
                    continue;
                }
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[1] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x5Cu32));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A0789u32, 0x02023B23u32) {
                    return;
                }
                blk = 39;
                continue;
                blk = 37;
            }
            37 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 38;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 39;
                    continue;
                }
                blk = 38;
            }
            38 => {
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[1] = 0x2u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x5Cu32));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A0789u32, 0x02023B43u32) {
                    return;
                }
                blk = 39;
            }
            39 => {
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
                    blk = 40;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E804u32;
                (*c).r[2] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add(0xCu32));
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add(0x10u32));
                if !call_fn(c, 0x0202AF79u32, 0x02023B59u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 40;
                    continue;
                }
                (*c).r[4] = 0x0u32;
                blk = 40;
            }
            40 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 42;
                    continue;
                }
                if !call_fn(c, 0x0202558Du32, 0x02023B67u32) {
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
                    blk = 41;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x5Cu32));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[4] = 0x02062168u32;
                if !call_fn(c, 0x020A0789u32, 0x02023B7Du32) {
                    return;
                }
                blk = 42;
                continue;
                blk = 41;
            }
            41 => {
                if !call_fn(c, 0x0202588Du32, 0x02023B83u32) {
                    return;
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 42;
                    continue;
                }
                (*c).r[3] = ((*c).r[2] << 2);
                (*c).r[2] = 0x02062124u32;
                (*c).r[0] = 0x1u32;
                (*c).r[4] = 0x020621D0u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x020623C0u32;
                (*c).r[2] = ldr32(c, (*c).r[2].wrapping_add((*c).r[3]));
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
                if !call_fn(c, 0x02013EFCu32, 0x02023BA1u32) {
                    return;
                }
                blk = 42;
            }
            42 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 43;
                    continue;
                }
                blk = 55;
                continue;
                blk = 43;
            }
            43 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 45;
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
                    blk = 45;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 45;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 45;
                    continue;
                }
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 44;
                    continue;
                }
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x64u32));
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
                    blk = 45;
                    continue;
                }
                blk = 44;
            }
            44 => {
                if !call_fn(c, 0x02024CE9u32, 0x02023BDBu32) {
                    return;
                }
                blk = 45;
            }
            45 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[0] = 0x40u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 46;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[5] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001EC84u32;
                (*c).r[5] = (*c).r[5].wrapping_add(0x20u32);
                st32(c, (*c).r[1].wrapping_add((*c).r[0]) & !3u32, (*c).r[7]);
                (*c).r[3] = (*c).r[13].wrapping_add(0x1Cu32);
                {
                    let b0 = (*c).r[5];
                    let a = b0 & !3u32;
                    (*c).r[0] = ld32(c, a);
                    (*c).r[1] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = b0.wrapping_add(8);
                }
                (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                (*c).r[0] = ldr32(c, (*c).r[5]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x54u32));
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x58u32));
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x5Cu32));
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02023ECDu32, 0x02023C19u32) {
                    return;
                }
                blk = 46;
            }
            46 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 49;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 49;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 49;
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
                    blk = 47;
                    continue;
                }
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x64u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 48;
                    continue;
                }
                blk = 47;
            }
            47 => {
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                blk = 48;
            }
            48 => {
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 49;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020A0789u32, 0x02023C55u32) {
                    return;
                }
                blk = 49;
            }
            49 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                (*c).r[1] = 0x10u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 50;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                blk = 50;
            }
            50 => {
                (*c).r[1] = 0x80u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 51;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                blk = 51;
            }
            51 => {
                (*c).r[1] = 0x2u32;
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 52;
                    continue;
                }
                (*c).r[0] = 0x61u32;
                (*c).r[1] = 0x62u32;
                {
                    let b = 0x63u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[2] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[2]));
                if !call_fn(c, 0x0202516Du32, 0x02023C83u32) {
                    return;
                }
                (*c).r[1] = 0x0207862Cu32;
                st32(c, (*c).r[1].wrapping_add(0x50u32) & !3u32, (*c).r[0]);
                blk = 52;
            }
            52 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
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
                    blk = 55;
                    continue;
                }
                (*c).r[3] = 0x0206B45Cu32;
                (*c).r[2] = 0x0001EC24u32;
                (*c).r[0] = ldr32(c, (*c).r[3].wrapping_add(0x4u32));
                (*c).r[5] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 53;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x4u32));
                {
                    let a = (*c).r[2];
                    let b = 0xCu32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[1] = 0x020623C4u32;
                (*c).r[2] = ld8(c, (*c).r[2]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x40u32);
                if !call_fn(c, 0x02013EFCu32, 0x02023CB1u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x140u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xC0u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x40u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02025EB1u32, 0x02023CBDu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0xC0u32);
                if !call_fn(c, 0x0201F93Du32, 0x02023CC3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 54;
                    continue;
                }
                (*c).r[5] = (*c).r[13].wrapping_add(0xC0u32);
                blk = 54;
                continue;
                blk = 53;
            }
            53 => {
                (*c).r[2] = 0x020623D8u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x140u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0xC0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02025EB1u32, 0x02023CD7u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0xC0u32);
                if !call_fn(c, 0x0201F93Du32, 0x02023CDDu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 54;
                    continue;
                }
                (*c).r[5] = (*c).r[13].wrapping_add(0xC0u32);
                blk = 54;
            }
            54 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[13].wrapping_add(0x140u32);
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
                if !call_fn(c, 0x0203F025u32, 0x02023CEDu32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = ((*c).r[0] << 2);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x0001EA10u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x0001EC24u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                st32(c, (*c).r[0].wrapping_add(0x28u32) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x02045BC5u32, 0x02023D05u32) {
                    return;
                }
                blk = 55;
            }
            55 => {
                if !call_fn(c, 0x02046FD5u32, 0x02023D09u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x02028C59u32, 0x02023D13u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E808u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02026015u32, 0x02023D1Fu32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001F3A8u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                let x = arm_iw((*c).r[1]);
                if !call_fn(c, x, 0x02023D2Du32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E808u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02026089u32, 0x02023D39u32) {
                    return;
                }
                (*c).r[0] = 0x2u32;
                (*c).r[1] = 0x040004C8u32;
                {
                    let b = ((*c).r[0] << 18);
                    let cf = (((*c).r[0] >> 14) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x7FFFu32;
                st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E804u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202A3F9u32, 0x02023D51u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x0202A031u32, 0x02023D5Bu32) {
                    return;
                }
                (*c).r[7] = 0x0u32;
                (*c).r[4] = 0x0206B45Cu32;
                (*c).r[5] = (*c).r[7].wrapping_add(0x0u32);
                blk = 56;
            }
            56 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02028C59u32, 0x02023D6Bu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001F3B0u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 58;
                    continue;
                }
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x60u32));
                {
                    let a = (*c).r[0];
                    let b = 0x53u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 58;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x5Au32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 58;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
                (*c).r[3] = 0x1E6Du32;
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x20u32));
                (*c).r[1] = 0x1333u32;
                (*c).r[2] = (*c).r[2].wrapping_add((*c).r[1]);
                (*c).r[1] = 0x0001F3B0u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[2].wrapping_add((*c).r[5]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                (*c).r[0] = 0x0001F3B0u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[2].wrapping_add((*c).r[5]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x50u32));
                (*c).r[0] = 0x0001F3B0u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                st32(c, (*c).r[0].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001F3B0u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[1] = 0x1E6Cu32;
                (*c).r[1] = ldrsb(c, (*c).r[2].wrapping_add((*c).r[1]));
                (*c).r[2] = ldrsb(c, (*c).r[2].wrapping_add((*c).r[3]));
                if !call_fn(c, 0x02059AD1u32, 0x02023DC1u32) {
                    return;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[3].wrapping_add(0x4u32);
                (*c).r[6] = (*c).r[3].wrapping_add((*c).r[5]);
                (*c).r[3] = 0x1E6Eu32;
                blk = 57;
                continue;
                blk = 57;
            }
            57 => {
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[6] = ldrsb(c, (*c).r[6].wrapping_add((*c).r[3]));
                (*c).r[3] = 0xAu32;
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let r = (*c).r[6].wrapping_mul((*c).r[3]);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02029261u32, 0x02023E3Fu32) {
                    return;
                }
                blk = 58;
            }
            58 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02028DD5u32, 0x02023E49u32) {
                    return;
                }
                (*c).r[0] = 0x7Au32;
                (*c).r[0] = ((*c).r[0] << 6);
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[7];
                    let b = 0x10u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 56;
                    continue;
                }
                if !call_fn(c, 0x02025669u32, 0x02023E59u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x0001E808u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02026089u32, 0x02023E65u32) {
                    return;
                }
                if !call_fn(c, 0x02046915u32, 0x02023E69u32) {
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
                    blk = 59;
                    continue;
                }
                if !call_fn(c, 0x0204AFEDu32, 0x02023E71u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x00023A5Cu32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0205A5C1u32, 0x02023E7Du32) {
                    return;
                }
                blk = 61;
                continue;
                blk = 59;
            }
            59 => {
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x00023A5Cu32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                let x = arm_iw((*c).r[1]);
                if !call_fn(c, x, 0x02023E8Du32) {
                    return;
                }
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x60u32));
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
                    blk = 60;
                    continue;
                }
                (*c).r[0] = 0x0206CA72u32;
                (*c).r[1] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                {
                    let b = ((*c).r[0] << 10);
                    let cf = (((*c).r[0] >> 22) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 61;
                    continue;
                }
                blk = 60;
            }
            60 => {
                if !call_fn(c, 0x02025C49u32, 0x02023EA5u32) {
                    return;
                }
                blk = 61;
            }
            61 => {
                if !call_fn(c, 0x02025E41u32, 0x02023EA9u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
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
                    blk = 62;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                blk = 62;
            }
            62 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x1C0u32);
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

pub(super) unsafe extern "C" fn fn_020245a4(c: *mut Cpu) {
    (*c).r[0] = 0x0206B45Cu32;
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_02024660(c: *mut Cpu) {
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
                (*c).r[1] = 0x0206B45Cu32;
                (*c).r[2] = 0x71u32;
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[3] = 0x0001F3BCu32;
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = ((*c).r[2] << 4);
                blk = 1;
            }
            1 => {
                (*c).r[5] = ldr32(c, (*c).r[6].wrapping_add((*c).r[3]));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[2] = 0x0001F3BCu32;
                (*c).r[2] = (*c).r[1].wrapping_add((*c).r[2]);
                (*c).r[1] = 0x71u32;
                (*c).r[1] = ((*c).r[1] << 4);
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add((*c).r[2]);
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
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
                if !call_fn(c, 0x020244FDu32, 0x02024693u32) {
                    return;
                }
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02024579u32, 0x0202469Du32) {
                    return;
                }
                st32(c, (*c).r[5] & !3u32, (*c).r[4]);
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

pub(super) unsafe extern "C" fn fn_02024a0c(c: *mut Cpu) {
    (*c).r[0] = 0x0206B45Cu32;
    (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
    (*c).r[0] = 0x0001EC18u32;
    (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
    (*c).r[0] = ld8(c, (*c).r[0]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_02024ad0(c: *mut Cpu) {
    (*c).r[0] = 0x0206B45Cu32;
    (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
    (*c).r[0] = 0x0001EC24u32;
    (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_0202558c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(4) & !3u32;
                    st32(c, a, (*c).r[4]);
                    (*c).r[13] = b0.wrapping_sub(4);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
                (*c).r[3] = 0x02062188u32;
                (*c).r[2] = (*c).r[13].wrapping_add(0x0u32);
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
                (*c).r[0] = ldr32(c, (*c).r[3]);
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x5Cu32));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x20u32));
                {
                    let a = (*c).r[2];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                {
                    let a = (*c).r[2];
                    let b = 0x2Du32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                blk = 1;
            }
            1 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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
                    (*c).r[13] = b0.wrapping_add(4);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[2] = ldr32(c, (*c).r[13]);
                (*c).r[4] = (*c).r[3].wrapping_sub((*c).r[2]);
                (*c).r[3] = 0xFFFFF060u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[3];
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
                (*c).r[2] = 0xFAu32;
                (*c).r[2] = ((*c).r[2] << 4);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[4] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[4]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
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
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[3];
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
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 4;
                    continue;
                }
                blk = 3;
            }
            3 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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
                    (*c).r[13] = b0.wrapping_add(4);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x0209C9B4u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x68u32));
                (*c).r[0] = 0x2u32;
                {
                    let b = ((*c).r[0] << 12);
                    let cf = (((*c).r[0] >> 20) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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
                    (*c).r[13] = b0.wrapping_add(4);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 5;
            }
            5 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0202561c(c: *mut Cpu) {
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
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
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
                (*c).r[0] = 0x0u32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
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
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x0001E808u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202854Du32, 0x02025637u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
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
                (*c).r[1] = (*c).r[1].wrapping_add(0x02025640u32);
                (*c).r[1] = ldrh(c, (*c).r[1].wrapping_add(0x6u32));
                (*c).r[1] = ((*c).r[1] << 16);
                {
                    let b = (((*c).r[1] as i32) >> 16) as u32;
                    let cf = (((*c).r[1] >> 15) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x02025648u32.wrapping_add((*c).r[1]) & !1u32) | 1u32;
                    match x {
                        0x0202564Fu32 => {
                            blk = 2;
                            continue;
                        }
                        0x02025653u32 => {
                            blk = 3;
                            continue;
                        }
                        0x02025657u32 => {
                            blk = 4;
                            continue;
                        }
                        0x0202565Bu32 => {
                            blk = 5;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 2;
            }
            2 => {
                {
                    let b = 0x35u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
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
                blk = 3;
            }
            3 => {
                {
                    let b = 0x36u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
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
                blk = 4;
            }
            4 => {
                {
                    let b = 0x37u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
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
                blk = 5;
            }
            5 => {
                {
                    let b = 0x38u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                blk = 6;
            }
            6 => {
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

pub(super) unsafe extern "C" fn fn_02025668(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x28u32);
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x0203F76Du32, 0x02025687u32) {
                    return;
                }
                (*c).r[7] = 0x0u32;
                (*c).r[4] = 0x0206B45Cu32;
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[5] = (*c).r[7].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[13].wrapping_add(0x4u32);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[3] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add(0x1Cu32));
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[3].wrapping_add(0x24u32));
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add(0x5Cu32));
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
                (*c).r[3] = 0x7FFFFFFFu32;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = (*c).r[3].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                blk = 2;
            }
            2 => {
                blk = 13;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[13].wrapping_add(0x10u32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x1Cu32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201FDC5u32, 0x020256C5u32) {
                    return;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[3].wrapping_add((*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add(0x60u32));
                {
                    let a = (*c).r[0];
                    let b = 0x53u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x5Au32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = 0x59u32;
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xEDAu32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0x1E68u32;
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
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
                if !call_fn(c, 0x02002C3Cu32, 0x020256EDu32) {
                    return;
                }
                (*c).r[1] = 0x2u32;
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 13;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0x1E74u32;
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x40u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x186u32;
                if !call_fn(c, 0x02056775u32, 0x02025709u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = 0x1u32;
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 13;
                continue;
                blk = 4;
            }
            4 => {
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
                if !call_fn(c, 0x02002C3Cu32, 0x0202571Bu32) {
                    return;
                }
                (*c).r[1] = 0x3u32;
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 13;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = 0x1E74u32;
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x40u32;
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                {
                    let b = 0x14u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020569E1u32, 0x02025735u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = 0x0u32;
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 13;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x1E74u32;
                (*c).r[1] = 0x40u32;
                (*c).r[0] = (*c).r[3].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020569E1u32, 0x02025751u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = 0x1u32;
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 13;
                continue;
                blk = 6;
            }
            6 => {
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
                if !call_fn(c, 0x02002C3Cu32, 0x02025763u32) {
                    return;
                }
                (*c).r[1] = 0xAu32;
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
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
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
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
                blk = 8;
            }
            8 => {
                (*c).r[0] = 0x1E68u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x02046915u32, 0x0202577Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x60u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                blk = 10;
                continue;
                blk = 9;
            }
            9 => {
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 10;
            }
            10 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[1] = 0x0u32.wrapping_sub((*c).r[1]);
                blk = 11;
            }
            11 => {
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 10);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                if (*c).n != (*c).v {
                    blk = 12;
                    continue;
                }
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 13;
                continue;
                blk = 12;
            }
            12 => {
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[5]);
                (*c).r[0] = 0x1E68u32;
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 13;
            }
            13 => {
                (*c).r[0] = 0x7Au32;
                (*c).r[0] = ((*c).r[0] << 6);
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[7];
                    let b = 0x10u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 14;
                    continue;
                }
                poll(c);
                blk = 1;
                continue;
                blk = 14;
            }
            14 => {
                if !call_fn(c, 0x02024A0Du32, 0x020257D9u32) {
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
                    blk = 16;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x5Bu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 15;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x5Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x1E64u32;
                st32(c, (*c).r[1].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                blk = 16;
                continue;
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0x0206B45Cu32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x1E64u32;
                st32(c, (*c).r[1].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                blk = 16;
            }
            16 => {
                if !call_fn(c, 0x02024A0Du32, 0x02025807u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x9u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 18;
                    continue;
                }
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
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
                    blk = 18;
                    continue;
                }
                if !call_fn(c, 0x02046915u32, 0x0202581Bu32) {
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
                    blk = 18;
                    continue;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x1Cu32);
                if !call_fn(c, 0x0202561Du32, 0x02025825u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x38u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[1] = 0x0206B45Cu32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x20u32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[1] = 0x00023A60u32;
                (*c).r[0] = 0xFAu32;
                {
                    let a = (*c).r[2];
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
                if !call_fn(c, 0x02056775u32, 0x0202583Fu32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0x20u32) & !3u32, (*c).r[1]);
                (*c).r[13] = (*c).r[13].wrapping_add(0x28u32);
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
                blk = 17;
            }
            17 => {
                {
                    let a = (*c).r[0];
                    let b = 0x38u32;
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
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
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
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = 0x00023A60u32;
                {
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x020569E1u32, 0x02025861u32) {
                    return;
                }
                (*c).r[0] = 0x0206B45Cu32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0x20u32) & !3u32, (*c).r[1]);
                blk = 18;
            }
            18 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x28u32);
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

pub(super) unsafe extern "C" fn fn_0202588c(c: *mut Cpu) {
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
                (*c).r[3] = 0x0209CA1Cu32;
                (*c).r[2] = 0x1u32;
                (*c).r[0] = ldr32(c, (*c).r[3]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x64u32));
                (*c).r[1] = 0xFAu32;
                (*c).r[1] = ((*c).r[1] << 2);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x020258AFu32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0xAu32;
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
                blk = 1;
            }
            1 => {
                (*c).r[2] = 0x2u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x64u32));
                (*c).r[1] = 0x1388u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x020258D1u32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0xBu32;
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
                blk = 2;
            }
            2 => {
                (*c).r[2] = 0x4u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x64u32));
                (*c).r[1] = 0x2710u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x020258F3u32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0xCu32;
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
                blk = 3;
            }
            3 => {
                (*c).r[1] = 0x8u32;
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[2] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[2].wrapping_add(0x64u32));
                (*c).r[2] = 0x4E20u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x02025915u32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0xDu32;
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
                blk = 4;
            }
            4 => {
                (*c).r[2] = ((*c).r[1] << 11);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[2] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[2].wrapping_add(0x64u32));
                (*c).r[2] = 0x7530u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let b = ((*c).r[1] << 11);
                    let cf = (((*c).r[1] >> 21) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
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
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x02025937u32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0xEu32;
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
                blk = 5;
            }
            5 => {
                (*c).r[2] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[2] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[2].wrapping_add(0x64u32));
                (*c).r[2] = 0x9C40u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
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
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x02025959u32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0xFu32;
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
                blk = 6;
            }
            6 => {
                (*c).r[2] = 0x10u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x64u32));
                (*c).r[1] = 0x000186A0u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02022241u32, 0x0202597Bu32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                {
                    let b = 0x10u32;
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
                blk = 7;
            }
            7 => {
                (*c).r[2] = 0x20u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x64u32));
                (*c).r[1] = 0xC350u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 8;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[3]);
                (*c).r[0] = (*c).r[0] | ((*c).r[2]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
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
                blk = 8;
            }
            8 => {
                (*c).r[2] = 0x1u32;
                (*c).r[2] = ((*c).r[2] << 12);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x64u32));
                (*c).r[1] = 0x000124F8u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[3]);
                (*c).r[0] = (*c).r[0] | ((*c).r[2]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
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
                blk = 9;
            }
            9 => {
                (*c).r[1] = 0x0209C9B4u32;
                (*c).r[4] = 0x0u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x4Cu32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x50u32));
                (*c).r[5] = 0x20u32;
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[5] = 0x1u32;
                (*c).r[4] = 0x0u32;
                (*c).r[5] = ((*c).r[5] << 22);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[4] = 0x40u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let a = (*c).r[5];
                    let b = (*c).r[4];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[3]);
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                {
                    let b = 0x4u32;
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
                blk = 10;
            }
            10 => {
                (*c).r[5] = 0x1u32;
                (*c).r[4] = 0x0u32;
                (*c).r[5] = ((*c).r[5] << 8);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[4] = 0x8u32;
                (*c).r[5] = 0x0u32;
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[4] = 0x80u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let a = (*c).r[5];
                    let b = (*c).r[4];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[3]);
                (*c).r[0] = (*c).r[0] | ((*c).r[4]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                {
                    let b = 0x5u32;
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
                blk = 11;
            }
            11 => {
                (*c).r[5] = 0x2u32;
                (*c).r[4] = 0x0u32;
                (*c).r[5] = ((*c).r[5] << 10);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[4] = 0x2u32;
                (*c).r[5] = 0x0u32;
                (*c).r[4] = ((*c).r[4] << 14);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[4] = 0x2u32;
                (*c).r[4] = ((*c).r[4] << 14);
                (*c).r[4] = ((*c).r[4] >> 7);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 14);
                (*c).r[1] = ldr32(c, (*c).r[3]);
                {
                    let b = ((*c).r[0] >> 7);
                    let cf = (((*c).r[0] >> 6) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                {
                    let b = 0x6u32;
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
                blk = 12;
            }
            12 => {
                (*c).r[5] = 0x2u32;
                (*c).r[4] = 0x0u32;
                (*c).r[5] = ((*c).r[5] << 12);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                (*c).r[4] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[5] = 0x1u32;
                (*c).r[4] = 0x0u32;
                (*c).r[5] = ((*c).r[5] << 24);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[4] = 0x1u32;
                (*c).r[4] = ((*c).r[4] << 24);
                (*c).r[4] = ((*c).r[4] >> 15);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[1] = ldr32(c, (*c).r[3]);
                {
                    let b = ((*c).r[0] >> 15);
                    let cf = (((*c).r[0] >> 14) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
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
                blk = 13;
            }
            13 => {
                (*c).r[4] = 0x40u32;
                (*c).r[5] = 0x0u32;
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[4] = 0x1u32;
                (*c).r[5] = 0x0u32;
                (*c).r[4] = ((*c).r[4] << 12);
                (*c).r[4] = (*c).r[4] & ((*c).r[1]);
                (*c).r[6] = 0x0u32;
                (*c).r[5] = (*c).r[5] & ((*c).r[2]);
                (*c).r[6] = (*c).r[6] ^ ((*c).r[4]);
                (*c).r[7] = 0x0u32;
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[4] = (*c).r[4] ^ ((*c).r[7]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[6];
                    let r = a | b;
                    (*c).r[4] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[4] = 0x1u32;
                (*c).r[4] = ((*c).r[4] << 12);
                (*c).r[4] = ((*c).r[4] >> 2);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 12);
                (*c).r[1] = ldr32(c, (*c).r[3]);
                {
                    let b = ((*c).r[0] >> 2);
                    let cf = (((*c).r[0] >> 1) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                {
                    let b = 0x8u32;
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
                blk = 14;
            }
            14 => {
                (*c).r[5] = 0x0007FFFFu32;
                (*c).r[4] = 0x0u32;
                (*c).r[4] = !((*c).r[4]);
                (*c).r[5] = (*c).r[5] & ((*c).r[1]);
                (*c).r[4] = (*c).r[4] & ((*c).r[2]);
                (*c).r[2] = 0x0007FFFFu32;
                (*c).r[1] = 0x0u32;
                (*c).r[1] = !((*c).r[1]);
                (*c).r[2] = (*c).r[2] ^ ((*c).r[5]);
                (*c).r[1] = (*c).r[1] ^ ((*c).r[4]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a | b;
                    (*c).r[1] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[1] = 0x2u32;
                (*c).r[1] = ((*c).r[1] << 10);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[3]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                {
                    let b = 0x9u32;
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
                blk = 15;
            }
            15 => {
                (*c).r[1] = 0x1u32;
                {
                    let b = ((*c).r[1] << 16);
                    let cf = (((*c).r[1] >> 16) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0x0209C9B4u32;
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x64u32));
                (*c).r[0] = 0x0007C830u32;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0xBFu32;
                (*c).r[2] = ldr32(c, (*c).r[3]);
                {
                    let b = ((*c).r[0] << 6);
                    let cf = (((*c).r[0] >> 26) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = (*c).r[0] | ((*c).r[2]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                {
                    let b = 0x2u32;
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
                blk = 16;
            }
            16 => {
                (*c).r[0] = 0x0u32;
                {
                    let b = (*c).r[0];
                    let r = !b;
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

pub(super) unsafe extern "C" fn fn_02025e40(c: *mut Cpu) {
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
                (*c).r[0] = 0x0206B45Cu32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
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
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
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
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x0209C9B4u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x68u32));
                (*c).r[0] = 0x10u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[4] = 0x020994CAu32;
                if !call_fn(c, 0x02022295u32, 0x02025E6Du32) {
                    return;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                (*c).r[1] = 0x0209CA14u32;
                (*c).r[0] = 0xEu32;
                (*c).r[0] = ldrsb(c, (*c).r[1].wrapping_add((*c).r[0]));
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
                st8(c, (*c).r[1].wrapping_add(0xEu32), (*c).r[0]);
                st8(c, (*c).r[4], (*c).r[2]);
                blk = 1;
            }
            1 => {
                if !call_fn(c, 0x02022241u32, 0x02025E85u32) {
                    return;
                }
                (*c).r[1] = 0x0209CA14u32;
                (*c).r[2] = 0xEu32;
                (*c).r[1] = ldrsb(c, (*c).r[1].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                (*c).r[0] = 0x020994ACu32;
                {
                    let a = (*c).r[2];
                    let b = 0xFu32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st8(c, (*c).r[0].wrapping_add(0x1Eu32), (*c).r[2]);
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_02026014(c: *mut Cpu) {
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
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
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
                    blk = 4;
                    continue;
                }
                if !call_fn(c, 0x02046915u32, 0x02026023u32) {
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
                if !call_fn(c, 0x0204695Du32, 0x0202602Bu32) {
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
                (*c).r[0] = 0x11u32;
                (*c).r[1] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 4);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = 0x8F4u32;
                (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x11u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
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
                if !call_fn(c, 0x02027E79u32, 0x02026057u32) {
                    return;
                }
                (*c).r[0] = 0x11u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ((*c).r[0] << 4);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x838u32;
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
                if !call_fn(c, 0x0202844Du32, 0x0202606Du32) {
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
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                if !call_fn(c, 0x02027741u32, 0x0202607Fu32) {
                    return;
                }
                blk = 4;
            }
            4 => {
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

pub(super) unsafe extern "C" fn fn_02026088(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(12) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[4]);
        st32(c, a.wrapping_add(8), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(12);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
    st32(c, (*c).r[13] & !3u32, (*c).r[0]);
    (*c).r[0] = 0x1u32;
    {
        let b = ((*c).r[0] << 14);
        let cf = (((*c).r[0] >> 18) & 1u32);
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
    (*c).r[0] = 0x020710C4u32;
    st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
    (*c).r[0] = ldr32(c, (*c).r[4]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
    (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
    (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
    if !call_fn(c, 0x020025E8u32, 0x020260A9u32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0x50u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    (*c).r[3] = 0x02071108u32;
    (*c).r[2] = (*c).r[2] & !((*c).r[0]);
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
    (*c).r[0] = 0x020712BCu32;
    st32(c, (*c).r[0].wrapping_add(0x40u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
    st32(c, (*c).r[0].wrapping_add(0x44u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
    st32(c, (*c).r[0].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
    st32(c, (*c).r[0].wrapping_add(0x4Cu32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x30u32));
    st32(c, (*c).r[0].wrapping_add(0x50u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x34u32));
    st32(c, (*c).r[0].wrapping_add(0x54u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x20u32));
    st32(c, (*c).r[0].wrapping_add(0x58u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
    st32(c, (*c).r[0].wrapping_add(0x5Cu32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
    st32(c, (*c).r[0].wrapping_add(0x60u32) & !3u32, (*c).r[1]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[4] = (*c).r[4].wrapping_add(0x20u32);
    (*c).r[0] = (*c).r[0].wrapping_add(0x14u32);
    (*c).r[1] = (*c).r[1].wrapping_add(0x2Cu32);
    {
        let a = (*c).r[4];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x02001E1Cu32, 0x020260EBu32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0xE8u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a & !b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
    (*c).r[13] = (*c).r[13].wrapping_add(0xCu32);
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

pub(super) unsafe extern "C" fn fn_02026214(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[3] = ldr32(c, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[3];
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
                (*c).r[2] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[3];
                    let b = (*c).r[2];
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
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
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
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[2];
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
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 1;
            }
            1 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_02026238(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x18u32);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x14u32));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x02026215u32, 0x02026263u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x18u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[4] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                {
                    let a = (*c).r[2];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = 0x119Au32;
                (*c).r[0] = (*c).r[3].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[2];
                    let b = (*c).r[4];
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
                blk = 2;
            }
            2 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x18u32);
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
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x02026215u32, 0x02026287u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x18u32);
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

pub(super) unsafe extern "C" fn fn_0202632c(c: *mut Cpu) {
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
                (*c).r[14] = (*c).r[2];
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x34u32));
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[7] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[3] = ldr32(c, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                (*c).r[6] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[3];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                (*c).r[3] = (*c).r[14];
                st32(c, (*c).r[3] & !3u32, (*c).r[1]);
                st32(c, (*c).r[7] & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[3] = 0x1u32;
                st32(c, (*c).r[1] & !3u32, (*c).r[3]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x2u32;
                st32(c, (*c).r[6] & !3u32, (*c).r[1]);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                st32(c, (*c).r[6] & !3u32, (*c).r[3]);
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x1u32;
                blk = 3;
            }
            3 => {
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                (*c).r[3] = (*c).r[5].wrapping_sub(0x1u32);
                (*c).r[3] = ((*c).r[3] << 2);
                (*c).r[3] = ldr32(c, (*c).r[2].wrapping_add((*c).r[3]));
                {
                    let a = (*c).r[3];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                (*c).r[3] = (*c).r[5].wrapping_sub(0x2u32);
                (*c).r[1] = (*c).r[14];
                st32(c, (*c).r[1] & !3u32, (*c).r[3]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                (*c).r[3] = (*c).r[1].wrapping_sub(0x1u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                st32(c, (*c).r[1] & !3u32, (*c).r[3]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                (*c).r[1] = (*c).r[1].wrapping_sub(0x1u32);
                st32(c, (*c).r[6] & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = (*c).r[1].wrapping_sub(0x3u32);
                blk = 5;
                continue;
                blk = 4;
            }
            4 => {
                (*c).r[1] = (*c).r[1].wrapping_sub(0x2u32);
                blk = 5;
            }
            5 => {
                st32(c, (*c).r[7] & !3u32, (*c).r[1]);
                (*c).r[1] = 0x1u32;
                blk = 6;
            }
            6 => {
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
                    blk = 10;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                (*c).r[1] = 0x0u32;
                (*c).r[3] = (*c).r[3].wrapping_sub(0x1u32);
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 10;
                    continue;
                }
                blk = 7;
            }
            7 => {
                (*c).r[5] = ldr32(c, (*c).r[2]);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 9;
                    continue;
                }
                (*c).r[5] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = (*c).r[14];
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[0] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[1].wrapping_sub(0x1u32);
                st32(c, (*c).r[7] & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[1].wrapping_add(0x2u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x28u32));
                (*c).r[1] = (*c).r[1].wrapping_sub(0x1u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 8;
                    continue;
                }
                st32(c, (*c).r[6] & !3u32, (*c).r[2]);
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
                blk = 8;
            }
            8 => {
                st32(c, (*c).r[6] & !3u32, (*c).r[0]);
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
                blk = 9;
            }
            9 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x4u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 7;
                    continue;
                }
                blk = 10;
            }
            10 => {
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

pub(super) unsafe extern "C" fn fn_020263dc(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x18u32);
                (*c).r[5] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[2]);
                (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x10u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x8u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x14u32);
                (*c).r[3] = (*c).r[13].wrapping_add(0xCu32);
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
                if !call_fn(c, 0x0202632Du32, 0x02026401u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[6].wrapping_add(0x2Cu32));
                (*c).r[2] = 0xCu32;
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[2].wrapping_mul((*c).r[3]);
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[2] = (*c).r[3].wrapping_mul((*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[2]);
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
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[5] & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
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
                    blk = 2;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[1]);
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x18u32);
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

pub(super) unsafe extern "C" fn fn_02026440(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x40u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x58u32));
                (*c).r[4] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x58u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x5Cu32));
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x5Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x7FFFFFFFu32;
                (*c).r[5] = (*c).r[2].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x64u32));
                (*c).r[6] = (*c).r[3].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[4]);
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
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[4]);
                blk = 2;
            }
            2 => {
                (*c).r[7] = (*c).r[13].wrapping_add(0x34u32);
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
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
                st32(c, (*c).r[13] & !3u32, (*c).r[4]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x58u32));
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201FFE5u32, 0x02026485u32) {
                    return;
                }
                blk = 5;
                continue;
                blk = 4;
            }
            4 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = (*c).r[13].wrapping_add(0x28u32);
                if !call_fn(c, 0x0201FFADu32, 0x02026493u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x28u32);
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
                if !call_fn(c, 0x0201FDC5u32, 0x0202649Du32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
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
                if !call_fn(c, 0x02002C3Cu32, 0x020264A7u32) {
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
                    blk = 6;
                    continue;
                }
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
                if !call_fn(c, 0x02002C3Cu32, 0x020264B1u32) {
                    return;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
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
                if !call_fn(c, 0x02002C3Cu32, 0x020264BBu32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 8;
                    continue;
                }
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 9;
                    continue;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x8u32);
                poll(c);
                blk = 3;
                continue;
                blk = 9;
            }
            9 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x5Cu32));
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
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                blk = 10;
            }
            10 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                {
                    let a = (*c).r[1];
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
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                blk = 11;
            }
            11 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                (*c).r[13] = (*c).r[13].wrapping_add(0x40u32);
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

pub(super) unsafe extern "C" fn fn_02026504(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0xB8u32);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x7FFFFFFFu32;
                (*c).r[6] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x48u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = 0x20u32;
                (*c).r[6] = !((*c).r[6]);
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[3]);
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
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[5] = 0x0u32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x34u32));
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 6;
                    continue;
                }
                (*c).r[7] = (*c).r[4].wrapping_add(0x0u32);
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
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
                (*c).r[2] = (*c).r[13].wrapping_add(0xACu32);
                if !call_fn(c, 0x0201FDC5u32, 0x0202654Fu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0xB0u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0xACu32);
                if !call_fn(c, 0x02002C3Cu32, 0x02026559u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0xACu32);
                if (*c).n == (*c).v {
                    blk = 3;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x02026563u32) {
                    return;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                if !call_fn(c, 0x02002C3Cu32, 0x0202656Bu32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x34u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 5;
                    continue;
                }
                st32(c, (*c).r[13].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
                (*c).r[7] = (*c).r[7].wrapping_add(0xCu32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                blk = 6;
            }
            6 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[3] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
                {
                    let a = (*c).r[3];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[0] = 0xCu32;
                (*c).r[1] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x80u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x84u32) & !3u32, (*c).r[0]);
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[1] = (*c).r[3].wrapping_add(0x1u32);
                (*c).r[0] = 0xCu32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[0].wrapping_mul((*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x80u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x84u32) & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[7] = 0xCu32;
                (*c).r[2] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[7].wrapping_mul((*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[1] = (*c).r[4].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0x88u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                st32(c, (*c).r[13].wrapping_add(0x8Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                st32(c, (*c).r[13].wrapping_add(0x90u32) & !3u32, (*c).r[5]);
                (*c).r[5] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                st32(c, (*c).r[13].wrapping_add(0xA0u32) & !3u32, (*c).r[5]);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add((*c).r[2]));
                st32(c, (*c).r[13].wrapping_add(0xA4u32) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                (*c).r[1] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[7].wrapping_mul((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xA8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13].wrapping_add(0x94u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0xA0u32);
                st32(c, (*c).r[13].wrapping_add(0x98u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[1] = ((*c).r[6] << 2);
                st32(c, (*c).r[13].wrapping_add(0x9Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let b = ((*c).r[3] << 2);
                    let cf = (((*c).r[3] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[3] = (*c).r[13].wrapping_add(0x94u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[13].wrapping_add(0x88u32);
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x7Cu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x64u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x48u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                if !call_fn(c, 0x02026441u32, 0x0202661Bu32) {
                    return;
                }
                blk = 21;
                continue;
                blk = 9;
            }
            9 => {
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                {
                    let a = (*c).r[6];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = 0xCu32;
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x88u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x8Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x90u32) & !3u32, (*c).r[0]);
                blk = 11;
                continue;
                blk = 10;
            }
            10 => {
                (*c).r[1] = (*c).r[2].wrapping_sub(0x1u32);
                (*c).r[0] = 0xCu32;
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[0].wrapping_mul((*c).r[3]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[3]));
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[3]);
                st32(c, (*c).r[13].wrapping_add(0x88u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x8Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x90u32) & !3u32, (*c).r[0]);
                blk = 11;
            }
            11 => {
                (*c).r[5] = 0xCu32;
                (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[5].wrapping_mul((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[7] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x4u32);
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[7] = (*c).r[7].wrapping_add(0x8u32);
                st32(c, (*c).r[13].wrapping_add(0x80u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[7].wrapping_add((*c).r[1]));
                (*c).r[5] = (*c).r[2].wrapping_mul((*c).r[5]);
                st32(c, (*c).r[13].wrapping_add(0x84u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[5]));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[5];
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13].wrapping_add(0xA0u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0xA4u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0xA8u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x94u32) & !3u32, (*c).r[3]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[3] = (*c).r[13].wrapping_add(0x94u32);
                st32(c, (*c).r[13].wrapping_add(0x98u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add((*c).r[1]));
                (*c).r[1] = ((*c).r[2] << 2);
                st32(c, (*c).r[13].wrapping_add(0x9Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[2] = (*c).r[13].wrapping_add(0xA0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let b = ((*c).r[6] << 2);
                    let cf = (((*c).r[6] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[13].wrapping_add(0x88u32);
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x7Cu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x64u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x48u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                if !call_fn(c, 0x02026441u32, 0x020266B3u32) {
                    return;
                }
                blk = 21;
                continue;
                blk = 12;
            }
            12 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 13;
                    continue;
                }
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 14;
                    continue;
                }
                blk = 13;
            }
            13 => {
                blk = 21;
                continue;
                blk = 14;
            }
            14 => {
                (*c).r[7] = 0xCu32;
                (*c).r[5] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[7].wrapping_mul((*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[5]));
                (*c).r[2] = (*c).r[6].wrapping_add(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0xA0u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[5]));
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0xA4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[5]));
                (*c).r[1] = (*c).r[7].wrapping_mul((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xA8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[3] = (*c).r[6].wrapping_sub(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x94u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x98u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x9Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[7].wrapping_mul((*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                st32(c, (*c).r[13].wrapping_add(0x88u32) & !3u32, (*c).r[3]);
                (*c).r[3] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[3].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x8Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[3].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x90u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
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
                    blk = 15;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x80u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x84u32) & !3u32, (*c).r[0]);
                blk = 16;
                continue;
                blk = 15;
            }
            15 => {
                (*c).r[0] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[7].wrapping_mul((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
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
                st32(c, (*c).r[13].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x80u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x84u32) & !3u32, (*c).r[0]);
                blk = 16;
            }
            16 => {
                (*c).r[0] = (*c).r[13].wrapping_add(0x7Cu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x58u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x44u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x88u32);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0xA0u32);
                (*c).r[3] = (*c).r[13].wrapping_add(0x94u32);
                if !call_fn(c, 0x02026441u32, 0x02026753u32) {
                    return;
                }
                (*c).r[2] = (*c).r[6].wrapping_sub(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[7] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0xCu32;
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[7] = (*c).r[7].wrapping_add(0x8u32);
                st32(c, (*c).r[13].wrapping_add(0xA0u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x4u32);
                (*c).r[3] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0xA4u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[7].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0xA8u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[5]));
                st32(c, (*c).r[13].wrapping_add(0x94u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x38u32));
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add((*c).r[5]));
                st32(c, (*c).r[13].wrapping_add(0x98u32) & !3u32, (*c).r[3]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x3Cu32));
                (*c).r[3] = ldr32(c, (*c).r[3].wrapping_add((*c).r[5]));
                st32(c, (*c).r[13].wrapping_add(0x9Cu32) & !3u32, (*c).r[3]);
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x88u32) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x8Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[7].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x90u32) & !3u32, (*c).r[0]);
                blk = 18;
                continue;
                blk = 17;
            }
            17 => {
                (*c).r[1] = (*c).r[2].wrapping_sub(0x1u32);
                (*c).r[0] = 0xCu32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[0].wrapping_mul((*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[2]);
                st32(c, (*c).r[13].wrapping_add(0x88u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x8Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x90u32) & !3u32, (*c).r[0]);
                blk = 18;
            }
            18 => {
                (*c).r[1] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[0] = 0xCu32;
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[0].wrapping_mul((*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[2]));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13].wrapping_add(0x7Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0xA0u32);
                st32(c, (*c).r[13].wrapping_add(0x80u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x88u32);
                st32(c, (*c).r[13].wrapping_add(0x84u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x7Cu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x4Cu32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x40u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[3] = (*c).r[13].wrapping_add(0x94u32);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                if !call_fn(c, 0x02026441u32, 0x020267D9u32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 19;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x44u32));
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x58u32));
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x5Cu32));
                st32(c, (*c).r[13].wrapping_add(0x68u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                st32(c, (*c).r[13].wrapping_add(0x6Cu32) & !3u32, (*c).r[1]);
                blk = 20;
                continue;
                blk = 19;
            }
            19 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x40u32));
                (*c).r[0] = (*c).r[6].wrapping_sub(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4Cu32));
                st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x50u32));
                st32(c, (*c).r[13].wrapping_add(0x68u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x54u32));
                st32(c, (*c).r[13].wrapping_add(0x6Cu32) & !3u32, (*c).r[1]);
                blk = 20;
            }
            20 => {
                (*c).r[1] = ((*c).r[0] << 2);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = ((*c).r[6] << 2);
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                blk = 21;
            }
            21 => {
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x48u32));
                {
                    let a = (*c).r[3];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (((*c).r[0] as i32) >> 31) as u32;
                {
                    let b = (((*c).r[2] as i32) >> 31) as u32;
                    let cf = (((*c).r[2] >> 30) & 1u32);
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0201929Cu32, 0x02026827u32) {
                    return;
                }
                (*c).r[2] = 0x2u32;
                (*c).r[3] = 0x0u32;
                (*c).r[2] = ((*c).r[2] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[3]).wrapping_add((*c).c);
                (*c).r[0] = ((*c).r[1] << 20);
                (*c).r[1] = ((*c).r[2] >> 12);
                (*c).r[1] = (*c).r[1] | ((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                (*c).r[4] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x64u32));
                st32(c, (*c).r[13].wrapping_add(0x70u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x68u32));
                st32(c, (*c).r[13].wrapping_add(0x74u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x6Cu32));
                st32(c, (*c).r[13].wrapping_add(0x78u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[0] = (*c).r[13].wrapping_add(0x70u32);
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02026857u32) {
                    return;
                }
                blk = 22;
            }
            22 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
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
                    blk = 23;
                    continue;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[4]);
                blk = 23;
            }
            23 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0xB8u32);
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

pub(super) unsafe extern "C" fn fn_02026c8c(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x44u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
                (*c).r[3] = (*c).r[13].wrapping_add(0x10u32);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x1Cu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x14u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x18u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x0202632Du32, 0x02026CABu32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[1] = 0xCu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = (*c).r[3].wrapping_mul((*c).r[1]);
                (*c).r[7] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[1] = 0xCu32;
                (*c).r[1] = (*c).r[2].wrapping_mul((*c).r[1]);
                (*c).r[12] = (*c).r[2];
                (*c).r[4] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[1] = 0xCu32;
                (*c).r[1] = (*c).r[2].wrapping_mul((*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xCu32;
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[1] = ((*c).r[3] << 2);
                st32(c, (*c).r[13].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[12];
                (*c).r[2] = ((*c).r[0] << 2);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add((*c).r[2]));
                if (*c).z != 0 {
                    blk = 6;
                    continue;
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
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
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
                if !call_fn(c, 0x0200293Cu32, 0x02026D09u32) {
                    return;
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[2];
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
                (*c).r[0] = ldr32(c, (*c).r[4]);
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x20u32));
                (*c).r[0] = 0x20u32;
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
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x20u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x38u32);
                (*c).r[1] = (*c).r[7].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = (*c).r[13].wrapping_add(0x2Cu32);
                if !call_fn(c, 0x0201FFE5u32, 0x02026D43u32) {
                    return;
                }
                blk = 5;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[7].wrapping_add(0x0u32);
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
                (*c).r[3] = (*c).r[13].wrapping_add(0x20u32);
                if !call_fn(c, 0x0201FFADu32, 0x02026D4Fu32) {
                    return;
                }
                blk = 5;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x20u32));
                (*c).r[0] = 0x20u32;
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
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x20u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x38u32);
                (*c).r[1] = (*c).r[7].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = (*c).r[13].wrapping_add(0x2Cu32);
                if !call_fn(c, 0x0201FFE5u32, 0x02026D6Bu32) {
                    return;
                }
                blk = 5;
                continue;
                blk = 4;
            }
            4 => {
                (*c).r[0] = (*c).r[7].wrapping_add(0x0u32);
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
                (*c).r[3] = (*c).r[13].wrapping_add(0x20u32);
                if !call_fn(c, 0x0201FFADu32, 0x02026D77u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[6];
                    let b = 0x0u32;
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
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                st32(c, (*c).r[6] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                st32(c, (*c).r[6].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                st32(c, (*c).r[6].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 6;
            }
            6 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x44u32);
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

pub(super) unsafe extern "C" fn fn_02027390(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x78u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x44u32;
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE4u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[7] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x24u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0xE4u32);
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[3] = (*c).r[13].wrapping_add(0x3Cu32);
                if !call_fn(c, 0x02026505u32, 0x020273CFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[6] = 0x0u32.wrapping_sub((*c).r[6]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = 0x2u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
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
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 15;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x4u32;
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
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 15;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA8u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x12u32;
                (*c).r[0] = ((*c).r[0] << 4);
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
                    blk = 5;
                    continue;
                }
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[1];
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
                blk = 13;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0x54u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                st32(c, (*c).r[13].wrapping_add(0x6Cu32) & !3u32, (*c).r[0]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x70u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0x74u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5]);
                st32(c, (*c).r[13].wrapping_add(0x60u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x68u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x64u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x6Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x60u32);
                if !call_fn(c, 0x0201FDC5u32, 0x0202743Fu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x54u32);
                if !call_fn(c, 0x02002C3Cu32, 0x02027445u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x54u32);
                if (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x0202744Fu32) {
                    return;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                if !call_fn(c, 0x02002C3Cu32, 0x02027457u32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                (*c).r[1] = 0xAu32;
                (*c).r[1] = ((*c).r[1] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x21u32;
                (*c).r[0] = ((*c).r[0] << 6);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xB4u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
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
                    blk = 8;
                    continue;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x54u32);
                if !call_fn(c, 0x02002C3Cu32, 0x0202747Du32) {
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
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 9;
                    continue;
                }
                blk = 8;
            }
            8 => {
                blk = 12;
                continue;
                blk = 9;
            }
            9 => {
                (*c).r[3] = 0x0205C1B8u32;
                (*c).r[1] = 0x0u32;
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[1] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[1]));
                (*c).r[2] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[2]));
                (*c).r[0] = (*c).r[13].wrapping_add(0x18u32);
                if !call_fn(c, 0x02000F55u32, 0x02027493u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x18u32);
                {
                    let a = (*c).r[0];
                    let b = 0x24u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[13].wrapping_add(0xCu32);
                if !call_fn(c, 0x0201FB0Du32, 0x0202749Fu32) {
                    return;
                }
                (*c).r[1] = 0x45u32;
                (*c).r[0] = ldr32(c, (*c).r[5]);
                (*c).r[1] = ((*c).r[1] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[3] = ldr32(c, (*c).r[5]);
                (*c).r[0] = ((*c).r[2] << 2);
                (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[3].wrapping_add((*c).r[0]);
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[0] = ((*c).r[2] << 2);
                (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[3].wrapping_add((*c).r[0]);
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[3] = 0x8F4u32;
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[3]) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5]);
                (*c).r[0] = (*c).r[0].wrapping_add(0xBCu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[0].wrapping_add(0xB0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB8u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xA8u32);
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xCu32);
                st32(c, (*c).r[4].wrapping_add((*c).r[2]) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xE8u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x10u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x14u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
                (*c).r[3] = (*c).r[3].wrapping_sub(0xB4u32);
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[0]);
                blk = 12;
                continue;
                blk = 10;
            }
            10 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = 0x8F4u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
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
                (*c).r[0] = 0x45u32;
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xC0u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xC4u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5]);
                (*c).r[1] = (*c).r[1].wrapping_add(0xB0u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0xB4u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0xB8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x1u32;
                (*c).r[2] = (*c).r[2].wrapping_add(0xA8u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0xCu32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE8u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 11;
            }
            11 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = 0x8F4u32;
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[1].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[0].wrapping_sub(0xB4u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                blk = 12;
            }
            12 => {
                (*c).r[0] = 0x49u32;
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[3] = 0x0u32;
                (*c).r[0] = 0x1Eu32;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(a >= b);
                }
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let s = (a as u64) + ((!b) as u64) + ((*c).c as u64);
                    let r = s as u32;
                    (*c).r[1] = r;
                    (*c).c = (s >> 32) as u32;
                }
                if (*c).c == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x266u32;
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[1] = 0x49u32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_sub(0x4u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = 0x8F4u32;
                st32(c, (*c).r[2].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[1] = 0x49u32;
                (*c).r[1] = ((*c).r[1] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                blk = 13;
            }
            13 => {
                (*c).r[1] = 0x16u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ((*c).r[1] << 4);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[1] = 0x2CCDu32;
                {
                    let a = (*c).r[6];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 15;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x8F4u32;
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
                blk = 15;
                continue;
                blk = 14;
            }
            14 => {
                (*c).r[1] = 0x3u32;
                (*c).r[1] = ((*c).r[1] << 12);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 15;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x8F4u32;
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
                blk = 15;
            }
            15 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                blk = 31;
                continue;
                blk = 16;
            }
            16 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xE0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x6Cu32);
                (*c).r[3] = (*c).r[13].wrapping_add(0x60u32);
                if !call_fn(c, 0x020263DDu32, 0x0202761Bu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x6Cu32);
                (*c).r[1] = (*c).r[13].wrapping_add(0x60u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x54u32);
                if !call_fn(c, 0x0201FDC5u32, 0x02027625u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x58u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = 0x2u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 25;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[7];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[3] = 0x0u32.wrapping_sub((*c).r[1]);
                blk = 18;
                continue;
                blk = 17;
            }
            17 => {
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                blk = 18;
            }
            18 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[12] = (*c).r[0];
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[2]);
                blk = 20;
                continue;
                blk = 19;
            }
            19 => {
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                blk = 20;
            }
            20 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 24;
                    continue;
                }
                blk = 21;
            }
            21 => {
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 22;
                    continue;
                }
                (*c).r[1] = 0x0u32.wrapping_sub((*c).r[1]);
                blk = 22;
            }
            22 => {
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 23;
                    continue;
                }
                (*c).r[2] = 0x0u32.wrapping_sub((*c).r[2]);
                blk = 23;
            }
            23 => {
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 29;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 29;
                    continue;
                }
                blk = 24;
            }
            24 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[12];
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[7]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 29;
                continue;
                blk = 25;
            }
            25 => {
                (*c).r[1] = 0x4u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[7]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 29;
                continue;
                blk = 26;
            }
            26 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[7];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 27;
                    continue;
                }
                (*c).r[2] = 0x0u32.wrapping_sub((*c).r[2]);
                blk = 27;
            }
            27 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE4u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                }
                if (*c).n == 0 {
                    blk = 28;
                    continue;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 28;
            }
            28 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 29;
                    continue;
                }
                (*c).r[0] = 0x3u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 29;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_sub((*c).r[7]);
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 29;
            }
            29 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 30;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xE0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 30;
            }
            30 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xE0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x48u32);
                if !call_fn(c, 0x02026C8Du32, 0x020276FFu32) {
                    return;
                }
                (*c).r[2] = 0x41u32;
                (*c).r[2] = ((*c).r[2] << 2);
                (*c).r[0] = (*c).r[13].wrapping_add(0x48u32);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x0201FDC5u32, 0x0202770Du32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x48u32));
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4Cu32));
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x50u32));
                (*c).r[13] = (*c).r[13].wrapping_add(0x78u32);
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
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
                blk = 31;
            }
            31 => {
                (*c).r[1] = 0x41u32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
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
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
                (*c).r[13] = (*c).r[13].wrapping_add(0x78u32);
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

pub(super) unsafe extern "C" fn fn_02027740(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x58u32);
                (*c).r[1] = 0x0u32;
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x9Cu32);
                (*c).r[5] = 0x0u32;
                (*c).r[5] = !((*c).r[5]);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[5]);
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
                blk = 56;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[6] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                if !call_fn(c, 0x02026089u32, 0x02027765u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[7] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[6]);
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
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                blk = 6;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x24u32));
                {
                    let a = (*c).r[1];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02026239u32, 0x0202778Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[5] = ldr32(c, (*c).r[6].wrapping_add(0x28u32));
                blk = 6;
                continue;
                blk = 4;
            }
            4 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x24u32));
                {
                    let a = (*c).r[1];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02026291u32, 0x0202779Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[5] = ldr32(c, (*c).r[6].wrapping_add(0x28u32));
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[5]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 6;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x24u32));
                {
                    let a = (*c).r[1];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020262A1u32, 0x020277B7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[5] = ldr32(c, (*c).r[6].wrapping_add(0x28u32));
                blk = 6;
            }
            6 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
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
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[5]);
                blk = 10;
                continue;
                blk = 7;
            }
            7 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[5]);
                blk = 11;
                continue;
                blk = 8;
            }
            8 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA4u32);
                (*c).r[2] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[5]);
                blk = 10;
                continue;
                blk = 9;
            }
            9 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x98u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = 0x53u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[2];
                    let b = (*c).r[5];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA4u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[5]);
                blk = 10;
            }
            10 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[6] = (*c).r[6].wrapping_add(0x34u32);
                {
                    let a = (*c).r[7];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                blk = 11;
            }
            11 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[1] = !((*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA0u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x21u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ((*c).r[0] << 6);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 12;
            }
            12 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 13;
            }
            13 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[3] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[6] = 0x44u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_mul((*c).r[0]);
                (*c).r[5] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA4u32);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_sub(0x45u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_mul((*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 14;
            }
            14 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA8u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 15;
                    continue;
                }
                {
                    let a = (*c).r[2];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                blk = 15;
            }
            15 => {
                blk = 31;
                continue;
                blk = 16;
            }
            16 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = 0x1u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x20u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                blk = 24;
                continue;
                blk = 17;
            }
            17 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x1u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xACu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[1];
                    let b = 0xB0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x020278D7u32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[1];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x020278E3u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x30u32));
                {
                    let a = (*c).r[1];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x020278FFu32) {
                    return;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                {
                    let a = (*c).r[1];
                    let b = 0xD4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x0202790Bu32) {
                    return;
                }
                blk = 18;
            }
            18 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 23;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x1u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xACu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[13].wrapping_add(0x4Cu32);
                if !call_fn(c, 0x0201FDC5u32, 0x02027933u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x50u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x4Cu32);
                if !call_fn(c, 0x02002C3Cu32, 0x0202793Du32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x4Cu32);
                if (*c).n == (*c).v {
                    blk = 19;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x02027947u32) {
                    return;
                }
                {
                    let a = 0x0u32;
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[6] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                blk = 20;
                continue;
                blk = 19;
            }
            19 => {
                if !call_fn(c, 0x02002C3Cu32, 0x0202794Fu32) {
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
                blk = 20;
            }
            20 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x34u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x34u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0x40u32);
                st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                if !call_fn(c, 0x0201FDC5u32, 0x02027967u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x40u32);
                if !call_fn(c, 0x02002C3Cu32, 0x02027971u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x40u32);
                if (*c).n == (*c).v {
                    blk = 21;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x0202797Bu32) {
                    return;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 22;
                continue;
                blk = 21;
            }
            21 => {
                if !call_fn(c, 0x02002C3Cu32, 0x02027983u32) {
                    return;
                }
                blk = 22;
            }
            22 => {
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
                if !call_fn(c, 0x0200293Cu32, 0x02027989u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x4Cu32);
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
                if !call_fn(c, 0x0201FE05u32, 0x02027991u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4Cu32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xBCu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[2] = 0xCu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x54u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                {
                    let a = (*c).r[1];
                    let b = 0xB0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02009624u32, 0x020279B9u32) {
                    return;
                }
                blk = 23;
            }
            23 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 25;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                {
                    let a = (*c).r[1];
                    let b = 0xB0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x020279CFu32) {
                    return;
                }
                blk = 25;
                continue;
                blk = 24;
            }
            24 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                {
                    let a = (*c).r[1];
                    let b = 0xF8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x020279DFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x40u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 25;
            }
            25 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x1u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xACu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                {
                    let a = (*c).r[1];
                    let b = 0xB0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02027A1Du32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[1];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02027A33u32) {
                    return;
                }
                blk = 26;
            }
            26 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 27;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x1u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xACu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x24u32);
                (*c).r[3] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x18u32);
                {
                    let a = (*c).r[3];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02026869u32, 0x02027A67u32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x24u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE4u32);
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02026505u32, 0x02027A7Du32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 27;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 27;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[1];
                    let b = 0xB0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02027A97u32) {
                    return;
                }
                blk = 27;
            }
            27 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = 0x8u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 28;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x20u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 31;
                    continue;
                }
                blk = 28;
            }
            28 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xACu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 29;
                    continue;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x18u32);
                {
                    let a = (*c).r[3];
                    let b = 0xECu32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02026869u32, 0x02027AD5u32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x24u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE4u32);
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02026505u32, 0x02027AEBu32) {
                    return;
                }
                blk = 30;
                continue;
                blk = 29;
            }
            29 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[1];
                    let b = 0xECu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02027AF9u32) {
                    return;
                }
                blk = 30;
            }
            30 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                {
                    let a = (*c).r[1];
                    let b = 0xF8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02027B07u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x40u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 31;
            }
            31 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA8u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                blk = 42;
                continue;
                blk = 32;
            }
            32 => {
                (*c).r[0] = 0x12u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 34;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 33;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xBCu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 33;
            }
            33 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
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
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 34;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB8u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 34;
            }
            34 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 35;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xBCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02027391u32, 0x02027BE1u32) {
                    return;
                }
                blk = 35;
            }
            35 => {
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xACu32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[2]);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                {
                    let a = (*c).r[3];
                    let b = 0xECu32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201FFADu32, 0x02027BF7u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 36;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 36;
                    continue;
                }
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xACu32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[2]);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC8u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xD4u32);
                {
                    let a = (*c).r[3];
                    let b = 0xF8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201FFADu32, 0x02027C1Bu32) {
                    return;
                }
                blk = 37;
                continue;
                blk = 36;
            }
            36 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                {
                    let a = (*c).r[1];
                    let b = 0xF8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02009624u32, 0x02027C2Bu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x40u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 37;
            }
            37 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE8u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 40;
                    continue;
                }
                (*c).r[1] = 0x12u32;
                (*c).r[1] = ((*c).r[1] << 4);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 38;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xACu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x7Au32);
                blk = 39;
                continue;
                blk = 38;
            }
            38 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xACu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x28u32);
                blk = 39;
            }
            39 => {
                (*c).r[1] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xACu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xACu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 40;
                    continue;
                }
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[1].wrapping_add(0xA8u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xACu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = 0x12u32;
                (*c).r[1] = ((*c).r[1] << 4);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA4u32);
                (*c).r[2] = ldr32(c, (*c).r[1]);
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 40;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = 0x8F4u32;
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 41;
                    continue;
                }
                blk = 40;
            }
            40 => {
                blk = 54;
                continue;
                blk = 41;
            }
            41 => {
                st32(c, (*c).r[3].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                blk = 54;
                continue;
                blk = 42;
            }
            42 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = 0x44u32;
                (*c).r[0] = (*c).r[1].wrapping_mul((*c).r[0]);
                (*c).r[5] = (*c).r[2].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 43;
                    continue;
                }
                blk = 53;
                continue;
                blk = 43;
            }
            43 => {
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x02027CCEu32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = (((*c).r[0] as i32) >> 16) as u32;
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x02027CD6u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x02027CDFu32 => {
                            blk = 44;
                            continue;
                        }
                        0x02027CFFu32 => {
                            blk = 45;
                            continue;
                        }
                        0x02027D1Fu32 => {
                            blk = 46;
                            continue;
                        }
                        0x02027D2Bu32 => {
                            blk = 47;
                            continue;
                        }
                        0x02027D6Fu32 => {
                            blk = 48;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 44;
            }
            44 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 53;
                continue;
                blk = 45;
            }
            45 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 53;
                continue;
                blk = 46;
            }
            46 => {
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
                    let b = 0xECu32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02027391u32, 0x02027D29u32) {
                    return;
                }
                blk = 53;
                continue;
                blk = 47;
            }
            47 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 53;
                continue;
                blk = 48;
            }
            48 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = (*c).r[13].wrapping_add(0x28u32);
                if !call_fn(c, 0x0201FDC5u32, 0x02027D7Bu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                if !call_fn(c, 0x02002C3Cu32, 0x02027D85u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                if (*c).n == (*c).v {
                    blk = 49;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x02027D8Fu32) {
                    return;
                }
                {
                    let a = 0x0u32;
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[6] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                blk = 50;
                continue;
                blk = 49;
            }
            49 => {
                if !call_fn(c, 0x02002C3Cu32, 0x02027D97u32) {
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
                blk = 50;
            }
            50 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x10u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0x1Cu32);
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                if !call_fn(c, 0x0201FDC5u32, 0x02027DAFu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x1Cu32);
                if !call_fn(c, 0x02002C3Cu32, 0x02027DB9u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x1Cu32);
                if (*c).n == (*c).v {
                    blk = 51;
                    continue;
                }
                if !call_fn(c, 0x02002C3Cu32, 0x02027DC3u32) {
                    return;
                }
                (*c).r[0] = 0x0u32.wrapping_sub((*c).r[0]);
                blk = 52;
                continue;
                blk = 51;
            }
            51 => {
                if !call_fn(c, 0x02002C3Cu32, 0x02027DCBu32) {
                    return;
                }
                blk = 52;
            }
            52 => {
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
                if !call_fn(c, 0x0200293Cu32, 0x02027DD1u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x28u32);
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
                if !call_fn(c, 0x0201FE05u32, 0x02027DD9u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0xF4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 53;
            }
            53 => {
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
                if !call_fn(c, 0x02026D8Du32, 0x02027DF9u32) {
                    return;
                }
                blk = 54;
            }
            54 => {
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x74u32));
                (*c).r[0] = 0x8F4u32;
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 55;
                    continue;
                }
                (*c).r[0] = 0x49u32;
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[3] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[3]);
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add(0x4u32));
                (*c).r[0] = 0x0u32;
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[2] = (*c).r[2].wrapping_add((*c).r[0]).wrapping_add((*c).c);
                st32(c, (*c).r[3] & !3u32, (*c).r[1]);
                st32(c, (*c).r[3].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                blk = 55;
            }
            55 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xECu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF0u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xF8u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xFCu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 8);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = ((*c).r[0] << 4);
                st32(c, (*c).r[4].wrapping_add(0x28u32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0x2Cu32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[4].wrapping_add(0x34u32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA8u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                    blk = 56;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                    blk = 56;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0xA4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[1]);
                blk = 56;
            }
            56 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x58u32);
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

pub(super) unsafe extern "C" fn fn_0202854c(c: *mut Cpu) {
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
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = 0x844u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[7] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[7] = !((*c).r[7]);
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
                blk = 1;
            }
            1 => {
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[4] = 0x0u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 6;
                    continue;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5]);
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
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                blk = 5;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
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
                if !call_fn(c, 0x02026239u32, 0x02028585u32) {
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
                (*c).r[7] = ldr32(c, (*c).r[5].wrapping_add(0x28u32));
                blk = 5;
                continue;
                blk = 4;
            }
            4 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x24u32));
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
                if !call_fn(c, 0x020262A1u32, 0x02028595u32) {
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
                (*c).r[7] = ldr32(c, (*c).r[5].wrapping_add(0x28u32));
                blk = 5;
            }
            5 => {
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[0] = 0x844u32;
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[5] = (*c).r[5].wrapping_add(0x34u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 2;
                    continue;
                }
                blk = 6;
            }
            6 => {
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

pub(super) unsafe extern "C" fn fn_020285b4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let a = (*c).r[0];
                    let b = 0x1Eu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x22u32;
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
                    let b = 0x3Bu32;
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
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[0];
                    let b = 0x13u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 2;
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
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 3;
                    continue;
                }
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[0];
                    let b = 0x50u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x46u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                blk = 3;
            }
            3 => {
                {
                    let b = 0x38u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xDu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xEu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 6;
                    continue;
                }
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[0];
                    let b = 0x12u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                blk = 6;
            }
            6 => {
                {
                    let b = 0x35u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 7;
            }
            7 => {
                {
                    let a = (*c).r[0];
                    let b = 0x8u32;
                    let r = a.wrapping_sub(b);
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
                    let b = 0xBu32;
                    let r = a.wrapping_sub(b);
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
                    let b = 0xCu32;
                    let r = a.wrapping_sub(b);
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
                    let b = 0x16u32;
                    let r = a.wrapping_sub(b);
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
                    let b = 0x19u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                blk = 8;
            }
            8 => {
                {
                    let b = 0x37u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 9;
            }
            9 => {
                {
                    let b = 0x36u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_02028604(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[3] = 0x020625D0u32;
                (*c).r[2] = 0x0u32;
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldr32(c, (*c).r[3]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x020625D4u32;
                {
                    let b = ((*c).r[2] << 3);
                    let cf = (((*c).r[2] >> 29) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[3] = (*c).r[3].wrapping_add(0x8u32);
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                {
                    let b = (*c).r[0];
                    let r = !b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_02028680(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020625B0u32;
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
    st32(c, (*c).r[4] & !3u32, (*c).r[1]);
    if !call_fn(c, 0x02028705u32, 0x0202868Du32) {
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

pub(super) unsafe extern "C" fn fn_02028704(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[2] = 0x7Au32;
    (*c).r[1] = 0x0u32;
    (*c).r[2] = ((*c).r[2] << 6);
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
    if !call_fn(c, 0x02009568u32, 0x02028713u32) {
        return;
    }
    (*c).r[0] = 0x0u32;
    st32(c, (*c).r[4].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x48u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x4Cu32) & !3u32, (*c).r[0]);
    (*c).r[1] = 0x1u32;
    (*c).r[2] = 0x1u32;
    st32(c, (*c).r[4].wrapping_add(0x50u32) & !3u32, (*c).r[0]);
    (*c).r[1] = ((*c).r[1] << 12);
    st32(c, (*c).r[4].wrapping_add(0x30u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[4].wrapping_add(0x34u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[4].wrapping_add(0x38u32) & !3u32, (*c).r[1]);
    (*c).r[1] = 0x59u32;
    st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
    (*c).r[1] = ((*c).r[1] << 2);
    st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
    st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
    (*c).r[3] = (*c).r[2].wrapping_sub(0x2u32);
    st32(c, (*c).r[4].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x5Cu32) & !3u32, (*c).r[3]);
    st32(c, (*c).r[4].wrapping_add(0x58u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[4].wrapping_add(0x54u32) & !3u32, (*c).r[0]);
    (*c).r[2] = (*c).r[1].wrapping_sub(0x4u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[2]) & !3u32, (*c).r[3]);
    (*c).r[2] = 0x8Fu32;
    (*c).r[2] = ((*c).r[2] << 4);
    st32(c, (*c).r[4].wrapping_add((*c).r[2]) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[1].wrapping_add(0x4u32);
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
    if !call_fn(c, 0x0201E9B1u32, 0x0202875Fu32) {
        return;
    }
    (*c).r[0] = 0x1E4Cu32;
    (*c).r[1] = 0x8F4u32;
    (*c).r[2] = 0x0u32;
    st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[3].wrapping_add(0x10u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[3] = (*c).r[3].wrapping_sub(0x8u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[3] = (*c).r[3].wrapping_add(0x8u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[0].wrapping_add(0x4u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[3] = (*c).r[3].wrapping_add(0x14u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
    (*c).r[3] = (*c).r[0].wrapping_sub(0x4u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[3]) & !3u32, (*c).r[2]);
    (*c).r[0] = (*c).r[0].wrapping_add(0xCu32);
    st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
    (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
    st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = (*c).r[2].wrapping_sub(0x1u32);
    (*c).r[2] = 0x1u32;
    {
        let a = (*c).r[0];
        let b = 0x60u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    {
        let b = ((*c).r[2] << 8);
        let cf = (((*c).r[2] >> 24) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02011B84u32, 0x0202879Fu32) {
        return;
    }
    (*c).r[1] = 0x0u32;
    (*c).r[0] = 0x1E6Au32;
    (*c).r[1] = !((*c).r[1]);
    st8(c, (*c).r[4].wrapping_add((*c).r[0]), (*c).r[1]);
    (*c).r[1] = (*c).r[0].wrapping_add(0x2u32);
    (*c).r[0] = (*c).r[0].wrapping_add(0x6u32);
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
    st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[2]);
    if !call_fn(c, 0x0204DD7Du32, 0x020287B5u32) {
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

pub(super) unsafe extern "C" fn fn_02028dd4(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x40u32));
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x58u32));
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
                    blk = 6;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                (*c).r[0] = 0x7FFFFFFFu32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x20u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1E6Au32;
                (*c).r[1] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x02071108u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x18u32);
                (*c).r[2] = (*c).r[13].wrapping_add(0x24u32);
                if !call_fn(c, 0x0201FC59u32, 0x02028E1Bu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 6;
                    continue;
                }
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x1E48u32;
                (*c).r[0] = 0x858u32;
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = (*c).r[1].wrapping_add(0x10u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x82u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0203989Cu32, 0x02028E3Du32) {
                    return;
                }
                (*c).r[0] = 0x5Au32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                if !call_fn(c, 0x0201F229u32, 0x02028E47u32) {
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
                if !call_fn(c, 0x020290D5u32, 0x02028E4Du32) {
                    return;
                }
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 10);
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x4CDu32;
                (*c).r[2] = 0x79u32;
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[2] = ((*c).r[2] << 6);
                (*c).r[0] = 0x0u32;
                (*c).r[5] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x34u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[5] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = 0x93u32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x24u32));
                (*c).r[5] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[3] = (*c).r[3].wrapping_add((*c).r[5]);
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                (*c).r[3] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[5] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[0].wrapping_mul((*c).r[5]);
                (*c).r[3] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[5] = (*c).r[4].wrapping_add((*c).r[5]);
                (*c).r[5] = ldr32(c, (*c).r[5].wrapping_add((*c).r[3]));
                (*c).r[3] = (*c).r[2].wrapping_sub(0x4u32);
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[3]));
                (*c).r[1] = (*c).r[1].wrapping_add(0x8u32);
                (*c).r[3] = (*c).r[5].wrapping_sub((*c).r[3]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
                (*c).r[2] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[2]));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[0] = (*c).r[2].wrapping_mul((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[3].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x20u32));
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ((*c).r[0] << 10);
                (*c).r[0] = (*c).r[1].wrapping_sub((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x79u32;
                (*c).r[0] = ((*c).r[0] << 6);
                (*c).r[1] = ldrsb(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                {
                    let a = (*c).r[0];
                    let b = 0x48u32;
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
                (*c).r[0] = 0x8Fu32;
                (*c).r[0] = ((*c).r[0] << 4);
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
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                if !call_fn(c, 0x0201F8EDu32, 0x02028ED9u32) {
                    return;
                }
                (*c).r[0] = 0x8Fu32;
                {
                    let b = ((*c).r[0] << 4);
                    let cf = (((*c).r[0] >> 28) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[2] = (*c).r[13].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[13].wrapping_add(0xCu32);
                if !call_fn(c, 0x0201F49Du32, 0x02028EE9u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                if !call_fn(c, 0x02035B84u32, 0x02028EEDu32) {
                    return;
                }
                if !call_fn(c, 0x02038D94u32, 0x02028EF1u32) {
                    return;
                }
                blk = 6;
            }
            6 => {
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

pub(super) unsafe extern "C" fn fn_02028f90(c: *mut Cpu) {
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
                (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[2] = 0x714u32;
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[2].wrapping_mul((*c).r[4]);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x9A8u32;
                (*c).r[3] = (*c).r[5].wrapping_add((*c).r[4]);
                (*c).r[2] = ldr32(c, (*c).r[3].wrapping_add((*c).r[2]));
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
                if !call_fn(c, 0x02028FEDu32, 0x02028FABu32) {
                    return;
                }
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
                if !call_fn(c, 0x02024661u32, 0x02028FB1u32) {
                    return;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x908u32;
                (*c).r[7] = (*c).r[5].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[7];
                    let b = (*c).r[4];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201E9B1u32, 0x02028FBDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = (*c).r[7].wrapping_add((*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0201F835u32, 0x02028FC7u32) {
                    return;
                }
                (*c).r[1] = (*c).r[5].wrapping_add((*c).r[4]);
                (*c).r[0] = 0x904u32;
                {
                    let a = (*c).r[6];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[1].wrapping_add((*c).r[0]) & !3u32, (*c).r[6]);
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x1E6Cu32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_020290d4(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x60u32);
                (*c).r[1] = 0x90Cu32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x18u32);
                (*c).r[6] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[0] = 0x5Au32;
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[7] = (*c).r[5].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x48u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0xA4u32;
                (*c).r[4] = (*c).r[5].wrapping_add((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x9A8u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x9u32;
                {
                    let b = ((*c).r[1] << 8);
                    let cf = (((*c).r[1] >> 24) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[2] = (*c).r[13].wrapping_add(0x30u32);
                (*c).r[3] = (*c).r[13].wrapping_add(0xCu32);
                if !call_fn(c, 0x0201F3A1u32, 0x02029111u32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x54u32));
                (*c).r[0] = 0x90Cu32;
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x58u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x5Cu32));
                (*c).r[0] = 0x914u32;
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x19Au32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x10u32);
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x928u32;
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                st32(c, (*c).r[5].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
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
                if !call_fn(c, 0x02035CDCu32, 0x02029137u32) {
                    return;
                }
                (*c).r[1] = 0x02071178u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0xCu32);
                if !call_fn(c, 0x020094FCu32, 0x0202913Fu32) {
                    return;
                }
                (*c).r[0] = 0x0207113Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x7Cu32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1] & !((*c).r[0]);
                (*c).r[0] = 0x0207113Cu32;
                st32(c, (*c).r[0].wrapping_add(0x7Cu32) & !3u32, (*c).r[1]);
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
                if !call_fn(c, 0x02035D0Cu32, 0x02029151u32) {
                    return;
                }
                if !call_fn(c, 0x02035B84u32, 0x02029155u32) {
                    return;
                }
                if !call_fn(c, 0x02038D94u32, 0x02029159u32) {
                    return;
                }
                (*c).r[0] = 0x9A8u32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0203989Cu32, 0x02029163u32) {
                    return;
                }
                (*c).r[0] = 0x9A8u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02039734u32, 0x0202916Fu32) {
                    return;
                }
                (*c).r[0] = 0x9A8u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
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
                if !call_fn(c, 0x020396BCu32, 0x0202917Bu32) {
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
                if !call_fn(c, 0x02036648u32, 0x02029181u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x714u32;
                (*c).r[5] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[7] = (*c).r[7].wrapping_add((*c).r[0]);
                (*c).r[6] = (*c).r[6].wrapping_add((*c).r[0]);
                (*c).r[4] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x60u32);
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

pub(super) unsafe extern "C" fn fn_020292a0(c: *mut Cpu) {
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
                (*c).r[0] = 0x1E64u32;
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
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x02075A14u32;
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[4] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[4];
                    let b = 0x4u32;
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
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02028605u32, 0x020292CBu32) {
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
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x16u32;
                {
                    let b = ((*c).r[0] << 4);
                    let cf = (((*c).r[0] >> 28) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02028605u32, 0x020292D9u32) {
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
                blk = 2;
            }
            2 => {
                if !call_fn(c, 0x02024A0Du32, 0x020292DFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0xFu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x2Du32;
                (*c).r[0] = ((*c).r[0] << 4);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                {
                    let a = (*c).r[0];
                    let b = 0x48u32;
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
                blk = 4;
            }
            4 => {
                blk = 32;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[0] = (*c).r[4].wrapping_sub(0x1u32);
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                blk = 23;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202561Du32, 0x0202930Fu32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                if !call_fn(c, 0x020285B5u32, 0x0202931Fu32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x17u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x19u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                blk = 8;
            }
            8 => {
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_sub(0x3u32);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                blk = 9;
            }
            9 => {
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                {
                    let b = ((*c).r[1] << 16);
                    let cf = (((*c).r[1] >> 16) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02002A70u32, 0x02029347u32) {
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
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029357u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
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
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202862Du32, 0x0202936Bu32) {
                    return;
                }
                blk = 10;
            }
            10 => {
                {
                    let a = (*c).r[4];
                    let b = 0x2u32;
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
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xAu32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[0] = ((*c).r[0] << 1);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 12;
                    continue;
                }
                blk = 11;
            }
            11 => {
                blk = 32;
                continue;
                blk = 12;
            }
            12 => {
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029391u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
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
                    blk = 21;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202862Du32, 0x020293A5u32) {
                    return;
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
                blk = 13;
            }
            13 => {
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 17;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_sub(0x3u32);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 15;
                    continue;
                }
                blk = 14;
            }
            14 => {
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[1] = 0xFu32;
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02002A70u32, 0x020293C7u32) {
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
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020293D7u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 15;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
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
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202862Du32, 0x020293EBu32) {
                    return;
                }
                blk = 15;
            }
            15 => {
                {
                    let a = (*c).r[4];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = 0x1u32;
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[1] = ((*c).r[1] << 14);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = ((*c).r[0] << 7);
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
                    blk = 21;
                    continue;
                }
                blk = 16;
            }
            16 => {
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x0202940Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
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
                    blk = 21;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202862Du32, 0x02029423u32) {
                    return;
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
                blk = 17;
            }
            17 => {
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_sub(0x3u32);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 19;
                    continue;
                }
                blk = 18;
            }
            18 => {
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[1] = 0xEu32;
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02002A70u32, 0x02029441u32) {
                    return;
                }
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
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029451u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202862Du32, 0x02029465u32) {
                    return;
                }
                blk = 19;
            }
            19 => {
                {
                    let a = (*c).r[4];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xAu32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 20;
                    continue;
                }
                (*c).r[0] = ((*c).r[0] << 1);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 21;
                    continue;
                }
                blk = 20;
            }
            20 => {
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029489u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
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
                    blk = 21;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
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
                    blk = 22;
                    continue;
                }
                blk = 21;
            }
            21 => {
                blk = 32;
                continue;
                blk = 22;
            }
            22 => {
                (*c).r[0] = 0x1E6Cu32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202862Du32, 0x0202949Fu32) {
                    return;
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
                blk = 23;
            }
            23 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202561Du32, 0x020294A9u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 24;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                if !call_fn(c, 0x020285B5u32, 0x020294B9u32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                blk = 24;
            }
            24 => {
                (*c).r[0] = 0x13u32;
                (*c).r[0] = ((*c).r[0] << 4);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 25;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x70u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 25;
                    continue;
                }
                (*c).r[1] = 0xFu32;
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02002A70u32, 0x020294D3u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 25;
                    continue;
                }
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xA5u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 25;
                    continue;
                }
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x020294F1u32) {
                    return;
                }
                blk = 25;
            }
            25 => {
                (*c).r[0] = 0x12Eu32;
                (*c).r[1] = (*c).r[4].wrapping_sub((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x72u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[1] = 0xFu32;
                {
                    let b = ((*c).r[1] << 12);
                    let cf = (((*c).r[1] >> 20) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02002A70u32, 0x02029509u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 26;
                    continue;
                }
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029519u32) {
                    return;
                }
                blk = 26;
            }
            26 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x5Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0xCu32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 32;
                    continue;
                }
                (*c).r[0] = 0x4B1u32;
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 27;
                    continue;
                }
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 29;
                    continue;
                }
                blk = 27;
            }
            27 => {
                (*c).r[0] = 0x1Au32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xFu32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                if !call_fn(c, 0x02024A0Du32, 0x02029541u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 28;
                    continue;
                }
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = 0xAAu32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029551u32) {
                    return;
                }
                blk = 29;
                continue;
                blk = 28;
            }
            28 => {
                if !call_fn(c, 0x02024A0Du32, 0x02029557u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x7u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 29;
                    continue;
                }
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = 0xD6u32;
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = 0x18u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02056775u32, 0x02029567u32) {
                    return;
                }
                blk = 29;
            }
            29 => {
                (*c).r[0] = 0x16u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[1] = 0x4B2u32;
                blk = 30;
                continue;
                blk = 30;
            }
            30 => {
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
                    blk = 32;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x40u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x19u32;
                (*c).r[0] = ((*c).r[0] << 12);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 31;
                    continue;
                }
                (*c).r[0] = 0xFu32;
                (*c).r[0] = ((*c).r[0] << 14);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 32;
                    continue;
                }
                blk = 31;
            }
            31 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x18u32);
                (*c).r[0] = 0xAEu32;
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
                if !call_fn(c, 0x02056775u32, 0x020295ADu32) {
                    return;
                }
                blk = 32;
            }
            32 => {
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

pub(super) unsafe extern "C" fn fn_020295c8(c: *mut Cpu) {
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
                if !call_fn(c, 0x0201F8EDu32, 0x020295D1u32) {
                    return;
                }
                if !call_fn(c, 0x02035B84u32, 0x020295D5u32) {
                    return;
                }
                if !call_fn(c, 0x02038D94u32, 0x020295D9u32) {
                    return;
                }
                (*c).r[2] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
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
                if !call_fn(c, 0x020295F9u32, 0x020295E7u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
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
                    blk = 2;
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
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020295F9u32, 0x020295F5u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_02029654(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(12) & !3u32;
                    st32(c, a, (*c).r[3]);
                    st32(c, a.wrapping_add(4), (*c).r[4]);
                    st32(c, a.wrapping_add(8), (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(12);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x24u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[2];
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
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020295F9u32, 0x02029667u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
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
                    blk = 2;
                    continue;
                }
                if !call_fn(c, 0x02035E10u32, 0x02029673u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x020094FCu32, 0x02029679u32) {
                    return;
                }
                (*c).r[1] = 0x02071178u32;
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x020094FCu32, 0x02029681u32) {
                    return;
                }
                (*c).r[1] = 0x0207113Cu32;
                (*c).r[0] = 0xA4u32;
                (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
                (*c).r[2] = (*c).r[2] & !((*c).r[0]);
                st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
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
                if !call_fn(c, 0x020295F9u32, 0x02029695u32) {
                    return;
                }
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 2;
            }
            2 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x24u32);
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0202a030(c: *mut Cpu) {
    (*c).r[3] = 0x02028DD5u32;
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_0202b598(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                {
                    let b = ((*c).r[5] << 13);
                    let cf = (((*c).r[5] >> 19) & 1u32);
                    let r = b;
                    (*c).r[6] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02007874u32, 0x0202B5A9u32) {
                    return;
                }
                {
                    let a = (*c).r[5];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x11u32;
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
                if !call_fn(c, 0x0203E26Cu32, 0x0202B5B9u32) {
                    return;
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
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x2u32;
                (*c).r[1] = ((*c).r[1] << 14);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[0] = 0x21u32;
                {
                    let a = (*c).r[6];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0203E26Cu32, 0x0202B5CBu32) {
                    return;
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

pub(super) unsafe extern "C" fn fn_0202b5fc(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0x0206052Cu32;
                (*c).r[2] = ((*c).r[0] << 1);
                (*c).r[2] = ldrh(c, (*c).r[1].wrapping_add((*c).r[2]));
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
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 26);
                (*c).r[2] = ldrh(c, (*c).r[2].wrapping_add((*c).r[1]));
                {
                    let b = ((*c).r[1] >> 13);
                    let cf = (((*c).r[1] >> 12) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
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
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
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

pub(super) unsafe extern "C" fn fn_0202ba20(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[1];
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
                if !call_fn(c, 0x0202B5FDu32, 0x0202BA2Du32) {
                    return;
                }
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
                if !call_fn(c, 0x0202B599u32, 0x0202BA33u32) {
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
                blk = 1;
            }
            1 => {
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
                if !call_fn(c, 0x0202B5CDu32, 0x0202BA3Bu32) {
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0202ba3c(c: *mut Cpu) {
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
                (*c).r[4] = ldrh(c, (*c).r[2].wrapping_add(0x6u32));
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = ldrh(c, (*c).r[2].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 2;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                (*c).r[1] = ((*c).r[1] << 26);
                (*c).r[2] = ldr32(c, (*c).r[1]);
                (*c).r[1] = ((*c).r[1] << 4);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                blk = 4;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x0u32;
                blk = 4;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x04001000u32;
                (*c).r[2] = ldr32(c, (*c).r[1]);
                (*c).r[1] = ((*c).r[1] << 18);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[1] = 0x0u32;
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BA21u32, 0x0202BA7Bu32) {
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
                blk = 5;
            }
            5 => {
                (*c).r[1] = ldr32(c, (*c).r[3]);
                {
                    let a = (*c).r[1];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[1] = 0x0u32;
                blk = 7;
            }
            7 => {
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0202BA21u32, 0x0202BA93u32) {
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_0202ba98(c: *mut Cpu) {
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
    (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
    (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
    {
        let a = (*c).r[3];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[7] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x02007874u32, 0x0202BAABu32) {
        return;
    }
    (*c).r[0] = 0x020606A4u32;
    (*c).r[1] = ((*c).r[5] << 2);
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
    (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
    (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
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
    if !call_fn(c, 0x0203E26Cu32, 0x0202BABBu32) {
        return;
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

pub(super) unsafe extern "C" fn fn_0202bac0(c: *mut Cpu) {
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
    (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
    (*c).r[0] = (*c).r[0].wrapping_add(0xCu32);
    (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
    {
        let a = (*c).r[3];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[7] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x02007874u32, 0x0202BAD5u32) {
        return;
    }
    (*c).r[4] = (*c).r[4].wrapping_add(0xCu32);
    (*c).r[0] = 0x020606C4u32;
    (*c).r[1] = ((*c).r[5] << 2);
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
    (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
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
    if !call_fn(c, 0x0203E26Cu32, 0x0202BAE7u32) {
        return;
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

pub(super) unsafe extern "C" fn fn_0202baec(c: *mut Cpu) {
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
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[4] = (*c).r[2].wrapping_add(0x0u32);
                {
                    let a = (*c).r[3];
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
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[3].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BA3Du32, 0x0202BB0Du32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x0202BA99u32, 0x0202BB1Du32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[5];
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
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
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
                if !call_fn(c, 0x0202BAC1u32, 0x0202BB2Du32) {
                    return;
                }
                blk = 3;
            }
            3 => {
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

pub(super) unsafe extern "C" fn fn_0202bb58(c: *mut Cpu) {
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
                    (*c).r[0] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201D869u32, 0x0202BB65u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[6]);
                (*c).r[1] = 0x504B3244u32;
                (*c).r[4] = (*c).r[6].wrapping_add(0x0u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[1];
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
                if !call_fn(c, 0x0202BF71u32, 0x0202BB77u32) {
                    return;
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
                blk = 1;
            }
            1 => {
                if !call_fn(c, 0x0201D7A5u32, 0x0202BB7Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[6].wrapping_add(0x50u32));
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
                if !call_fn(c, 0x02031E44u32, 0x0202BB8Bu32) {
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x3Cu32));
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
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02031DACu32, 0x0202BB9Fu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x38u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x02031DF8u32, 0x0202BBB5u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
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
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                blk = 7;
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

pub(super) unsafe extern "C" fn fn_0202bbc4(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[2] = 0x43u32;
    (*c).r[0] = 0x027E134Cu32;
    (*c).r[1] = 0x0u32;
    {
        let b = ((*c).r[2] << 2);
        let cf = (((*c).r[2] >> 30) & 1u32);
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x02009568u32, 0x0202BBD3u32) {
        return;
    }
    (*c).r[1] = 0x01FFEBBDu32;
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x02006498u32, 0x0202BBDBu32) {
        return;
    }
    (*c).r[1] = 0x01FFEC55u32;
    {
        let b = 0x2u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x02006498u32, 0x0202BBE3u32) {
        return;
    }
    {
        let b = 0x3u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x02006668u32, 0x0202BBE9u32) {
        return;
    }
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x020033D0u32, 0x0202BBEFu32) {
        return;
    }
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0200339Cu32, 0x0202BBF5u32) {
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

pub(super) unsafe extern "C" fn fn_0202bc04(c: *mut Cpu) {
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
                st32(c, (*c).r[13] & !3u32, (*c).r[1]);
                (*c).r[7] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[4] = 0x0u32;
                {
                    let a = (*c).r[6];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 2;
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
                if !call_fn(c, 0x020033D0u32, 0x0202BC19u32) {
                    return;
                }
                (*c).r[2] = 0x04000004u32;
                (*c).r[0] = 0x1u32;
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldrh(c, (*c).r[2]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x027E134Cu32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                blk = 4;
                continue;
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[6];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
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
                if !call_fn(c, 0x0200339Cu32, 0x0202BC33u32) {
                    return;
                }
                (*c).r[2] = 0x04000004u32;
                (*c).r[0] = 0x2u32;
                blk = 3;
            }
            3 => {
                (*c).r[1] = ldrh(c, (*c).r[2]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    poll(c);
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x027E134Cu32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                blk = 5;
            }
            5 => {
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 5;
                    continue;
                }
                blk = 6;
            }
            6 => {
                {
                    let a = (*c).r[6];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[5] = 0x027E1358u32;
                blk = 8;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[5] = 0x027E13D8u32;
                blk = 8;
            }
            8 => {
                (*c).r[1] = 0x0u32;
                blk = 9;
            }
            9 => {
                (*c).r[0] = ldr32(c, (*c).r[5]);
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
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                (*c).r[5] = (*c).r[5].wrapping_add(0x20u32);
                {
                    let a = (*c).r[1];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 9;
                    continue;
                }
                blk = 10;
            }
            10 => {
                (*c).r[1] = ldr32(c, (*c).r[13]);
                {
                    let a = (*c).r[5];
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
                if !call_fn(c, 0x0201413Cu32, 0x0202BC77u32) {
                    return;
                }
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[5].wrapping_add(0x14u32) & !3u32, (*c).r[7]);
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 11;
                    continue;
                }
                st32(c, (*c).r[5].wrapping_add(0x1Cu32) & !3u32, (*c).r[4]);
                st32(c, (*c).r[4].wrapping_add(0x18u32) & !3u32, (*c).r[5]);
                blk = 12;
                continue;
                blk = 11;
            }
            11 => {
                st32(c, (*c).r[5].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                blk = 12;
            }
            12 => {
                {
                    let a = (*c).r[6];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[0] = 0x027E134Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[5]);
                blk = 13;
            }
            13 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020033D0u32, 0x0202BCA1u32) {
                    return;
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
                blk = 14;
            }
            14 => {
                {
                    let a = (*c).r[6];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 16;
                    continue;
                }
                (*c).r[0] = 0x027E134Cu32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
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
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[5]);
                blk = 15;
            }
            15 => {
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0200339Cu32, 0x0202BCB7u32) {
                    return;
                }
                blk = 16;
            }
            16 => {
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

pub(super) unsafe extern "C" fn fn_0202bcc8(c: *mut Cpu) {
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
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[4] = 0x0u32;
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
                (*c).r[0] = 0x027E134Cu32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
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
                (*c).r[0] = 0x027E134Cu32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                blk = 2;
            }
            2 => {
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
                    blk = 5;
                    continue;
                }
                blk = 3;
            }
            3 => {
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
                if !call_fn(c, 0x02014058u32, 0x0202BCEBu32) {
                    return;
                }
                (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x020142A0u32, 0x0202BCF5u32) {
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
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[4]);
                (*c).r[0] = 0x2u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a | b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
                blk = 4;
            }
            4 => {
                (*c).r[4] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 3;
                    continue;
                }
                blk = 5;
            }
            5 => {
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

pub(super) unsafe extern "C" fn fn_0202bd10(c: *mut Cpu) {
    (*c).r[0] = 0x027E134Cu32;
    (*c).r[0] = ldr32(c, (*c).r[0]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_0202bd1c(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(4) & !3u32;
                    st32(c, a, (*c).r[14]);
                    (*c).r[13] = b0.wrapping_sub(4);
                }
                (*c).r[13] = (*c).r[13].wrapping_sub(0x54u32);
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if !call_fn(c, 0x02008948u32, 0x0202BD27u32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                (*c).r[0] = ld8(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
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
                (*c).r[0] = (*c).r[0].wrapping_add(0x0202BD34u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x6u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = (((*c).r[0] as i32) >> 16) as u32;
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                {
                    let x = (0x0202BD3Cu32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x0202BD83u32 => {
                            blk = 6;
                            continue;
                        }
                        0x0202BD47u32 => {
                            blk = 1;
                            continue;
                        }
                        0x0202BD53u32 => {
                            blk = 2;
                            continue;
                        }
                        0x0202BD5Fu32 => {
                            blk = 3;
                            continue;
                        }
                        0x0202BD6Bu32 => {
                            blk = 4;
                            continue;
                        }
                        0x0202BD77u32 => {
                            blk = 5;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BD91u32, 0x0202BD4Fu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    let v = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x2u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BD91u32, 0x0202BD5Bu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    let v = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x3u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BD91u32, 0x0202BD67u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    let v = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x4u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BD91u32, 0x0202BD73u32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    let v = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x5u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BD91u32, 0x0202BD7Fu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    let v = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x1u32;
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BD91u32, 0x0202BD8Bu32) {
                    return;
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x54u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    let v = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                    (*c).pc = arm_iw(v);
                    return;
                }
            }
            _ => unreachable!(),
        }
    }
}
