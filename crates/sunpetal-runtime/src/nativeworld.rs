//! Native map visibility, culling, drawing, stage animation, and map-zone helpers (K-231, step Э6,
//! `docs/NATIVE-WORLD.md`). Behind `SUNPETAL_NATIVE_WORLD=1` (also included under the `SUNPETAL_NATIVE=1`
//! umbrella; a comma-separated key list selects a subset for bisection).
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};
use std::sync::OnceLock;

const MAP_ZONE_CUR: u32 = 0x0209_94AC + 0x1F; // i8 current map zone category
const SINCOS_TABLE: u32 = 0x0205_B1B8; // FX_SinCosTable_ (i16 sin, i16 cos pairs)
const PAD_STATE: u32 = 0x0206_B344; // +4: u16 held key mask
const PAD_TRIG: u32 = 0x0206_CA72; // u16 newly pressed key mask
const TOUCH_WALK: u32 = 0x0207_862C; // +0x5C touch ui, +0x64 tap, +0x6C mode, +0x70 dx, +0x74 dy
const RUN_FLAGS: u32 = 0x0209_C9B4; // +0x68 bit 0x1000: fast run unlocked
const WALK_LOCK: u32 = 0x0206_B478; // != 0 zeroes hero velocity
const STORY_TRIG_TABLE: u32 = 0x0206_271C; // 4 x 16 bytes: (ev_id, ch, map_id, trig_id)
const HINT_TRIG_TABLE: u32 = 0x0206_2994; // 31 x 0x28 bytes: trigger hint descriptors
const FMT_STORY_DIR: u32 = 0x0206_3494;
const FMT_DOOR_ALT: u32 = 0x0206_34A8;
const ARG_DOOR_ALT: u32 = 0x0206_34C0;
const FMT_DOOR_DEF: u32 = 0x0206_34CC;
const ARG_DOOR_DEF: u32 = 0x0206_34E0;
const FMT_MAP_PREFIX: u32 = 0x0206_342C; // "%s/A%02d/a%02d"
const ARG_MAP_DIR: u32 = 0x0206_343C; // "Model/Area"
const FMT_MAP_DSL_DEF: u32 = 0x0206_3448; // "%s.dsl.Z"
const FMT_MAP_DSL_VAR: u32 = 0x0206_3454; // "%s_%02d.dsl.Z"
const FMT_MAP_DSL_VAR0: u32 = 0x0206_3464; // "%s.dsl.Z"
const FMT_MAP_NSBMD: u32 = 0x0206_3470; // "%s_%02d.nsbmd.Z"
const FMT_MAP_NSBCA: u32 = 0x0206_3480; // "%s_00_%02d.nsbca"
const BUF_MD_PATHS: u32 = 0x0206_C484; // 0x80 bytes (2 x 0x40)
const BUF_CA_PATHS: u32 = 0x0206_C504; // 0x280 bytes (10 x 0x40)
const WATER_TABLE: u32 = 0x0206_2880; // 3 x 0x5C bytes
const WATER_POST_TABLE: u32 = 0x0206_27C8; // 2 x 0x5C bytes

const CHECK_MAP: u32 = 0x0202_5D89;
const SPHERES_HIT: u32 = 0x0201_DB89;
const DSL_FLOOR_Y: u32 = 0x0201_DEFD;
const DSL_RAY_CELL: u32 = 0x0201_E045;
const DSL_RAY_CAST: u32 = 0x0201_E101;
const DSL_SEG_TRI: u32 = 0x0201_E381;
const DSL_SPH_SEG: u32 = 0x0201_E455;
const DSL_SPH_TRI: u32 = 0x0201_E595;
const DSL_SPH_CELL: u32 = 0x0201_E6AD;
const DSL_SPH_CAST: u32 = 0x0201_E7A5;
const VEC3_DOT_SAFE: u32 = 0x0201_FE79;
const VEC3_IS_ZERO: u32 = 0x0201_FED5;
const MAT22_MUL: u32 = 0x0201_FEF1;
const WRAP_ANGLE16: u32 = 0x0202_0245;
const HERO_WALK: u32 = 0x0202_9A55;
const CROSS2D: u32 = 0x0202_A075;
const SEG_INTERSECT: u32 = 0x0202_A0D5;
const AABB_FROM_8: u32 = 0x0202_A149;
const POINT_IN_AABB: u32 = 0x0202_A1AD;
const FRUSTUM_HITS: u32 = 0x0202_A1E1;
const MAP_UNLOAD: u32 = 0x0202_A355;
const MAP_COLLIDE_WRAP: u32 = 0x0202_A3E1;
const MAP_DRAW: u32 = 0x0202_A3F9;
const BUILD_BOXES: u32 = 0x0202_A565;
const MAP_CULL: u32 = 0x0202_A649;
const MAP_LOAD: u32 = 0x0202_A6C1;
const MAP_LOAD_FILES: u32 = 0x0202_A8A1;
const MAP_TRIGGER: u32 = 0x0202_A9D9;
const MAP_BUILD: u32 = 0x0202_ABFD;
const MAP_STAGE_ANIM: u32 = 0x0202_AEDD;
const MAP_COLLIDE: u32 = 0x0202_AFBD;
const MAP_WATER_POST: u32 = 0x0202_B4D5;

// ARM / Thumb helpers kept on the ARM side (NitroSDK / G3D / water / soft-float)
const FX_DIV: u32 = 0x0200_293C; // ARM FX_Div (updates HW divider registers)
const VEC_DOT: u32 = 0x0200_2B7C; // ARM VEC_DotProduct (native under NATIVE_MATH)
const VEC_MAG: u32 = 0x0200_2C3C; // ARM VEC_Mag (updates HW sqrt registers)
const VEC_NORM: u32 = 0x0200_2C9C; // ARM VEC_Normalize (updates HW sqrt registers)
const VEC_MULT_ADD: u32 = 0x0200_2EE0; // ARM VEC_MultAdd(scale, v1, v2, out)
const FX_ATAN2: u32 = 0x0200_3014; // ARM FX_Atan2
const MEM_FILL8: u32 = 0x0200_9568; // ARM MI_CpuFill8(dst, val, len)
const MEM_COPY: u32 = 0x0200_9624; // ARM MI_CpuCopy8(src, dst, len)
const SPRINTF: u32 = 0x0201_3EFC; // ARM sprintf
const AEABI_FDIV: u32 = 0x0201_87FC; // ARM soft-float division
const AEABI_F2IZ: u32 = 0x0201_8BB4; // ARM soft-float f32 -> i32
const AEABI_I2F: u32 = 0x0201_8BE8; // ARM soft-float i32 -> f32
const DSL_LOAD: u32 = 0x0201_DDBD; // Thumb .dsl.Z loader
const DSL_TRI_Y: u32 = 0x0201_DDD5; // Thumb triangle XZ containment + Y solve
const MODEL_FREE: u32 = 0x0201_E9B1; // Thumb G3D model slot unload
const MODEL_INIT: u32 = 0x0201_EA69; // Thumb G3D model + anims slot init
const MODEL_ANIM_FREE: u32 = 0x0201_EDA5; // Thumb G3D anims slot unload
const VEC_SUB: u32 = 0x0201_FDC5; // Thumb VEC_Subtract wrapper
const VEC_ADD: u32 = 0x0201_FDD9; // Thumb VEC_Add wrapper
const VEC_SCALE: u32 = 0x0201_FE05; // Thumb VEC_Scale wrapper
const VEC_CROSS: u32 = 0x0201_FE8D; // Thumb VEC_CrossProduct wrapper
const ANIM_SET: u32 = 0x0201_EF65; // Thumb G3D clip set (native under NATIVE_CHARS)
const ANIM_TICK: u32 = 0x0201_F1A1; // Thumb G3D clip tick (native under NATIVE_CHARS)
const MODEL_DRAW: u32 = 0x0201_F229; // Thumb G3D model draw
const MODEL_FILE_LOAD: u32 = 0x0201_F445; // Thumb .nsbmd.Z loader
const DSL_FREE: u32 = 0x0201_F8A1; // Thumb .dsl buffer free
const G3D_BEGIN: u32 = 0x0201_F8ED; // Thumb G3D map pass begin
const FILE_EXISTS: u32 = 0x0201_F93D; // Thumb ROM file existence check
const GET_EVENT: u32 = 0x0202_49CD; // Thumb event record lookup by id
const GET_CHAPTER: u32 = 0x0202_4A0D; // Thumb current chapter getter
const BUILD_EV_PATH: u32 = 0x0202_5EB1; // Thumb build event script paths
const SET_MOTION: u32 = 0x0202_8BC1; // Thumb char set motion (native under NATIVE_CHARS)
const G3D_RESET1: u32 = 0x0203_5B84; // ARM G3D state reset 1
const G3D_RESET2: u32 = 0x0203_8D94; // ARM G3D state reset 2
const START_SCRIPT: u32 = 0x0203_F025; // Thumb script loader/starter
const SCRIPT_ACTIVE: u32 = 0x0204_6915; // Thumb returns 0 when script is idle
const WATER_INIT: u32 = 0x0205_3521; // Thumb water/env init
const WATER_RESET: u32 = 0x0205_3541; // Thumb water/env reset
const WATER_BIND: u32 = 0x0205_355D; // Thumb water/env bind to MDL0
const WATER_FLAG2: u32 = 0x0205_35C9; // Thumb water/env flag 2
const WATER_FLAG1: u32 = 0x0205_35ED; // Thumb water/env flag 1
const WATER_PRE: u32 = 0x0205_3601; // Thumb water/env draw prep
const HINT_DRAW: u32 = 0x0205_41D1; // Thumb trigger hint draw
const HINT_HIDE: u32 = 0x0205_4349; // Thumb trigger hint hide/reset
const HINT_SHOW: u32 = 0x0205_4359; // Thumb trigger hint show
const HINT_VISIBLE: u32 = 0x0205_461D; // Thumb trigger hint visibility check
const TOUCH_CLOSE: u32 = 0x020A_0789; // Thumb close touch overlay before door script

const SLOT_STRIDE: u32 = 0x794;
const CHAR_STRIDE: u32 = 0x1E80;
const AABB_NEG_INF: i32 = 0xE796_1000_u32 as i32; // -99999 << 12
const AABB_POS_INF: i32 = 0x1869_F000; // +99999 << 12

#[inline]
fn fx_mul(a: i32, b: i32) -> i32 {
    (((a as i64).wrapping_mul(b as i64).wrapping_add(0x800)) >> 12) as i32
}

#[inline]
unsafe fn ret(c: *mut Cpu, lr: u32) {
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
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

/// Zone/lighting category of `map_id` (`0x02025D88`), compared with `[0x020994AC + 0x1F]` by `CHANGEMAP*`.
pub fn map_zone(map_id: i32) -> i32 {
    let mut z = 0;
    if matches!(map_id, 8 | 0x46 | 0x58 | 0x4E..=0x50 | 0x13..=0x3B) {
        z = 0;
    }
    if matches!(map_id, 0x43 | 0x53 | 3..=7 | 9..=0xC) {
        z = 1;
    }
    if matches!(map_id, 0x10 | 0x3C | 0x52 | 0x3E..=0x42 | 0x47..=0x49) {
        z = 2;
    }
    if matches!(map_id, 1 | 2 | 0xD | 0xE | 0x12 | 0x4D | 0x5B) {
        z = 3;
    }
    if matches!(map_id, 0x3D | 0x44 | 0x45 | 0x4A | 0x4B | 0x59 | 0x5A | 0x54..=0x57) {
        z = 4;
    }
    if map_id == 0xF {
        z = 5;
    }
    z
}

/// `0x02025D88(map_id) -> 0|1`: returns 1 if `map_id` belongs to a different zone category than current.
unsafe extern "C" fn check_map(c: *mut Cpu) {
    let lr = (*c).r[14];
    let z = map_zone((*c).r[0] as i32);
    let cur = mem_read8(c, MAP_ZONE_CUR) as i8 as i32;
    (*c).r[0] = u32::from(z != cur);
    ret(c, lr);
}

/// `0x0201FEF0(v2, mat22, out2)`: 2D fixed-point vector × 2×2 matrix.
pub fn mat22_mul_vec2(v: [i32; 2], m: [i32; 4]) -> [i32; 2] {
    [fx_mul(m[0], v[0]).wrapping_add(fx_mul(m[2], v[1])), fx_mul(m[1], v[0]).wrapping_add(fx_mul(m[3], v[1]))]
}

unsafe extern "C" fn mat22_mul_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let vp = (*c).r[0];
    let mp = (*c).r[1];
    let out = (*c).r[2];
    let v = [mem_read32(c, vp) as i32, mem_read32(c, vp + 4) as i32];
    let m = [mem_read32(c, mp) as i32, mem_read32(c, mp + 4) as i32, mem_read32(c, mp + 8) as i32, mem_read32(c, mp + 12) as i32];
    let r = mat22_mul_vec2(v, m);
    mem_write32(c, out, r[0] as u32);
    mem_write32(c, out + 4, r[1] as u32);
    crate::nativechar::spend(c, 4);
    ret(c, lr);
}

/// `0x0202A074(a, b, p)`: 2D cross product `((a - p) >> 3) × ((b - p) >> 3)` in fx32.
pub fn cross2d(a: [i32; 2], b: [i32; 2], p: [i32; 2]) -> i32 {
    let p1 = fx_mul(a[0].wrapping_sub(p[0]) >> 3, b[1].wrapping_sub(p[1]) >> 3);
    let p2 = fx_mul(a[1].wrapping_sub(p[1]) >> 3, b[0].wrapping_sub(p[0]) >> 3);
    p1.wrapping_sub(p2)
}

unsafe extern "C" fn cross2d_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let (ap, bp, pp) = ((*c).r[0], (*c).r[1], (*c).r[2]);
    let a = [mem_read32(c, ap) as i32, mem_read32(c, ap + 4) as i32];
    let b = [mem_read32(c, bp) as i32, mem_read32(c, bp + 4) as i32];
    let p = [mem_read32(c, pp) as i32, mem_read32(c, pp + 4) as i32];
    (*c).r[0] = cross2d(a, b, p) as u32;
    crate::nativechar::spend(c, 2);
    ret(c, lr);
}

/// `0x0202A0D4(a, b, p, q)`: strict 2D segment intersection test; returns `(intersects, arm_polls)`.
pub fn seg_intersect2d(a: [i32; 2], b: [i32; 2], p: [i32; 2], q: [i32; 2]) -> (bool, u32) {
    let c1 = cross2d(a, b, q);
    let c2 = cross2d(a, b, p);
    if fx_mul(c1 >> 3, c2 >> 3) >= 0 {
        return (false, 7);
    }
    let c3 = cross2d(p, q, a);
    let c4 = c3.wrapping_add(c2).wrapping_sub(c1);
    if fx_mul(c3 >> 3, c4 >> 3) >= 0 {
        return (false, 11);
    }
    (true, 11)
}

unsafe extern "C" fn seg_intersect_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let (ap, bp, pp, qp) = ((*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]);
    let a = [mem_read32(c, ap) as i32, mem_read32(c, ap + 4) as i32];
    let b = [mem_read32(c, bp) as i32, mem_read32(c, bp + 4) as i32];
    let p = [mem_read32(c, pp) as i32, mem_read32(c, pp + 4) as i32];
    let q = [mem_read32(c, qp) as i32, mem_read32(c, qp + 4) as i32];
    let (hit, polls) = seg_intersect2d(a, b, p, q);
    crate::nativechar::spend(c, polls);
    (*c).r[0] = u32::from(hit);
    ret(c, lr);
}

/// `0x0202A148(verts8, out_aabb)`: builds `[max_x, max_y, max_z, min_x, min_y, min_z]` from 8 vertices.
pub fn aabb_from_8(verts: &[[i32; 3]; 8]) -> [i32; 6] {
    let mut b = [AABB_NEG_INF, AABB_NEG_INF, AABB_NEG_INF, AABB_POS_INF, AABB_POS_INF, AABB_POS_INF];
    for v in verts {
        for axis in 0..3 {
            if b[axis] < v[axis] {
                b[axis] = v[axis];
            }
        }
        for axis in 0..3 {
            if b[3 + axis] > v[axis] {
                b[3 + axis] = v[axis];
            }
        }
    }
    b
}

unsafe extern "C" fn aabb_from_8_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let vp = (*c).r[0];
    let out = (*c).r[1];
    let mut verts = [[0i32; 3]; 8];
    for (i, v) in verts.iter_mut().enumerate() {
        let base = vp + (i as u32) * 12;
        v[0] = mem_read32(c, base) as i32;
        v[1] = mem_read32(c, base + 4) as i32;
        v[2] = mem_read32(c, base + 8) as i32;
    }
    let b = aabb_from_8(&verts);
    for (i, &val) in b.iter().enumerate() {
        mem_write32(c, out + (i as u32) * 4, val as u32);
    }
    crate::nativechar::spend(c, 7);
    ret(c, lr);
}

/// `0x0202A1AC(aabb, point)`: inclusive check `min <= pt <= max` on all three axes.
pub fn point_in_aabb(aabb: [i32; 6], pt: [i32; 3]) -> bool {
    aabb[3] <= pt[0] && pt[0] <= aabb[0] && aabb[4] <= pt[1] && pt[1] <= aabb[1] && aabb[5] <= pt[2] && pt[2] <= aabb[2]
}

unsafe fn point_in_aabb_mem(c: *mut Cpu, aabb_ptr: u32, pt_ptr: u32) -> bool {
    let aabb = [
        mem_read32(c, aabb_ptr) as i32,
        mem_read32(c, aabb_ptr + 4) as i32,
        mem_read32(c, aabb_ptr + 8) as i32,
        mem_read32(c, aabb_ptr + 12) as i32,
        mem_read32(c, aabb_ptr + 16) as i32,
        mem_read32(c, aabb_ptr + 20) as i32,
    ];
    let pt = [mem_read32(c, pt_ptr) as i32, mem_read32(c, pt_ptr + 4) as i32, mem_read32(c, pt_ptr + 8) as i32];
    point_in_aabb(aabb, pt)
}

unsafe extern "C" fn point_in_aabb_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let hit = point_in_aabb_mem(c, (*c).r[0], (*c).r[1]);
    (*c).r[0] = u32::from(hit);
    ret(c, lr);
}

/// `0x0202A1E0(cam, box8)`: tests XZ intersection between the camera's 2D view triangle and the slot's 4 base corners.
unsafe extern "C" fn frustum_hits_box(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (cam, box8) = ((*c).r[0], (*c).r[1]);
    (*c).r[13] = sp0.wrapping_sub(0x78);

    let div = call(c, FX_DIV, 0x0202_A1F9, [mem_read32(c, cam), mem_read32(c, cam + 4), 0, 0]) as i32;
    let far = 0x1E << 12;
    let half_w = fx_mul(div, far);
    crate::nativechar::spend(c, 1); // mul64

    let yaw_idx = ((mem_read16(c, cam + 0x6E) as i32) >> 4) as u32;
    let sin = mem_read16(c, SINCOS_TABLE + yaw_idx * 4) as i16 as i32;
    let cos = mem_read16(c, SINCOS_TABLE + yaw_idx * 4 + 2) as i16 as i32;
    let m = [cos, sin, sin.wrapping_neg(), cos];
    crate::nativechar::spend(c, 1); // bl 0x02000DC4 (MTX_Rot22_)

    let left = mat22_mul_vec2([half_w, far], m);
    let right = mat22_mul_vec2([half_w.wrapping_neg(), far], m);
    crate::nativechar::spend(c, 10); // 2 * (bl 0x0201FEF0 + 4 internal mul64)

    let eye = [mem_read32(c, cam + 0x14) as i32, mem_read32(c, cam + 0x1C) as i32];
    let tri = [eye, [left[0].wrapping_add(eye[0]), left[1].wrapping_add(eye[1])], [right[0].wrapping_add(eye[0]), right[1].wrapping_add(eye[1])]];
    let mut quad = [[0i32; 2]; 4];
    for (i, q) in quad.iter_mut().enumerate() {
        let base = box8 + (i as u32) * 12;
        q[0] = mem_read32(c, base) as i32;
        q[1] = mem_read32(c, base + 8) as i32;
    }
    crate::nativechar::spend(c, 3); // 3 back-edges of copy loop

    let mut found = 0u32;
    for t in 0..3 {
        let a = tri[t];
        let b = tri[(t + 2) % 3];
        for q in 0..4 {
            let p = quad[q];
            let r = quad[(q + 3) % 4];
            let (hit, polls) = seg_intersect2d(a, b, p, r);
            crate::nativechar::spend(c, 1 + polls);
            if hit {
                found = 1;
                break;
            }
            if q + 1 < 4 {
                crate::nativechar::spend(c, 1);
            }
        }
        if found != 0 {
            break;
        }
        if t + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[0] = found;
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// Builds the 8 box corners in the exact order written by `0x0202A564`.
pub fn box_corners(min: [i32; 3], ext: [i32; 3], scale: i32) -> [[i32; 3]; 8] {
    let x0 = scale.wrapping_mul(min[0]);
    let y0 = scale.wrapping_mul(min[1]);
    let z0 = scale.wrapping_mul(min[2]);
    let x1 = x0.wrapping_add(scale.wrapping_mul(ext[0]));
    let y1 = y0.wrapping_add(scale.wrapping_mul(ext[1]));
    let z1 = z0.wrapping_add(scale.wrapping_mul(ext[2]));
    [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]]
}

/// `0x0202A564(map)`: populates 8 box corners (`+0xC..+0x6B`), visibility flag (`+8`), and AABB (`+0x6C..+0x83`) for each map slot.
unsafe extern "C" fn build_slot_boxes(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    (*c).r[13] = sp0.wrapping_sub(0x28);

    let mut count = mem_read32(c, map) as i32;
    let mut i = 0i32;
    while i < count {
        let slot = map + (i as u32) * SLOT_STRIDE;
        let mdl = mem_read32(c, slot + 0x124);
        if mdl != 0 {
            let raw_scale = mem_read32(c, mdl + 0x1C);
            let f = call(c, AEABI_I2F, 0x0202_A595, [raw_scale, 0, 0, 0]);
            let f = call(c, AEABI_FDIV, 0x0202_A59B, [f, 0x4580_0000, 0, 0]);
            let s = call(c, AEABI_F2IZ, 0x0202_A59F, [f, 0, 0, 0]) as i32;
            let min = [mem_read16(c, mdl + 0x2C) as i16 as i32, mem_read16(c, mdl + 0x2E) as i16 as i32, mem_read16(c, mdl + 0x30) as i16 as i32];
            let ext = [mem_read16(c, mdl + 0x32) as i16 as i32, mem_read16(c, mdl + 0x34) as i16 as i32, mem_read16(c, mdl + 0x36) as i16 as i32];
            let corners = box_corners(min, ext, s);
            for (k, v) in corners.iter().enumerate() {
                let base = slot + 0x0C + (k as u32) * 12;
                mem_write32(c, base, v[0] as u32);
                mem_write32(c, base + 4, v[1] as u32);
                mem_write32(c, base + 8, v[2] as u32);
            }
            mem_write32(c, slot + 8, 1);
            let aabb = aabb_from_8(&corners);
            for (k, &val) in aabb.iter().enumerate() {
                mem_write32(c, slot + 0x6C + (k as u32) * 4, val as u32);
            }
            crate::nativechar::spend(c, 8); // bl 0x0202A148 + 7 internal loop polls
        }
        i += 1;
        count = mem_read32(c, map) as i32;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// Body of `0x0202A648(map)`: visibility pass over map slots (compatible with `nativecam::with_cull_camera`).
unsafe fn map_cull_body(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    (*c).r[13] = sp0.wrapping_sub(0x18);

    let mut count = mem_read32(c, map) as i32;
    let mut i = 0i32;
    while i < count {
        mem_write32(c, map + (i as u32) * SLOT_STRIDE + 8, 1);
        count = mem_read32(c, map) as i32;
        i += 1;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    i = 0;
    while i < count {
        let slot = map + (i as u32) * SLOT_STRIDE;
        let cam = mem_read32(c, map + 0xF30);
        let in_box = point_in_aabb_mem(c, slot + 0x6C, cam + 0x14);
        crate::nativechar::spend(c, 1); // bl 0x0202A1AC
        if in_box {
            mem_write32(c, slot + 8, 1);
        } else {
            let cam2 = mem_read32(c, map + 0xF30);
            let hit = call(c, FRUSTUM_HITS, 0x0202_A69D, [cam2, slot + 0x0C, 0, 0]);
            if hit != 0 {
                mem_write32(c, slot + 8, 1);
            }
        }
        i += 1;
        count = mem_read32(c, map) as i32;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

unsafe extern "C" fn map_cull(c: *mut Cpu) {
    crate::nativecam::with_cull_camera(c, |c| map_cull_body(c));
}

#[inline]
unsafe fn anm_frame_count_fx(c: *mut Cpu, slot: u32) -> u32 {
    let anm = mem_read32(c, slot + 0x130);
    let hdr = mem_read32(c, anm + 8);
    mem_read16(c, hdr + 4) << 12
}

/// `0x0202A3F8(map)`: runs visibility, advances map slot animations, draws slots and trigger hint.
unsafe extern "C" fn map_draw(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    (*c).r[13] = sp0.wrapping_sub(0x18);

    if mem_read32(c, map + 0x4454) != 0 {
        call(c, WATER_PRE, 0x0202_A40B, [1, 0, 0, 0]);
    }
    call(c, MAP_CULL, 0x0202_A411, [map, 0, 0, 0]);
    call(c, G3D_BEGIN, 0x0202_A415, [0, 0, 0, 0]);
    call(c, G3D_RESET1, 0x0202_A419, [0, 0, 0, 0]);
    call(c, G3D_RESET2, 0x0202_A41D, [0, 0, 0, 0]);

    let mut count = mem_read32(c, map) as i32;
    let mut i = 0i32;
    while i < count {
        let slot = map + (i as u32) * SLOT_STRIDE;
        let ctrl = slot + 0x84;
        if mem_read32(c, slot + 0xCC) != 0 && mem_read32(c, slot + 8) != 0 {
            let mode = mem_read8(c, slot + 0x790);
            if mode != 0 {
                let flag = mem_read32(c, slot + 0x794);
                if flag == 1 {
                    if mode == 1 && mem_read32(c, slot + 0x798) > mem_read32(c, slot + 0xBC) {
                        let f = mem_read32(c, slot + 0xBC).wrapping_add(0x1000);
                        mem_write32(c, slot + 0xBC, f);
                    }
                    if mem_read8(c, slot + 0x790) == 2 && mem_read32(c, slot + 0x798) < mem_read32(c, slot + 0xBC) {
                        let f = mem_read32(c, slot + 0xBC).wrapping_sub(0x1000);
                        mem_write32(c, slot + 0xBC, f);
                    }
                }
                let flag2 = mem_read32(c, slot + 0x794);
                if flag2 == 2 {
                    if mem_read8(c, slot + 0x790) == 1 {
                        let limit = anm_frame_count_fx(c, slot).wrapping_sub(0x1000) as i32;
                        let cur = mem_read32(c, slot + 0xBC) as i32;
                        if cur < limit {
                            mem_write32(c, slot + 0xBC, cur.wrapping_add(0x1000) as u32);
                        }
                    }
                    if mem_read8(c, slot + 0x790) == 2 {
                        let cur = mem_read32(c, slot + 0xBC) as i32;
                        if cur > 0 {
                            mem_write32(c, slot + 0xBC, cur.wrapping_sub(0x1000) as u32);
                        }
                    }
                }
                if mem_read32(c, slot + 0x794) == 0 && mem_read8(c, slot + 0x790) == 1 {
                    let f = mem_read32(c, slot + 0xBC).wrapping_add(0x1000);
                    mem_write32(c, slot + 0xBC, f);
                }
                call(c, ANIM_TICK, 0x0202_A52D, [ctrl, 0, 0, 0]);
            }
            call(c, MODEL_DRAW, 0x0202_A533, [ctrl, 0, 0, 0]);
        }
        i += 1;
        count = mem_read32(c, map) as i32;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    call(c, G3D_RESET1, 0x0202_A547, [0, 0, 0, 0]);
    call(c, G3D_RESET2, 0x0202_A54B, [0, 0, 0, 0]);
    call(c, HINT_DRAW, 0x0202_A553, [map + 0xF38, 0, 0, 0]);

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0202AEDC(map, mode, flag, frame, [sp]=anim_slot)`: starts/sets a stage animation on slot 0.
unsafe extern "C" fn map_stage_anim(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    let mode = (*c).r[1] as u8;
    let flag = (*c).r[2];
    let frame = (*c).r[3];
    let anim_slot = mem_read32(c, sp0);
    (*c).r[13] = sp0.wrapping_sub(0x18);

    mem_write8(c, map + 0x790, mode as u32);
    mem_write32(c, map + 0x794, flag);
    call(c, ANIM_SET, 0x0202_AEFD, [map + 0x84, anim_slot, 1, 0]);

    let limit = if mode == 1 && flag == 2 { anm_frame_count_fx(c, map).wrapping_sub(1) } else { frame << 12 };
    mem_write32(c, map + 0x798, limit);

    let start_frame = if mode == 2 { anm_frame_count_fx(c, map) } else { 0 };
    mem_write32(c, map + 0xBC, start_frame);

    if flag == 3 {
        mem_write32(c, map + 0x794, 1);
        mem_write32(c, map + 0xBC, frame << 12);
        let end_fx = anm_frame_count_fx(c, map).wrapping_sub(1);
        mem_write32(c, map + 0x798, end_fx);
    }

    if mem_read8(c, map + 0x790) == 0 {
        call(c, ANIM_TICK, 0x0202_AF6F, [map + 0x84, 0, 0, 0]);
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02020244(angle)`: wraps an angle into `[0, 0x10000)` using the exact bit sequence of the ARM Thumb routine.
pub fn wrap_angle16(a: u32) -> u32 {
    let sign = a >> 31;
    let mut r = (a << 16).wrapping_sub(sign).rotate_right(16).wrapping_add(sign) as i32;
    if r >= 0x10000 {
        r = r.wrapping_sub(0x10000);
    }
    if r < 0 {
        r = r.wrapping_add(0x10000);
    }
    if r < 0 {
        r = r.wrapping_neg();
    }
    r as u32
}

/// Converts `FX_Atan2` output (fx12 radians) to u16 angle exactly like `0x02029B6A`/`0x02029CF2`.
pub fn atan2_to_u16(a: i32) -> u32 {
    let prod = (a as i64).wrapping_mul(0x0000_28BE_60DB_9391_i64);
    let hi = (prod >> 32) as u32;
    let cf = ((a as u32) >> 30) & 1;
    let r1 = hi.wrapping_add(0x800).wrapping_add(cf);
    (r1 << 4) >> 16
}

unsafe extern "C" fn wrap_angle16_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = wrap_angle16((*c).r[0]);
    ret(c, lr);
}

unsafe extern "C" fn vec3_is_zero_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = (*c).r[0];
    let zero = mem_read32(c, p) == 0 && mem_read32(c, p + 4) == 0 && mem_read32(c, p + 8) == 0;
    (*c).r[0] = u32::from(zero);
    ret(c, lr);
}

unsafe extern "C" fn vec3_dot_safe_hook(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (a, b) = ((*c).r[0], (*c).r[1]);
    if a == 0 || b == 0 {
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }
    (*c).r[13] = sp0.wrapping_sub(8);
    let d = call(c, VEC_DOT, 0x0201_FE8B, [a, b, 0, 0]);
    (*c).r[0] = d;
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0201DB88(p1, r1, p2, r2)`: 3D sphere-sphere overlap test with per-axis `FX_Div` early-out.
unsafe extern "C" fn spheres_hit_hook(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (p1, r1, p2, r2) = ((*c).r[0], (*c).r[1] as i32, (*c).r[2], (*c).r[3] as i32);
    (*c).r[13] = sp0.wrapping_sub(0x30);

    let r_sum = r1.wrapping_add(r2);
    let r_sum_sq = fx_mul(r_sum, r_sum);
    crate::nativechar::spend(c, 1); // blx 0x0201929C

    let diff = if p2 != 0 && p1 != 0 {
        crate::nativechar::spend(c, 2); // bl 0x0201FDC4 + blx 0x02002AE0
        [
            (mem_read32(c, p2) as i32).wrapping_sub(mem_read32(c, p1) as i32),
            (mem_read32(c, p2 + 4) as i32).wrapping_sub(mem_read32(c, p1 + 4) as i32),
            (mem_read32(c, p2 + 8) as i32).wrapping_sub(mem_read32(c, p1 + 8) as i32),
        ]
    } else {
        crate::nativechar::spend(c, 1);
        [0, 0, 0]
    };

    const DIV_RETS: [u32; 3] = [0x0201_DBC5, 0x0201_DBE1, 0x0201_DBFD];
    for axis in 0..3 {
        let mut d = diff[axis];
        if d < 0 {
            d = d.wrapping_neg();
        }
        let q = call(c, FX_DIV, DIV_RETS[axis], [d as u32, r_sum_sq as u32, 0, 0]) as i32;
        if q > (10 << 12) {
            (*c).r[0] = 0;
            (*c).r[13] = sp0;
            ret(c, lr);
            return;
        }
    }

    let d2 = fx_mul(diff[2], diff[2]);
    let d0 = fx_mul(diff[0], diff[0]);
    let d1 = fx_mul(diff[1], diff[1]);
    crate::nativechar::spend(c, 3); // 3 * blx 0x0201929C
    let dist_sq = d2.wrapping_add(d0.wrapping_add(d1));

    (*c).r[0] = u32::from(dist_sq <= r_sum_sq);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02029A54(hero, npc_count, npcs)`: DS hero movement, camera-relative heading, walk/run clips, and NPC/camera sphere blocks.
unsafe extern "C" fn hero_walk_tick(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (hero, npc_count, npcs) = ((*c).r[0], (*c).r[1] as i32, (*c).r[2]);
    let sp = sp0.wrapping_sub(0x78);
    (*c).r[13] = sp;

    mem_write32(c, hero + 0x1E84, 1);
    let saved_yaw = mem_read32(c, hero + 0x4C);
    let mut dir_angle = 0u32;
    let mut slow_walk = 0u32;
    let mut keep_dir = 0u32;
    let mut touch_active = 0u32;
    let mut moved_input = 0u32;
    let special_char_map = u32::from(mem_read32(c, hero + 0x5C) == 0x19 && mem_read32(c, hero + 0x0C) == 0x48);

    if mem_read32(c, hero + 0x8F4) == 0 {
        let cam = mem_read32(c, hero + 0x1E88);
        if mem_read32(c, cam + 0x9C) != 0 {
            let cur_idx = mem_read32(c, cam + 0xA0);
            if cur_idx != 0xFFFF_FFFF && cur_idx != mem_read32(c, hero + 0x1E8C) {
                keep_dir = 1;
            }
        }
    }

    if mem_read32(c, hero + 0x1E9C) == 0 {
        let touch_mode = mem_read32(c, TOUCH_WALK + 0x6C);
        if touch_mode == 0 {
            let keys = mem_read16(c, PAD_STATE + 4);
            let up = keys & 0x40 != 0;
            let down = keys & 0x80 != 0;
            let left = keys & 0x20 != 0;
            let right = keys & 0x10 != 0;
            if up && left {
                dir_angle = 0xFFFF_E000;
            } else if up && right {
                dir_angle = 0x2000;
            } else if up {
                dir_angle = 0;
            } else if down && left {
                dir_angle = 0xFFFF_A000;
            } else if down && right {
                dir_angle = 0x6000;
            } else if down {
                dir_angle = 0x8000;
            } else if left {
                dir_angle = 0xFFFF_C000;
            } else if right {
                dir_angle = 0x4000;
            } else {
                mem_write32(c, hero + 0x1E84, 0);
            }
            if mem_read32(c, hero + 0x1E94) != dir_angle && keep_dir != 0 {
                keep_dir = 0;
            }
            if mem_read32(c, hero + 0x1E84) == 0 {
                keep_dir = 0;
                mem_write32(c, hero + 0x1E94, 0xFFFF_FFFF);
            } else {
                mem_write32(c, hero + 0x1E94, dir_angle);
            }
        } else {
            if touch_mode == 1 {
                slow_walk = 1;
            }
            let tx = mem_read32(c, TOUCH_WALK + 0x70);
            let ty = 0u32.wrapping_sub(mem_read32(c, TOUCH_WALK + 0x74));
            let a = call(c, FX_ATAN2, 0x0202_9B6B, [tx, ty, 0, 0]) as i32;
            dir_angle = atan2_to_u16(a);
            crate::nativechar::spend(c, 1); // blx 0x0201929C
            touch_active = 1;
            mem_write32(c, hero + 0x1E84, 1);
            if mem_read32(c, hero + 0x1E90) != dir_angle && keep_dir != 0 {
                keep_dir = 0;
            }
            mem_write32(c, hero + 0x1E90, dir_angle);
        }

        if mem_read32(c, hero + 0x8F4) != 0 {
            keep_dir = 0;
            mem_write32(c, hero + 0x1E94, 0xFFFF_FFFF);
            mem_write32(c, hero + 0x1E90, 0xFFFF_FFFF);
        }
        if mem_read32(c, hero + 0x1E7C) != 0 && keep_dir != 0 {
            keep_dir = 0;
        }
        let step_cnt = if mem_read32(c, hero + 0x1E84) != 0 { mem_read32(c, hero + 0x1E80).wrapping_add(1) } else { 0 };
        mem_write32(c, hero + 0x1E80, step_cnt);

        let vel_zero = mem_read32(c, hero + 0x24) == 0 && mem_read32(c, hero + 0x28) == 0 && mem_read32(c, hero + 0x2C) == 0;
        crate::nativechar::spend(c, 1); // bl 0x0201FED4
        if vel_zero && mem_read32(c, hero + 0x1E7C) == 0 {
            keep_dir = 0;
        }

        if mem_read32(c, hero + 0x1E84) == 0 && mem_read32(c, hero + 0x8F4) == 0 {
            if mem_read32(c, hero + 0x160) != 0 {
                call(c, SET_MOTION, 0x0202_9DFF, [hero, 1, 0, 1]);
            }
            mem_write32(c, hero + 0x24, 0);
            mem_write32(c, hero + 0x2C, 0);
            mem_write32(c, hero + 0x28, 0);
        } else {
            let map_id = mem_read32(c, hero + 0x0C) as i32;
            if (0x1E..=0x20).contains(&map_id) || (0x25..=0x3B).contains(&map_id) || map_id == 0x58 {
                if mem_read32(c, hero + 0x5C) == 2 {
                    if touch_active == 0 && slow_walk != 0 {
                        slow_walk = 0;
                    }
                } else {
                    mem_write32(c, hero + 0x1E80, 0);
                    slow_walk = 1;
                }
            }

            let speed: i32;
            if mem_read32(c, hero + 0x8F4) == 0 {
                let keys = mem_read16(c, PAD_STATE + 4);
                if (keys & 2) != 0 || slow_walk != 0 {
                    if special_char_map != 0 {
                        call(c, SET_MOTION, 0x0202_9C5D, [hero, 1, 3, 1]);
                    } else {
                        call(c, SET_MOTION, 0x0202_9C6B, [hero, 1, 1, 1]);
                    }
                    speed = 0x112;
                    moved_input = 1;
                } else if (mem_read32(c, RUN_FLAGS + 0x68) & 0x1000) != 0 && ((keys & 0x200) != 0 || (keys & 0x100) != 0) {
                    if special_char_map != 0 {
                        call(c, SET_MOTION, 0x0202_9C9B, [hero, 1, 4, 1]);
                    } else {
                        call(c, SET_MOTION, 0x0202_9CA9, [hero, 0, 2, 1]);
                    }
                    speed = 0x666;
                    moved_input = 1;
                } else {
                    if special_char_map != 0 {
                        call(c, SET_MOTION, 0x0202_9CC3, [hero, 1, 4, 1]);
                    } else {
                        call(c, SET_MOTION, 0x0202_9CD1, [hero, 0, 2, 1]);
                    }
                    speed = 0x333;
                    moved_input = 1;
                }

                dir_angle = wrap_angle16(dir_angle);
                crate::nativechar::spend(c, 1); // bl 0x02020244
                let cam = mem_read32(c, hero + 0x1E88);
                let dx = mem_read32(c, cam + 0x20).wrapping_sub(mem_read32(c, cam + 0x14));
                let dz = mem_read32(c, cam + 0x28).wrapping_sub(mem_read32(c, cam + 0x1C));
                let cam_a = call(c, FX_ATAN2, 0x0202_9CF3, [dx, dz, 0, 0]) as i32;
                let cam_yaw = atan2_to_u16(cam_a);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
                let yaw = wrap_angle16(cam_yaw.wrapping_sub(dir_angle));
                crate::nativechar::spend(c, 1); // bl 0x02020244
                mem_write32(c, hero + 0x4C, yaw);
            } else {
                call(c, SET_MOTION, 0x0202_9D1B, [hero, 0, 2, 1]);
                speed = 0x333;
            }

            if mem_read32(c, hero + 0x8F4) == 0 && keep_dir != 0 {
                mem_write32(c, hero + 0x4C, saved_yaw);
            }
            if mem_read32(c, hero + 0x8F4) != 0 || keep_dir == 0 || moved_input != 0 {
                let idx1 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                let sin = mem_read16(c, SINCOS_TABLE + idx1 * 4) as i16 as i32;
                mem_write32(c, hero + 0x24, fx_mul(sin, speed) as u32);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
                let idx2 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                let cos = mem_read16(c, SINCOS_TABLE + idx2 * 4 + 2) as i16 as i32;
                mem_write32(c, hero + 0x2C, fx_mul(cos, speed) as u32);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
            }
            mem_write32(c, hero + 0x28, 0);
        }
    }

    // NPC and camera sphere blocking checks (`L_02029E06`)
    let hero_r = ((mem_read32(c, npcs + 0x44) as i32) >> 1) as u32;
    let next_ptr = sp + 0x54;
    let nx = mem_read32(c, hero + 0x18).wrapping_add(mem_read32(c, hero + 0x24));
    let ny = mem_read32(c, hero + 0x1C).wrapping_add(mem_read32(c, hero + 0x28));
    let nz = mem_read32(c, hero + 0x20).wrapping_add(mem_read32(c, hero + 0x2C));
    mem_write32(c, next_ptr, nx);
    mem_write32(c, next_ptr + 4, ny);
    mem_write32(c, next_ptr + 8, nz);

    if npc_count > 0 {
        for i in 0..npc_count {
            let npc = npcs.wrapping_add((i as u32).wrapping_mul(CHAR_STRIDE));
            let mut npc_r = (mem_read32(c, npc + 0x44) as i32) >> 1;
            let kind = mem_read32(c, npc + 0x5C);
            if kind == 0x33 || kind == 0x34 {
                npc_r = (((npc_r as i64) << 15).wrapping_add(0x800) >> 12) as i32;
            }
            if (0x3B..=0x3D).contains(&kind) {
                npc_r = fx_mul(npc_r, 0x3000);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
            }
            if mem_read32(c, npc + 0x54) != 0 && mem_read32(c, hero + 0x0C) == mem_read32(c, npc + 0x0C) {
                let hit = call(c, SPHERES_HIT, 0x0202_9E95, [next_ptr, hero_r, npc + 0x18, npc_r as u32]);
                if hit != 0 {
                    let idx1 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                    let sin = mem_read16(c, SINCOS_TABLE + idx1 * 4) as i16 as i32;
                    let idx2 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                    let cos = mem_read16(c, SINCOS_TABLE + idx2 * 4 + 2) as i16 as i32;
                    mem_write32(c, sp + 0x48, sin as u32);
                    mem_write32(c, sp + 0x4C, 0);
                    mem_write32(c, sp + 0x50, cos as u32);
                    mem_write32(c, sp + 0x3C, mem_read32(c, npc + 0x18).wrapping_sub(mem_read32(c, hero + 0x18)));
                    mem_write32(c, sp + 0x40, mem_read32(c, npc + 0x1C).wrapping_sub(mem_read32(c, hero + 0x1C)));
                    mem_write32(c, sp + 0x44, mem_read32(c, npc + 0x20).wrapping_sub(mem_read32(c, hero + 0x20)));
                    let dot = call(c, VEC3_DOT_SAFE, 0x0202_9F0F, [sp + 0x48, sp + 0x3C, 0, 0]) as i32;
                    if dot > 0 {
                        mem_write32(c, hero + 0x24, 0);
                        mem_write32(c, hero + 0x2C, 0);
                    }
                    break;
                }
            }
            if i + 1 < npc_count {
                crate::nativechar::spend(c, 1); // loop back-edge
            }
        }
    }

    if mem_read32(c, hero + 0x8F4) == 0 {
        let cam = mem_read32(c, hero + 0x1E88);
        let cam_data = mem_read32(c, cam + 0x9C);
        if cam_data != 0 {
            let cam_idx = mem_read32(c, cam + 0xA0);
            if cam_idx != 0xFFFF_FFFF {
                let rec_list = mem_read32(c, cam_data + 0x0C);
                let cam_mode = mem_read32(c, rec_list + cam_idx.wrapping_mul(0x44) + 0x24);
                if cam_mode == 0 || cam_mode == 2 {
                    let cx = mem_read32(c, cam + 0xEC);
                    let cz = mem_read32(c, cam + 0xF4);
                    mem_write32(c, sp + 0x30, cx);
                    mem_write32(c, sp + 0x34, ny);
                    mem_write32(c, sp + 0x38, cz);
                    let cam_r = if mem_read32(c, hero + 0x0C) == 0x52 { 0x666 } else { 0xA66 };
                    let hit = call(c, SPHERES_HIT, 0x0202_9F89, [next_ptr, hero_r, sp + 0x30, cam_r]);
                    if hit != 0 {
                        let idx1 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                        let sin = mem_read16(c, SINCOS_TABLE + idx1 * 4) as i16 as i32;
                        let idx2 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                        let cos = mem_read16(c, SINCOS_TABLE + idx2 * 4 + 2) as i16 as i32;
                        mem_write32(c, sp + 0x24, sin as u32);
                        mem_write32(c, sp + 0x28, 0);
                        mem_write32(c, sp + 0x2C, cos as u32);
                        mem_write32(c, sp + 0x18, cx.wrapping_sub(mem_read32(c, hero + 0x18)));
                        mem_write32(c, sp + 0x1C, ny.wrapping_sub(mem_read32(c, hero + 0x1C)));
                        mem_write32(c, sp + 0x20, cz.wrapping_sub(mem_read32(c, hero + 0x20)));
                        let dot = call(c, VEC3_DOT_SAFE, 0x0202_9FF7, [sp + 0x24, sp + 0x18, 0, 0]) as i32;
                        if dot > 0 {
                            mem_write32(c, hero + 0x24, 0);
                            mem_write32(c, hero + 0x2C, 0);
                        }
                    }
                }
                if mem_read32(c, WALK_LOCK) != 0 {
                    mem_write32(c, hero + 0x24, 0);
                    mem_write32(c, hero + 0x28, 0);
                    mem_write32(c, hero + 0x2C, 0);
                }
            }
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
    #[cfg(feature = "debug-tools")]
    crate::nativewalk::after_hero_tick(c);
}

// ---- Э6.4: .dsl collision mesh query library (0x0201DEFC..0x0201E9A8) ----

const F32_4096: u32 = 0x4580_0000; // 4096.0f32
const TRI_STRIDE: u32 = 0x38;

/// Converts fixed-point `val` to signed integer cell index via ARM soft-float `i2f(val) / 4096.0 -> i32`.
unsafe fn fx_to_grid_signed(c: *mut Cpu, val: u32, r_i2f: u32, r_fdiv: u32, r_f2iz: u32) -> i32 {
    let f = call(c, AEABI_I2F, r_i2f, [val, 0, 0, 0]);
    let q = call(c, AEABI_FDIV, r_fdiv, [f, F32_4096, 0, 0]);
    call(c, AEABI_F2IZ, r_f2iz, [q, 0, 0, 0]) as i32
}

/// Exact ARM `MATH_ABS(FX_Whole(val))` pattern used by `0x0201E100` and `0x0201E7A4`.
unsafe fn fx_to_grid_abs(c: *mut Cpu, val: u32, r1: [u32; 3], r_neg: [u32; 3], r_pos: [u32; 3]) -> i32 {
    let t = fx_to_grid_signed(c, val, r1[0], r1[1], r1[2]);
    if t < 0 {
        fx_to_grid_signed(c, val, r_neg[0], r_neg[1], r_neg[2]).wrapping_neg()
    } else {
        fx_to_grid_signed(c, val, r_pos[0], r_pos[1], r_pos[2])
    }
}

/// Exact ARM `MATH_ABS(VEC_Mag(v))` pattern (evaluates `VEC_Mag` twice, matching HW sqrt & polls).
unsafe fn vec_mag_abs(c: *mut Cpu, v: u32, r1: u32, r_neg: u32, r_pos: u32) -> i32 {
    let m = call(c, VEC_MAG, r1, [v, 0, 0, 0]) as i32;
    if m < 0 {
        (call(c, VEC_MAG, r_neg, [v, 0, 0, 0]) as i32).wrapping_neg()
    } else {
        call(c, VEC_MAG, r_pos, [v, 0, 0, 0]) as i32
    }
}

/// Plane-segment side rejection from `0x0201E380` (`num = dot(v0 - p0, n)`, `den = dot(p1 - p0, n)`).
pub fn dsl_seg_plane_reject(num: i32, den: i32) -> bool {
    (num < 0 && den > num) || den > 0 || (den == 0 && num != 0)
}

/// Floor distance filter from `0x0201DEFC` (`mode`: 0 = nearest, 1 = strictly below, 2 = strictly above).
pub fn dsl_floor_mode_dist(mode: i32, y: i32, py: i32, prev_dist: i32) -> Option<i32> {
    match mode {
        0 => {
            let d = y.wrapping_sub(py);
            Some(if d < 0 { d.wrapping_neg() } else { d })
        }
        1 => (py > y).then(|| py.wrapping_sub(y)),
        2 => (py < y).then(|| y.wrapping_sub(py)),
        _ => Some(prev_dist),
    }
}

/// `0x0201DEFC(grid, pos, out_y, mode) -> 0|1`: floor height query in the spatial grid cell of `pos`.
unsafe extern "C" fn dsl_floor_y_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let grid = (*c).r[0];
    let pos = (*c).r[1];
    let out_y = (*c).r[2];
    let mode = (*c).r[3] as i32;
    let sp0 = (*c).r[13];

    if out_y != 0 {
        mem_write32(c, out_y, 0);
    }
    if grid == 0 || pos == 0 {
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let sp = sp0.wrapping_sub(0x08);
    (*c).r[13] = sp;
    let sp_y = sp;

    let px = mem_read32(c, pos) as i32;
    let min_x = mem_read32(c, grid + 0x14) as i32;
    let cell_x = mem_read32(c, grid + 0x20);
    let gx_fx = call(c, FX_DIV, 0x0201_DF39, [px.wrapping_sub(min_x) as u32, cell_x, 0, 0]);

    let pz = mem_read32(c, pos + 8) as i32;
    let min_z = mem_read32(c, grid + 0x1C) as i32;
    let cell_z = mem_read32(c, grid + 0x28);
    let gz_fx = call(c, FX_DIV, 0x0201_DF4B, [pz.wrapping_sub(min_z) as u32, cell_z, 0, 0]);

    let gx = fx_to_grid_signed(c, gx_fx, 0x0201_DF53, 0x0201_DF59, 0x0201_DF5D);
    let gz = fx_to_grid_signed(c, gz_fx, 0x0201_DF65, 0x0201_DF6B, 0x0201_DF6F);

    let nx = mem_read32(c, grid + 0x08) as i32;
    let nz = mem_read32(c, grid + 0x10) as i32;
    if gx >= nx || gz >= nz || gx < 0 || gz < 0 {
        (*c).r[13] = sp0;
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let mut best_y = mem_read32(c, pos + 4) as i32;
    let mut best_dist = 0xFA_i32 << 14;
    let mut found = 0u32;
    let mut dist = 0i32;

    let cells = mem_read32(c, grid + 0x44);
    let cell = cells.wrapping_add((gx as u32) << 3).wrapping_add(((gz.wrapping_mul(nx)) as u32) << 3);
    let count = mem_read32(c, cell) as i32;
    if count > 0 {
        let mut i = 0i32;
        loop {
            let indices = mem_read32(c, cell + 4);
            let tri_idx = mem_read32(c, indices.wrapping_add((i as u32) * 4)) as i32;
            if tri_idx != -1 {
                let tris = mem_read32(c, grid + 0x4C);
                let tri = tris.wrapping_add((tri_idx as u32).wrapping_mul(TRI_STRIDE));
                if (mem_read32(c, tri + 0x2C) as i32) > 0 {
                    let hit = call(c, DSL_TRI_Y, 0x0201_DFD5, [tri, pos, sp_y, 0]);
                    if hit == 1 {
                        let y = mem_read32(c, sp_y) as i32;
                        let py = mem_read32(c, pos + 4) as i32;
                        if let Some(d) = dsl_floor_mode_dist(mode, y, py, dist) {
                            dist = d;
                            if dist < best_dist && dist >= 0 {
                                best_dist = dist;
                                best_y = y;
                            }
                            found = 1;
                        }
                    }
                }
            }
            i += 1;
            let cur_count = mem_read32(c, cell) as i32;
            if i < cur_count {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
    }

    if out_y != 0 {
        mem_write32(c, out_y, best_y as u32);
    }
    (*c).r[13] = sp0;
    (*c).r[0] = found;
    ret(c, lr);
}

/// `0x0201E044(grid, p0, p1, out_tri, [sp+0]: out_hit, [sp+4]: gx, [sp+8]: gz) -> 0|1`:
/// closest segment-triangle hit in a single spatial grid cell.
unsafe extern "C" fn dsl_ray_cell_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let grid = (*c).r[0];
    let p0 = (*c).r[1];
    let p1 = (*c).r[2];
    let out_tri = (*c).r[3];
    let sp0 = (*c).r[13];
    let out_hit = mem_read32(c, sp0);
    let gx = mem_read32(c, sp0 + 4) as i32;
    let gz = mem_read32(c, sp0 + 8) as i32;

    let sp = sp0.wrapping_sub(0x20);
    (*c).r[13] = sp;
    let sp_diff = sp;
    let sp_hit = sp + 0x0C;

    let cells = mem_read32(c, grid + 0x44);
    let nx = mem_read32(c, grid + 0x08) as i32;
    let cell = cells.wrapping_add((gx as u32) << 3).wrapping_add(((gz.wrapping_mul(nx)) as u32) << 3);

    let mut best_dist = 0x19_i32 << 14;
    let mut found = 0u32;
    let count = mem_read32(c, cell) as i32;
    if count > 0 {
        let mut i = 0i32;
        loop {
            let indices = mem_read32(c, cell + 4);
            let tri_idx = mem_read32(c, indices.wrapping_add((i as u32) * 4)) as i32;
            if tri_idx != -1 {
                let tris = mem_read32(c, grid + 0x4C);
                let tri = tris.wrapping_add((tri_idx as u32).wrapping_mul(TRI_STRIDE));
                let hit = call(c, DSL_SEG_TRI, 0x0201_E0A1, [tri, p0, p1, sp_hit]);
                if hit == 1 {
                    call(c, VEC_SUB, 0x0201_E0AF, [p0, sp_hit, sp_diff, 0]);
                    let dist = vec_mag_abs(c, sp_diff, 0x0201_E0B5, 0x0201_E0BF, 0x0201_E0C7);
                    if best_dist > dist {
                        best_dist = dist;
                        if out_hit != 0 {
                            mem_write32(c, out_hit, mem_read32(c, sp_hit));
                            mem_write32(c, out_hit + 4, mem_read32(c, sp_hit + 4));
                            mem_write32(c, out_hit + 8, mem_read32(c, sp_hit + 8));
                        }
                        if out_tri != 0 {
                            mem_write32(c, out_tri, tri);
                        }
                        found = 1;
                    }
                }
            }
            i += 1;
            let cur_count = mem_read32(c, cell) as i32;
            if i < cur_count {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
    }

    (*c).r[13] = sp0;
    (*c).r[0] = found;
    ret(c, lr);
}

/// `0x0201E100(grid, p0, p1, out_tri, [sp+0]: out_hit) -> 0|1`:
/// segment cast across the spatial grid cells spanned by `p0..p1`.
unsafe extern "C" fn dsl_ray_cast_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let grid = (*c).r[0];
    let p0 = (*c).r[1];
    let p1 = (*c).r[2];
    let out_tri = (*c).r[3];
    let sp0 = (*c).r[13];
    let out_hit = mem_read32(c, sp0);

    if grid == 0 || p0 == 0 || p1 == 0 {
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let sp = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp;

    let min_x = mem_read32(c, grid + 0x14) as i32;
    let cell_x = mem_read32(c, grid + 0x20);
    let min_z = mem_read32(c, grid + 0x1C) as i32;
    let cell_z = mem_read32(c, grid + 0x28);

    let p0x = mem_read32(c, p0) as i32;
    let gx0_fx = call(c, FX_DIV, 0x0201_E137, [p0x.wrapping_sub(min_x) as u32, cell_x, 0, 0]);
    let p0z = mem_read32(c, p0 + 8) as i32;
    let gz0_fx = call(c, FX_DIV, 0x0201_E14B, [p0z.wrapping_sub(min_z) as u32, cell_z, 0, 0]);

    let gx0 = fx_to_grid_abs(c, gx0_fx, [0x0201_E153, 0x0201_E159, 0x0201_E15D], [0x0201_E167, 0x0201_E16D, 0x0201_E171], [0x0201_E17B, 0x0201_E181, 0x0201_E185]);
    let gz0 = fx_to_grid_abs(c, gz0_fx, [0x0201_E18F, 0x0201_E195, 0x0201_E199], [0x0201_E1A3, 0x0201_E1A9, 0x0201_E1AD], [0x0201_E1B7, 0x0201_E1BD, 0x0201_E1C1]);

    let nx = mem_read32(c, grid + 0x08) as i32;
    let nz = mem_read32(c, grid + 0x10) as i32;
    if gx0 >= nx || gz0 >= nz || gx0 < 0 || gz0 < 0 {
        if out_hit != 0 {
            mem_write32(c, out_hit, mem_read32(c, p0));
            mem_write32(c, out_hit + 4, mem_read32(c, p0 + 4));
            mem_write32(c, out_hit + 8, mem_read32(c, p0 + 8));
        }
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    let p1x = mem_read32(c, p1) as i32;
    let gx1_fx = call(c, FX_DIV, 0x0201_E219, [p1x.wrapping_sub(min_x) as u32, cell_x, 0, 0]);
    let p1z = mem_read32(c, p1 + 8) as i32;
    let gz1_fx = call(c, FX_DIV, 0x0201_E22D, [p1z.wrapping_sub(min_z) as u32, cell_z, 0, 0]);

    let gx1 = fx_to_grid_abs(c, gx1_fx, [0x0201_E235, 0x0201_E23B, 0x0201_E23F], [0x0201_E249, 0x0201_E24F, 0x0201_E253], [0x0201_E25D, 0x0201_E263, 0x0201_E267]);
    let gz1 = fx_to_grid_abs(c, gz1_fx, [0x0201_E26F, 0x0201_E275, 0x0201_E279], [0x0201_E283, 0x0201_E289, 0x0201_E28D], [0x0201_E297, 0x0201_E29D, 0x0201_E2A1]);

    if gx1 >= nx || gz1 >= nz || gx1 < 0 || gz1 < 0 {
        if out_hit != 0 {
            mem_write32(c, out_hit, mem_read32(c, p0));
            mem_write32(c, out_hit + 4, mem_read32(c, p0 + 4));
            mem_write32(c, out_hit + 8, mem_read32(c, p0 + 8));
        }
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    mem_write32(c, sp, out_hit);
    mem_write32(c, sp + 4, gx0 as u32);
    mem_write32(c, sp + 8, gz0 as u32);
    let mut res = call(c, DSL_RAY_CELL, 0x0201_E2F9, [grid, p0, p1, out_tri]);

    if res == 0 && (gx0 != gx1 || gz0 != gz1) {
        mem_write32(c, sp, out_hit);
        mem_write32(c, sp + 4, gx1 as u32);
        mem_write32(c, sp + 8, gz1 as u32);
        res = call(c, DSL_RAY_CELL, 0x0201_E319, [grid, p0, p1, out_tri]);
    }

    if res == 0 {
        let (min_gx, max_gx) = if gx0 > gx1 { (gx1, gx0) } else { (gx0, gx1) };
        let (min_gz, max_gz) = if gz0 > gz1 { (gz1, gz0) } else { (gz0, gz1) };
        let mut z = min_gz;
        'outer: while z <= max_gz {
            let mut x = min_gx;
            while x <= max_gx {
                if !((x == min_gx && z == min_gz) || (x == max_gx && z == max_gz)) {
                    mem_write32(c, sp, out_hit);
                    mem_write32(c, sp + 4, x as u32);
                    mem_write32(c, sp + 8, z as u32);
                    res = call(c, DSL_RAY_CELL, 0x0201_E365, [grid, p0, p1, out_tri]);
                    if res == 1 {
                        break 'outer;
                    }
                }
                x += 1;
                if x <= max_gx {
                    crate::nativechar::spend(c, 1);
                }
            }
            if res == 1 {
                break;
            }
            z += 1;
            if z <= max_gz {
                crate::nativechar::spend(c, 1);
            }
        }
    }

    (*c).r[13] = sp0;
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x0201E380(tri, p0, p1, out_hit) -> 0|1`: segment vs triangle intersection.
unsafe extern "C" fn dsl_seg_tri_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let tri = (*c).r[0];
    let p0 = (*c).r[1];
    let p1 = (*c).r[2];
    let out_hit = (*c).r[3];
    let sp0 = (*c).r[13];

    let sp = sp0.wrapping_sub(0x30);
    (*c).r[13] = sp;
    let sp_e = sp; // 0x00..0x0C
    let sp_u = sp + 0x0C; // 0x0C..0x18
    let sp_dir = sp + 0x18; // 0x18..0x24
    let sp_e0 = sp + 0x24; // 0x24..0x30

    let n = tri + 0x28;
    call(c, VEC_SUB, 0x0201_E395, [tri + 4, p0, sp_e0, 0]);
    call(c, VEC_SUB, 0x0201_E39F, [p1, p0, sp_dir, 0]);
    let num = call(c, VEC3_DOT_SAFE, 0x0201_E3A9, [sp_e0, n, 0, 0]) as i32;
    let den = call(c, VEC3_DOT_SAFE, 0x0201_E3B5, [sp_dir, n, 0, 0]) as i32;

    if dsl_seg_plane_reject(num, den) {
        (*c).r[13] = sp0;
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    if out_hit != 0 {
        let t = if den == 0 && num == 0 { 0 } else { call(c, FX_DIV, 0x0201_E3ED, [num as u32, den as u32, 0, 0]) as i32 };
        if !(0..=0x1000).contains(&t) {
            (*c).r[13] = sp0;
            (*c).r[0] = 0;
            ret(c, lr);
            return;
        }
        call(c, VEC_MULT_ADD, 0x0201_E409, [t as u32, sp_dir, p0, out_hit]);
    }

    let mut prev = tri + 0x1C;
    let mut cur = tri + 0x04;
    let mut i = 0;
    loop {
        call(c, VEC_SUB, 0x0201_E421, [out_hit, prev, sp_u, 0]);
        call(c, VEC_SUB, 0x0201_E42B, [prev, cur, sp_e, 0]);
        call(c, VEC_CROSS, 0x0201_E435, [sp_u, sp_e, sp_u, 0]);
        let d = call(c, VEC3_DOT_SAFE, 0x0201_E43D, [sp_u, n, 0, 0]) as i32;
        if d < 0 {
            (*c).r[13] = sp0;
            (*c).r[0] = 0;
            ret(c, lr);
            return;
        }
        prev = cur;
        cur += 0x0C;
        i += 1;
        if i < 3 {
            crate::nativechar::spend(c, 1);
        } else {
            break;
        }
    }

    (*c).r[13] = sp0;
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x0201E454(center, radius, a, b, [sp+0]: out_pt) -> 0|1`: sphere vs line segment intersection.
unsafe extern "C" fn dsl_sphere_seg_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let center = (*c).r[0];
    let radius = (*c).r[1] as i32;
    let a = (*c).r[2];
    let b = (*c).r[3];
    let sp0 = (*c).r[13];
    let out_pt = mem_read32(c, sp0);

    let sp = sp0.wrapping_sub(0x40);
    (*c).r[13] = sp;
    let sp_diff = sp + 0x04;
    let sp_proj = sp + 0x10;
    let sp_ab = sp + 0x1C;
    let sp_cb = sp + 0x28;
    let sp_ca = sp + 0x34;

    let r2 = fx_mul(radius, radius);
    crate::nativechar::spend(c, 1); // blx 0x0201929C

    call(c, VEC_SUB, 0x0201_E485, [center, a, sp_ca, 0]);
    if (call(c, VEC3_DOT_SAFE, 0x0201_E48D, [sp_ca, sp_ca, 0, 0]) as i32) < r2 {
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    call(c, VEC_SUB, 0x0201_E4A1, [center, b, sp_cb, 0]);
    if (call(c, VEC3_DOT_SAFE, 0x0201_E4A9, [sp_cb, sp_cb, 0, 0]) as i32) < r2 {
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    call(c, VEC_SUB, 0x0201_E4BD, [b, a, sp_ab, 0]);
    if call(c, VEC3_IS_ZERO, 0x0201_E4C3, [sp_ab, 0, 0, 0]) != 0 {
        (*c).r[13] = sp0;
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let num = call(c, VEC3_DOT_SAFE, 0x0201_E4D5, [sp_ca, sp_ab, 0, 0]);
    let den = call(c, VEC3_DOT_SAFE, 0x0201_E4DF, [sp_ab, sp_ab, 0, 0]);
    let t = call(c, FX_DIV, 0x0201_E4E7, [num, den, 0, 0]) as i32;
    if !(0..=0x1000).contains(&t) {
        (*c).r[13] = sp0;
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let abx = mem_read32(c, sp_ab) as i32;
    let aby = mem_read32(c, sp_ab + 4) as i32;
    let abz = mem_read32(c, sp_ab + 8) as i32;
    mem_write32(c, sp_proj, fx_mul(abx, t) as u32);
    mem_write32(c, sp_proj + 4, fx_mul(aby, t) as u32);
    mem_write32(c, sp_proj + 8, fx_mul(abz, t) as u32);
    crate::nativechar::spend(c, 3); // 3x blx 0x0201929C

    call(c, VEC_ADD, 0x0201_E565, [a, sp_proj, sp_proj, 0]);
    call(c, VEC_SUB, 0x0201_E56F, [center, sp_proj, sp_diff, 0]);
    if (call(c, VEC3_DOT_SAFE, 0x0201_E577, [sp_diff, sp_diff, 0, 0]) as i32) <= r2 {
        if out_pt != 0 {
            call(c, MEM_COPY, 0x0201_E589, [sp_proj, out_pt, 12, 0]);
        }
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    (*c).r[13] = sp0;
    (*c).r[0] = 0;
    ret(c, lr);
}

/// `0x0201E594(tri, center, radius, out_pt) -> 0|1`: sphere vs triangle intersection.
unsafe extern "C" fn dsl_sphere_tri_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let tri = (*c).r[0];
    let center = (*c).r[1];
    let radius = (*c).r[2] as i32;
    let out_pt = (*c).r[3];
    let sp0 = (*c).r[13];

    let sp = sp0.wrapping_sub(0x44);
    (*c).r[13] = sp;
    // [sp+0] is used as 5th stack arg for dsl_sphere_seg
    let sp_cr = sp + 0x14;
    let sp_e = sp + 0x20;
    let sp_u = sp + 0x2C;
    let sp_proj = sp + 0x38;

    let n = tri + 0x28;
    call(c, VEC_SUB, 0x0201_E5A9, [tri + 4, center, sp_u, 0]);
    let dist = call(c, VEC3_DOT_SAFE, 0x0201_E5B3, [sp_u, n, 0, 0]) as i32;
    // blx 0x02018BE8 (i2f) + blx 0x0201872C (fcmp < 0.0f): exact equivalent for any i32 is dist < 0
    crate::nativechar::spend(c, 2);
    let abs_dist = if dist < 0 { dist.wrapping_neg() } else { dist };
    if radius < abs_dist {
        (*c).r[13] = sp0;
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let nx = mem_read32(c, n) as i32;
    let ny = mem_read32(c, n + 4) as i32;
    let nz = mem_read32(c, n + 8) as i32;
    mem_write32(c, sp_proj, fx_mul(nx, dist) as u32);
    mem_write32(c, sp_proj + 4, fx_mul(ny, dist) as u32);
    mem_write32(c, sp_proj + 8, fx_mul(nz, dist) as u32);
    crate::nativechar::spend(c, 3); // 3x blx 0x0201929C
    call(c, VEC_ADD, 0x0201_E639, [sp_proj, center, sp_proj, 0]);

    let mut prev = tri + 0x1C;
    let mut cur = tri + 0x04;
    let mut i = 0;
    loop {
        call(c, VEC_SUB, 0x0201_E655, [sp_proj, prev, sp_u, 0]);
        call(c, VEC_SUB, 0x0201_E65F, [prev, cur, sp_e, 0]);
        mem_write32(c, sp, sp_proj);
        if call(c, DSL_SPH_SEG, 0x0201_E66F, [center, radius as u32, prev, cur]) != 0 {
            break;
        }
        call(c, VEC_CROSS, 0x0201_E67D, [sp_u, sp_e, sp_cr, 0]);
        if (call(c, VEC3_DOT_SAFE, 0x0201_E685, [sp_cr, n, 0, 0]) as i32) < 0 {
            (*c).r[13] = sp0;
            (*c).r[0] = 0;
            ret(c, lr);
            return;
        }
        prev = cur;
        cur += 0x0C;
        i += 1;
        if i < 3 {
            crate::nativechar::spend(c, 1);
        } else {
            break;
        }
    }

    if out_pt != 0 {
        call(c, MEM_COPY, 0x0201_E6A7, [sp_proj, out_pt, 12, 0]);
    }
    (*c).r[13] = sp0;
    (*c).r[0] = 1;
    ret(c, lr);
}

/// `0x0201E6AC(grid, pos, vel, radius, [sp+0]: out_tri, [sp+4]: out_hit, [sp+8]: gx, [sp+12]: gz) -> 0|1`:
/// closest wall sphere-triangle hit in a single spatial grid cell.
unsafe extern "C" fn dsl_sphere_cell_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let grid = (*c).r[0];
    let pos = (*c).r[1];
    let vel = (*c).r[2];
    let radius = (*c).r[3];
    let sp0 = (*c).r[13];
    let out_tri = mem_read32(c, sp0);
    let out_hit = mem_read32(c, sp0 + 4);
    let gx = mem_read32(c, sp0 + 8) as i32;
    let gz = mem_read32(c, sp0 + 12) as i32;

    let sp = sp0.wrapping_sub(0x28);
    (*c).r[13] = sp;
    let sp_center = sp; // 0x00..0x0C
    let sp_diff = sp + 0x0C; // 0x0C..0x18
    let sp_hit = sp + 0x18; // 0x18..0x24

    call(c, VEC_ADD, 0x0201_E6CF, [pos, vel, sp_center, 0]);
    let vel_zero = call(c, VEC3_IS_ZERO, 0x0201_E6D5, [vel, 0, 0, 0]);

    let cells = mem_read32(c, grid + 0x44);
    let nx = mem_read32(c, grid + 0x08) as i32;
    let cell = cells.wrapping_add((gx as u32) << 3).wrapping_add(((gz.wrapping_mul(nx)) as u32) << 3);

    let mut best_dist = 0x19_i32 << 14;
    let mut found = 0u32;
    let count = mem_read32(c, cell) as i32;
    if count > 0 {
        let mut i = 0i32;
        loop {
            let indices = mem_read32(c, cell + 4);
            let tri_idx = mem_read32(c, indices.wrapping_add((i as u32) * 4)) as i32;
            if tri_idx != -1 {
                let tris = mem_read32(c, grid + 0x4C);
                let tri = tris.wrapping_add((tri_idx as u32).wrapping_mul(TRI_STRIDE));
                let ny = mem_read32(c, tri + 0x2C) as i32;
                let abs_ny = if ny < 0 { ny.wrapping_neg() } else { ny };
                if abs_ny != 0x1000 {
                    let dot = call(c, VEC3_DOT_SAFE, 0x0201_E72D, [vel, tri + 0x28, 0, 0]) as i32;
                    if !(dot > 0 && vel_zero == 0) {
                        let hit = call(c, DSL_SPH_TRI, 0x0201_E743, [tri, sp_center, radius, sp_hit]);
                        if hit == 1 {
                            call(c, VEC_SUB, 0x0201_E751, [sp_center, sp_hit, sp_diff, 0]);
                            let dist = vec_mag_abs(c, sp_diff, 0x0201_E757, 0x0201_E761, 0x0201_E769);
                            if best_dist > dist {
                                best_dist = dist;
                                if out_hit != 0 {
                                    mem_write32(c, out_hit, mem_read32(c, sp_hit));
                                    mem_write32(c, out_hit + 4, mem_read32(c, sp_hit + 4));
                                    mem_write32(c, out_hit + 8, mem_read32(c, sp_hit + 8));
                                }
                                if out_tri != 0 {
                                    mem_write32(c, out_tri, tri);
                                }
                                found = 1;
                            }
                        }
                    }
                }
            }
            i += 1;
            let cur_count = mem_read32(c, cell) as i32;
            if i < cur_count {
                crate::nativechar::spend(c, 1);
            } else {
                break;
            }
        }
    }

    (*c).r[13] = sp0;
    (*c).r[0] = found;
    ret(c, lr);
}

/// `0x0201E7A4(grid, pos, vel, radius, [sp+0]: out_tri, [sp+4]: out_hit) -> 0|1`:
/// sphere collision query across start and end grid cells (`pos` and `pos + vel`).
unsafe extern "C" fn dsl_sphere_cast_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let grid = (*c).r[0];
    let pos = (*c).r[1];
    let vel = (*c).r[2];
    let radius = (*c).r[3];
    let sp0 = (*c).r[13];
    let out_tri = mem_read32(c, sp0);
    let out_hit = mem_read32(c, sp0 + 4);

    if grid == 0 || pos == 0 || vel == 0 {
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }

    let sp = sp0.wrapping_sub(0x14);
    (*c).r[13] = sp;

    let min_x = mem_read32(c, grid + 0x14) as i32;
    let cell_x = mem_read32(c, grid + 0x20);
    let min_z = mem_read32(c, grid + 0x1C) as i32;
    let cell_z = mem_read32(c, grid + 0x28);

    let px = mem_read32(c, pos) as i32;
    let gx0_fx = call(c, FX_DIV, 0x0201_E7D1, [px.wrapping_sub(min_x) as u32, cell_x, 0, 0]);
    let pz = mem_read32(c, pos + 8) as i32;
    let gz0_fx = call(c, FX_DIV, 0x0201_E7DF, [pz.wrapping_sub(min_z) as u32, cell_z, 0, 0]);

    let gx0 = fx_to_grid_abs(c, gx0_fx, [0x0201_E7E7, 0x0201_E7ED, 0x0201_E7F1], [0x0201_E7FB, 0x0201_E801, 0x0201_E805], [0x0201_E811, 0x0201_E817, 0x0201_E81B]);
    let gz0 = fx_to_grid_abs(c, gz0_fx, [0x0201_E823, 0x0201_E829, 0x0201_E82D], [0x0201_E837, 0x0201_E83D, 0x0201_E841], [0x0201_E84D, 0x0201_E853, 0x0201_E857]);

    let nx = mem_read32(c, grid + 0x08) as i32;
    let nz = mem_read32(c, grid + 0x10) as i32;
    if gx0 >= nx || gz0 >= nz || gx0 < 0 || gz0 < 0 {
        if out_hit != 0 {
            mem_write32(c, out_hit, mem_read32(c, pos));
            mem_write32(c, out_hit + 4, mem_read32(c, pos + 4));
            mem_write32(c, out_hit + 8, mem_read32(c, pos + 8));
        }
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    let vx = mem_read32(c, vel) as i32;
    let px2 = mem_read32(c, pos) as i32;
    let gx1_fx = call(c, FX_DIV, 0x0201_E8A3, [vx.wrapping_add(px2).wrapping_sub(min_x) as u32, cell_x, 0, 0]);
    let vz = mem_read32(c, vel + 8) as i32;
    let pz2 = mem_read32(c, pos + 8) as i32;
    let gz1_fx = call(c, FX_DIV, 0x0201_E8B7, [vz.wrapping_add(pz2).wrapping_sub(min_z) as u32, cell_z, 0, 0]);

    let gx1 = fx_to_grid_abs(c, gx1_fx, [0x0201_E8BF, 0x0201_E8C5, 0x0201_E8C9], [0x0201_E8D3, 0x0201_E8D9, 0x0201_E8DD], [0x0201_E8E9, 0x0201_E8EF, 0x0201_E8F3]);
    let gz1 = fx_to_grid_abs(c, gz1_fx, [0x0201_E8FB, 0x0201_E901, 0x0201_E905], [0x0201_E90F, 0x0201_E915, 0x0201_E919], [0x0201_E923, 0x0201_E929, 0x0201_E92D]);

    if gx1 >= nx || gz1 >= nz || gx1 < 0 || gz1 < 0 {
        if out_hit != 0 {
            mem_write32(c, out_hit, mem_read32(c, pos));
            mem_write32(c, out_hit + 4, mem_read32(c, pos + 4));
            mem_write32(c, out_hit + 8, mem_read32(c, pos + 8));
        }
        (*c).r[13] = sp0;
        (*c).r[0] = 1;
        ret(c, lr);
        return;
    }

    mem_write32(c, sp, out_tri);
    mem_write32(c, sp + 4, out_hit);
    mem_write32(c, sp + 8, gx0 as u32);
    mem_write32(c, sp + 12, gz0 as u32);
    let mut res = call(c, DSL_SPH_CELL, 0x0201_E97D, [grid, pos, vel, radius]);

    if res == 0 && (gx0 != gx1 || gz0 != gz1) {
        mem_write32(c, sp, out_tri);
        mem_write32(c, sp + 4, out_hit);
        mem_write32(c, sp + 8, gx1 as u32);
        mem_write32(c, sp + 12, gz1 as u32);
        res = call(c, DSL_SPH_CELL, 0x0201_E9A7, [grid, pos, vel, radius]);
    }

    (*c).r[13] = sp0;
    (*c).r[0] = res;
    ret(c, lr);
}

#[inline]
unsafe fn read_vec3(c: *mut Cpu, addr: u32) -> [i32; 3] {
    [mem_read32(c, addr) as i32, mem_read32(c, addr + 4) as i32, mem_read32(c, addr + 8) as i32]
}

#[inline]
unsafe fn write_vec3(c: *mut Cpu, addr: u32, v: [i32; 3]) {
    mem_write32(c, addr, v[0] as u32);
    mem_write32(c, addr + 4, v[1] as u32);
    mem_write32(c, addr + 8, v[2] as u32);
}

/// Pure helper for `0x0202AFBC` (`L_0202B3D4`): clamps steep drop (`orig_y - out_y > half_h`) back to `orig_y + vel_y`.
pub fn clamp_fall_y(orig_y: i32, out_y: i32, half_h: i32, vel_y: i32) -> i32 {
    if orig_y > out_y && orig_y.wrapping_sub(half_h) > out_y {
        orig_y.wrapping_add(vel_y)
    } else {
        out_y
    }
}

/// Pure helper for `0x0202AFBC` (`L_0202B40A`): zeroes tiny vertical jitter (`1..=5` fx32) while touching a wall.
pub fn damped_wall_vy(vy: i32, sph_hit: u32) -> i32 {
    let abs_vy = if vy < 0 { 0i32.wrapping_sub(vy) } else { vy };
    if sph_hit != 0 && abs_vy > 0 && abs_vy <= 5 {
        0
    } else {
        vy
    }
}

/// Pure helper for `0x0202A9D8` (`L_0202AA0E`): returns true when a story trigger event is already spent.
pub fn story_trigger_blocked(ev_flags: u32, ev_done: u32) -> bool {
    (ev_flags & 0x2801) != 0 && ev_done != 0
}

/// `0x0202A3E0(map, is_hero, pos, vel, rot, cap, wall_out)`: thin stack-forwarding wrapper around `0x0202AFBC`.
unsafe extern "C" fn map_collide_wrap(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let (a0, a1, a2, a3) = ((*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]);
    let a4 = mem_read32(c, sp0);
    let a5 = mem_read32(c, sp0 + 4);
    let a6 = mem_read32(c, sp0 + 8);
    let sp = sp0.wrapping_sub(12);
    (*c).r[13] = sp;
    mem_write32(c, sp, a4);
    mem_write32(c, sp + 4, a5);
    mem_write32(c, sp + 8, a6);
    let r = call(c, MAP_COLLIDE, 0x0202_A3F5, [a0, a1, a2, a3]);
    (*c).r[13] = sp0;
    (*c).r[0] = r;
    ret(c, lr);
}

/// `0x0202A9D8(map, trig_id)`: updates trigger hint UI and launches stairs story events or door scripts (`a%02d.txt`).
unsafe extern "C" fn map_trigger(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let map = (*c).r[0];
    let trig_id = (*c).r[1];
    let sp = sp0.wrapping_sub(0x1E0);
    (*c).r[13] = sp;

    // 1. Check 4 story triggers on stairs (`0x0206271C`, stride 16)
    let mut matched_idx = -1i32;
    let mut ev = 0u32;
    for idx in 0..4u32 {
        let ch = call(c, GET_CHAPTER, 0x0202_A9F1, [0, 0, 0, 0]);
        let entry = STORY_TRIG_TABLE + idx * 16;
        if mem_read32(c, entry + 4) == ch && mem_read32(c, map + 0xFE8) == mem_read32(c, entry + 8) && trig_id == mem_read32(c, entry + 0xC) {
            ev = call(c, GET_EVENT, 0x0202_AA0D, [mem_read32(c, entry), 0, 0, 0]);
            let flags = mem_read32(c, ev + 0x38);
            let done = mem_read32(c, ev + 0x30);
            if !story_trigger_blocked(flags, done) {
                matched_idx = idx as i32;
                break;
            }
            ev = 0;
        }
        if idx + 1 < 4 {
            crate::nativechar::spend(c, 1);
        }
    }

    // 2. Check 31 trigger hint entries (`0x02062994`, stride 0x28)
    for i in 0..31u32 {
        let entry = HINT_TRIG_TABLE + i * 0x28;
        if mem_read32(c, map + 0xFE8) == mem_read32(c, entry) && trig_id == mem_read32(c, entry + 4) {
            let ch = call(c, GET_CHAPTER, 0x0202_AA5D, [0, 0, 0, 0]) as i32;
            let min_ch = mem_read32(c, entry + 0x24) as i32;
            if min_ch <= ch {
                if mem_read32(c, map + 0xFE4) != i {
                    call(c, HINT_HIDE, 0x0202_AA75, [map + 0xF38, 0, 0, 0]);
                }
                mem_write32(c, map + 0xFE4, i);
                mem_write32(c, sp, mem_read32(c, entry + 0x14));
                mem_write32(c, sp + 4, mem_read32(c, entry + 0x18));
                mem_write32(c, sp + 8, mem_read32(c, entry + 0x1C));
                mem_write32(c, sp + 12, mem_read32(c, entry + 0x20));
                let a1 = mem_read32(c, entry + 0x08);
                let a2 = mem_read32(c, entry + 0x0C);
                let a3 = mem_read32(c, entry + 0x10);
                call(c, HINT_SHOW, 0x0202_AAA9, [map + 0xF38, a1, a2, a3]);
                break;
            }
        }
        if i + 1 < 31 {
            crate::nativechar::spend(c, 1);
        }
    }

    // 3. Fire story event or door script when idle and unlocked
    if call(c, SCRIPT_ACTIVE, 0x0202_AABB, [0, 0, 0, 0]) == 0 && (trig_id as i32) < 10 && mem_read32(c, WALK_LOCK) == 0 {
        let map_id = mem_read32(c, map + 0xFE8);
        let stairs_blocked = mem_read32(c, map + 0xFE4) == 0xFFFF_FFFF && map_id == 0x1E;
        let stairs_input_ok = map_id != 0x1E || (mem_read16(c, PAD_TRIG) & 1) != 0 || mem_read32(c, TOUCH_WALK + 0x64) != 0;
        if !stairs_blocked && stairs_input_ok {
            if ev != 0 {
                let buf_dir = sp + 0x5C;
                let buf_opt = sp + 0xDC;
                let buf_scr = sp + 0x15C;
                let ev_ch = mem_read32(c, STORY_TRIG_TABLE + 4 + (matched_idx as u32) * 16);
                call(c, SPRINTF, 0x0202_AB0F, [buf_dir, FMT_STORY_DIR, ev_ch, 0]);
                call(c, BUILD_EV_PATH, 0x0202_AB1B, [buf_scr, buf_opt, buf_dir, ev]);
                let opt = if call(c, FILE_EXISTS, 0x0202_AB21, [buf_opt, 0, 0, 0]) != 0 { buf_opt } else { 0 };
                call(c, START_SCRIPT, 0x0202_AB31, [buf_scr, 0, opt, 0]);
                mem_write32(c, ev + 0x30, 1);
                if mem_read32(c, map + 0xFE8) == 0x1E {
                    call(c, HINT_HIDE, 0x0202_AB45, [map + 0xF38, 0, 0, 0]);
                }
            } else {
                let buf_door = sp + 0x1C;
                let use_alt = (map_id == 0x3E || map_id == 0x10) && trig_id == 0 && (call(c, GET_CHAPTER, 0x0202_AB59, [0, 0, 0, 0]) as i32) <= 0xC;
                mem_write32(c, sp, trig_id);
                let cur_map = mem_read32(c, map + 0xFE8);
                if use_alt {
                    call(c, SPRINTF, 0x0202_AB6D, [buf_door, FMT_DOOR_ALT, ARG_DOOR_ALT, cur_map]);
                } else {
                    call(c, SPRINTF, 0x0202_AB7F, [buf_door, FMT_DOOR_DEF, ARG_DOOR_DEF, cur_map]);
                }
                if call(c, FILE_EXISTS, 0x0202_AB85, [buf_door, 0, 0, 0]) != 0 {
                    let ui = mem_read32(c, TOUCH_WALK + 0x5C);
                    if ui != 0 {
                        call(c, TOUCH_CLOSE, 0x0202_AB99, [ui, 2, 0, 0]);
                    }
                    call(c, START_SCRIPT, 0x0202_ABA3, [buf_door, 0, 0, 0]);
                    mem_write32(c, map + 0xFEC, 1);
                    mem_write32(c, map + 0xFF0, 1);
                    call(c, HINT_HIDE, 0x0202_ABB5, [map + 0xF38, 0, 0, 0]);
                }
            }
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0202AFBC(map, is_hero, pos, vel, rot, cap, wall_out)`: full map floor/wall/ceiling collision + trigger dispatch.
unsafe extern "C" fn map_collide(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let map = (*c).r[0];
    let is_hero = (*c).r[1];
    let pos_ptr = (*c).r[2];
    let vel_ptr = (*c).r[3];
    let rot_ptr = mem_read32(c, sp0);
    let cap_ptr = mem_read32(c, sp0 + 4);
    let wall_out = mem_read32(c, sp0 + 8);

    let sp = sp0.wrapping_sub(0xD0);
    (*c).r[13] = sp;

    let tri_sph2_p = sp + 0x24;
    let tri_ray_p = sp + 0x28;
    let tri_sph_p = sp + 0x2C;
    let floor_y_p = sp + 0x30;
    let push_p = sp + 0x34;
    let slide_p = sp + 0x40;
    let vcopy_p = sp + 0x4C;
    let to_hit_p = sp + 0x58;
    let fwd_p = sp + 0x64;
    let sph_hit_p = sp + 0x70;
    let aux_p = sp + 0x7C;
    let sph_p = sp + 0x88;
    let out_p = sp + 0x94;
    let cand_p = sp + 0xA0;
    let vel_xz_p = sp + 0xAC;
    let ray_end_p = sp + 0xB8;
    let orig_p = sp + 0xC4;

    mem_write32(c, tri_ray_p, 0);
    mem_write32(c, tri_sph_p, 0);
    let mut sph_hit = 0u32;

    let cap_h = mem_read32(c, cap_ptr + 4) as i32;
    let half_h = cap_h >> 1;
    let orig = read_vec3(c, pos_ptr);
    let vel = read_vec3(c, vel_ptr);
    write_vec3(c, orig_p, orig);

    let mut cand = [orig[0].wrapping_add(vel[0]), orig[1].wrapping_add(vel[1]), orig[2].wrapping_add(vel[2])];
    write_vec3(c, cand_p, cand);

    let yaw = mem_read32(c, rot_ptr + 4) as i32;
    let idx = ((yaw >> 4) as u32).wrapping_shl(1);
    let radius = mem_read32(c, cap_ptr + 8) as i32;
    let sin_v = mem_read16(c, SINCOS_TABLE.wrapping_add(idx.wrapping_shl(1))) as i16 as i32;
    let fwd_x = fx_mul(sin_v, radius);
    crate::nativechar::spend(c, 1); // blx __aeabi_lmul
    let cos_v = mem_read16(c, SINCOS_TABLE.wrapping_add(idx.wrapping_add(1).wrapping_shl(1))) as i16 as i32;
    let fwd_z = fx_mul(cos_v, radius);
    crate::nativechar::spend(c, 1); // blx __aeabi_lmul

    let ray_end = [cand[0].wrapping_add(fwd_x), cand[1], cand[2].wrapping_add(fwd_z)];
    write_vec3(c, ray_end_p, ray_end);
    write_vec3(c, out_p, [0, 0, 0]);

    let dsl = mem_read32(c, map + 4);
    mem_write32(c, sp, out_p);
    let ray_hit = call(c, DSL_RAY_CAST, 0x0202_B08F, [dsl, orig_p, ray_end_p, tri_ray_p]);

    let mut do_free_floor = false;
    if is_hero == 0 {
        if ray_hit != 0 {
            let out = read_vec3(c, out_p);
            write_vec3(c, vel_ptr, [out[0].wrapping_sub(orig[0]), out[1].wrapping_sub(orig[1]), out[2].wrapping_sub(orig[2])]);
            (*c).r[13] = sp0;
            (*c).r[0] = 0xFFFF_FFFF;
            ret(c, lr);
            return;
        }
        do_free_floor = true;
    } else {
        if ray_hit != 0 {
            let out_y = mem_read32(c, out_p + 4) as i32;
            mem_write32(c, vel_ptr + 4, out_y.wrapping_sub(orig[1]) as u32);
        }

        // Sphere sweep against walls
        let mid_y = orig[1].wrapping_add(half_h);
        write_vec3(c, sph_p, [orig[0], mid_y, orig[2]]);
        write_vec3(c, aux_p, [ray_end[0], mid_y, ray_end[2]]);
        write_vec3(c, vel_xz_p, [mem_read32(c, vel_ptr) as i32, 0, mem_read32(c, vel_ptr + 8) as i32]);
        mem_write32(c, sp, tri_sph_p);
        mem_write32(c, sp + 4, sph_hit_p);
        sph_hit = call(c, DSL_SPH_CAST, 0x0202_B105, [dsl, sph_p, vel_xz_p, radius as u32]);

        // Discard sphere hit behind character's facing vector
        write_vec3(c, fwd_p, [fwd_x, 0, fwd_z]);
        let hit_p = read_vec3(c, sph_hit_p);
        write_vec3(c, to_hit_p, [hit_p[0].wrapping_sub(orig[0]), 0, hit_p[2].wrapping_sub(orig[2])]);
        let dot = call(c, VEC3_DOT_SAFE, 0x0202_B133, [fwd_p, to_hit_p, 0, 0]) as i32;
        if dot < 0 {
            sph_hit = 0;
        }

        if ray_hit != 0 && sph_hit == 0 {
            // Forward ray hit (slope/step) without wall sphere hit
            let out_y = mem_read32(c, out_p + 4) as i32;
            mem_write32(c, floor_y_p, out_y as u32);
            if call(c, DSL_FLOOR_Y, 0x0202_B155, [dsl, cand_p, floor_y_p, 1]) == 0 {
                if call(c, DSL_FLOOR_Y, 0x0202_B165, [dsl, cand_p, floor_y_p, 2]) == 0 {
                    cand[1] = out_y;
                } else {
                    let fy = mem_read32(c, floor_y_p) as i32;
                    cand[1] = if out_y > fy { out_y } else { fy };
                }
            } else {
                mem_write32(c, cand_p + 4, orig[1] as u32);
                if call(c, DSL_FLOOR_Y, 0x0202_B18B, [dsl, cand_p, floor_y_p, 0]) == 0 {
                    cand[1] = out_y;
                } else {
                    cand[1] = mem_read32(c, floor_y_p) as i32;
                }
            }
            mem_write32(c, cand_p + 4, cand[1] as u32);
            let nx = orig[0].wrapping_add(mem_read32(c, vel_ptr) as i32);
            let nz = orig[2].wrapping_add(mem_read32(c, vel_ptr + 8) as i32);
            let ny = cand[1];
            write_vec3(c, out_p, [nx, ny, nz]);
            write_vec3(c, sph_p, [nx, ny.wrapping_add(half_h), nz]);
            write_vec3(c, aux_p, [nx, ny.wrapping_add(cap_h), nz]);
            mem_write32(c, sp, 0);
            if call(c, DSL_RAY_CAST, 0x0202_B1D1, [dsl, sph_p, aux_p, 0]) != 0 {
                write_vec3(c, out_p, orig);
            }
        } else if sph_hit == 1 {
            // Wall hit: slide along wall normal
            let tri_sph = mem_read32(c, tri_sph_p);
            if tri_sph != 0 {
                mem_write32(c, tri_sph2_p, 0);
                write_vec3(c, vcopy_p, read_vec3(c, vel_ptr));
                let normal_p = tri_sph.wrapping_add(0x28);
                let d = call(c, VEC_DOT, 0x0202_B21D, [vcopy_p, normal_p, 0, 0]) as i32;
                call(c, VEC_MULT_ADD, 0x0202_B22B, [0i32.wrapping_sub(d) as u32, normal_p, vcopy_p, slide_p]);
                let sv = read_vec3(c, slide_p);
                cand = [orig[0].wrapping_add(sv[0]), orig[1].wrapping_add(sv[1]), orig[2].wrapping_add(sv[2])];
                write_vec3(c, cand_p, cand);
                if call(c, DSL_FLOOR_Y, 0x0202_B24F, [dsl, cand_p, floor_y_p, 0]) == 0 {
                    write_vec3(c, out_p, orig);
                } else {
                    mem_write32(c, slide_p + 4, 0);
                    call(c, VEC_SUB, 0x0202_B26F, [sph_hit_p, aux_p, push_p, 0]);
                    mem_write32(c, push_p + 4, 0);
                    call(c, VEC_NORM, 0x0202_B27B, [push_p, push_p, 0, 0]);
                    let dot2 = call(c, VEC_DOT, 0x0202_B283, [push_p, vcopy_p, 0, 0]) as i32;
                    let scale: i32 = if dot2 > 0 { 0x14 } else { -0x14 };
                    call(c, VEC_SCALE, if dot2 > 0 { 0x0202_B2A7 } else { 0x0202_B293 }, [scale as u32, push_p, push_p, 0]);
                    call(c, VEC_ADD, if dot2 > 0 { 0x0202_B2B1 } else { 0x0202_B29D }, [push_p, slide_p, slide_p, 0]);
                    let fy = mem_read32(c, floor_y_p) as i32;
                    cand = [orig[0], fy, orig[2]];
                    write_vec3(c, cand_p, cand);
                    write_vec3(c, aux_p, [orig[0], fy.wrapping_add(half_h), orig[2]]);
                    mem_write32(c, sp, tri_sph2_p);
                    mem_write32(c, sp + 4, sph_hit_p);
                    if call(c, DSL_SPH_CAST, 0x0202_B2DD, [dsl, aux_p, slide_p, radius as u32]) != 0 {
                        write_vec3(c, out_p, orig);
                    } else {
                        let sv2 = read_vec3(c, slide_p);
                        mem_write32(c, out_p, cand[0].wrapping_add(sv2[0]) as u32);
                        mem_write32(c, out_p + 8, cand[2].wrapping_add(sv2[2]) as u32);
                    }
                    mem_write32(c, out_p + 4, cand[1] as u32);
                }
            } else {
                write_vec3(c, out_p, orig);
            }
            mem_write32(c, sp, sph_hit_p);
            if call(c, DSL_RAY_CAST, 0x0202_B321, [dsl, pos_ptr, out_p, tri_sph_p]) != 0 {
                let hit_y = mem_read32(c, sph_hit_p + 4) as i32;
                let out_y = mem_read32(c, out_p + 4) as i32;
                if out_y < hit_y {
                    mem_write32(c, out_p + 4, hit_y.wrapping_add(4) as u32);
                }
            }
        } else if ray_hit == 0 && sph_hit == 0 {
            do_free_floor = true;
        }
    }

    if do_free_floor {
        let mut found_clamp = false;
        if call(c, DSL_FLOOR_Y, 0x0202_B34D, [dsl, cand_p, floor_y_p, 2]) != 0 {
            found_clamp = true;
        } else if call(c, DSL_FLOOR_Y, 0x0202_B35D, [dsl, cand_p, floor_y_p, 1]) != 0 {
            cand[1] = mem_read32(c, floor_y_p) as i32;
        } else if call(c, DSL_FLOOR_Y, 0x0202_B36D, [dsl, cand_p, floor_y_p, 0]) != 0 {
            found_clamp = true;
        } else {
            cand[1] = ray_end[1];
        }
        if found_clamp {
            let fy = mem_read32(c, floor_y_p) as i32;
            cand[1] = if orig[1].wrapping_add(half_h) < fy { orig[1] } else { fy };
        }
        mem_write32(c, cand_p + 4, cand[1] as u32);
        let nx = orig[0].wrapping_add(mem_read32(c, vel_ptr) as i32);
        let nz = orig[2].wrapping_add(mem_read32(c, vel_ptr + 8) as i32);
        let ny = cand[1];
        write_vec3(c, out_p, [nx, ny, nz]);
        write_vec3(c, sph_p, [nx, ny.wrapping_add(half_h), nz]);
        write_vec3(c, aux_p, [nx, ny.wrapping_add(cap_h), nz]);
        mem_write32(c, sp, 0);
        if call(c, DSL_RAY_CAST, 0x0202_B3C5, [dsl, sph_p, aux_p, 0]) != 0 {
            write_vec3(c, out_p, orig);
        }
    }

    // Clamp steep drops and write back adjusted velocity
    let mut out = read_vec3(c, out_p);
    out[1] = clamp_fall_y(orig[1], out[1], half_h, mem_read32(c, vel_ptr + 4) as i32);
    let vx = out[0].wrapping_sub(orig[0]);
    let vy = damped_wall_vy(out[1].wrapping_sub(orig[1]), sph_hit);
    let vz = out[2].wrapping_sub(orig[2]);
    write_vec3(c, vel_ptr, [vx, vy, vz]);

    // Trigger dispatch & hint visibility
    let mut ret_val = 0xFFFF_FFFF_u32;
    let tri_ray = mem_read32(c, tri_ray_p);
    if tri_ray != 0 && is_hero != 0 {
        let obj_idx = mem_read32(c, tri_ray);
        if obj_idx != 0xFFFF_FFFF {
            let objs = mem_read32(c, dsl + 0x54);
            let attr_ptr = mem_read32(c, objs.wrapping_add(obj_idx.wrapping_mul(0x48)).wrapping_add(0x44));
            if attr_ptr != 0 {
                ret_val = mem_read32(c, attr_ptr);
                call(c, MAP_TRIGGER, 0x0202_B44D, [map, ret_val, 0, 0]);
            } else {
                mem_write32(c, map + 0xFEC, 0);
                call(c, HINT_HIDE, 0x0202_B45D, [map + 0xF38, 0, 0, 0]);
                mem_write32(c, map + 0xFE4, ret_val);
            }
        } else if mem_read32(c, map + 0xFF0) == 0 && call(c, SCRIPT_ACTIVE, 0x0202_B473, [0, 0, 0, 0]) == 0 {
            mem_write32(c, map + 0xFEC, 0);
            if call(c, HINT_VISIBLE, 0x0202_B485, [map + 0xF38, 0, 0, 0]) != 0 {
                call(c, HINT_HIDE, 0x0202_B491, [map + 0xF38, 0, 0, 0]);
                mem_write32(c, map + 0xFE4, ret_val);
            }
        } else {
            call(c, HINT_HIDE, 0x0202_B4A1, [map + 0xF38, 0, 0, 0]);
            mem_write32(c, map + 0xFE4, 0xFFFF_FFFF);
        }
    }

    if wall_out != 0 {
        mem_write32(c, wall_out, u32::from(sph_hit == 1));
    }

    (*c).r[13] = sp0;
    (*c).r[0] = ret_val;
    ret(c, lr);
}

/// One row of `data/ult/ds_maps.tsv` (92 DS maps, extracted from ARM9 RODATA `0x02062E6C` + `0x0206275C`).
#[derive(Debug, Clone)]
pub struct DsMapRow {
    pub map_id: u32,
    pub n_md: u32,
    pub n_ca: u32,
    pub init_anim_id: i32,
    pub init_anim_mode: i32,
    pub zone: i32,
    pub variants: Vec<DsMapVariant>,
}

/// Chapter-specific `.dsl.Z` / initial animation override for a DS map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DsMapVariant {
    pub chapter: u8,
    pub dsl_var: u8,
    pub anim_act: u8,
    pub anim_mode: i32,
    pub anim_id: i32,
}

const DS_MAPS_TSV: &str = include_str!("../../../data/ult/ds_maps.tsv");
// Exact ARM9 lookup order of the 9 chapter-variant entries at `0x0206275C` (for exact ARM_POLL parity).
const VARIANT_ARM_ORDER: [(u32, u8); 9] = [(8, 8), (78, 8), (78, 9), (78, 10), (78, 0), (62, 13), (62, 18), (62, 17), (9, 18)];

/// Parses `data/ult/ds_maps.tsv` into a 92-entry table indexed by `map_id`.
pub fn ds_maps() -> &'static [DsMapRow] {
    static TABLE: OnceLock<Vec<DsMapRow>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut out = Vec::with_capacity(92);
        for line in DS_MAPS_TSV.lines().skip(1) {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            let mut variants = Vec::new();
            if cols[6] != "-" {
                for item in cols[6].split(';') {
                    let p: Vec<&str> = item.split(':').collect();
                    variants.push(DsMapVariant {
                        chapter: p[0].parse().unwrap(),
                        dsl_var: p[1].parse().unwrap(),
                        anim_act: p[2].parse().unwrap(),
                        anim_mode: p[3].parse().unwrap(),
                        anim_id: p[4].parse().unwrap(),
                    });
                }
            }
            out.push(DsMapRow {
                map_id: cols[0].parse().unwrap(),
                n_md: cols[1].parse().unwrap(),
                n_ca: cols[2].parse().unwrap(),
                init_anim_id: cols[3].parse().unwrap(),
                init_anim_mode: cols[4].parse().unwrap(),
                zone: cols[5].parse().unwrap(),
                variants,
            });
        }
        out
    })
}

/// Finds a chapter variant for `(map_id, chapter)` and returns `(variant, arm_loop_polls)`.
pub fn find_map_variant(map_id: u32, chapter: u8) -> (Option<DsMapVariant>, u32) {
    let mut polls = 0u32;
    for (i, &(m, ch)) in VARIANT_ARM_ORDER.iter().enumerate() {
        if m == map_id && ch == chapter {
            let v = ds_maps().get(map_id as usize).and_then(|r| r.variants.iter().find(|v| v.chapter == chapter).copied());
            return (v, polls);
        }
        if i + 1 < VARIANT_ARM_ORDER.len() {
            polls += 1;
        }
    }
    (None, polls)
}

#[inline]
fn arm_asr(v: i32, shift: u32) -> i32 {
    if shift >= 32 {
        v >> 31
    } else {
        v >> shift
    }
}

/// Pure helper for `0x0202ABFC` (`L_0202AE32`): signed midpoint `min + (max - min) / 2` (truncating toward zero).
pub fn aabb_mid(min: i32, max: i32) -> i32 {
    let d = max.wrapping_sub(min);
    let bias = ((d as u32) >> 31) as i32;
    min.wrapping_add(d.wrapping_add(bias) >> 1)
}

/// `0x0202A354(map)`: unloads current map `.dsl`, G3D model/animation slots, and water/env effect.
unsafe extern "C" fn map_unload(c: *mut Cpu) {
    let lr = (*c).r[14];
    let map = (*c).r[0];

    let dsl = mem_read32(c, map + 4);
    if dsl != 0 {
        call(c, DSL_FREE, 0x0202_A363, [dsl, 0, 0, 0]);
        mem_write32(c, map + 4, 0);
    }

    let slot_count = mem_read32(c, map) as i32;
    if slot_count > 0 {
        let mut i = 0i32;
        while i < mem_read32(c, map) as i32 {
            let slot = map.wrapping_add((i as u32).wrapping_mul(SLOT_STRIDE));
            let ctrl = slot.wrapping_add(0x84);
            call(c, MODEL_ANIM_FREE, 0x0202_A37F, [ctrl, 0, 0, 0]);
            call(c, MODEL_FREE, 0x0202_A385, [ctrl, 0, 0, 0]);
            mem_write8(c, slot + 0x790, 0);
            mem_write32(c, slot + 0x794, 0);
            mem_write32(c, slot + 0x798, 0);
            i += 1;
            if i < mem_read32(c, map) as i32 {
                crate::nativechar::spend(c, 1);
            }
        }
    }

    for i in 0..3u32 {
        let map_id = mem_read32(c, map + 0xFE8);
        if map_id == mem_read32(c, WATER_TABLE + i * 0x5C + 0x50) {
            call(c, WATER_RESET, 0x0202_A3B7, [0, 0, 0, 0]);
        }
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }

    if mem_read32(c, map + 0x4454) != 0 {
        call(c, WATER_RESET, 0x0202_A3CB, [0, 0, 0, 0]);
    }

    ret(c, lr);
}

/// `0x0202A6C0(map, map_id)`: unloads old map, loads new map files, starts initial stage animations and water effect.
unsafe extern "C" fn map_load(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let map = (*c).r[0];
    let map_id = (*c).r[1];

    if map_id >= 0x5C {
        mem_write32(c, map + 0xFEC, 0);
        mem_write32(c, map + 0xFF0, 0);
        ret(c, lr);
        return;
    }

    let sp = sp0.wrapping_sub(8);
    (*c).r[13] = sp;

    call(c, MAP_UNLOAD, 0x0202_A6DB, [map, 0, 0, 0]);
    let prev = mem_read32(c, map + 0xFE8);
    mem_write32(c, map + 0xFF4, prev);
    mem_write32(c, map + 0xFE8, map_id);
    mem_write32(c, map + 0x4454, 0);

    call(c, MAP_LOAD_FILES, 0x0202_A6F5, [map, map_id, 0, 0]);

    let ch = mem_read8(c, map + 0xF34) as u8;
    let (var_opt, polls) = find_map_variant(map_id, ch);
    crate::nativechar::spend(c, polls);

    let row = &ds_maps()[map_id as usize];
    if let Some(v) = var_opt {
        if v.anim_id != -1 {
            mem_write32(c, sp, v.anim_id as u32);
            call(c, MAP_STAGE_ANIM, 0x0202_A7B3, [map, v.anim_act as u32, v.anim_mode as u32, 0]);
            if (map_id == 0x4E || map_id == 0x4F) && ch >= 9 {
                if map_id == 0x4E {
                    mem_write32(c, sp, row.init_anim_id as u32);
                    call(c, MAP_STAGE_ANIM, 0x0202_A7DB, [map, 2, 3, 0x78]);
                }
                if map_id == 0x4F {
                    mem_write32(c, sp, row.init_anim_id as u32);
                    call(c, MAP_STAGE_ANIM, 0x0202_A7F3, [map, 2, 3, 0x1E]);
                }
            }
        }
    } else if row.init_anim_id != -1 {
        mem_write32(c, sp, row.init_anim_id as u32);
        if row.init_anim_mode == 0 {
            call(c, MAP_STAGE_ANIM, 0x0202_A749, [map, 1, 0, 0]);
        } else {
            call(c, MAP_STAGE_ANIM, 0x0202_A757, [map, 1, 2, 0]);
        }
        if (map_id == 0x4E || map_id == 0x4F) && ch >= 9 {
            if map_id == 0x4E {
                mem_write32(c, sp, row.init_anim_id as u32);
                call(c, MAP_STAGE_ANIM, 0x0202_A77B, [map, 2, 3, 0x78]);
            }
            if map_id == 0x4F {
                mem_write32(c, sp, row.init_anim_id as u32);
                call(c, MAP_STAGE_ANIM, 0x0202_A78F, [map, 2, 3, 0x1E]);
            }
        }
    }

    for i in 0..3u32 {
        let rec = WATER_TABLE + i * 0x5C;
        if map_id == mem_read32(c, rec + 0x50) {
            call(c, WATER_INIT, 0x0202_A80D, [rec + 0x10, 0, 0, 0]);
            let mdl = mem_read32(c, map + 0x124);
            call(c, WATER_BIND, 0x0202_A819, [mdl, rec, 0, 0]);
            if (mem_read32(c, rec + 0x58) & 1) != 0 {
                call(c, WATER_FLAG1, 0x0202_A827, [0, 0, 0, 0]);
            }
            if mem_read32(c, rec + 0x54) == 1 {
                call(c, WATER_FLAG2, 0x0202_A833, [0, 0, 0, 0]);
            }
            call(c, WATER_PRE, 0x0202_A839, [0, 0, 0, 0]);
            mem_write32(c, map + 0x4454, 1);
            break;
        }
        if i + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }

    if call(c, HINT_VISIBLE, 0x0202_A851, [map + 0xF38, 0, 0, 0]) != 0 {
        call(c, HINT_HIDE, 0x0202_A85D, [map + 0xF38, 0, 0, 0]);
    }
    mem_write32(c, map + 0xFF0, 0);

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0202A8A0(map, map_id)`: builds ROM paths for `.dsl.Z`, `.nsbmd.Z`, `.nsbca` from `data/ult/ds_maps.tsv` and calls `0x0202ABFC`.
unsafe extern "C" fn map_load_files(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let map = (*c).r[0];
    let map_id = (*c).r[1];
    let sp = sp0.wrapping_sub(0x90);
    (*c).r[13] = sp;

    let buf_prefix = sp + 0x0C;
    let buf_dsl = sp + 0x4C;
    call(c, MEM_FILL8, 0x0202_A8B7, [buf_dsl, 0, 0x40, 0]);
    call(c, MEM_FILL8, 0x0202_A8C1, [buf_prefix, 0, 0x40, 0]);
    call(c, MEM_FILL8, 0x0202_A8CB, [BUF_MD_PATHS, 0, 0x80, 0]);
    call(c, MEM_FILL8, 0x0202_A8D7, [BUF_CA_PATHS, 0, 0x280, 0]);

    let ch = mem_read8(c, map + 0xF34) as u8;
    let (var_opt, polls) = find_map_variant(map_id, ch);
    crate::nativechar::spend(c, polls);

    mem_write32(c, sp, map_id);
    call(c, SPRINTF, 0x0202_A911, [buf_prefix, FMT_MAP_PREFIX, ARG_MAP_DIR, map_id]);

    match var_opt {
        None => {
            call(c, SPRINTF, 0x0202_A91F, [buf_dsl, FMT_MAP_DSL_DEF, buf_prefix, 0]);
        }
        Some(v) if v.dsl_var != 0 => {
            call(c, SPRINTF, 0x0202_A92F, [buf_dsl, FMT_MAP_DSL_VAR, buf_prefix, v.dsl_var as u32]);
        }
        Some(_) => {
            call(c, SPRINTF, 0x0202_A937, [buf_dsl, FMT_MAP_DSL_VAR0, buf_prefix, 0]);
        }
    }

    let row = &ds_maps()[map_id as usize];
    for i in 0..row.n_md {
        call(c, SPRINTF, 0x0202_A953, [BUF_MD_PATHS + i * 0x40, FMT_MAP_NSBMD, buf_prefix, i]);
        if i + 1 < row.n_md {
            crate::nativechar::spend(c, 1);
        }
    }
    for i in 0..row.n_ca {
        call(c, SPRINTF, 0x0202_A97B, [BUF_CA_PATHS + i * 0x40, FMT_MAP_NSBCA, buf_prefix, i]);
        if i + 1 < row.n_ca {
            crate::nativechar::spend(c, 1);
        }
    }

    mem_write32(c, sp, row.n_ca);
    mem_write32(c, sp + 4, BUF_CA_PATHS);
    call(c, MAP_BUILD, 0x0202_A99D, [map, buf_dsl, row.n_md, BUF_MD_PATHS]);

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0202ABFC(map, dsl_path, n_md, md_paths, n_ca, ca_paths)`: loads G3D models and `.dsl`, builds boxes and trigger meshes.
unsafe extern "C" fn map_build(c: *mut Cpu) {
    let lr = (*c).r[14];
    let sp0 = (*c).r[13];
    let map = (*c).r[0];
    let dsl_path = (*c).r[1];
    let n_md = (*c).r[2];
    let md_paths = (*c).r[3];
    let n_ca = mem_read32(c, sp0);
    let ca_paths = mem_read32(c, sp0 + 4);

    let sp = sp0.wrapping_sub(0x10);
    (*c).r[13] = sp;
    let mdl_out_p = sp + 8;
    mem_write32(c, mdl_out_p, 0);

    mem_write32(c, map, n_md);
    if (n_md as i32) > 0 {
        let mut i = 0i32;
        while i < mem_read32(c, map) as i32 {
            let slot_ctrl = map.wrapping_add(0x84).wrapping_add((i as u32).wrapping_mul(SLOT_STRIDE));
            call(c, MODEL_FILE_LOAD, 0x0202_AC25, [md_paths.wrapping_add((i as u32) * 0x40), mdl_out_p, 0, 0]);
            let mdl = mem_read32(c, mdl_out_p);
            mem_write32(c, sp, 0);
            mem_write32(c, sp + 4, 0);
            if i == 0 {
                call(c, MODEL_INIT, 0x0202_AC3B, [slot_ctrl, mdl, n_ca, ca_paths]);
            } else {
                call(c, MODEL_INIT, 0x0202_AC4F, [slot_ctrl, mdl, 0, 0]);
            }
            i += 1;
            if i < mem_read32(c, map) as i32 {
                crate::nativechar::spend(c, 1);
            }
        }
    }

    let dsl = call(c, DSL_LOAD, 0x0202_AC65, [dsl_path, 0, 0, 0]);
    mem_write32(c, map + 4, dsl);
    call(c, BUILD_BOXES, 0x0202_AC6F, [map, 0, 0, 0]);

    let dsl = mem_read32(c, map + 4);
    let tris_base = mem_read32(c, dsl + 0x4C);
    let n_objs = mem_read32(c, dsl + 0x50) as i32;
    let mut out_count = 0u32;

    if n_objs > 0 {
        let mut out_base = map;
        let mut obj_i = 0i32;
        while obj_i < n_objs {
            let objs = mem_read32(c, dsl + 0x54);
            let attr = mem_read32(c, objs.wrapping_add((obj_i as u32).wrapping_mul(0x48)).wrapping_add(0x44));
            if attr != 0 {
                let mut max_v = [i32::MIN; 3];
                let mut min_v = [i32::MAX; 3];
                mem_write32(c, out_base + 0xFFC, mem_read32(c, attr));
                let n_tris = mem_read32(c, attr + 4) as i32;
                let mut written = 0i32;
                if n_tris > 0 {
                    let mut vert_base = out_base;
                    for t_i in 0..n_tris {
                        mem_write32(c, out_base + 0x100C, written as u32);
                        if written > 0x3C {
                            break;
                        }
                        let tri_idx = mem_read32(c, mem_read32(c, attr + 8).wrapping_add((t_i as u32) * 4));
                        let tri = tris_base.wrapping_add(tri_idx.wrapping_mul(0x38));
                        let nx = (mem_read32(c, tri + 0x28) as i32) / 50;
                        crate::nativechar::spend(c, 1);
                        let ny = (mem_read32(c, tri + 0x2C) as i32) / 50;
                        crate::nativechar::spend(c, 1);
                        let nz = (mem_read32(c, tri + 0x30) as i32) / 50;
                        crate::nativechar::spend(c, 1);
                        let shift = mem_read32(c, dsl + 0x58) & 0xFF;
                        for k in 0..3u32 {
                            let vo = tri + 4 + k * 12;
                            let x = mem_read32(c, vo) as i32;
                            let y = mem_read32(c, vo + 4) as i32;
                            let z = mem_read32(c, vo + 8) as i32;
                            mem_write16(c, vert_base + 0x1010 + k * 6, arm_asr(x, shift).wrapping_add(nx) as u32);
                            mem_write16(c, vert_base + 0x1012 + k * 6, arm_asr(y, shift).wrapping_add(ny) as u32);
                            mem_write16(c, vert_base + 0x1014 + k * 6, arm_asr(z, shift).wrapping_add(nz) as u32);
                        }
                        for k in 0..3u32 {
                            let vo = tri + 4 + k * 12;
                            let x = mem_read32(c, vo) as i32;
                            let y = mem_read32(c, vo + 4) as i32;
                            let z = mem_read32(c, vo + 8) as i32;
                            if max_v[0] < x {
                                max_v[0] = x;
                            }
                            if max_v[1] < y {
                                max_v[1] = y;
                            }
                            if max_v[2] < z {
                                max_v[2] = z;
                            }
                            if min_v[0] > x {
                                min_v[0] = x;
                            }
                            if min_v[1] > y {
                                min_v[1] = y;
                            }
                            if min_v[2] > z {
                                min_v[2] = z;
                            }
                            if k < 2 {
                                crate::nativechar::spend(c, 1);
                            }
                        }
                        vert_base = vert_base.wrapping_add(0x12);
                        written += 1;
                        if t_i + 1 < n_tris {
                            crate::nativechar::spend(c, 1);
                        }
                    }
                }
                if mem_read32(c, out_base + 0x100C) != 0 {
                    mem_write32(c, out_base + 0x1000, aabb_mid(min_v[0], max_v[0]) as u32);
                    mem_write32(c, out_base + 0x1004, aabb_mid(min_v[1], max_v[1]) as u32);
                    mem_write32(c, out_base + 0x1008, aabb_mid(min_v[2], max_v[2]) as u32);
                }
                out_base = out_base.wrapping_add(0x53C);
                out_count += 1;
            }
            obj_i += 1;
            if obj_i < n_objs {
                crate::nativechar::spend(c, 1);
            }
        }
    }

    mem_write32(c, map + 0xFF8, out_count);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0202B4D4(map, idx)`: post-load water/environment activation for special map table `0x020627C8`.
unsafe extern "C" fn map_water_post(c: *mut Cpu) {
    let lr = (*c).r[14];
    let map = (*c).r[0];
    let idx = (*c).r[1];

    if mem_read32(c, map + 0x4454) != 0 {
        call(c, WATER_RESET, 0x0202_B4E7, [0, 0, 0, 0]);
    }
    let rec = WATER_POST_TABLE.wrapping_add(idx.wrapping_mul(0x5C));
    if mem_read32(c, map + 0xFE8) == mem_read32(c, rec + 0x50) {
        call(c, WATER_INIT, 0x0202_B503, [rec + 0x10, 0, 0, 0]);
        let mdl = mem_read32(c, map + 0x124);
        call(c, WATER_BIND, 0x0202_B50F, [mdl, rec, 0, 0]);
        if (mem_read32(c, rec + 0x58) & 1) != 0 {
            call(c, WATER_FLAG1, 0x0202_B51D, [0, 0, 0, 0]);
        }
        if mem_read32(c, rec + 0x54) == 1 {
            call(c, WATER_FLAG2, 0x0202_B529, [0, 0, 0, 0]);
        }
    }
    mem_write32(c, map + 0x4454, 1);
    ret(c, lr);
}

const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("checkmap", CHECK_MAP, check_map),
    ("spheres", SPHERES_HIT, spheres_hit_hook),
    ("dsl_floor", DSL_FLOOR_Y, dsl_floor_y_hook),
    ("dsl_ray_cell", DSL_RAY_CELL, dsl_ray_cell_hook),
    ("dsl_ray", DSL_RAY_CAST, dsl_ray_cast_hook),
    ("dsl_seg_tri", DSL_SEG_TRI, dsl_seg_tri_hook),
    ("dsl_sph_seg", DSL_SPH_SEG, dsl_sphere_seg_hook),
    ("dsl_sph_tri", DSL_SPH_TRI, dsl_sphere_tri_hook),
    ("dsl_sph_cell", DSL_SPH_CELL, dsl_sphere_cell_hook),
    ("dsl_sph", DSL_SPH_CAST, dsl_sphere_cast_hook),
    ("vec_dot", VEC3_DOT_SAFE, vec3_dot_safe_hook),
    ("vec_zero", VEC3_IS_ZERO, vec3_is_zero_hook),
    ("mat22", MAT22_MUL, mat22_mul_hook),
    ("wrap_ang", WRAP_ANGLE16, wrap_angle16_hook),
    ("herowalk", HERO_WALK, hero_walk_tick),
    ("cross2d", CROSS2D, cross2d_hook),
    ("seg2d", SEG_INTERSECT, seg_intersect_hook),
    ("aabb", AABB_FROM_8, aabb_from_8_hook),
    ("in_aabb", POINT_IN_AABB, point_in_aabb_hook),
    ("frustum", FRUSTUM_HITS, frustum_hits_box),
    ("map_unload", MAP_UNLOAD, map_unload),
    ("map_coll_w", MAP_COLLIDE_WRAP, map_collide_wrap),
    ("boxes", BUILD_BOXES, build_slot_boxes),
    ("cull", MAP_CULL, map_cull),
    ("map_load", MAP_LOAD, map_load),
    ("map_files", MAP_LOAD_FILES, map_load_files),
    ("mapdraw", MAP_DRAW, map_draw),
    ("map_trig", MAP_TRIGGER, map_trigger),
    ("map_build", MAP_BUILD, map_build),
    ("stageanim", MAP_STAGE_ANIM, map_stage_anim),
    ("map_coll", MAP_COLLIDE, map_collide),
    ("map_water", MAP_WATER_POST, map_water_post),
];

/// Whether `SUNPETAL_NATIVE_WORLD` (or the `SUNPETAL_NATIVE` umbrella) requests any world/map hooks.
pub fn enabled() -> bool {
    match std::env::var("SUNPETAL_NATIVE_WORLD") {
        Ok(v) if v == "0" || v.is_empty() => false,
        Ok(_) => true,
        Err(_) => crate::nativeflag::all(),
    }
}

/// Installs the selected world/map native hooks (`SUNPETAL_NATIVE_WORLD=1` or comma-separated keys).
pub fn install() -> usize {
    let raw = std::env::var("SUNPETAL_NATIVE_WORLD").ok();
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
    fn map_zone_covers_all_arm_branches() {
        assert_eq!(map_zone(0), 0);
        assert_eq!(map_zone(8), 0);
        assert_eq!(map_zone(46), 0);
        assert_eq!(map_zone(78), 0);
        assert_eq!(map_zone(3), 1);
        assert_eq!(map_zone(12), 1);
        assert_eq!(map_zone(67), 1);
        assert_eq!(map_zone(83), 1);
        assert_eq!(map_zone(16), 2);
        assert_eq!(map_zone(62), 2);
        assert_eq!(map_zone(82), 2);
        assert_eq!(map_zone(1), 3);
        assert_eq!(map_zone(18), 3);
        assert_eq!(map_zone(91), 3);
        assert_eq!(map_zone(61), 4);
        assert_eq!(map_zone(85), 4);
        assert_eq!(map_zone(90), 4);
        assert_eq!(map_zone(15), 5);
    }

    #[test]
    fn seg_intersect2d_matches_crossing_and_parallel_cases() {
        let a = [0, 0];
        let b = [16 << 12, 16 << 12];
        let p = [0, 16 << 12];
        let q = [16 << 12, 0];
        assert_eq!(seg_intersect2d(a, b, p, q), (true, 11));
        // disjoint on one side: early exit with 7 polls
        let p2 = [0, 20 << 12];
        let q2 = [4 << 12, 24 << 12];
        assert_eq!(seg_intersect2d(a, b, p2, q2), (false, 7));
        // straddles first line, misses second line: 11 polls
        let p3 = [20 << 12, 24 << 12];
        let q3 = [24 << 12, 20 << 12];
        assert_eq!(seg_intersect2d(a, b, p3, q3), (false, 11));
    }

    #[test]
    fn box_corners_and_aabb_roundtrip() {
        let corners = box_corners([-2, 0, -4], [6, 10, 8], 4096);
        let aabb = aabb_from_8(&corners);
        assert_eq!(aabb, [4 * 4096, 10 * 4096, 4 * 4096, -2 * 4096, 0, -4 * 4096]);
        assert!(point_in_aabb(aabb, [0, 5 * 4096, 0]));
        assert!(point_in_aabb(aabb, [-2 * 4096, 0, -4 * 4096]));
        assert!(!point_in_aabb(aabb, [4 * 4096 + 1, 0, 0]));
    }

    #[test]
    fn mat22_rotates_90_degrees() {
        // cos=0, sin=4096 -> [0, 4096, -4096, 0]
        let m = [0, 4096, -4096, 0];
        assert_eq!(mat22_mul_vec2([4096, 0], m), [0, 4096]);
        assert_eq!(mat22_mul_vec2([0, 4096], m), [-4096, 0]);
    }

    #[test]
    fn wrap_angle16_matches_arm_boundaries() {
        assert_eq!(wrap_angle16(0), 0);
        assert_eq!(wrap_angle16(0x4000), 0x4000);
        assert_eq!(wrap_angle16(0x10000), 0);
        assert_eq!(wrap_angle16(0x1_2345), 0x2345);
        assert_eq!(wrap_angle16((-1i32) as u32), 0xFFFF);
        assert_eq!(wrap_angle16((-0x2000i32) as u32), 0xE000);
        assert_eq!(wrap_angle16((-0x10000i32) as u32), 0);
        assert_eq!(wrap_angle16((-0x10001i32) as u32), 0xFFFF);
    }

    #[test]
    fn atan2_to_u16_converts_cardinal_angles() {
        // 0 rad -> 0, pi/2 (~6434) -> ~0x4000, pi (~12868) -> ~0x8000, -pi/2 (~-6434) -> ~0xC000
        assert_eq!(atan2_to_u16(0), 0);
        assert!((atan2_to_u16(6434) as i32 - 0x4000).abs() <= 2);
        assert!((atan2_to_u16(12868) as i32 - 0x8000).abs() <= 4);
        assert!((atan2_to_u16(-6434) as i32 - 0xC000).abs() <= 2);
    }

    #[test]
    fn dsl_seg_plane_reject_matches_arm_branches() {
        // Approaching plane (num < 0, den <= num): accepted
        assert!(!dsl_seg_plane_reject(-4096, -8192));
        assert!(!dsl_seg_plane_reject(-4096, -4096));
        // Short of plane (num < 0, den > num): rejected
        assert!(dsl_seg_plane_reject(-4096, -2048));
        // Moving away from plane (den > 0): rejected
        assert!(dsl_seg_plane_reject(4096, 1));
        assert!(dsl_seg_plane_reject(-4096, 1));
        // Parallel off-plane vs coplanar
        assert!(dsl_seg_plane_reject(1, 0));
        assert!(!dsl_seg_plane_reject(0, 0));
    }

    #[test]
    fn dsl_floor_mode_dist_covers_modes() {
        assert_eq!(dsl_floor_mode_dist(0, 100, 150, 0), Some(50));
        assert_eq!(dsl_floor_mode_dist(0, 200, 150, 0), Some(50));
        // mode 1: strictly below py
        assert_eq!(dsl_floor_mode_dist(1, 100, 150, 0), Some(50));
        assert_eq!(dsl_floor_mode_dist(1, 150, 150, 0), None);
        assert_eq!(dsl_floor_mode_dist(1, 200, 150, 0), None);
        // mode 2: strictly above py
        assert_eq!(dsl_floor_mode_dist(2, 200, 150, 0), Some(50));
        assert_eq!(dsl_floor_mode_dist(2, 150, 150, 0), None);
        assert_eq!(dsl_floor_mode_dist(2, 100, 150, 0), None);
    }

    #[test]
    fn clamp_fall_y_limits_steep_drop_only() {
        // drop > half_h -> clamped to orig_y + vel_y
        assert_eq!(clamp_fall_y(1000, 200, 500, -100), 900);
        // drop == half_h -> not strictly greater, kept as-is
        assert_eq!(clamp_fall_y(1000, 500, 500, -100), 500);
        // moving up -> kept as-is
        assert_eq!(clamp_fall_y(1000, 1200, 500, -100), 1200);
    }

    #[test]
    fn damped_wall_vy_zeroes_small_wall_jitter() {
        assert_eq!(damped_wall_vy(0, 1), 0);
        assert_eq!(damped_wall_vy(5, 1), 0);
        assert_eq!(damped_wall_vy(-5, 1), 0);
        assert_eq!(damped_wall_vy(6, 1), 6);
        assert_eq!(damped_wall_vy(-6, 1), -6);
        assert_eq!(damped_wall_vy(3, 0), 3);
    }

    #[test]
    fn story_trigger_blocked_checks_flag_mask_and_done() {
        assert!(!story_trigger_blocked(0, 1));
        assert!(!story_trigger_blocked(0x2801, 0));
        assert!(story_trigger_blocked(0x0001, 1));
        assert!(story_trigger_blocked(0x0800, 1));
        assert!(story_trigger_blocked(0x2000, 1));
    }

    #[test]
    fn ds_maps_tsv_has_all_92_maps_and_matches_map_zone() {
        let maps = ds_maps();
        assert_eq!(maps.len(), 92);
        for (i, r) in maps.iter().enumerate() {
            assert_eq!(r.map_id as usize, i);
            assert_eq!(r.zone, map_zone(i as i32));
        }
        assert_eq!(maps[0].n_md, 0);
        assert_eq!(maps[3].n_ca, 6);
        assert_eq!(maps[78].init_anim_mode, 1);
        let (v78, p78) = find_map_variant(78, 9);
        assert_eq!(p78, 2);
        assert_eq!(v78.unwrap().dsl_var, 2);
        assert_eq!(v78.unwrap().anim_id, 0);
        let (vnone, pnone) = find_map_variant(46, 2);
        assert_eq!(pnone, 8);
        assert!(vnone.is_none());
    }

    #[test]
    fn aabb_mid_truncates_toward_zero_like_arm() {
        assert_eq!(aabb_mid(0, 10), 5);
        assert_eq!(aabb_mid(-10, 10), 0);
        assert_eq!(aabb_mid(-5, -2), -4);
        assert_eq!(aabb_mid(10, 7), 9); // d=-3, (-3+1)>>1 = -1 -> 9
    }
}
