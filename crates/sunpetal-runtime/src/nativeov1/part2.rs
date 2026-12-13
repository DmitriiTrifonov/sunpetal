//! Part 2 of native overlay `arm9_ov1` (95 Thumb functions).
#![allow(clippy::all, unused_parens, unused_variables, unreachable_code)]
use super::*;

pub(super) unsafe extern "C" fn fn_020a9e94(c: *mut Cpu) {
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
                (*c).r[0] = 0x020B1E98u32;
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
                if !call_fn(c, 0x020A9C15u32, 0x020A9EA3u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D53Du32, 0x020A9EABu32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
                st16(c, (*c).r[4].wrapping_add(0x20u32) & !1u32, (*c).r[1]);
                (*c).r[0] = 0x36u32;
                st32(c, (*c).r[4].wrapping_add(0x3Cu32) & !3u32, (*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 6);
                st32(c, (*c).r[4].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, (*c).r[2].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x4u32);
                {
                    let a = (*c).r[1];
                    let b = 0x6u32;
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020a9ed0(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = 0x020B1E98u32;
    st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
    if !call_fn(c, 0x020A9C7Du32, 0x020A9EDFu32) {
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
    if !call_fn(c, 0x020A9F3Du32, 0x020A9EE5u32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0xCu32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D559u32, 0x020A9EEDu32) {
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
    if !call_fn(c, 0x020A9C25u32, 0x020A9EF3u32) {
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

pub(super) unsafe extern "C" fn fn_020a9efc(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = 0x020B1E98u32;
    st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
    if !call_fn(c, 0x020A9C7Du32, 0x020A9F0Bu32) {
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
    if !call_fn(c, 0x020A9F3Du32, 0x020A9F11u32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0xCu32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204D559u32, 0x020A9F19u32) {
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
    if !call_fn(c, 0x020A9C25u32, 0x020A9F1Fu32) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020A9F25u32) {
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

pub(super) unsafe extern "C" fn fn_020a9f2c(c: *mut Cpu) {
    (*c).r[1] = 0x0u32;
    (*c).r[1] = !((*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x20u32) & !1u32, (*c).r[1]);
    (*c).r[3] = 0x020A9C55u32;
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
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_020a9f3c(c: *mut Cpu) {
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
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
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
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D5F5u32, 0x020A9F4Fu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_020a9f54(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x6Cu32);
                (*c).r[3] = 0x020AD6ACu32;
                (*c).r[7] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x5Cu32);
                (*c).r[1] = 0xAu32;
                blk = 1;
            }
            1 => {
                (*c).r[0] = ld8(c, (*c).r[3]);
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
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
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = ldrh(c, (*c).r[5]);
                (*c).r[1] = (*c).r[13].wrapping_add(0x64u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x2u32);
                (*c).r[4] = 0x10u32;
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
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x2Cu32) & !3u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                {
                    let a = (*c).r[0];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = 0x0u32;
                st16(c, (*c).r[1] & !1u32, (*c).r[0]);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[7].wrapping_add(0x0u32);
                (*c).r[1] = 0x78u32;
                {
                    let a = (*c).r[4];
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
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[6]);
                if !call_fn(c, 0x02021F45u32, 0x020A9FA1u32) {
                    return;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0xDu32);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                st16(c, (*c).r[1] & !1u32, (*c).r[0]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x2u32);
                blk = 4;
            }
            4 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x2u32);
                (*c).r[0] = ldrh(c, (*c).r[5]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 2;
                    continue;
                }
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x3Cu32));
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
                blk = 23;
                continue;
                blk = 6;
            }
            6 => {
                if !call_fn(c, 0x0204E1F1u32, 0x020A9FC1u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[5] = 0x0u32;
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x3Cu32));
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[5]);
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
                    blk = 7;
                    continue;
                }
                blk = 23;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[2] = (*c).r[13].wrapping_add(0x34u32);
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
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
                    blk = 9;
                    continue;
                }
                if !call_fn(c, 0x020A37E5u32, 0x020A9FEFu32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    blk = 10;
                    continue;
                }
                blk = 9;
            }
            9 => {
                blk = 22;
                continue;
                blk = 10;
            }
            10 => {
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
                if !call_fn(c, 0x020A37D5u32, 0x020A9FFBu32) {
                    return;
                }
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[4] = ldrh(c, (*c).r[0].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 18;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020AA00Au32);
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
                    let x = (0x020AA012u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020AA01Bu32 => {
                            blk = 11;
                            continue;
                        }
                        0x020AA04Fu32 => {
                            blk = 13;
                            continue;
                        }
                        0x020AA07Fu32 => {
                            blk = 15;
                            continue;
                        }
                        0x020AA0B1u32 => {
                            blk = 17;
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
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 18;
                    continue;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0207866Cu32;
                (*c).r[7] = (*c).r[13].wrapping_add(0x34u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                blk = 12;
            }
            12 => {
                (*c).r[0] = 0xFu32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let mut sc = (*c).c;
                    let b = arm_lsl_c((*c).r[1], (*c).r[6] & 0xFFu32, &mut sc);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = sc;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                {
                    let mut sc = (*c).c;
                    let b = arm_asr_c((*c).r[0], (*c).r[6] & 0xFFu32, &mut sc);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = sc;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020AA03Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                {
                    let b0 = (*c).r[7];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[1]);
                    (*c).r[7] = b0.wrapping_add(4);
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 12;
                    continue;
                }
                blk = 18;
                continue;
                blk = 13;
            }
            13 => {
                (*c).r[7] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 18;
                    continue;
                }
                (*c).r[0] = 0x0207866Cu32;
                (*c).r[6] = (*c).r[13].wrapping_add(0x34u32);
                (*c).r[0] = ldrh(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                blk = 14;
            }
            14 => {
                (*c).r[0] = (*c).r[4].wrapping_sub((*c).r[7]);
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
                (*c).r[2] = ((*c).r[0] << 2);
                (*c).r[0] = 0xFu32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let mut sc = (*c).c;
                    let b = arm_lsl_c((*c).r[1], (*c).r[2] & 0xFFu32, &mut sc);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = sc;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                {
                    let mut sc = (*c).c;
                    let b = arm_asr_c((*c).r[0], (*c).r[2] & 0xFFu32, &mut sc);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = sc;
                }
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020AA075u32) {
                    return;
                }
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[1]);
                    (*c).r[6] = b0.wrapping_add(4);
                }
                {
                    let a = (*c).r[7];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 14;
                    continue;
                }
                blk = 18;
                continue;
                blk = 15;
            }
            15 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 18;
                    continue;
                }
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[6] = (*c).r[13].wrapping_add(0x34u32);
                blk = 16;
            }
            16 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x20u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x24u32));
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
                if !call_fn(c, 0x020196DCu32, 0x020AA099u32) {
                    return;
                }
                (*c).r[1] = 0xFu32;
                (*c).r[0] = (*c).r[0] & ((*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[0] = ((*c).r[0] >> 24);
                {
                    let b0 = (*c).r[6];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    (*c).r[6] = b0.wrapping_add(4);
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[7] = (*c).r[7].wrapping_add(0x4u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 16;
                    continue;
                }
                blk = 18;
                continue;
                blk = 17;
            }
            17 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_add(0x6Cu32);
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
                blk = 18;
            }
            18 => {
                {
                    let a = (*c).r[5];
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
                if !call_fn(c, 0x020192ECu32, 0x020AA0BFu32) {
                    return;
                }
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0xFu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020AA0CBu32) {
                    return;
                }
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[1] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[0] = 0xFu32;
                (*c).r[5] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[5] = (*c).r[0].wrapping_mul((*c).r[5]);
                blk = 19;
            }
            19 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 21;
                    continue;
                }
                (*c).r[6] = (*c).r[13].wrapping_add(0x34u32);
                blk = 20;
            }
            20 => {
                {
                    let a = (*c).r[5];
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
                if !call_fn(c, 0x020192ECu32, 0x020AA0E9u32) {
                    return;
                }
                (*c).r[7] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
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
                if !call_fn(c, 0x020192ECu32, 0x020AA0F3u32) {
                    return;
                }
                st32(c, (*c).r[13].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[6]);
                {
                    let b = 0xAu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020AA0FDu32) {
                    return;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x5Cu32);
                (*c).r[0] = ldrsb(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x30u32));
                (*c).r[1] = ((*c).r[7] << 3);
                (*c).r[3] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[2] = 0xAu32;
                (*c).r[2] = (*c).r[3].wrapping_mul((*c).r[2]);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x1Fu32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0x88u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xA0u32);
                (*c).r[1] = ((*c).r[1] << 16);
                (*c).r[2] = ((*c).r[2] << 16);
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = (((*c).r[1] as i32) >> 16) as u32;
                {
                    let b = (((*c).r[2] as i32) >> 16) as u32;
                    let cf = (((*c).r[2] >> 15) & 1u32);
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
                if !call_fn(c, 0x020A9C99u32, 0x020AA127u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 20;
                    continue;
                }
                blk = 21;
            }
            21 => {
                {
                    let a = (*c).r[5];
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
                if !call_fn(c, 0x020192ECu32, 0x020AA13Du32) {
                    return;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 22;
                    continue;
                }
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
                blk = 22;
            }
            22 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x3Cu32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 23;
                    continue;
                }
                poll(c);
                blk = 8;
                continue;
                blk = 23;
            }
            23 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x1FCu32);
                (*c).r[13] = (*c).r[13].wrapping_add(0x6Cu32);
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

pub(super) unsafe extern "C" fn fn_020aa168(c: *mut Cpu) {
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
                if !call_fn(c, 0x020A9F3Du32, 0x020AA173u32) {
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
                if (*c).c != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x020B1C2Cu32;
                (*c).r[1] = ((*c).r[4] << 2);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[1]));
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
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xCu32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D589u32, 0x020AA18Du32) {
                    return;
                }
                st32(c, (*c).r[5].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                st16(c, (*c).r[5].wrapping_add(0x20u32) & !1u32, (*c).r[4]);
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

pub(super) unsafe extern "C" fn fn_020aa198(c: *mut Cpu) {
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
                (*c).r[4] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x3Cu32) & !3u32, (*c).r[2]);
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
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
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 2;
                    continue;
                }
                blk = 1;
            }
            1 => {
                (*c).r[3] = ldr32(c, (*c).r[1]);
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                st32(c, (*c).r[0].wrapping_add(0x24u32) & !3u32, (*c).r[3]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x4u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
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
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_020aa1b8(c: *mut Cpu) {
    (*c).r[1] = 0x020B1EB8u32;
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    (*c).r[1] = 0x0u32;
    st32(c, (*c).r[0].wrapping_add(0x6Cu32) & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[2].wrapping_add(0x98u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x94u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x9Cu32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x76u32);
    st16(c, (*c).r[2] & !1u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x20u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x24u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x2Cu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x28u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x30u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x34u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x38u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x78u32) & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    st32(c, (*c).r[0].wrapping_add(0x7Cu32) & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[2].wrapping_add(0x80u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x88u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x84u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x8Cu32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0x90u32);
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).r[2] = (*c).r[0].wrapping_add(0x0u32);
    {
        let a = (*c).r[2];
        let b = 0xA0u32;
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, (*c).r[2] & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aa224(c: *mut Cpu) {
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aa228(c: *mut Cpu) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020AA231u32) {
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

pub(super) unsafe extern "C" fn fn_020aa234(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[4]);
                (*c).r[1] = 0x2u32;
                st32(c, (*c).r[5].wrapping_add(0x6Cu32) & !3u32, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 10);
                (*c).r[0] = 0xDDBu32;
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x15C3u32;
                st32(c, (*c).r[5].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x32u32;
                st32(c, (*c).r[5].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                (*c).r[0] = ((*c).r[0] << 16);
                st32(c, (*c).r[5].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = ((*c).r[0] >> 16);
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02020245u32, 0x020AA25Fu32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x98u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = ((*c).r[0] >> 16);
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02020245u32, 0x020AA273u32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = ((*c).r[0] >> 16);
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x02020245u32, 0x020AA287u32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x9Cu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = 0x0u32;
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[5].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 12);
                st32(c, (*c).r[5].wrapping_add(0x34u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[5].wrapping_add(0x38u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                st32(c, (*c).r[5].wrapping_add(0x78u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[4]);
                st32(c, (*c).r[5].wrapping_add(0x7Cu32) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x80u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0x88u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0x84u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xA0u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[1] = 0x10u32;
                (*c).r[2] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8Cu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 3;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x5Au32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                (*c).r[0] = ((*c).r[2] >> 31);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (((*c).r[0] as i32) >> 1) as u32;
                (*c).r[2] = 0x0B60B60Bu32;
                {
                    let b = (((*c).r[0] as i32) >> 31) as u32;
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                {
                    let b = 0xB6u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201929Cu32, 0x020AA2F7u32) {
                    return;
                }
                (*c).r[0] = 0x800u32;
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]).wrapping_add((*c).c);
                (*c).r[0] = (((*c).r[1] as i32) >> 12) as u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x94u32);
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[0] = ((*c).r[0] >> 4);
                (*c).r[2] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8Cu32);
                st32(c, (*c).r[1] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x94u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 3;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = ((*c).r[1] << 12);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 3;
            }
            3 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x24u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x20u32);
                (*c).r[1] = 0xCu32;
                blk = 4;
            }
            4 => {
                (*c).r[0] = ld8(c, (*c).r[4]);
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                st8(c, (*c).r[5], (*c).r[0]);
                (*c).r[5] = (*c).r[5].wrapping_add(0x1u32);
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
                    blk = 4;
                    continue;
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

pub(super) unsafe extern "C" fn fn_020aa358(c: *mut Cpu) {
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
    (*c).r[13] = (*c).r[13].wrapping_sub(0xB4u32);
    (*c).r[3] = 0x020AD6C4u32;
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
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[3] = b0.wrapping_add(8);
    }
    (*c).r[2] = (*c).r[13].wrapping_add(0x3Cu32);
    {
        let b0 = (*c).r[2];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[2] = b0.wrapping_add(8);
    }
    (*c).r[0] = ldr32(c, (*c).r[3]);
    (*c).r[3] = 0x020AD6B8u32;
    st32(c, (*c).r[2] & !3u32, (*c).r[0]);
    {
        let b0 = (*c).r[3];
        let a = b0 & !3u32;
        (*c).r[0] = ld32(c, a);
        (*c).r[1] = ld32(c, a.wrapping_add(4));
        (*c).r[3] = b0.wrapping_add(8);
    }
    (*c).r[2] = (*c).r[13].wrapping_add(0x30u32);
    {
        let b0 = (*c).r[2];
        let a = b0 & !3u32;
        st32(c, a, (*c).r[0]);
        st32(c, a.wrapping_add(4), (*c).r[1]);
        (*c).r[2] = b0.wrapping_add(8);
    }
    (*c).r[0] = ldr32(c, (*c).r[3]);
    st32(c, (*c).r[2] & !3u32, (*c).r[0]);
    if !call_fn(c, 0x02035BFCu32, 0x020AA37Bu32) {
        return;
    }
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x14u32));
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
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
    (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
    (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
    (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x10u32));
    if !call_fn(c, 0x020025E8u32, 0x020AA395u32) {
        return;
    }
    (*c).r[1] = 0x0207113Cu32;
    (*c).r[0] = 0x50u32;
    (*c).r[2] = ldr32(c, (*c).r[1].wrapping_add(0x7Cu32));
    (*c).r[2] = (*c).r[2] & !((*c).r[0]);
    st32(c, (*c).r[1].wrapping_add(0x7Cu32) & !3u32, (*c).r[2]);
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
    if !call_fn(c, 0x020AA509u32, 0x020AA3A5u32) {
        return;
    }
    (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
    (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x7Cu32));
    {
        let a = (*c).r[0];
        let b = 0x80u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x48u32);
    if !call_fn(c, 0x02000E28u32, 0x020AA3B3u32) {
        return;
    }
    (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x94u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0]);
    if !call_fn(c, 0x02020245u32, 0x020AA3BDu32) {
        return;
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x98u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0]);
    if !call_fn(c, 0x02020245u32, 0x020AA3C9u32) {
        return;
    }
    (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x9Cu32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[0] = ldr32(c, (*c).r[0]);
    if !call_fn(c, 0x02020245u32, 0x020AA3D5u32) {
        return;
    }
    (*c).r[0] = (((*c).r[6] as i32) >> 4) as u32;
    (*c).r[2] = ((*c).r[0] << 1);
    (*c).r[1] = ((*c).r[2] << 1);
    (*c).r[3] = 0x0205B1B8u32;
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
    if !call_fn(c, 0x02000F39u32, 0x020AA3EBu32) {
        return;
    }
    (*c).r[0] = (((*c).r[4] as i32) >> 4) as u32;
    (*c).r[2] = ((*c).r[0] << 1);
    (*c).r[1] = ((*c).r[2] << 1);
    (*c).r[3] = 0x0205B1B8u32;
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
    if !call_fn(c, 0x02000F55u32, 0x020AA401u32) {
        return;
    }
    (*c).r[0] = (*c).r[13].wrapping_add(0x90u32);
    (*c).r[1] = (*c).r[13].wrapping_add(0x6Cu32);
    (*c).r[2] = (*c).r[13].wrapping_add(0x48u32);
    if !call_fn(c, 0x020013B8u32, 0x020AA40Bu32) {
        return;
    }
    (*c).r[0] = (*c).r[13].wrapping_add(0x3Cu32);
    (*c).r[1] = (*c).r[13].wrapping_add(0x48u32);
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
    if !call_fn(c, 0x020015D8u32, 0x020AA415u32) {
        return;
    }
    (*c).r[0] = (*c).r[13].wrapping_add(0x30u32);
    (*c).r[1] = (*c).r[13].wrapping_add(0x48u32);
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
    if !call_fn(c, 0x020015D8u32, 0x020AA41Fu32) {
        return;
    }
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x3Cu32));
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
    (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[0].wrapping_mul((*c).r[2]);
    (*c).r[0] = (((*c).r[2] as i32) >> 11) as u32;
    (*c).r[0] = ((*c).r[0] >> 20);
    (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
    (*c).r[0] = (((*c).r[0] as i32) >> 12) as u32;
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x40u32));
    st32(c, (*c).r[13].wrapping_add(0x3Cu32) & !3u32, (*c).r[0]);
    (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x44u32));
    (*c).r[2] = (*c).r[0].wrapping_mul((*c).r[2]);
    (*c).r[0] = (((*c).r[2] as i32) >> 11) as u32;
    (*c).r[0] = ((*c).r[0] >> 20);
    (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
    (*c).r[0] = (((*c).r[0] as i32) >> 12) as u32;
    st32(c, (*c).r[13].wrapping_add(0x40u32) & !3u32, (*c).r[0]);
    (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
    (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[0].wrapping_mul((*c).r[2]);
    (*c).r[0] = (((*c).r[2] as i32) >> 11) as u32;
    (*c).r[0] = ((*c).r[0] >> 20);
    (*c).r[0] = (*c).r[2].wrapping_add((*c).r[0]);
    (*c).r[0] = (((*c).r[0] as i32) >> 12) as u32;
    (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
    st32(c, (*c).r[13].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x3Cu32);
    (*c).r[1] = (*c).r[1].wrapping_add(0x24u32);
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
    if !call_fn(c, 0x0201FDD9u32, 0x020AA463u32) {
        return;
    }
    (*c).r[1] = (*c).r[13].wrapping_add(0xCu32);
    (*c).r[0] = 0x0u32;
    st32(c, (*c).r[1] & !3u32, (*c).r[0]);
    st32(c, (*c).r[1].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
    st32(c, (*c).r[1].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
    (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x78u32));
    (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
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
    if !call_fn(c, 0x0201929Cu32, 0x020AA479u32) {
        return;
    }
    (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
    {
        let a = (*c).r[2];
        let b = 0x80u32;
        let r = a.wrapping_add(b);
        (*c).r[2] = r;
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[2] = ldr32(c, (*c).r[2]);
    {
        let b = (((*c).r[2] as i32) >> 31) as u32;
        let cf = (((*c).r[2] >> 30) & 1u32);
        let r = b;
        (*c).r[3] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    if !call_fn(c, 0x020190A4u32, 0x020AA485u32) {
        return;
    }
    st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0xCu32);
    (*c).r[1] = (*c).r[13].wrapping_add(0x48u32);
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
    if !call_fn(c, 0x020015D8u32, 0x020AA491u32) {
        return;
    }
    (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[13].wrapping_add(0xCu32);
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
    (*c).r[2] = (*c).r[13].wrapping_add(0x24u32);
    if !call_fn(c, 0x0201FDD9u32, 0x020AA49Du32) {
        return;
    }
    (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[13].wrapping_add(0xCu32);
    {
        let a = (*c).r[1];
        let b = 0x24u32;
        let r = a.wrapping_add(b);
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[2] = (*c).r[13].wrapping_add(0x18u32);
    if !call_fn(c, 0x0201FDD9u32, 0x020AA4A9u32) {
        return;
    }
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
    (*c).r[0] = 0x020712BCu32;
    (*c).r[3] = 0x02071108u32;
    st32(c, (*c).r[0].wrapping_add(0x40u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x28u32));
    (*c).r[2] = (*c).r[13].wrapping_add(0x18u32);
    st32(c, (*c).r[0].wrapping_add(0x44u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
    st32(c, (*c).r[0].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x30u32));
    st32(c, (*c).r[0].wrapping_add(0x4Cu32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x34u32));
    st32(c, (*c).r[0].wrapping_add(0x50u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x38u32));
    (*c).r[5] = (*c).r[5].wrapping_add(0x30u32);
    st32(c, (*c).r[0].wrapping_add(0x54u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
    st32(c, (*c).r[0].wrapping_add(0x58u32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
    st32(c, (*c).r[0].wrapping_add(0x5Cu32) & !3u32, (*c).r[1]);
    (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
    st32(c, (*c).r[0].wrapping_add(0x60u32) & !3u32, (*c).r[1]);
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
    if !call_fn(c, 0x02001E1Cu32, 0x020AA4DDu32) {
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
    (*c).r[13] = (*c).r[13].wrapping_add(0xB4u32);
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

pub(super) unsafe extern "C" fn fn_020aa508(c: *mut Cpu) {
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
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xA0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x02020245u32, 0x020AA541u32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 5;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x0206CA74u32;
                (*c).r[1] = 0x2u32;
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 8);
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
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[0].wrapping_sub((*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x02020245u32, 0x020AA5A1u32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x0206CA74u32;
                (*c).r[1] = 0x1u32;
                (*c).r[0] = ldrh(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 8);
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
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                (*c).r[2] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ((*c).r[1] << 1);
                (*c).r[1] = (*c).r[2].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x94u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 4;
            }
            4 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x90u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8Cu32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x02020245u32, 0x020AA601u32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[1] = ((*c).r[0] >> 16);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x94u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x0206CA74u32;
                (*c).r[4] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x2u32;
                (*c).r[0] = ((*c).r[0] << 10);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[4];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x84u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1Eu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020AA62Bu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[5].wrapping_add(0x6Cu32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x84u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 6;
                    continue;
                }
                st32(c, (*c).r[5].wrapping_add(0x6Cu32) & !3u32, (*c).r[0]);
                blk = 6;
            }
            6 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
                {
                    let a = (*c).r[0];
                    let b = 0x80u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 7;
            }
            7 => {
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
                    let b = (*c).r[4];
                    let r = a & b;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x84u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).r[0] = r;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x1Eu32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020192ECu32, 0x020AA661u32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[5].wrapping_add(0x6Cu32) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x88u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 8;
                    continue;
                }
                st32(c, (*c).r[5].wrapping_add(0x6Cu32) & !3u32, (*c).r[0]);
                blk = 8;
            }
            8 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x6Cu32));
                {
                    let a = (*c).r[5];
                    let b = 0x80u32;
                    let r = a.wrapping_add(b);
                    (*c).r[5] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 9;
            }
            9 => {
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

pub(super) unsafe extern "C" fn fn_020aa680(c: *mut Cpu) {
    (*c).r[1] = 0x020B1E48u32;
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aa690(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020B1E48u32;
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
    if !call_fn(c, 0x020AA7F5u32, 0x020AA69Du32) {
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

pub(super) unsafe extern "C" fn fn_020aa6a4(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020B1E48u32;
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
    if !call_fn(c, 0x020AA7F5u32, 0x020AA6B1u32) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020AA6B7u32) {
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

pub(super) unsafe extern "C" fn fn_020aa6c0(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x64u32);
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = 0x0u32;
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
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020AA7F5u32, 0x020AA6D1u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[3] = (*c).r[13].wrapping_add(0x1Cu32);
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[3].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
                }
                {
                    let b0 = (*c).r[2];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[2] = b0.wrapping_add(8);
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
                if !call_fn(c, 0x0200C1FCu32, 0x020AA6F3u32) {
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
                if !call_fn(c, 0x0202BDB1u32, 0x020AA6F9u32) {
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
                (*c).r[0] = (*c).r[13].wrapping_add(0x1Cu32);
                if !call_fn(c, 0x0200C4DCu32, 0x020AA701u32) {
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
                    blk = 15;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x44u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x40u32));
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
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[13].wrapping_add(0x1Cu32);
                if !call_fn(c, 0x0200C524u32, 0x020AA713u32) {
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
                if !call_fn(c, 0x0202BDB1u32, 0x020AA719u32) {
                    return;
                }
                (*c).r[1] = (*c).r[13].wrapping_add(0x18u32);
                if !call_fn(c, 0x0201F889u32, 0x020AA71Fu32) {
                    return;
                }
                (*c).r[7] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[6] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[4] = (*c).r[7].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                blk = 5;
                continue;
                blk = 1;
            }
            1 => {
                {
                    let a = (*c).r[1];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[4];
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
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x1u32);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 2;
            }
            2 => {
                (*c).r[4] = 0x0u32;
                blk = 4;
                continue;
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
                if !call_fn(c, 0x020AA895u32, 0x020AA74Du32) {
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
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                blk = 4;
            }
            4 => {
                (*c).r[7] = (*c).r[7].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x2u32);
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                {
                    let a = (*c).r[7];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[1] = ldrh(c, (*c).r[6]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    poll(c);
                    blk = 1;
                    continue;
                }
                blk = 6;
            }
            6 => {
                (*c).r[6] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[6].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[4] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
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
                    blk = 14;
                    continue;
                }
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BFADu32, 0x020AA77Bu32) {
                    return;
                }
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 8;
                    continue;
                }
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                blk = 7;
            }
            7 => {
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, (*c).r[3].wrapping_add((*c).r[2]) & !3u32, (*c).r[0]);
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[2] = (*c).r[2].wrapping_add(0x4u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[3];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 7;
                    continue;
                }
                blk = 8;
            }
            8 => {
                (*c).r[7] = 0x0u32;
                blk = 13;
                continue;
                blk = 9;
            }
            9 => {
                {
                    let a = (*c).r[1];
                    let b = 0xAu32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 11;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 10;
                    continue;
                }
                {
                    let a = (*c).r[4];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[0] << 1);
                    let cf = (((*c).r[0] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BFADu32, 0x020AA7ABu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                st32(c, (*c).r[1].wrapping_add((*c).r[7]) & !3u32, (*c).r[0]);
                st32(c, (*c).r[13] & !3u32, (*c).r[4]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add((*c).r[7]));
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
                if !call_fn(c, 0x020AA8CDu32, 0x020AA7BFu32) {
                    return;
                }
                (*c).r[7] = (*c).r[7].wrapping_add(0x4u32);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[6]);
                blk = 10;
            }
            10 => {
                (*c).r[4] = 0x0u32;
                blk = 12;
                continue;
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
                if !call_fn(c, 0x020AA895u32, 0x020AA7CDu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                blk = 12;
            }
            12 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[6] = (*c).r[6].wrapping_add(0x2u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 13;
            }
            13 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 {
                    blk = 14;
                    continue;
                }
                (*c).r[1] = ldrh(c, (*c).r[6]);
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
                    poll(c);
                    blk = 9;
                    continue;
                }
                blk = 14;
            }
            14 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                if !call_fn(c, 0x0201F8A1u32, 0x020AA7EFu32) {
                    return;
                }
                blk = 15;
            }
            15 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x64u32);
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

pub(super) unsafe extern "C" fn fn_020aa7f4(c: *mut Cpu) {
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
                    blk = 4;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[6] = 0x0u32;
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
                    blk = 3;
                    continue;
                }
                (*c).r[4] = (*c).r[6].wrapping_add(0x0u32);
                (*c).r[7] = (*c).r[6].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[4]));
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
                if !call_fn(c, 0x0202BFC1u32, 0x020AA817u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[0].wrapping_add((*c).r[4]) & !3u32, (*c).r[7]);
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[6] = (*c).r[6].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x4u32);
                {
                    let a = (*c).r[6];
                    let b = (*c).r[0];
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
                blk = 3;
            }
            3 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                if !call_fn(c, 0x0202BFC1u32, 0x020AA82Fu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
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

pub(super) unsafe extern "C" fn fn_020aa834(c: *mut Cpu) {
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
                if (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                {
                    let b = ((*c).r[1] << 2);
                    let cf = (((*c).r[1] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[2].wrapping_add((*c).r[0]));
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

pub(super) unsafe extern "C" fn fn_020aa84c(c: *mut Cpu) {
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
                (*c).r[6] = (*c).r[2].wrapping_add(0x0u32);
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
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[4] = ((*c).r[1] << 2);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add((*c).r[4]));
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
                if !call_fn(c, 0x0202BFC1u32, 0x020AA86Bu32) {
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
                if !call_fn(c, 0x02014058u32, 0x020AA871u32) {
                    return;
                }
                (*c).r[7] = (*c).r[0].wrapping_add(0x0u32);
                {
                    let a = (*c).r[7];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = ((*c).r[0] << 1);
                    let cf = (((*c).r[0] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BFADu32, 0x020AA87Bu32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[1].wrapping_add((*c).r[4]) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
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
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add((*c).r[4]));
                if !call_fn(c, 0x0202216Du32, 0x020AA889u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[2] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add((*c).r[4]));
                {
                    let b = ((*c).r[7] << 1);
                    let cf = (((*c).r[7] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st16(c, (*c).r[1].wrapping_add((*c).r[0]) & !1u32, (*c).r[2]);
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

pub(super) unsafe extern "C" fn fn_020aa894(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let a = (*c).r[1];
                    let b = 0xDu32;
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
                    let a = (*c).r[1];
                    let b = 0xAu32;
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0xFEFFu32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0xFFFFu32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020aa8cc(c: *mut Cpu) {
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
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[7] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[5] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                {
                    let a = (*c).r[7];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = 0x0u32;
                {
                    let b = ((*c).r[2] << 1);
                    let cf = (((*c).r[2] >> 31) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
                if !call_fn(c, 0x02011B84u32, 0x020AA8E9u32) {
                    return;
                }
                (*c).r[4] = 0x0u32;
                (*c).r[6] = (*c).r[7].wrapping_add(0x0u32);
                blk = 3;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldrh(c, (*c).r[5]);
                (*c).r[0] = ldr32(c, (*c).r[13]);
                if !call_fn(c, 0x020AA895u32, 0x020AA8F7u32) {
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
                (*c).r[0] = ldrh(c, (*c).r[5]);
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                st16(c, (*c).r[6] & !1u32, (*c).r[0]);
                (*c).r[6] = (*c).r[6].wrapping_add(0x2u32);
                blk = 2;
            }
            2 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0x2u32);
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
                {
                    let a = (*c).r[7];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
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
                blk = 4;
            }
            4 => {
                (*c).r[1] = 0x0u32;
                {
                    let b = ((*c).r[4] << 1);
                    let cf = (((*c).r[4] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                st16(c, (*c).r[7].wrapping_add((*c).r[0]) & !1u32, (*c).r[1]);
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

pub(super) unsafe extern "C" fn fn_020aa91c(c: *mut Cpu) {
    (*c).r[1] = 0x020B1EA8u32;
    (*c).r[2] = 0x0u32;
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x14u32) & !3u32, (*c).r[2]);
    {
        let a = (*c).r[2];
        let b = 0x1u32;
        let r = a.wrapping_sub(b);
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(a >= b);
        (*c).v = ((a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x20u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x24u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x28u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x2Cu32) & !3u32, (*c).r[2]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aa940(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020B1EA8u32;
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
    if !call_fn(c, 0x020AAAC1u32, 0x020AA94Du32) {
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

pub(super) unsafe extern "C" fn fn_020aa954(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[1] = 0x020B1EA8u32;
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
    if !call_fn(c, 0x020AAAC1u32, 0x020AA961u32) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020AA967u32) {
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

pub(super) unsafe extern "C" fn fn_020aa970(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x98u32);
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
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[3]);
                st32(c, (*c).r[4].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                (*c).r[7] = ldr32(c, (*c).r[13].wrapping_add(0xB0u32));
                st32(c, (*c).r[4].wrapping_add(0x14u32) & !3u32, (*c).r[2]);
                if !call_fn(c, 0x020AAAC1u32, 0x020AA983u32) {
                    return;
                }
                {
                    let b = 0xCu32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BFA5u32, 0x020AA989u32) {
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
                if !call_fn(c, 0x020AA681u32, 0x020AA991u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x020B2C94u32;
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x020AA6C1u32, 0x020AA999u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                (*c).r[0] = !((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201D439u32, 0x020AA9ADu32) {
                    return;
                }
                st32(c, (*c).r[4].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201D661u32, 0x020AA9B9u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201D6F1u32, 0x020AA9C3u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                {
                    let b = 0x54u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201D725u32, 0x020AA9CDu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0201D6D1u32, 0x020AA9D7u32) {
                    return;
                }
                (*c).r[0] = 0x020AD6A4u32;
                (*c).r[2] = (*c).r[13].wrapping_add(0x4u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
                if !call_fn(c, 0x0201D531u32, 0x020AA9EBu32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                {
                    let b = 0x10u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BFA5u32, 0x020AA9F1u32) {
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
                    blk = 3;
                    continue;
                }
                if !call_fn(c, 0x0204C35Du32, 0x020AA9F9u32) {
                    return;
                }
                blk = 3;
            }
            3 => {
                st32(c, (*c).r[4].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                (*c).r[3] = (*c).r[13].wrapping_add(0xCu32);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[2] = 0x8u32;
                blk = 4;
            }
            4 => {
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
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
                {
                    let b0 = (*c).r[3];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    (*c).r[3] = b0.wrapping_add(8);
                }
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[4].wrapping_add(0x2Cu32) & !3u32, (*c).r[0]);
                (*c).r[2] = (*c).r[2].wrapping_add(0x2Cu32);
                (*c).r[3] = 0x1u32;
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[3];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[1] = arm_lsl((*c).r[1], (*c).r[0] & 0xFFu32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[7];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, (*c).r[2] & !3u32, (*c).r[1]);
                blk = 6;
            }
            6 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                {
                    let a = (*c).r[0];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n != (*c).v {
                    poll(c);
                    blk = 5;
                    continue;
                }
                (*c).r[2] = 0x0u32;
                (*c).r[6] = 0x020B1B8Cu32;
                {
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).c = u32::from(r < a);
                }
                (*c).r[5] = (*c).r[13].wrapping_add(0xCu32);
                blk = 7;
            }
            7 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = arm_lsl((*c).r[0], (*c).r[3] & 0xFFu32);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[7];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                st16(c, (*c).r[5] & !1u32, (*c).r[3]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[2]);
                (*c).r[1] = 0xCu32;
                (*c).r[1] = (*c).r[0].wrapping_mul((*c).r[1]);
                (*c).r[0] = 0xEEu32;
                (*c).r[0] = (*c).r[0].wrapping_sub((*c).r[1]);
                st16(c, (*c).r[5].wrapping_add(0x2u32) & !1u32, (*c).r[0]);
                (*c).r[0] = 0x8u32;
                st16(c, (*c).r[5].wrapping_add(0x4u32) & !1u32, (*c).r[0]);
                (*c).r[0] = (*c).r[0].wrapping_sub(0xCu32);
                st16(c, (*c).r[5].wrapping_add(0x6u32) & !1u32, (*c).r[0]);
                (*c).r[0] = 0x2u32;
                (*c).r[0] = !((*c).r[0]);
                st16(c, (*c).r[5].wrapping_add(0x8u32) & !1u32, (*c).r[0]);
                (*c).r[0] = 0x8u32;
                st16(c, (*c).r[5].wrapping_add(0xAu32) & !1u32, (*c).r[0]);
                st16(c, (*c).r[5].wrapping_add(0xCu32) & !1u32, (*c).r[0]);
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[5].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x4u32;
                st16(c, (*c).r[5].wrapping_add(0x14u32) & !1u32, (*c).r[0]);
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[6]);
                (*c).r[5] = (*c).r[5].wrapping_add(0x1Cu32);
                blk = 8;
            }
            8 => {
                (*c).r[3] = (*c).r[3].wrapping_add(0x1u32);
                (*c).r[6] = (*c).r[6].wrapping_add(0x20u32);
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
                    blk = 7;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[3] = (*c).r[13].wrapping_add(0xCu32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
                if !call_fn(c, 0x0204C3A9u32, 0x020AAA87u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                (*c).r[5] = 0x0u32;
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
                    blk = 10;
                    continue;
                }
                (*c).r[6] = (*c).r[5].wrapping_add(0x0u32);
                blk = 9;
            }
            9 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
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
                if !call_fn(c, 0x0204C4E9u32, 0x020AAA99u32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x14u32));
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x1Cu32));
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
                if !call_fn(c, 0x0201D6D1u32, 0x020AAAA5u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x1u32);
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[5] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x98u32);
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

pub(super) unsafe extern "C" fn fn_020aaac0(c: *mut Cpu) {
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
                (*c).r[0] = 0x0u32;
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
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
                    blk = 1;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x10u32));
                if !call_fn(c, 0x0201D445u32, 0x020AAAD5u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                (*c).r[0] = !((*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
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
                if !call_fn(c, 0x0204C445u32, 0x020AAAE5u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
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
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                let x = arm_iw((*c).r[1]);
                if !call_fn(c, x, 0x020AAAF1u32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                blk = 3;
            }
            3 => {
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
                    blk = 5;
                    continue;
                }
                if !call_fn(c, 0x020AA7F5u32, 0x020AAAFFu32) {
                    return;
                }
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
                    blk = 4;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x4u32));
                let x = arm_iw((*c).r[1]);
                if !call_fn(c, x, 0x020AAB0Bu32) {
                    return;
                }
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
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_020aab10(c: *mut Cpu) {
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
                if !call_fn(c, 0x020AABB1u32, 0x020AAB1Bu32) {
                    return;
                }
                st32(c, (*c).r[5].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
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
                if !call_fn(c, 0x0204C461u32, 0x020AAB25u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[4] = 0x0u32;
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
                    blk = 3;
                    continue;
                }
                blk = 1;
            }
            1 => {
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
                if !call_fn(c, 0x020AABE1u32, 0x020AAB35u32) {
                    return;
                }
                (*c).r[0] = ((*c).r[0] << 16);
                {
                    let b = (((*c).r[0] as i32) >> 16) as u32;
                    let cf = (((*c).r[0] >> 15) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                if !call_fn(c, 0x0204C505u32, 0x020AAB3Fu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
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
                if !call_fn(c, 0x020AAB95u32, 0x020AAB4Du32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x1u32);
                (*c).r[0] = ((*c).r[0] << 16);
                (*c).r[4] = (((*c).r[0] as i32) >> 16) as u32;
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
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

pub(super) unsafe extern "C" fn fn_020aab5c(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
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
                if !call_fn(c, 0x020AA835u32, 0x020AAB6Fu32) {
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
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[13] & !3u32, (*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                (*c).r[1] = 0x14u32;
                (*c).r[2] = 0x4u32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02021F45u32, 0x020AAB85u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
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

pub(super) unsafe extern "C" fn fn_020aab88(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x28u32));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aab8c(c: *mut Cpu) {
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0x28u32) & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aab94(c: *mut Cpu) {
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
                if !call_fn(c, 0x020AABE1u32, 0x020AAB9Du32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x1Cu32));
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
                    blk = 1;
                    continue;
                }
                st32(c, (*c).r[4].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x28u32) & !3u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_020aabac(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aabb0(c: *mut Cpu) {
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[4] = 0x0u32;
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
                    blk = 3;
                    continue;
                }
                blk = 1;
            }
            1 => {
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
                if !call_fn(c, 0x020AABE1u32, 0x020AABC5u32) {
                    return;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x2Cu32));
                (*c).r[4] = (*c).r[4].wrapping_add(0x1u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[0];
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
                blk = 3;
            }
            3 => {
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

pub(super) unsafe extern "C" fn fn_020aabdc(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aabe0(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
    if !call_fn(c, 0x0204C4E9u32, 0x020AABE9u32) {
        return;
    }
    {
        let b = 0x4u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).r[0] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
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

pub(super) unsafe extern "C" fn fn_020aabf0(c: *mut Cpu) {
    (*c).r[1] = 0x020B1E38u32;
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    (*c).r[1] = 0x1u32;
    (*c).r[1] = !((*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x4u32) & !1u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0xCu32) & !1u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aac08(c: *mut Cpu) {
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aac0c(c: *mut Cpu) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020AAC15u32) {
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

pub(super) unsafe extern "C" fn fn_020aac18(c: *mut Cpu) {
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
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = 0x4u32;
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
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020AAC28u32);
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
                    let x = (0x020AAC30u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020AAC6Fu32 => {
                            blk = 5;
                            continue;
                        }
                        0x020AAC39u32 => {
                            blk = 1;
                            continue;
                        }
                        0x020AAC47u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020AAC53u32 => {
                            blk = 3;
                            continue;
                        }
                        0x020AAC61u32 => {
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
                if !call_fn(c, 0x02056A21u32, 0x020AAC41u32) {
                    return;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 2;
            }
            2 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204DC51u32, 0x020AAC4Du32) {
                    return;
                }
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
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
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                (*c).r[0] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x02056A51u32, 0x020AAC5Bu32) {
                    return;
                }
                {
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[4] = ld32(c, a);
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x4u32;
                (*c).r[0] = ldrsh(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020569E9u32, 0x020AAC6Bu32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_020aac70(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                st16(c, (*c).r[0].wrapping_add(0xCu32) & !1u32, (*c).r[1]);
                (*c).r[2] = ((*c).r[1] << 1);
                (*c).r[1] = 0x020AD6D0u32;
                (*c).r[2] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[2]));
                (*c).r[1] = 0x4u32;
                (*c).r[1] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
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
                    let a = (*c).r[2];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                st16(c, (*c).r[0].wrapping_add(0x4u32) & !1u32, (*c).r[2]);
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020aac98(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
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
    if !call_fn(c, 0x02056A21u32, 0x020AACA5u32) {
        return;
    }
    (*c).r[0] = 0x0u32;
    st16(c, (*c).r[4].wrapping_add(0xCu32) & !1u32, (*c).r[0]);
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
    st16(c, (*c).r[4].wrapping_add(0x4u32) & !1u32, (*c).r[0]);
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

pub(super) unsafe extern "C" fn fn_020aacb0(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0x4u32;
                (*c).r[2] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[1].wrapping_sub(0x6u32);
                {
                    let a = (*c).r[2];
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

pub(super) unsafe extern "C" fn fn_020aacc4(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[1] = 0x4u32;
                (*c).r[2] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[1].wrapping_sub(0x5u32);
                (*c).r[3] = 0x0u32;
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_sub(0x6u32);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[3] = 0x1u32;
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
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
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

pub(super) unsafe extern "C" fn fn_020aace4(c: *mut Cpu) {
    {
        let b = 0x42u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aace8(c: *mut Cpu) {
    (*c).r[1] = 0x020B1E78u32;
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aad04(c: *mut Cpu) {
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aad08(c: *mut Cpu) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020AAD11u32) {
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

pub(super) unsafe extern "C" fn fn_020aad14(c: *mut Cpu) {
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    (*c).r[3] = 0x0u32;
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[3]);
    st32(c, (*c).r[0].wrapping_add(0x14u32) & !3u32, (*c).r[2]);
    st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[3]);
    {
        let b = 0x1u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[3]);
    st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[3]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aad28(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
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
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 1;
            }
            1 => {
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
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
                    blk = 2;
                    continue;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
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
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
                blk = 3;
            }
            3 => {
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
                (*c).r[2] = (*c).r[1].wrapping_add(0x1u32);
                st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[2]);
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
                if (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[0].wrapping_add(0x10u32));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                blk = 4;
            }
            4 => {
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020aad70(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x8u32));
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
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[0].wrapping_add(0x1Cu32) & !3u32, (*c).r[1]);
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

pub(super) unsafe extern "C" fn fn_020aad88(c: *mut Cpu) {
    (*c).r[1] = 0x020B1EC8u32;
    st32(c, (*c).r[0] & !3u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x14u32) & !1u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x4u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x6u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x8u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0xAu32) & !1u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aada4(c: *mut Cpu) {
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aada8(c: *mut Cpu) {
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
    if !call_fn(c, 0x0202BFB5u32, 0x020AADB1u32) {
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

pub(super) unsafe extern "C" fn fn_020aadb4(c: *mut Cpu) {
    st16(c, (*c).r[0].wrapping_add(0x14u32) & !1u32, (*c).r[1]);
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x4u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x6u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x8u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0xAu32) & !1u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aadc8(c: *mut Cpu) {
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
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[5].wrapping_add(0x10u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[5].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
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
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 {
                    blk = 5;
                    continue;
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
                blk = 1;
            }
            1 => {
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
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
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0xCu32));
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
                    blk = 7;
                    continue;
                }
                (*c).r[0] = 0x6u32;
                (*c).r[2] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x4u32;
                (*c).r[0] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                st16(c, (*c).r[5].wrapping_add(0x4u32) & !1u32, (*c).r[0]);
                st16(c, (*c).r[5].wrapping_add(0x6u32) & !1u32, (*c).r[2]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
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
                st32(c, (*c).r[5].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[2]);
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
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x6u32;
                (*c).r[2] = 0x4u32;
                (*c).r[3] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[2]));
                st16(c, (*c).r[5].wrapping_add(0x8u32) & !1u32, (*c).r[0]);
                st16(c, (*c).r[5].wrapping_add(0xAu32) & !1u32, (*c).r[3]);
                (*c).r[0] = 0x14u32;
                (*c).r[4] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x8u32;
                (*c).r[1] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[2]));
                (*c).r[0] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[0]));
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
                if !call_fn(c, 0x020114ACu32, 0x020AAE2Bu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[4];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 && (*c).n == (*c).v {
                    blk = 4;
                    continue;
                }
                (*c).r[0] = 0x6u32;
                (*c).r[1] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[0] = 0xAu32;
                (*c).r[0] = ldrsh(c, (*c).r[5].wrapping_add((*c).r[0]));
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
                if !call_fn(c, 0x020114ACu32, 0x020AAE3Du32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[4];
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
                blk = 4;
            }
            4 => {
                (*c).r[0] = 0x2u32;
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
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
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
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
                    blk = 6;
                    continue;
                }
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[2]);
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
                blk = 6;
            }
            6 => {
                (*c).r[0] = 0x6u32;
                (*c).r[2] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                (*c).r[0] = 0x4u32;
                (*c).r[0] = ldrsh(c, (*c).r[1].wrapping_add((*c).r[0]));
                st16(c, (*c).r[5].wrapping_add(0x8u32) & !1u32, (*c).r[0]);
                st16(c, (*c).r[5].wrapping_add(0xAu32) & !1u32, (*c).r[2]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[5].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
                blk = 7;
            }
            7 => {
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

pub(super) unsafe extern "C" fn fn_020aae68(c: *mut Cpu) {
    (*c).r[1] = 0xAu32;
    (*c).r[2] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
    (*c).r[1] = 0x6u32;
    (*c).r[0] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
    {
        let a = (*c).r[2];
        let b = (*c).r[0];
        let r = a.wrapping_sub(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(a >= b);
        (*c).v = ((a ^ b) & (a ^ r)) >> 31;
    }
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aae74(c: *mut Cpu) {
    (*c).r[1] = 0xAu32;
    (*c).r[2] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
    {
        let b = 0x8u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).r[1] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
    st16(c, (*c).r[0].wrapping_add(0x4u32) & !1u32, (*c).r[1]);
    st16(c, (*c).r[0].wrapping_add(0x6u32) & !1u32, (*c).r[2]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aae84(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
    (*c).r[0] = ldr32(c, (*c).r[0]);
    st32(c, (*c).r[0].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aae8c(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
    (*c).r[0] = ldr32(c, (*c).r[0]);
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x1Cu32));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aae94(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
    (*c).r[0] = ldr32(c, (*c).r[0]);
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x18u32));
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020aae9c(c: *mut Cpu) {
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
                (*c).r[0] = 0x0207862Cu32;
                (*c).r[2] = 0x0u32;
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0xCu32));
                (*c).r[3] = 0x020AD754u32;
                (*c).r[0] = (*c).r[2].wrapping_add(0x0u32);
                blk = 1;
            }
            1 => {
                (*c).r[1] = ldrsh(c, (*c).r[3].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z == 0 {
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x020AD756u32;
                {
                    let b = ((*c).r[2] << 2);
                    let cf = (((*c).r[2] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldrsh(c, (*c).r[0].wrapping_add((*c).r[1]));
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
                blk = 2;
            }
            2 => {
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[3] = (*c).r[3].wrapping_add(0x4u32);
                {
                    let a = (*c).r[2];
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
                    (*c).r[13] = b0.wrapping_add(8);
                }
                (*c).pc = arm_iw((*c).r[14]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020aaed4(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020AAEDDu32) {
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
                    let b = 0xE8u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BFA5u32, 0x020AAEE5u32) {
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
                {
                    let a = (*c).r[0];
                    let b = 0x20u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4919u32, 0x020AAEEFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A509Du32, 0x020AAEF7u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[6] & !3u32, (*c).r[4]);
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[4] & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[0];
                    let b = 0xE4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[5]);
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                st32(c, (*c).r[4].wrapping_add(0xCu32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x10u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x14u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                if !call_fn(c, 0x020AAE9Du32, 0x020AAF19u32) {
                    return;
                }
                (*c).r[2] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                blk = 2;
            }
            2 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xB8u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0x1u32);
                (*c).r[4] = (*c).r[4].wrapping_add(0x4u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x020AAF95u32;
                if !call_fn(c, 0x0202C8E9u32, 0x020AAF33u32) {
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

pub(super) unsafe extern "C" fn fn_020aaf3c(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020AAF43u32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[1] = 0x020B2CC8u32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BCC9u32, 0x020AAF4Du32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x020B2FB0u32;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = 0x04000010u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x04001010u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[0].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A50C5u32, 0x020AAF73u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x20u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4949u32, 0x020AAF7Bu32) {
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
                if !call_fn(c, 0x0202BFB5u32, 0x020AAF81u32) {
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

pub(super) unsafe extern "C" fn fn_020aaf94(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020AAF9Bu32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0xC8u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A5139u32, 0x020AAFA7u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xE4u32);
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
                    blk = 2;
                    continue;
                }
                if !call_fn(c, 0x0202CA51u32, 0x020AAFB5u32) {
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
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0xE4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = ldr32(c, (*c).r[0]);
                if !call_fn(c, 0x0202C96Du32, 0x020AAFC3u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = 0xE4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
                blk = 2;
            }
            2 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020AAFD8u32);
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
                    let x = (0x020AAFE0u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020AAFEBu32 => {
                            blk = 3;
                            continue;
                        }
                        0x020AAFF5u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020AAFFFu32 => {
                            blk = 5;
                            continue;
                        }
                        0x020AB009u32 => {
                            blk = 6;
                            continue;
                        }
                        0x020AB013u32 => {
                            blk = 7;
                            continue;
                        }
                        0x020AB01Du32 => {
                            blk = 8;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
                blk = 3;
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
                if !call_fn(c, 0x020AB031u32, 0x020AAFF1u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 9;
                continue;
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
                if !call_fn(c, 0x020AB0CDu32, 0x020AAFFBu32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 9;
                continue;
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
                if !call_fn(c, 0x020AB1F9u32, 0x020AB005u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 9;
                continue;
                blk = 6;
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
                if !call_fn(c, 0x020AB229u32, 0x020AB00Fu32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 9;
                continue;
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
                if !call_fn(c, 0x020AB249u32, 0x020AB019u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 9;
                continue;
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
                if !call_fn(c, 0x0202CA45u32, 0x020AB023u32) {
                    return;
                }
                blk = 9;
            }
            9 => {
                if !call_fn(c, 0x0202CA2Du32, 0x020AB027u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020AAE85u32, 0x020AB02Du32) {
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020ab030(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                (*c).r[1] = 0x020B2CB0u32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[1]);
                (*c).r[4] = 0x0u32;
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
                if !call_fn(c, 0x020AB271u32, 0x020AB045u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x20u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xB8u32);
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
                if !call_fn(c, 0x020A49C1u32, 0x020AB063u32) {
                    return;
                }
                (*c).r[1] = 0x020B2CD0u32;
                (*c).r[2] = 0x020AB281u32;
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202BC05u32, 0x020AB06Du32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB0u32;
                (*c).r[1] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[0] & !3u32, (*c).r[5]);
                (*c).r[0] = 0x020B2CB0u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[2] = 0x1u32;
                (*c).r[2] = ((*c).r[2] << 26);
                (*c).r[1] = ldr32(c, (*c).r[2]);
                (*c).r[0] = 0xFFFFE0FFu32;
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = 0x15u32;
                (*c).r[3] = (*c).r[3] & ((*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 8);
                (*c).r[3] = (*c).r[3] | ((*c).r[1]);
                st32(c, (*c).r[2] & !3u32, (*c).r[3]);
                (*c).r[3] = 0x04001000u32;
                (*c).r[2] = ldr32(c, (*c).r[3]);
                (*c).r[0] = (*c).r[0] & ((*c).r[2]);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[3] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x4u32;
                (*c).r[1] = 0x6u32;
                (*c).r[2] = 0x3u32;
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
                st32(c, (*c).r[13] & !3u32, (*c).r[4]);
                if !call_fn(c, 0x020503E1u32, 0x020AB0A5u32) {
                    return;
                }
                (*c).r[5] = (*c).r[5].wrapping_add(0xE4u32);
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                (*c).r[0] = 0x020B2CB0u32;
                (*c).r[4] = 0x1u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[4]);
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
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

pub(super) unsafe extern "C" fn fn_020ab0cc(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x0206CA70u32;
                (*c).r[4] = 0x1u32;
                (*c).r[2] = ldrh(c, (*c).r[0]);
                (*c).r[0] = 0x20u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x10u32));
                {
                    let a = (*c).r[1];
                    let b = 0x4u32;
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
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 7;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Bu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB0F5u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                (*c).r[2] = 0x3u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x020503E1u32, 0x020AB109u32) {
                    return;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE4u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[4] = 0x2u32;
                blk = 7;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x10u32;
                {
                    let a = (*c).r[0];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 4;
                    continue;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x1Cu32));
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).n == (*c).v {
                    blk = 7;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Au32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB131u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x18u32));
                (*c).r[1] = 0x1u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                st32(c, (*c).r[5].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x0u32;
                (*c).r[2] = 0x3u32;
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                if !call_fn(c, 0x020503E1u32, 0x020AB145u32) {
                    return;
                }
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xE4u32);
                st32(c, (*c).r[1] & !3u32, (*c).r[0]);
                (*c).r[4] = 0x2u32;
                blk = 7;
                continue;
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[1];
                    let b = 0x5u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Eu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB15Du32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                st32(c, (*c).r[5].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[4] = 0x4u32;
                blk = 7;
                continue;
                blk = 5;
            }
            5 => {
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Eu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB173u32) {
                    return;
                }
                (*c).r[4] = 0x4u32;
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                (*c).r[0] = (*c).r[0].wrapping_add(0x20u32);
                (*c).r[2] = (*c).r[2].wrapping_add(0xB8u32);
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
                if !call_fn(c, 0x020A4471u32, 0x020AB199u32) {
                    return;
                }
                blk = 7;
            }
            7 => {
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[5] = (*c).r[5].wrapping_add(0xC8u32);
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
                if !call_fn(c, 0x020A518Du32, 0x020AB1B5u32) {
                    return;
                }
                blk = 11;
                continue;
                blk = 8;
            }
            8 => {
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 9;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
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
                (*c).r[5] = (*c).r[5].wrapping_add(0xC8u32);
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
                if !call_fn(c, 0x020A5145u32, 0x020AB1CDu32) {
                    return;
                }
                blk = 11;
                continue;
                blk = 9;
            }
            9 => {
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
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
                (*c).r[0] = ldr32(c, (*c).r[0]);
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
                (*c).r[5] = (*c).r[5].wrapping_add(0xC8u32);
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
                if !call_fn(c, 0x020A515Du32, 0x020AB1E5u32) {
                    return;
                }
                blk = 11;
                continue;
                blk = 10;
            }
            10 => {
                (*c).r[5] = (*c).r[5].wrapping_add(0xC8u32);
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
                if !call_fn(c, 0x020A5175u32, 0x020AB1EFu32) {
                    return;
                }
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x8u32);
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

pub(super) unsafe extern "C" fn fn_020ab1f8(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[4]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x8u32);
    (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0xC8u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020A518Du32, 0x020AB205u32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[0].wrapping_add(0xC0u32);
    st32(c, (*c).r[13] & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[0].wrapping_add(0xC4u32);
    st32(c, (*c).r[13].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[2] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x18u32));
    (*c).r[4] = (*c).r[4].wrapping_add(0xBCu32);
    (*c).r[0] = (*c).r[0].wrapping_add(0x20u32);
    (*c).r[2] = (*c).r[2].wrapping_add(0xB8u32);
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
    if !call_fn(c, 0x020A49C1u32, 0x020AB223u32) {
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

pub(super) unsafe extern "C" fn fn_020ab228(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(12) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[4]);
        st32(c, a.wrapping_add(8), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(12);
    }
    (*c).r[13] = (*c).r[13].wrapping_sub(0x4u32);
    {
        let a = (*c).r[0];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[3] = 0x0u32;
    (*c).r[0] = 0x2u32;
    (*c).r[1] = 0x5u32;
    {
        let b = 0x3u32;
        let r = b;
        (*c).r[2] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st32(c, (*c).r[13] & !3u32, (*c).r[3]);
    if !call_fn(c, 0x020503E1u32, 0x020AB23Du32) {
        return;
    }
    {
        let a = (*c).r[4];
        let b = 0xE4u32;
        let r = a.wrapping_add(b);
        (*c).r[4] = r;
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    st32(c, (*c).r[4] & !3u32, (*c).r[0]);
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
        let v = ld32(c, a.wrapping_add(8));
        (*c).r[13] = b0.wrapping_add(12);
        (*c).pc = arm_iw(v);
        return;
    }
}

pub(super) unsafe extern "C" fn fn_020ab248(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x4u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x14u32));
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
                (*c).r[0] = 0x0u32;
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                blk = 2;
            }
            2 => {
                (*c).r[3] = 0x0u32;
                (*c).r[1] = 0x6u32;
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                if !call_fn(c, 0x020503E1u32, 0x020AB267u32) {
                    return;
                }
                {
                    let a = (*c).r[4];
                    let b = 0xE4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[4] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                {
                    let b = 0x5u32;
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

pub(super) unsafe extern "C" fn fn_020ab270(c: *mut Cpu) {
    (*c).r[3] = 0x020A50E9u32;
    (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0xC8u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0xCu32));
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_020ab280(c: *mut Cpu) {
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
                (*c).r[0] = 0x020B2FB0u32;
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
                {
                    let a = (*c).r[0];
                    let b = 0x20u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A4629u32, 0x020AB291u32) {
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

pub(super) unsafe extern "C" fn fn_020ab298(c: *mut Cpu) {
    (*c).r[0] = ldr32(c, (*c).r[0].wrapping_add(0x24u32));
    (*c).r[2] = ldr32(c, (*c).r[0]);
    (*c).r[0] = 0x9u32;
    {
        let b = ((*c).r[0] << 6);
        let cf = (((*c).r[0] >> 26) & 1u32);
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = cf;
    }
    st32(c, (*c).r[2].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020ab2a4(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020AB2AFu32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[6] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = 0x91u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BFA5u32, 0x020AB2B9u32) {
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
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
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
                if !call_fn(c, 0x0201ADB4u32, 0x020AB2CFu32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x34u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D53Du32, 0x020AB2D7u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A5261u32, 0x020AB2DFu32) {
                    return;
                }
                (*c).r[0] = 0x79u32;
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
                if !call_fn(c, 0x0204D709u32, 0x020AB2E9u32) {
                    return;
                }
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x8Fu32;
                st32(c, (*c).r[6] & !3u32, (*c).r[4]);
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[2] = ldr32(c, (*c).r[5]);
                {
                    let a = (*c).r[1];
                    let b = 0x4u32;
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[4].wrapping_add(0x4u32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[4].wrapping_add(0x8u32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                st32(c, (*c).r[4].wrapping_add(0xCu32) & !3u32, (*c).r[2]);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add(0xCu32));
                st32(c, (*c).r[4].wrapping_add(0x50u32) & !3u32, (*c).r[2]);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x48u32) & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                st32(c, (*c).r[4].wrapping_add(0x4Cu32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x020A5699u32, 0x020AB315u32) {
                    return;
                }
                st32(c, (*c).r[4].wrapping_add(0x54u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[4].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x020AB399u32;
                if !call_fn(c, 0x0202C8E9u32, 0x020AB321u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB327u32) {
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

pub(super) unsafe extern "C" fn fn_020ab338(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020AB33Fu32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x30u32));
                if !call_fn(c, 0x0202BF71u32, 0x020AB347u32) {
                    return;
                }
                (*c).r[0] = 0x0u32;
                st32(c, (*c).r[4].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x19u32;
                (*c).r[0] = ((*c).r[0] << 4);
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
                if !call_fn(c, 0x02021C71u32, 0x020AB355u32) {
                    return;
                }
                (*c).r[0] = 0x67u32;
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
                if !call_fn(c, 0x02021F11u32, 0x020AB35Fu32) {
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
                    blk = 1;
                    continue;
                }
                (*c).r[0] = 0x79u32;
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
                if !call_fn(c, 0x0204D759u32, 0x020AB36Du32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A52A9u32, 0x020AB375u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x34u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D559u32, 0x020AB37Du32) {
                    return;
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
                if !call_fn(c, 0x0201AEF4u32, 0x020AB38Bu32) {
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
                if !call_fn(c, 0x0202BFB5u32, 0x020AB391u32) {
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

pub(super) unsafe extern "C" fn fn_020ab398(c: *mut Cpu) {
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
                if !call_fn(c, 0x0202CA39u32, 0x020AB39Fu32) {
                    return;
                }
                (*c).r[4] = ldr32(c, (*c).r[0]);
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB3A7u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x20u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204C461u32, 0x020AB3B1u32) {
                    return;
                }
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x4u32));
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A5379u32, 0x020AB3BBu32) {
                    return;
                }
                (*c).r[0] = 0x79u32;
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
                if !call_fn(c, 0x0204D7A9u32, 0x020AB3C5u32) {
                    return;
                }
                (*c).r[0] = 0x79u32;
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
                if !call_fn(c, 0x0204D949u32, 0x020AB3CFu32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x44u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).z != 0 || (*c).n != (*c).v {
                    blk = 1;
                    continue;
                }
                (*c).r[0] = (*c).r[0].wrapping_sub(0x1u32);
                st32(c, (*c).r[4].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x8Fu32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                    blk = 3;
                    continue;
                }
                if !call_fn(c, 0x0202CA51u32, 0x020AB3E7u32) {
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
                    blk = 2;
                    continue;
                }
                (*c).r[0] = 0x8Fu32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                if !call_fn(c, 0x0202C96Du32, 0x020AB3F5u32) {
                    return;
                }
                (*c).r[0] = 0x8Fu32;
                (*c).r[1] = 0x0u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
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
                    let v = ld32(c, a.wrapping_add(4));
                    (*c).r[13] = b0.wrapping_add(8);
                    (*c).pc = arm_iw(v);
                    return;
                }
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[4]);
                {
                    let a = (*c).r[0];
                    let b = 0x9u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 12;
                    continue;
                }
                {
                    let a = (*c).r[0];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[0].wrapping_add(0x020AB40Cu32);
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
                    let x = (0x020AB414u32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020AB427u32 => {
                            blk = 4;
                            continue;
                        }
                        0x020AB431u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020AB43Bu32 => {
                            blk = 6;
                            continue;
                        }
                        0x020AB445u32 => {
                            blk = 7;
                            continue;
                        }
                        0x020AB44Fu32 => {
                            blk = 8;
                            continue;
                        }
                        0x020AB459u32 => {
                            blk = 9;
                            continue;
                        }
                        0x020AB463u32 => {
                            blk = 10;
                            continue;
                        }
                        0x020AB47Du32 => {
                            blk = 13;
                            continue;
                        }
                        0x020AB46Du32 => {
                            blk = 11;
                            continue;
                        }
                        0x020AB477u32 => {
                            blk = 12;
                            continue;
                        }
                        _ => {
                            crate::services::arm_jump(c, x);
                            return;
                        }
                    }
                }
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
                if !call_fn(c, 0x020AB48Du32, 0x020AB42Du32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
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
                if !call_fn(c, 0x020AB575u32, 0x020AB437u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
                blk = 6;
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
                if !call_fn(c, 0x020AB79Du32, 0x020AB441u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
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
                if !call_fn(c, 0x020AB7A1u32, 0x020AB44Bu32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
                blk = 8;
            }
            8 => {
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
                if !call_fn(c, 0x020AB7D1u32, 0x020AB455u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
                blk = 9;
            }
            9 => {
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
                if !call_fn(c, 0x020AB811u32, 0x020AB45Fu32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
                blk = 10;
            }
            10 => {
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
                if !call_fn(c, 0x020AB8F5u32, 0x020AB469u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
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
                if !call_fn(c, 0x020AB901u32, 0x020AB473u32) {
                    return;
                }
                st32(c, (*c).r[4] & !3u32, (*c).r[0]);
                blk = 13;
                continue;
                blk = 12;
            }
            12 => {
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB47Du32) {
                    return;
                }
                blk = 13;
            }
            13 => {
                if !call_fn(c, 0x0202CA2Du32, 0x020AB481u32) {
                    return;
                }
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020AB299u32, 0x020AB487u32) {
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020ab48c(c: *mut Cpu) {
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
                if !call_fn(c, 0x020AB92Du32, 0x020AB497u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x54u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x0u32);
                if (*c).z != 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = 0x020B2E84u32;
                if !call_fn(c, 0x0202BB59u32, 0x020AB4A5u32) {
                    return;
                }
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x020B2E9Cu32;
                if !call_fn(c, 0x0202BB59u32, 0x020AB4ADu32) {
                    return;
                }
                blk = 2;
            }
            2 => {
                st32(c, (*c).r[4].wrapping_add(0x30u32) & !3u32, (*c).r[0]);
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
                if !call_fn(c, 0x0202BAEDu32, 0x020AB4BBu32) {
                    return;
                }
                (*c).r[0] = 0x19u32;
                (*c).r[0] = ((*c).r[0] << 4);
                (*c).r[1] = 0x020B2EB4u32;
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
                if !call_fn(c, 0x02021C59u32, 0x020AB4C7u32) {
                    return;
                }
                (*c).r[2] = 0x67u32;
                (*c).r[2] = ((*c).r[2] << 2);
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[2] = (*c).r[2].wrapping_sub(0xCu32);
                (*c).r[3] = 0x020B2CE4u32;
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x02021D5Du32, 0x020AB4D9u32) {
                    return;
                }
                (*c).r[1] = 0x19u32;
                (*c).r[1] = ((*c).r[1] << 4);
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[1]);
                (*c).r[1] = (*c).r[1].wrapping_add(0x8Cu32);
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
                if !call_fn(c, 0x0204D98Du32, 0x020AB4E7u32) {
                    return;
                }
                (*c).r[2] = 0x87u32;
                (*c).r[0] = 0xFu32;
                (*c).r[2] = ((*c).r[2] << 2);
                (*c).r[1] = ((*c).r[0] << 5);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[2] = r;
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                {
                    let b = 0x20u32;
                    let r = b;
                    (*c).r[3] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0203E26Cu32, 0x020AB4F7u32) {
                    return;
                }
                (*c).r[2] = 0x79u32;
                (*c).r[2] = ((*c).r[2] << 2);
                (*c).r[1] = (*c).r[2].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[2]);
                (*c).r[1] = (*c).r[1].wrapping_sub(0x54u32);
                (*c).r[2] = (*c).r[2].wrapping_sub(0x48u32);
                (*c).r[1] = (*c).r[4].wrapping_add((*c).r[1]);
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
                if !call_fn(c, 0x0204D77Du32, 0x020AB50Bu32) {
                    return;
                }
                (*c).r[1] = 0x1Fu32;
                (*c).r[0] = 0x76u32;
                (*c).r[1] = ((*c).r[1] << 4);
                st16(c, (*c).r[4].wrapping_add((*c).r[1]) & !1u32, (*c).r[0]);
                (*c).r[2] = 0x68u32;
                (*c).r[0] = (*c).r[1].wrapping_add(0x2u32);
                st16(c, (*c).r[4].wrapping_add((*c).r[0]) & !1u32, (*c).r[2]);
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[3] = 0x8u32;
                (*c).r[0] = (*c).r[0].wrapping_add(0x20u32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[3]);
                (*c).r[2] = ((*c).r[3] << 10);
                (*c).r[0] = ((*c).r[3] << 6);
                (*c).r[1] = (*c).r[1].wrapping_sub(0xCu32);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[1];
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
                if !call_fn(c, 0x0204D961u32, 0x020AB531u32) {
                    return;
                }
                (*c).r[0] = 0x79u32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204D975u32, 0x020AB53Du32) {
                    return;
                }
                (*c).r[1] = 0x0u32;
                {
                    let a = (*c).r[4];
                    let b = 0x0u32;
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
                if !call_fn(c, 0x020AB981u32, 0x020AB547u32) {
                    return;
                }
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB54Du32) {
                    return;
                }
                (*c).r[0] = 0x2u32;
                st32(c, (*c).r[4].wrapping_add(0x44u32) & !3u32, (*c).r[0]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020ab568(c: *mut Cpu) {
    (*c).r[3] = 0x020AB981u32;
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    let x = arm_iw((*c).r[3]);
    crate::services::arm_jump(c, x);
    return;
}

pub(super) unsafe extern "C" fn fn_020ab574(c: *mut Cpu) {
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
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[5] = 0x1u32;
                (*c).r[1] = ldr32(c, (*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = 0x4u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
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
                (*c).r[1] = (*c).r[1].wrapping_add(0x020AB588u32);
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
                    let x = (0x020AB590u32.wrapping_add((*c).r[1]) & !1u32) | 1u32;
                    match x {
                        0x020AB599u32 => {
                            blk = 1;
                            continue;
                        }
                        0x020AB5A3u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020AB5F9u32 => {
                            blk = 5;
                            continue;
                        }
                        0x020AB661u32 => {
                            blk = 12;
                            continue;
                        }
                        0x020AB757u32 => {
                            blk = 19;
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
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x44u32));
                {
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                st32(c, (*c).r[0] & !3u32, (*c).r[5]);
                blk = 20;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[0] = 0x1u32;
                (*c).r[0] = ((*c).r[0] << 26);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[2] = 0xFFFFE0FFu32;
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = 0x15u32;
                (*c).r[3] = (*c).r[3] & ((*c).r[2]);
                (*c).r[1] = ((*c).r[1] << 8);
                (*c).r[1] = (*c).r[1] | ((*c).r[3]);
                (*c).r[3] = 0x04001000u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[3]);
                (*c).r[2] = (*c).r[2] & ((*c).r[1]);
                (*c).r[1] = ((*c).r[3] >> 14);
                (*c).r[1] = (*c).r[1] | ((*c).r[2]);
                st32(c, (*c).r[3] & !3u32, (*c).r[1]);
                (*c).r[1] = 0x7Du32;
                (*c).r[1] = ((*c).r[1] << 18);
                st32(c, (*c).r[0].wrapping_add(0x18u32) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x50u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[4]);
                if (*c).z != 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[3] = 0x020AB569u32;
                (*c).r[0] = 0x2u32;
                (*c).r[1] = 0x6u32;
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020503E1u32, 0x020AB5DDu32) {
                    return;
                }
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = 0x3u32;
                (*c).r[3] = 0x020AB569u32;
                (*c).r[1] = 0x6u32;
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
                if !call_fn(c, 0x020503E1u32, 0x020AB5EBu32) {
                    return;
                }
                blk = 4;
            }
            4 => {
                (*c).r[1] = 0x8Fu32;
                (*c).r[1] = ((*c).r[1] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x2u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 20;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[1] = 0x7Du32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = ((*c).r[0] << 31);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x2u32);
                (*c).r[1] = ld8(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 24);
                (*c).r[3] = ((*c).r[1] >> 25);
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                (*c).r[3] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                blk = 7;
            }
            7 => {
                (*c).r[1] = 0x85u32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[2] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                (*c).r[1] = ((*c).r[3] << 1);
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                blk = 9;
                continue;
                blk = 8;
            }
            8 => {
                (*c).r[0] = 0x0u32;
                blk = 9;
            }
            9 => {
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
                blk = 10;
            }
            10 => {
                blk = 20;
                continue;
                blk = 11;
            }
            11 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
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
                if !call_fn(c, 0x020A5529u32, 0x020AB63Fu32) {
                    return;
                }
                (*c).r[0] = 0x6u32;
                (*c).r[1] = 0x0u32;
                {
                    let b = ((*c).r[0] << 6);
                    let cf = (((*c).r[0] >> 26) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB64Du32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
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
                if !call_fn(c, 0x0204C295u32, 0x020AB659u32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x3u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 20;
                continue;
                blk = 12;
            }
            12 => {
                (*c).r[0] = 0x61u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ((*c).r[0] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0xBCu32);
                (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 13;
                    continue;
                }
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[5]);
                blk = 20;
                continue;
                blk = 13;
            }
            13 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A54D1u32, 0x020AB67Fu32) {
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
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x48u32));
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
                (*c).r[1] = 0x3u32;
                (*c).r[0] = 0x020B2FB4u32;
                blk = 15;
                continue;
                blk = 14;
            }
            14 => {
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x2u32;
                blk = 15;
            }
            15 => {
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB69Bu32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB6A7u32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x4u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                blk = 20;
                continue;
                blk = 16;
            }
            16 => {
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A54E5u32, 0x020AB6B7u32) {
                    return;
                }
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x8u32;
                st32(c, (*c).r[0].wrapping_add(0x4u32) & !3u32, (*c).r[1]);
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
                if !call_fn(c, 0x0202CA45u32, 0x020AB6C7u32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB6D3u32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x4u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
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
                if !call_fn(c, 0x020A55A9u32, 0x020AB6E3u32) {
                    return;
                }
                (*c).r[0] = 0x6u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ((*c).r[0] << 6);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x50u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 20;
                    continue;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                st32(c, (*c).r[4].wrapping_add(0x4Cu32) & !3u32, (*c).r[0]);
                blk = 20;
                continue;
                blk = 17;
            }
            17 => {
                (*c).r[0] = 0x9u32;
                (*c).r[0] = ((*c).r[0] << 6);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 18;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Eu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB70Bu32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB717u32) {
                    return;
                }
                (*c).r[0] = 0x61u32;
                (*c).r[1] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = ((*c).r[0] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[5] = 0x8u32;
                blk = 20;
                continue;
                blk = 18;
            }
            18 => {
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 20;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Eu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB737u32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB743u32) {
                    return;
                }
                (*c).r[0] = 0x61u32;
                (*c).r[2] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[0] = ((*c).r[0] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[2]);
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                st32(c, (*c).r[4].wrapping_add(0x4Cu32) & !3u32, (*c).r[2]);
                (*c).r[5] = 0x8u32;
                blk = 20;
                continue;
                blk = 19;
            }
            19 => {
                (*c).r[0] = 0x61u32;
                (*c).r[0] = ((*c).r[0] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[5]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A5635u32, 0x020AB765u32) {
                    return;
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
                (*c).r[0] = 0x61u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ((*c).r[0] << 2);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x58u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x020A55A9u32, 0x020AB779u32) {
                    return;
                }
                (*c).r[0] = 0x6u32;
                (*c).r[1] = 0x0u32;
                (*c).r[0] = ((*c).r[0] << 6);
                st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
                (*c).r[0] = 0x020B2FB4u32;
                st32(c, (*c).r[0] & !3u32, (*c).r[1]);
                (*c).r[5] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                blk = 20;
            }
            20 => {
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

pub(super) unsafe extern "C" fn fn_020ab79c(c: *mut Cpu) {
    {
        let b = 0x2u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020ab7a0(c: *mut Cpu) {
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
                if !call_fn(c, 0x0204EA95u32, 0x020AB7A9u32) {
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
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020AB981u32, 0x020AB7B1u32) {
                    return;
                }
                (*c).r[1] = 0x020994ACu32;
                (*c).r[0] = 0x020996B4u32;
                (*c).r[1] = ld8(c, (*c).r[1].wrapping_add(0x14u32));
                if !call_fn(c, 0x02057A21u32, 0x020AB7BBu32) {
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
                    blk = 1;
                    continue;
                }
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
                    let b = 0x6u32;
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

pub(super) unsafe extern "C" fn fn_020ab7d0(c: *mut Cpu) {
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
                    let b = 0x4u32;
                    let r = b;
                    (*c).r[4] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x02057DC1u32, 0x020AB7D9u32) {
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
                (*c).r[0] = (*c).r[0].wrapping_add(0x020AB7E2u32);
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
                    let x = (0x020AB7EAu32.wrapping_add((*c).r[0]) & !1u32) | 1u32;
                    match x {
                        0x020AB809u32 => {
                            blk = 2;
                            continue;
                        }
                        0x020AB7F7u32 => {
                            blk = 1;
                            continue;
                        }
                        0x020AB80Bu32 => {
                            blk = 3;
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
                if !call_fn(c, 0x02057BA1u32, 0x020AB7FBu32) {
                    return;
                }
                if !call_fn(c, 0x02057DC9u32, 0x020AB7FFu32) {
                    return;
                }
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0202CA45u32, 0x020AB805u32) {
                    return;
                }
                (*c).r[4] = 0x5u32;
                blk = 3;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[4] = 0x6u32;
                blk = 3;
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

pub(super) unsafe extern "C" fn fn_020ab810(c: *mut Cpu) {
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
                (*c).r[1] = 0x020B2FB4u32;
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                (*c).r[4] = 0x5u32;
                {
                    let a = (*c).r[1];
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
                    let a = (*c).r[1];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 2;
                    continue;
                }
                {
                    let a = (*c).r[1];
                    let b = 0x2u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 7;
                    continue;
                }
                blk = 10;
                continue;
                blk = 1;
            }
            1 => {
                {
                    let b = 0x2u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020AB981u32, 0x020AB82Fu32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x1u32;
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                blk = 10;
                continue;
                blk = 2;
            }
            2 => {
                (*c).r[1] = 0x7Du32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[0] = ((*c).r[0] << 31);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 3;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x2u32);
                (*c).r[1] = ld8(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[0] = (*c).r[5].wrapping_add((*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 24);
                (*c).r[3] = ((*c).r[1] >> 25);
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[0] = (*c).r[0].wrapping_add(0x8u32);
                (*c).r[1] = (*c).r[1].wrapping_add(0x4u32);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                (*c).r[3] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                blk = 4;
            }
            4 => {
                (*c).r[1] = 0x85u32;
                (*c).r[1] = ((*c).r[1] << 2);
                (*c).r[2] = ldr32(c, (*c).r[5].wrapping_add((*c).r[1]));
                (*c).r[1] = ((*c).r[3] << 1);
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[1]);
                {
                    let a = (*c).r[2];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    blk = 5;
                    continue;
                }
                (*c).r[0] = 0x1u32;
                blk = 6;
                continue;
                blk = 5;
            }
            5 => {
                (*c).r[0] = 0x0u32;
                blk = 6;
            }
            6 => {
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
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = 0x1u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB87Du32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x2u32;
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                blk = 10;
                continue;
                blk = 7;
            }
            7 => {
                (*c).r[0] = 0x9u32;
                (*c).r[0] = ((*c).r[0] << 6);
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let a = (*c).r[0];
                    let b = 0x1u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 10;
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
                (*c).r[1] = 0x0206CA72u32;
                (*c).r[2] = ldrh(c, (*c).r[1]);
                (*c).r[1] = 0x1u32;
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
                (*c).r[1] = 0x2u32;
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a & b;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 8;
            }
            8 => {
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Eu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB8ADu32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB8B9u32) {
                    return;
                }
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                (*c).r[4] = 0x8u32;
                blk = 10;
                continue;
                blk = 9;
            }
            9 => {
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 10;
                    continue;
                }
                (*c).r[1] = 0x0u32;
                (*c).r[0] = 0x6Eu32;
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
                if !call_fn(c, 0x02056775u32, 0x020AB8D1u32) {
                    return;
                }
                (*c).r[0] = 0x63u32;
                {
                    let b = ((*c).r[0] << 2);
                    let cf = (((*c).r[0] >> 30) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).c = cf;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add((*c).r[0]));
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x0204C295u32, 0x020AB8DDu32) {
                    return;
                }
                (*c).r[0] = 0x1u32;
                st32(c, (*c).r[5].wrapping_add(0x4Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x020B2FB4u32;
                (*c).r[1] = 0x0u32;
                st32(c, (*c).r[0].wrapping_add(0x8u32) & !3u32, (*c).r[1]);
                (*c).r[4] = 0x8u32;
                blk = 10;
            }
            10 => {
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

pub(super) unsafe extern "C" fn fn_020ab8f4(c: *mut Cpu) {
    {
        let b0 = (*c).r[13];
        let a = b0.wrapping_sub(8) & !3u32;
        st32(c, a, (*c).r[3]);
        st32(c, a.wrapping_add(4), (*c).r[14]);
        (*c).r[13] = b0.wrapping_sub(8);
    }
    {
        let b = 0x3u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x020AB981u32, 0x020AB8FDu32) {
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
        let v = ld32(c, a.wrapping_add(4));
        (*c).r[13] = b0.wrapping_add(8);
        (*c).pc = arm_iw(v);
        return;
    }
}

pub(super) unsafe extern "C" fn fn_020ab900(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x4u32);
                (*c).r[4] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add(0x4Cu32));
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
                (*c).r[0] = 0x0u32;
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[0] = 0x1u32;
                blk = 2;
            }
            2 => {
                (*c).r[3] = 0x0u32;
                (*c).r[1] = 0x6u32;
                {
                    let b = 0x3u32;
                    let r = b;
                    (*c).r[2] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                if !call_fn(c, 0x020503E1u32, 0x020AB91Fu32) {
                    return;
                }
                (*c).r[1] = 0x8Fu32;
                {
                    let b = ((*c).r[1] << 2);
                    let cf = (((*c).r[1] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).c = cf;
                }
                st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
                {
                    let b = 0x9u32;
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

pub(super) unsafe extern "C" fn fn_020ab92c(c: *mut Cpu) {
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
    (*c).r[0] = 0x1u32;
    st32(c, (*c).r[13] & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0x8u32));
    (*c).r[3] = 0x020AD75Cu32;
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
    if !call_fn(c, 0x0204C3A9u32, 0x020AB945u32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[1] = ldr32(c, (*c).r[4].wrapping_add(0xCu32));
    {
        let a = (*c).r[0];
        let b = 0x58u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020A52E1u32, 0x020AB94Fu32) {
        return;
    }
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x58u32;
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
    if !call_fn(c, 0x020A55A9u32, 0x020AB959u32) {
        return;
    }
    (*c).r[0] = 0x6u32;
    (*c).r[1] = 0x0u32;
    (*c).r[0] = ((*c).r[0] << 6);
    st32(c, (*c).r[4].wrapping_add((*c).r[0]) & !3u32, (*c).r[1]);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    {
        let a = (*c).r[0];
        let b = 0x10u32;
        let r = a.wrapping_add(b);
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x0204C505u32, 0x020AB969u32) {
        return;
    }
    (*c).r[1] = 0x63u32;
    {
        let b = ((*c).r[1] << 2);
        let cf = (((*c).r[1] >> 30) & 1u32);
        let r = b;
        (*c).r[1] = r;
        (*c).c = cf;
    }
    st32(c, (*c).r[4].wrapping_add((*c).r[1]) & !3u32, (*c).r[0]);
    (*c).r[0] = ldr32(c, (*c).r[4].wrapping_add((*c).r[1]));
    {
        let b = 0x0u32;
        let r = b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    if !call_fn(c, 0x0204C295u32, 0x020AB977u32) {
        return;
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

pub(super) unsafe extern "C" fn fn_020ab980(c: *mut Cpu) {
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
                (*c).r[0] = 0x67u32;
                (*c).r[0] = ((*c).r[0] << 2);
                (*c).r[4] = (*c).r[1].wrapping_add(0x0u32);
                {
                    let a = (*c).r[5];
                    let b = (*c).r[0];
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
                if !call_fn(c, 0x02021F35u32, 0x020AB993u32) {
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
                    blk = 3;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[5].wrapping_add(0x54u32));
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
                (*c).r[1] = 0x1u32;
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[1] = 0x0u32;
                blk = 2;
            }
            2 => {
                (*c).r[3] = ((*c).r[1] << 4);
                (*c).r[1] = 0x020B2D04u32;
                (*c).r[2] = ((*c).r[4] << 2);
                (*c).r[1] = (*c).r[1].wrapping_add((*c).r[3]);
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[2].wrapping_add((*c).r[1]));
                {
                    let a = (*c).r[0];
                    let b = 0x34u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D589u32, 0x020AB9B5u32) {
                    return;
                }
                (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
                {
                    let a = (*c).r[0];
                    let b = 0x34u32;
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x0204D60Du32, 0x020AB9BDu32) {
                    return;
                }
                (*c).r[1] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = 0x7Du32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                if !call_fn(c, 0x020AB9E5u32, 0x020AB9C9u32) {
                    return;
                }
                (*c).r[0] = 0x79u32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                if !call_fn(c, 0x0204D785u32, 0x020AB9D3u32) {
                    return;
                }
                (*c).r[0] = 0x79u32;
                (*c).r[0] = ((*c).r[0] << 2);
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
                if !call_fn(c, 0x0204D989u32, 0x020AB9DDu32) {
                    return;
                }
                blk = 3;
            }
            3 => {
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

pub(super) unsafe extern "C" fn fn_020ab9e4(c: *mut Cpu) {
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
                    let a = (*c).r[1];
                    let b = 0x0u32;
                    let r = a.wrapping_add(b);
                    (*c).r[3] = r;
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 31);
                {
                    let b = ((*c).r[1] >> 31);
                    let cf = (((*c).r[1] >> 30) & 1u32);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ld8(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 24);
                {
                    let b = ((*c).r[1] >> 25);
                    let cf = (((*c).r[1] >> 24) & 1u32);
                    let r = b;
                    (*c).r[2] = r;
                    (*c).c = cf;
                }
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[2] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                blk = 2;
            }
            2 => {
                {
                    let b = 0x0u32;
                    let r = b;
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                }
                if !call_fn(c, 0x020ABA05u32, 0x020ABA01u32) {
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

pub(super) unsafe extern "C" fn fn_020aba04(c: *mut Cpu) {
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
    (*c).r[4] = (*c).r[3].wrapping_add(0x0u32);
    (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
    (*c).r[0] = (*c).r[4].wrapping_add(0x0u32);
    (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
    {
        let a = (*c).r[2];
        let b = 0x0u32;
        let r = a.wrapping_add(b);
        (*c).r[7] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
        (*c).c = u32::from(r < a);
        (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
    }
    if !call_fn(c, 0x020168B4u32, 0x020ABA17u32) {
        return;
    }
    (*c).r[0] = ((*c).r[0] << 1);
    (*c).r[0] = (*c).r[4].wrapping_add((*c).r[0]);
    st32(c, (*c).r[13] & !3u32, (*c).r[0]);
    (*c).r[0] = (*c).r[13].wrapping_add(0x8u32);
    (*c).r[0] = ld8(c, (*c).r[0]);
    (*c).r[1] = (*c).r[13].wrapping_add(0x4u32);
    (*c).r[2] = (*c).r[7].wrapping_add(0x0u32);
    st8(c, (*c).r[1], (*c).r[0]);
    (*c).r[0] = (*c).r[5].wrapping_add(0x0u32);
    (*c).r[1] = (*c).r[6].wrapping_add(0x0u32);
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
    if !call_fn(c, 0x020ABA35u32, 0x020ABA31u32) {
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

pub(super) unsafe extern "C" fn fn_020aba34(c: *mut Cpu) {
    let mut blk: u32 = 0;
    loop {
        match blk {
            0 => {
                {
                    let b0 = (*c).r[13];
                    let a = b0.wrapping_sub(16) & !3u32;
                    st32(c, a, (*c).r[0]);
                    st32(c, a.wrapping_add(4), (*c).r[1]);
                    st32(c, a.wrapping_add(8), (*c).r[2]);
                    st32(c, a.wrapping_add(12), (*c).r[3]);
                    (*c).r[13] = b0.wrapping_sub(16);
                }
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0x38u32);
                (*c).r[5] = (*c).r[0].wrapping_add(0x0u32);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                (*c).r[6] = (*c).r[1].wrapping_add(0x0u32);
                st32(c, (*c).r[13].wrapping_add(0x60u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[5]);
                st32(c, (*c).r[13] & !3u32, (*c).r[3]);
                (*c).r[0] = ((*c).r[0] << 31);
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
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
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
                (*c).r[0] = ld8(c, (*c).r[5]);
                (*c).r[7] = (*c).r[5].wrapping_add(0x2u32);
                (*c).r[0] = ((*c).r[0] << 24);
                (*c).r[4] = ((*c).r[0] >> 25);
                (*c).r[0] = 0x5u32;
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                blk = 4;
                continue;
                blk = 3;
            }
            3 => {
                (*c).r[0] = ldr32(c, (*c).r[5]);
                (*c).r[7] = ldr32(c, (*c).r[5].wrapping_add(0x8u32));
                (*c).r[0] = ((*c).r[0] >> 1);
                (*c).r[4] = ldr32(c, (*c).r[5].wrapping_add(0x4u32));
                st32(c, (*c).r[13].wrapping_add(0x24u32) & !3u32, (*c).r[0]);
                blk = 4;
            }
            4 => {
                {
                    let a = (*c).r[6];
                    let b = (*c).r[4];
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
                (*c).r[0] = 0x020B2ED8u32;
                if !call_fn(c, 0x02013D54u32, 0x020ABA7Fu32) {
                    return;
                }
                if !call_fn(c, 0x020112ACu32, 0x020ABA83u32) {
                    return;
                }
                blk = 5;
            }
            5 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x58u32));
                (*c).r[1] = (*c).r[4].wrapping_sub((*c).r[6]);
                st32(c, (*c).r[13].wrapping_add(0x28u32) & !3u32, (*c).r[1]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 {
                    blk = 6;
                    continue;
                }
                (*c).r[0] = (*c).r[13].wrapping_add(0x28u32);
                blk = 7;
                continue;
                blk = 6;
            }
            6 => {
                (*c).r[0] = (*c).r[13].wrapping_add(0x58u32);
                blk = 7;
            }
            7 => {
                (*c).r[0] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                st32(c, (*c).r[13].wrapping_add(0x20u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13]);
                (*c).r[1] = (*c).r[1].wrapping_sub((*c).r[0]);
                (*c).r[0] = ((*c).r[1] >> 31);
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                (*c).r[0] = (((*c).r[0] as i32) >> 1) as u32;
                st32(c, (*c).r[13].wrapping_add(0x1Cu32) & !3u32, (*c).r[0]);
                (*c).r[0] = 0x7FFFFFFEu32;
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 && (*c).z == 0 {
                    blk = 8;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[1] = (*c).r[4].wrapping_sub((*c).r[1]);
                st32(c, (*c).r[13].wrapping_add(0xCu32) & !3u32, (*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[1] = (*c).r[0].wrapping_sub((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                {
                    let a = (*c).r[0];
                    let b = (*c).r[1];
                    let r = a.wrapping_sub(b);
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 || (*c).z != 0 {
                    blk = 9;
                    continue;
                }
                blk = 8;
            }
            8 => {
                (*c).r[0] = 0x020B2EF4u32;
                if !call_fn(c, 0x02013D54u32, 0x020ABAC3u32) {
                    return;
                }
                if !call_fn(c, 0x020112ACu32, 0x020ABAC7u32) {
                    return;
                }
                blk = 9;
            }
            9 => {
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0xCu32));
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x18u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[0] = (*c).r[6].wrapping_add((*c).r[0]);
                (*c).r[0] = (*c).r[4].wrapping_sub((*c).r[0]);
                st32(c, (*c).r[13].wrapping_add(0x14u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x24u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    blk = 17;
                    continue;
                }
                (*c).r[4] = (*c).r[0].wrapping_add(0x7u32);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[1] = 0x7u32;
                (*c).r[4] = (*c).r[4] & !((*c).r[1]);
                (*c).r[2] = (*c).r[0].wrapping_add(0x1u32);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c != 0 {
                    blk = 11;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x0u32);
                blk = 10;
            }
            10 => {
                (*c).r[1] = ((*c).r[4] << 1);
                (*c).r[4] = (*c).r[1].wrapping_add(0x7u32);
                (*c).r[4] = (*c).r[4] & !((*c).r[0]);
                {
                    let a = (*c).r[4];
                    let b = (*c).r[2];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                    (*c).v = ((a ^ b) & (a ^ r)) >> 31;
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 10;
                    continue;
                }
                blk = 11;
            }
            11 => {
                {
                    let b = ((*c).r[4] << 1);
                    let cf = (((*c).r[4] >> 31) & 1u32);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = cf;
                }
                if !call_fn(c, 0x0202BFA5u32, 0x020ABAFFu32) {
                    return;
                }
                st32(c, (*c).r[13].wrapping_add(0x10u32) & !3u32, (*c).r[0]);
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
                    blk = 12;
                    continue;
                }
                (*c).r[0] = 0x020B2D38u32;
                if !call_fn(c, 0x02013D54u32, 0x020ABB0Bu32) {
                    return;
                }
                if !call_fn(c, 0x020112ACu32, 0x020ABB0Fu32) {
                    return;
                }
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
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[1] = (*c).r[7].wrapping_add(0x0u32);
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
                if !call_fn(c, 0x02014864u32, 0x020ABB1Du32) {
                    return;
                }
                blk = 13;
            }
            13 => {
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[3] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                (*c).r[2] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[3] = (*c).r[3].wrapping_sub((*c).r[2]);
                (*c).r[2] = ((*c).r[3] >> 31);
                (*c).r[2] = (*c).r[3].wrapping_add((*c).r[2]);
                (*c).r[2] = (((*c).r[2] as i32) >> 1) as u32;
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                (*c).r[6] = ((*c).r[6] << 1);
                {
                    let a = (*c).r[0];
                    let b = (*c).r[6];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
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
                st32(c, (*c).r[13].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                if !call_fn(c, 0x02011B38u32, 0x020ABB39u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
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
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[2] = (*c).r[7].wrapping_add((*c).r[6]);
                (*c).r[1] = ((*c).r[0] << 1);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x8u32));
                (*c).r[0] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[1] = ((*c).r[1] << 1);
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
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                if !call_fn(c, 0x02014864u32, 0x020ABB55u32) {
                    return;
                }
                blk = 14;
            }
            14 => {
                (*c).r[0] = 0x020B2CD8u32;
                (*c).r[2] = ldrh(c, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[1] = ((*c).r[0] << 1);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                st16(c, (*c).r[0].wrapping_add((*c).r[1]) & !1u32, (*c).r[2]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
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
                if !call_fn(c, 0x0202BFB5u32, 0x020ABB6Du32) {
                    return;
                }
                blk = 16;
                continue;
                blk = 15;
            }
            15 => {
                (*c).r[1] = ldr32(c, (*c).r[5]);
                (*c).r[0] = 0x1u32;
                (*c).r[1] = (*c).r[1] & !((*c).r[0]);
                (*c).r[0] = 0x1u32;
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 16;
            }
            16 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x10u32));
                st32(c, (*c).r[5].wrapping_add(0x8u32) & !3u32, (*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                (*c).r[1] = ldr32(c, (*c).r[5]);
                (*c).r[0] = 0x1u32;
                (*c).r[1] = (*c).r[1] & ((*c).r[0]);
                (*c).r[0] = ((*c).r[4] << 1);
                (*c).r[0] = (*c).r[0] | ((*c).r[1]);
                st32(c, (*c).r[5] & !3u32, (*c).r[0]);
                blk = 24;
                continue;
                blk = 17;
            }
            17 => {
                (*c).r[0] = 0x0u32;
                (*c).r[1] = (*c).r[13].wrapping_add(0x2Cu32);
                (*c).r[3] = (*c).r[0].wrapping_add(0x0u32);
                blk = 18;
            }
            18 => {
                (*c).r[0] = (*c).r[0].wrapping_add(0x1u32);
                {
                    let b0 = (*c).r[1];
                    let a = b0 & !3u32;
                    st32(c, a, (*c).r[3]);
                    (*c).r[1] = b0.wrapping_add(4);
                }
                {
                    let a = (*c).r[0];
                    let b = 0x3u32;
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c == 0 {
                    poll(c);
                    blk = 18;
                    continue;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 20;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[0] = ((*c).r[6] << 1);
                (*c).r[0] = (*c).r[7].wrapping_add((*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 1);
                (*c).r[1] = (*c).r[0].wrapping_add((*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                {
                    let a = (*c).r[1];
                    let b = (*c).r[0];
                    let r = a.wrapping_sub(b);
                    (*c).c = u32::from(a >= b);
                }
                if (*c).c != 0 {
                    blk = 20;
                    continue;
                }
                (*c).r[0] = ((*c).r[4] << 1);
                (*c).r[1] = (*c).r[7].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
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
                    blk = 20;
                    continue;
                }
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x60u32));
                (*c).r[0] = (*c).r[13].wrapping_add(0x2Cu32);
                if !call_fn(c, 0x020ABC55u32, 0x020ABBC9u32) {
                    return;
                }
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x2Cu32));
                (*c).r[1] = (*c).r[13].wrapping_add(0x2Cu32);
                (*c).r[0] = ((*c).r[0] << 31);
                {
                    let b = ((*c).r[0] >> 31);
                    let r = b;
                    (*c).r[0] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 19;
                    continue;
                }
                (*c).r[0] = (*c).r[1].wrapping_add(0x2u32);
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                blk = 20;
                continue;
                blk = 19;
            }
            19 => {
                (*c).r[0] = ldr32(c, (*c).r[1].wrapping_add(0x8u32));
                st32(c, (*c).r[13] & !3u32, (*c).r[0]);
                blk = 20;
            }
            20 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                {
                    let a = (*c).r[0];
                    let b = 0x0u32;
                    let r = a.wrapping_sub(b);
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z != 0 {
                    blk = 21;
                    continue;
                }
                (*c).r[0] = ((*c).r[6] << 1);
                (*c).r[1] = (*c).r[7].wrapping_add((*c).r[0]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x20u32));
                (*c).r[0] = ((*c).r[0] << 1);
                (*c).r[2] = ((*c).r[2] << 1);
                (*c).r[0] = (*c).r[1].wrapping_add((*c).r[0]);
                {
                    let a = (*c).r[1];
                    let b = (*c).r[2];
                    let r = a.wrapping_add(b);
                    (*c).r[1] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x14u32));
                if !call_fn(c, 0x02014874u32, 0x020ABBF9u32) {
                    return;
                }
                blk = 21;
            }
            21 => {
                (*c).r[0] = ((*c).r[6] << 1);
                (*c).r[1] = ldr32(c, (*c).r[13]);
                (*c).r[2] = ldr32(c, (*c).r[13].wrapping_add(0x1Cu32));
                {
                    let a = (*c).r[7];
                    let b = (*c).r[0];
                    let r = a.wrapping_add(b);
                    (*c).r[0] = r;
                    (*c).n = r >> 31;
                    (*c).z = u32::from(r == 0);
                    (*c).c = u32::from(r < a);
                    (*c).v = (!(a ^ b) & (a ^ r)) >> 31;
                }
                if !call_fn(c, 0x02014874u32, 0x020ABC05u32) {
                    return;
                }
                (*c).r[0] = 0x020B2CD8u32;
                (*c).r[1] = ldrh(c, (*c).r[0].wrapping_add(0x2u32));
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[0] = ((*c).r[0] << 1);
                st16(c, (*c).r[7].wrapping_add((*c).r[0]) & !1u32, (*c).r[1]);
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x4u32));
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
                    blk = 22;
                    continue;
                }
                (*c).r[0] = ld8(c, (*c).r[5]);
                (*c).r[1] = 0xFEu32;
                (*c).r[0] = (*c).r[0] & !((*c).r[1]);
                (*c).r[1] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                (*c).r[1] = ((*c).r[1] << 24);
                (*c).r[1] = ((*c).r[1] >> 24);
                (*c).r[1] = ((*c).r[1] << 25);
                {
                    let b = ((*c).r[1] >> 24);
                    let cf = (((*c).r[1] >> 23) & 1u32);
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
                st8(c, (*c).r[5], (*c).r[0]);
                blk = 23;
                continue;
                blk = 22;
            }
            22 => {
                (*c).r[0] = ldr32(c, (*c).r[13].wrapping_add(0x18u32));
                st32(c, (*c).r[5].wrapping_add(0x4u32) & !3u32, (*c).r[0]);
                blk = 23;
            }
            23 => {
                (*c).r[0] = (*c).r[13].wrapping_add(0x2Cu32);
                if !call_fn(c, 0x0204DAD1u32, 0x020ABC35u32) {
                    return;
                }
                blk = 24;
            }
            24 => {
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
                (*c).r[13] = (*c).r[13].wrapping_add(0x38u32);
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[4] = ld32(c, a.wrapping_add(4));
                    (*c).r[5] = ld32(c, a.wrapping_add(8));
                    (*c).r[6] = ld32(c, a.wrapping_add(12));
                    (*c).r[7] = ld32(c, a.wrapping_add(16));
                    (*c).r[13] = b0.wrapping_add(20);
                }
                {
                    let b0 = (*c).r[13];
                    let a = b0 & !3u32;
                    (*c).r[3] = ld32(c, a);
                    (*c).r[13] = b0.wrapping_add(4);
                }
                (*c).r[13] = (*c).r[13].wrapping_add(0x10u32);
                (*c).pc = arm_iw((*c).r[3]);
                return;
            }
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020abc54(c: *mut Cpu) {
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
                (*c).r[13] = (*c).r[13].wrapping_sub(0xCu32);
                (*c).r[3] = (*c).r[1].wrapping_add(0x0u32);
                (*c).r[1] = ldr32(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 31);
                {
                    let b = ((*c).r[1] >> 31);
                    let r = b;
                    (*c).r[1] = r;
                    (*c).z = u32::from(r == 0);
                }
                if (*c).z == 0 {
                    blk = 1;
                    continue;
                }
                (*c).r[1] = ld8(c, (*c).r[0]);
                (*c).r[1] = ((*c).r[1] << 24);
                (*c).r[4] = ((*c).r[1] >> 25);
                blk = 2;
                continue;
                blk = 1;
            }
            1 => {
                (*c).r[4] = ldr32(c, (*c).r[0].wrapping_add(0x4u32));
                blk = 2;
            }
            2 => {
                st32(c, (*c).r[13] & !3u32, (*c).r[2]);
                (*c).r[1] = (*c).r[13].wrapping_add(0x8u32);
                (*c).r[1] = ld8(c, (*c).r[1]);
                (*c).r[2] = (*c).r[13].wrapping_add(0x4u32);
                st8(c, (*c).r[2], (*c).r[1]);
                (*c).r[1] = 0x0u32;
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
                if !call_fn(c, 0x020ABA35u32, 0x020ABC7Fu32) {
                    return;
                }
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
            _ => unreachable!(),
        }
    }
}

pub(super) unsafe extern "C" fn fn_020abc84(c: *mut Cpu) {
    {
        let b = 0x76u32;
        let r = b;
        (*c).r[0] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020abc88(c: *mut Cpu) {
    (*c).r[1] = 0x70u32;
    (*c).r[2] = 0x020AD778u32;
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
    (*c).pc = arm_iw((*c).r[14]);
    return;
}

pub(super) unsafe extern "C" fn fn_020b0b18(c: *mut Cpu) {
    (*c).r[1] = 0xBu32;
    (*c).r[0] = 0x020B19D0u32;
    {
        let b = (*c).r[1];
        let r = !b;
        (*c).r[1] = r;
        (*c).n = r >> 31;
        (*c).z = u32::from(r == 0);
    }
    st16(c, (*c).r[0].wrapping_add(0x24u32) & !1u32, (*c).r[1]);
    (*c).pc = arm_iw((*c).r[14]);
    return;
}
