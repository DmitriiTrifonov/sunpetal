//! Pose of a `G101` skeleton at a frame of a `GIM0100` motion (У1.10): keys sampled per joint, then the
//! world matrices down the joint tree. Same arithmetic as the reference `gigpose.py` (checked on the runtime's
//! `CurrentKey` in X-08), in f64. Also here: `Synthesis` (blend with the previous key after a change of motion, 12 frames) and the
//! additive rotation of `StartBehavior` bit 2 (F-201). Not done: stepping of `FrameNo` by `SetMotion`.
use super::gig::Joint;
use super::gim::Motion;

pub type Mat = [[f64; 4]; 4];
pub type Key = [f64; 6];

const IDENTITY: Mat = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
const HALF_PI: f64 = 1.570_796_4;

pub fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut m = [[0.0; 4]; 4];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

/// `T · Ry · Rz · Rx` of a key (position, rotation in radians).
pub fn key_matrix(k: &Key) -> Mat {
    let (cx, sx, cy, sy, cz, sz) = (k[3].cos(), k[3].sin(), k[4].cos(), k[4].sin(), k[5].cos(), k[5].sin());
    let rx = [[1.0, 0.0, 0.0, 0.0], [0.0, cx, -sx, 0.0], [0.0, sx, cx, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let ry = [[cy, 0.0, sy, 0.0], [0.0, 1.0, 0.0, 0.0], [-sy, 0.0, cy, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let rz = [[cz, -sz, 0.0, 0.0], [sz, cz, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let mut m = mul(&mul(&ry, &rz), &rx);
    m[0][3] = k[0];
    m[1][3] = k[1];
    m[2][3] = k[2];
    m
}

/// Parent of every joint from the first-child / next-sibling links (-1 for roots).
pub fn parents(joints: &[Joint]) -> Vec<i32> {
    let mut par = vec![-1; joints.len()];
    for (i, j) in joints.iter().enumerate() {
        let mut c = j.child as i32;
        let mut seen = std::collections::HashSet::new();
        while c >= 0 && (c as usize) < joints.len() && seen.insert(c) {
            par[c as usize] = i as i32;
            c = joints[c as usize].next as i32;
        }
    }
    par
}

/// World matrices from the keys, one per joint.
pub fn world(joints: &[Joint], keys: &[Key]) -> Vec<Mat> {
    let par = parents(joints);
    let mut w: Vec<Option<Mat>> = vec![None; joints.len()];
    fn get(i: usize, par: &[i32], keys: &[Key], w: &mut Vec<Option<Mat>>) -> Mat {
        if let Some(m) = w[i] {
            return m;
        }
        let m = key_matrix(&keys[i]);
        let m = if par[i] < 0 { m } else { mul(&get(par[i] as usize, par, keys, w), &m) };
        w[i] = Some(m);
        m
    }
    (0..joints.len()).map(|i| get(i, &par, keys, &mut w)).collect()
}

pub fn rest_keys(joints: &[Joint]) -> Vec<Key> {
    joints.iter().map(|j| j.init_key.map(f64::from)).collect()
}

/// Keys of every joint at `frame` (`GetKeyInterpolated`): the motion's joint is `STPTable[StandardJointNo]`
/// (0xFF: none, the rest key stays); linear between neighbouring keys, but for steps of up to 10 frames an axis
/// that jumps by more than π/2 takes the next key. A 0x20 key adds its position to the rest one, the rotation is
/// absolute; a rotation-only key keeps the rest position. `chara`: motion joint 0 is then absolute entirely.
pub fn sample(joints: &[Joint], m: &Motion, frame: f64, chara: bool) -> Vec<Key> {
    sample_ex(joints, m, frame, chara, false)
}

/// `StartBehavior` of a motion (`PHeader.flags` bits 1..3).
pub fn start_behavior(m: &Motion) -> u16 {
    (m.flags >> 1) & 7
}

/// `EndBehavior` of a motion (`PHeader.flags` bits 4..5): 0 stop, 1 loop, 2 loop and stop, 3 hold the last key.
pub fn end_behavior(m: &Motion) -> u16 {
    (m.flags >> 4) & 3
}

/// Frames over which a change of motion is blended (`SynthCnt` starts here).
pub const SYNTH_FRAMES: u32 = 12;

/// `Synthesis` (0x1341d0): the keys of the motion before (`cur`) blended into the new ones; `cnt` counts down
/// from [`SYNTH_FRAMES`]. A rotation axis that would turn by more than π/2 a frame takes the new value.
pub fn synthesis(cur: &[Key], new: &[Key], cnt: u32) -> Vec<Key> {
    synthesis_frac(cur, new, f64::from(cnt))
}

/// Fractional-frame [`synthesis`] for 60 fps interpolation (У5.7/У5.8): `rem` counts down in `0.0..=SYNTH_FRAMES`.
pub fn synthesis_frac(cur: &[Key], new: &[Key], rem: f64) -> Vec<Key> {
    if rem <= 0.0 || cur.len() != new.len() {
        return new.to_vec();
    }
    let w = (rem / f64::from(SYNTH_FRAMES)).clamp(0.0, 1.0);
    cur.iter()
        .zip(new)
        .map(|(c, n)| {
            let mut o = [0.0; 6];
            for a in 0..6 {
                o[a] = n[a] * (1.0 - w) + c[a] * w;
                if a >= 3 && ((c[a] - n[a]) / f64::from(SYNTH_FRAMES)).abs() > HALF_PI {
                    o[a] = n[a];
                }
            }
            o
        })
        .collect()
}

/// [`sample`] with `StartBehavior` bit 2 (`additive_rot`): on an exact key the rotation is the rest one plus the
/// key's, as the game does (between keys it is not).
pub fn sample_ex(joints: &[Joint], m: &Motion, frame: f64, chara: bool, additive_rot: bool) -> Vec<Key> {
    joints
        .iter()
        .map(|j| {
            let mut key = j.init_key.map(f64::from);
            let s = j.standard_joint;
            let k = if s >= 0 && (s as usize) < m.stp_table.len() { m.stp_table[s as usize] } else { 0xFF };
            let Some(gj) = (k != 0xFF).then(|| m.joints.get(k as usize)).flatten().and_then(|x| x.as_ref()) else { return key };
            if gj.keys.is_empty() {
                return key;
            }
            let ks = &gj.keys;
            let mut i = 0;
            while i + 1 < ks.len() && f64::from(ks[i + 1].frame) <= frame {
                i += 1;
            }
            let (k0, k1) = (&ks[i], &ks[(i + 1).min(ks.len() - 1)]);
            let (f0, f1) = (f64::from(k0.frame), f64::from(k1.frame));
            let t = if f1 == f0 || frame <= f0 { 0.0 } else { ((frame - f0) / (f1 - f0)).min(1.0) };
            let vals = |k: &super::gim::Key| -> Vec<f64> { k.pos.iter().flatten().chain(k.rot.iter()).map(|&x| f64::from(x)).collect() };
            let (v0, v1) = (vals(k0), vals(k1));
            let mut v: Vec<f64> = v0.iter().zip(&v1).map(|(x, y)| x + t * (y - x)).collect();
            if f1 - f0 <= 10.0 && t > 0.0 {
                for q in v.len() - 3..v.len() {
                    if (v1[q] - v0[q]).abs() > HALF_PI {
                        v[q] = v1[q];
                    }
                }
            }
            if gj.flag == 1 {
                key[3..6].copy_from_slice(&v);
            } else if k == 0 && chara {
                key.copy_from_slice(&v);
            } else {
                for a in 0..3 {
                    key[a] += v[a];
                }
                key[3..6].copy_from_slice(&v[3..6]);
            }
            if additive_rot && gj.flag != 1 && (t == 0.0 || t >= 1.0) {
                for a in 3..6 {
                    key[a] = f64::from(j.init_key[a]) + v[a];
                }
            }
            key
        })
        .collect()
}

pub fn identity() -> Mat {
    IDENTITY
}

/// Converts `SPM2` bones to `gig::Joint` entries sufficient for [`sample`] (`init_key` and `standard_joint`).
pub fn joints_from_spm2(bones: &[crate::spm2::Bone]) -> Vec<Joint> {
    bones.iter().map(|b| Joint { is_bone_ref: false, key_no: 0, child: -1, next: -1, standard_joint: b.standard.map_or(-1, |s| s as i16), init_key: b.rest }).collect()
}

/// Samples a PS2 `GIM0100` motion on an `SPM2` skeleton and returns world matrices (`Mat`) for every bone.
pub fn world_spm2(bones: &[crate::spm2::Bone], keys: &[Key]) -> Vec<Mat> {
    let mut w: Vec<Option<Mat>> = vec![None; bones.len()];
    fn get(i: usize, bones: &[crate::spm2::Bone], keys: &[Key], w: &mut Vec<Option<Mat>>) -> Mat {
        if let Some(m) = w[i] {
            return m;
        }
        let m = key_matrix(&keys[i]);
        let m = match bones[i].parent {
            Some(p) if (p as usize) < bones.len() && (p as usize) != i => mul(&get(p as usize, bones, keys, w), &m),
            _ => m,
        };
        w[i] = Some(m);
        m
    }
    (0..bones.len()).map(|i| get(i, bones, keys, &mut w)).collect()
}

/// Computes world bone matrices for an `SPM2` character at `frame` of `m` via [`sample`] and [`world_spm2`].
pub fn pose_spm2(bones: &[crate::spm2::Bone], m: &Motion, frame: f64, chara: bool) -> Vec<Mat> {
    let joints = joints_from_spm2(bones);
    let keys = sample(&joints, m, frame, chara);
    world_spm2(bones, &keys)
}

/// Core 15 humanoid bone mapping `(ps2_std, ds_stk_slot)` from `data/ult/bones.toml` (У5.2).
pub const DS_TO_PS2_STD: [(u16, usize); 15] = [
    (0, 2),   // Bip01_Pelvis -> pelvis
    (1, 3),   // Bip01_Spine -> spine
    (2, 8),   // Bip01_Head -> head
    (3, 14),  // Bip01_R_UpperArm -> r_upper_arm
    (4, 15),  // Bip01_R_Forearm -> r_forearm
    (5, 16),  // Bip01_R_Hand -> r_hand
    (7, 10),  // Bip01_L_UpperArm -> l_upper_arm
    (8, 11),  // Bip01_L_Forearm -> l_forearm
    (9, 12),  // Bip01_L_Hand -> l_hand
    (11, 17), // Bip01_R_Thigh -> r_thigh
    (12, 18), // Bip01_R_Calf -> r_calf
    (13, 19), // Bip01_R_Foot -> r_foot
    (14, 4),  // Bip01_L_Thigh -> l_thigh
    (15, 5),  // Bip01_L_Calf -> l_calf
    (16, 6),  // Bip01_L_Foot -> l_foot
];

/// Maps any DS humanoid skeleton node index (`0..21`, e.g. `SETEQUIP` attach node at `ch+0x900`) to its
/// PS2 `StandardJointNo` using `data/ult/bones.toml` (У5.2/У5.11).
pub fn ds_node_to_ps2_std(ds_node: usize) -> Option<u16> {
    match ds_node {
        1 | 2 => Some(0),      // Bip01 / Bip01_Pelvis -> pelvis
        3 | 9 | 13 => Some(1), // Bip01_Spine / clavicles -> spine
        7 | 8 => Some(2),      // Bip01_Neck / Bip01_Head -> head
        14 => Some(3),         // Bip01_R_UpperArm
        15 => Some(4),         // Bip01_R_Forearm
        16 => Some(5),         // Bip01_R_Hand
        10 => Some(7),         // Bip01_L_UpperArm
        11 => Some(8),         // Bip01_L_Forearm
        12 => Some(9),         // Bip01_L_Hand
        17 => Some(11),        // Bip01_R_Thigh
        18 => Some(12),        // Bip01_R_Calf
        19 => Some(13),        // Bip01_R_Foot
        4 => Some(14),         // Bip01_L_Thigh
        5 => Some(15),         // Bip01_L_Calf
        6 => Some(16),         // Bip01_L_Foot
        _ => None,
    }
}

/// Finds the PS2 `SPM2` bone index corresponding to DS attachment node `ds_node` (У5.11).
pub fn attach_bone_index(bones: &[crate::spm2::Bone], ds_node: usize) -> Option<usize> {
    let std = ds_node_to_ps2_std(ds_node)?;
    bones.iter().position(|b| b.standard == Some(std))
}

type Mat3 = [[f64; 3]; 3];
type Vec3 = [f64; 3];

const ID3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm3(v: Vec3) -> Option<Vec3> {
    let l = dot3(v, v).sqrt();
    (l > 1e-8).then(|| [v[0] / l, v[1] / l, v[2] / l])
}

fn mul3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

fn transpose3(a: &Mat3) -> Mat3 {
    [[a[0][0], a[1][0], a[2][0]], [a[0][1], a[1][1], a[2][1]], [a[0][2], a[1][2], a[2][2]]]
}

/// Shortest-arc rotation matrix mapping unit vector `u` onto unit vector `v`.
fn rot_between(u: Vec3, v: Vec3) -> Mat3 {
    let c = dot3(u, v).clamp(-1.0, 1.0);
    if c > 0.999_999 {
        return ID3;
    }
    if c < -0.999_999 {
        let ortho = if u[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let ax = norm3(cross3(u, ortho)).unwrap_or([0.0, 1.0, 0.0]);
        return [
            [2.0 * ax[0] * ax[0] - 1.0, 2.0 * ax[0] * ax[1], 2.0 * ax[0] * ax[2]],
            [2.0 * ax[1] * ax[0], 2.0 * ax[1] * ax[1] - 1.0, 2.0 * ax[1] * ax[2]],
            [2.0 * ax[2] * ax[0], 2.0 * ax[2] * ax[1], 2.0 * ax[2] * ax[2] - 1.0],
        ];
    }
    let k = cross3(u, v);
    let f = 1.0 / (1.0 + c);
    let kx = [[0.0, -k[2], k[1]], [k[2], 0.0, -k[0]], [-k[1], k[0], 0.0]];
    let kx2 = mul3(&kx, &kx);
    let mut r = ID3;
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] += kx[i][j] + kx2[i][j] * f;
        }
    }
    r
}

/// Orthonormal frame `[e0, e1, e2]` from a primary axis and a secondary direction (columns of the 3×3 matrix).
fn frame_from_two(primary: Vec3, secondary: Vec3) -> Option<Mat3> {
    let e0 = norm3(primary)?;
    let e2 = norm3(cross3(e0, secondary))?;
    let e1 = cross3(e2, e0);
    Some([[e0[0], e1[0], e2[0]], [e0[1], e1[1], e2[1]], [e0[2], e1[2], e2[2]]])
}

fn mat_rot(m: &Mat) -> Mat3 {
    [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]]
}

fn mat_pos(m: &Mat) -> Vec3 {
    [m[0][3], m[1][3], m[2][3]]
}

fn mat_from_rp(r: &Mat3, p: Vec3) -> Mat {
    [[r[0][0], r[0][1], r[0][2], p[0]], [r[1][0], r[1][1], r[1][2], p[1]], [r[2][0], r[2][1], r[2][2], p[2]], [0.0, 0.0, 0.0, 1.0]]
}

/// Fallback Р-2 pose (У5.6): drives an `SPM2` humanoid skeleton from live DS bone matrices (`ds_rel[0..21]`
/// in character root space, same scale as `InitKey`) using the 15-bone map of У5.2 (`data/ult/bones.toml`).
///
/// Core bones align their world orientation to the live DS segment directions while preserving PS2 bone
/// lengths via FK from the live DS pelvis position; unpaired PS2 bones (fingers, cloth) follow their parent
/// in rest pose. Returns `None` if the `SPM2` skeleton lacks the humanoid pelvis/spine standard joints.
pub fn retarget_ds_bones(bones: &[crate::spm2::Bone], ds_rel: &[Mat; 21]) -> Option<Vec<Mat>> {
    let rest_k: Vec<Key> = bones.iter().map(|b| b.rest.map(f64::from)).collect();
    let rest_w = world_spm2(bones, &rest_k);
    let mut std_bi = [None::<usize>; 17];
    for (bi, b) in bones.iter().enumerate() {
        if let Some(s) = b.standard.filter(|&s| (s as usize) < std_bi.len()) {
            std_bi[s as usize] = Some(bi);
        }
    }
    let _pelvis_bi = std_bi[0]?;
    let _spine_bi = std_bi[1]?;

    let ds_pos = |slot: usize| -> Vec3 { mat_pos(&ds_rel[slot]) };
    let rest_pos = |std: usize| -> Option<Vec3> { std_bi[std].map(|bi| mat_pos(&rest_w[bi])) };

    let mut delta_r: [Option<Mat3>; 17] = [None; 17];

    // Pelvis (std 0): primary = spine - pelvis, secondary = l_thigh - r_thigh
    if let (Some(p0), Some(p1), Some(pl), Some(pr)) = (rest_pos(0), rest_pos(1), rest_pos(14), rest_pos(11)) {
        if let (Some(fr), Some(fc)) = (frame_from_two(sub3(p1, p0), sub3(pl, pr)), frame_from_two(sub3(ds_pos(3), ds_pos(2)), sub3(ds_pos(4), ds_pos(17)))) {
            delta_r[0] = Some(mul3(&fc, &transpose3(&fr)));
        }
    }

    // Spine (std 1): primary = head - spine, secondary = l_upper_arm - r_upper_arm
    if let (Some(p1), Some(p2), Some(pl), Some(pr)) = (rest_pos(1), rest_pos(2), rest_pos(7), rest_pos(3)) {
        if let (Some(fr), Some(fc)) = (frame_from_two(sub3(p2, p1), sub3(pl, pr)), frame_from_two(sub3(ds_pos(8), ds_pos(3)), sub3(ds_pos(10), ds_pos(14)))) {
            delta_r[1] = Some(mul3(&fc, &transpose3(&fr)));
        }
    }

    // Head (std 2): DS Bip01_Head has +X=up, +Y=left, -Z=forward in Biped rest pose.
    {
        let h_cur = mat_rot(&ds_rel[8]);
        if let (Some(c0), Some(c1)) = (norm3([h_cur[0][0], h_cur[1][0], h_cur[2][0]]), norm3([h_cur[0][1], h_cur[1][1], h_cur[2][1]])) {
            if let Some(fc) = frame_from_two(c0, c1) {
                // Rest frame with primary=+Y (up), secondary=+X (left)
                if let Some(fr) = frame_from_two([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]) {
                    delta_r[2] = Some(mul3(&fc, &transpose3(&fr)));
                }
            }
        }
    }

    // Limb segments: shortest-arc rotation from rest segment vector to live DS segment vector.
    const SEGMENTS: [(usize, usize, usize, usize); 8] = [
        (3, 4, 14, 15),   // r_upper_arm -> r_forearm
        (4, 5, 15, 16),   // r_forearm -> r_hand
        (7, 8, 10, 11),   // l_upper_arm -> l_forearm
        (8, 9, 11, 12),   // l_forearm -> l_hand
        (11, 12, 17, 18), // r_thigh -> r_calf
        (12, 13, 18, 19), // r_calf -> r_foot
        (14, 15, 4, 5),   // l_thigh -> l_calf
        (15, 16, 5, 6),   // l_calf -> l_foot
    ];
    for (ps, cs, ds_p, ds_c) in SEGMENTS {
        if let (Some(rp), Some(rc)) = (rest_pos(ps), rest_pos(cs)) {
            if let (Some(u_rest), Some(u_cur)) = (norm3(sub3(rc, rp)), norm3(sub3(ds_pos(ds_c), ds_pos(ds_p)))) {
                delta_r[ps] = Some(rot_between(u_rest, u_cur));
            }
        }
    }

    // End effectors (hands & feet) inherit their parent limb's delta rotation (DS leaves have no child segment).
    delta_r[5] = delta_r[4];
    delta_r[9] = delta_r[8];
    delta_r[13] = delta_r[12];
    delta_r[16] = delta_r[15];

    // Forward kinematics over the PS2 bone tree: live pelvis position, PS2 bone lengths, retargeted orientations.
    let mut out: Vec<Option<Mat>> = vec![None; bones.len()];
    fn build(i: usize, bones: &[crate::spm2::Bone], rest_k: &[Key], rest_w: &[Mat], delta_r: &[Option<Mat3>; 17], pelvis_pos: Vec3, out: &mut Vec<Option<Mat>>) -> Mat {
        if let Some(m) = out[i] {
            return m;
        }
        let parent_m = match bones[i].parent {
            Some(p) if (p as usize) < bones.len() && (p as usize) != i => Some(build(p as usize, bones, rest_k, rest_w, delta_r, pelvis_pos, out)),
            _ => None,
        };
        let std = bones[i].standard.map(|s| s as usize);
        let m = if let Some(dr) = std.and_then(|s| delta_r.get(s).copied().flatten()) {
            let r_world = mul3(&dr, &mat_rot(&rest_w[i]));
            let p_world = if std == Some(0) {
                pelvis_pos
            } else if let Some(pm) = parent_m {
                let lp = [rest_k[i][0], rest_k[i][1], rest_k[i][2]];
                [
                    pm[0][0] * lp[0] + pm[0][1] * lp[1] + pm[0][2] * lp[2] + pm[0][3],
                    pm[1][0] * lp[0] + pm[1][1] * lp[1] + pm[1][2] * lp[2] + pm[1][3],
                    pm[2][0] * lp[0] + pm[2][1] * lp[1] + pm[2][2] * lp[2] + pm[2][3],
                ]
            } else {
                mat_pos(&rest_w[i])
            };
            mat_from_rp(&r_world, p_world)
        } else {
            let lm = key_matrix(&rest_k[i]);
            match parent_m {
                Some(pm) => mul(&pm, &lm),
                None => lm,
            }
        };
        out[i] = Some(m);
        m
    }
    let pelvis_pos = ds_pos(2);
    Some((0..bones.len()).map(|i| build(i, bones, &rest_k, &rest_w, &delta_r, pelvis_pos, &mut out)).collect())
}

/// World-space rotation delta of DS `Bip01_Head` (`ds_rel[8]`) relative to its Biped rest pose
/// (`+X = up`, `+Y = left`, `-Z = forward`).
fn ds_head_delta_rot(ds_head: &Mat) -> Option<Mat3> {
    let h_cur = mat_rot(ds_head);
    let c0 = norm3([h_cur[0][0], h_cur[1][0], h_cur[2][0]])?;
    let c1 = norm3([h_cur[0][1], h_cur[1][1], h_cur[2][1]])?;
    let fc = frame_from_two(c0, c1)?;
    let fr = frame_from_two([0.0, 1.0, 0.0], [1.0, 0.0, 0.0])?;
    Some(mul3(&fc, &transpose3(&fr)))
}

fn rest_world_of(bones: &[crate::spm2::Bone], mut idx: usize) -> Mat {
    let mut chain = Vec::new();
    let mut seen = 0;
    while idx < bones.len() && seen < bones.len() {
        chain.push(idx);
        seen += 1;
        match bones[idx].parent {
            Some(p) if (p as usize) < bones.len() && (p as usize) != idx => idx = p as usize,
            _ => break,
        }
    }
    let mut m = IDENTITY;
    for &i in chain.iter().rev() {
        m = mul(&m, &key_matrix(&bones[i].rest.map(f64::from)));
    }
    m
}

fn is_descendant(bones: &[crate::spm2::Bone], mut idx: usize, ancestor: usize) -> bool {
    let mut steps = 0;
    while idx < bones.len() && steps < bones.len() {
        steps += 1;
        match bones[idx].parent {
            Some(p) if (p as usize) == ancestor => return true,
            Some(p) if (p as usize) < bones.len() && (p as usize) != idx => idx = p as usize,
            _ => return false,
        }
    }
    false
}

fn mul3v(m: &Mat3, v: Vec3) -> Vec3 {
    [m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2], m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2], m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2]]
}

/// Overlays DS `Bip01_Head` world orientation (`ds_rel[8]`) onto the PS2 head bone (`standard == Some(2)`)
/// and propagates the incremental rotation around the head pivot to all descendants of the head bone (У5.10).
pub fn apply_ds_head_rot(bones: &[crate::spm2::Bone], world: &mut [Mat], ds_head: &Mat) -> bool {
    let Some(head_bi) = bones.iter().position(|b| b.standard == Some(2)) else {
        return false;
    };
    if head_bi >= world.len() {
        return false;
    }
    let Some(r_ds) = ds_head_delta_rot(ds_head) else {
        return false;
    };
    let r_rest_ps2 = mat_rot(&rest_world_of(bones, head_bi));
    let r_target = mul3(&r_ds, &r_rest_ps2);
    let r_cur = mat_rot(&world[head_bi]);
    let p_head = mat_pos(&world[head_bi]);
    let r_step = mul3(&r_target, &transpose3(&r_cur));
    world[head_bi] = mat_from_rp(&r_target, p_head);
    for i in 0..bones.len().min(world.len()) {
        if i != head_bi && is_descendant(bones, i, head_bi) {
            let r_new = mul3(&r_step, &mat_rot(&world[i]));
            let dp = mul3v(&r_step, sub3(mat_pos(&world[i]), p_head));
            world[i] = mat_from_rp(&r_new, [p_head[0] + dp[0], p_head[1] + dp[1], p_head[2] + dp[2]]);
        }
    }
    true
}

/// 3D angular difference (in degrees, `0..=180`) between the PS2 head bone's current world orientation
/// and DS `Bip01_Head` (`ds_rel[8]`) in character root space (KT У5.10).
pub fn head_angle_diff_deg(bones: &[crate::spm2::Bone], world: &[Mat], ds_head: &Mat) -> Option<f64> {
    let head_bi = bones.iter().position(|b| b.standard == Some(2))?;
    if head_bi >= world.len() {
        return None;
    }
    let r_ds = ds_head_delta_rot(ds_head)?;
    let r_rest_ps2 = mat_rot(&rest_world_of(bones, head_bi));
    let r_ps2 = mul3(&mat_rot(&world[head_bi]), &transpose3(&r_rest_ps2));
    let r_err = mul3(&r_ps2, &transpose3(&r_ds));
    let trace = r_err[0][0] + r_err[1][1] + r_err[2][2];
    let cos_t = ((trace - 1.0) * 0.5).clamp(-1.0, 1.0);
    Some(cos_t.acos().to_degrees())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joint(child: i16, next: i16, key: Key) -> Joint {
        Joint { is_bone_ref: false, key_no: 0, child, next, standard_joint: 0, init_key: key.map(|x| x as f32) }
    }

    #[test]
    fn synthesis_blends_and_ends_on_the_new_keys() {
        let (cur, new) = ([[0.0; 6]], [[1.0, 0.0, 0.0, 0.0, 0.5, 0.0]]);
        assert_eq!(synthesis(&cur, &new, 0), new.to_vec());
        let half = synthesis(&cur, &new, 6);
        assert!((half[0][0] - 0.5).abs() < 1e-12 && (half[0][4] - 0.25).abs() < 1e-12);
        // a turn of more than π/2 a frame takes the new value
        let far = synthesis(&[[0.0; 6]], &[[0.0, 0.0, 0.0, 20.0, 0.0, 0.0]], 6);
        assert_eq!(far[0][3], 20.0);
    }

    #[test]
    fn chain_composes_translations_and_rotations() {
        // root rotated 90° about Y (x → -z), child 1 unit along x
        let js = [joint(1, -1, [0.0, 0.0, 0.0, 0.0, std::f64::consts::FRAC_PI_2, 0.0]), joint(-1, -1, [1.0, 0.0, 0.0, 0.0, 0.0, 0.0])];
        let w = world(&js, &rest_keys(&js));
        assert_eq!(parents(&js), vec![-1, 0]);
        assert!(w[1][0][3].abs() < 1e-6 && (w[1][2][3] + 1.0).abs() < 1e-6);
        assert_eq!(identity()[1][1], 1.0);
    }

    #[test]
    fn pose_spm2_matches_gig_world() {
        let js = [
            Joint { is_bone_ref: false, key_no: 0, child: 1, next: -1, standard_joint: 0, init_key: [0.0, 8.0, 0.0, 0.0, 0.0, 0.0] },
            Joint { is_bone_ref: false, key_no: 0, child: -1, next: -1, standard_joint: 1, init_key: [0.0, 2.0, 0.0, 0.0, 0.0, 0.0] },
        ];
        let bones = [
            crate::spm2::Bone { parent: None, standard: Some(0), ds: Some(2), rest: [0.0, 8.0, 0.0, 0.0, 0.0, 0.0] },
            crate::spm2::Bone { parent: Some(0), standard: Some(1), ds: Some(3), rest: [0.0, 2.0, 0.0, 0.0, 0.0, 0.0] },
        ];
        let m = Motion {
            bone_type: 1,
            stp_table: vec![0, 1],
            flags: 0,
            range: 10,
            joints: vec![
                Some(super::super::gim::Joint {
                    flag: 0,
                    child: 1,
                    next: 255,
                    keys: vec![
                        super::super::gim::Key { frame: 0, flag: 0, pos: Some([0.0, 8.5, 0.0]), rot: [0.0, 0.0, 0.0] },
                        super::super::gim::Key { frame: 10, flag: 0, pos: Some([0.0, 9.5, 0.0]), rot: [0.0, std::f32::consts::FRAC_PI_2, 0.0] },
                    ],
                }),
                Some(super::super::gim::Joint {
                    flag: 1,
                    child: 255,
                    next: 255,
                    keys: vec![
                        super::super::gim::Key { frame: 0, flag: 0, pos: None, rot: [0.0, 0.0, 0.0] },
                        super::super::gim::Key { frame: 10, flag: 0, pos: None, rot: [0.4, 0.0, 0.0] },
                    ],
                }),
            ],
        };
        let w_gig = world(&js, &sample(&js, &m, 5.0, true));
        let w_spm = pose_spm2(&bones, &m, 5.0, true);
        assert_eq!(w_gig, w_spm);
    }

    #[test]
    fn retarget_ds_bones_reproduces_rest_pose_and_tracks_limb_swing() {
        let b = |parent: Option<u16>, standard: Option<u16>, pos: [f32; 3]| crate::spm2::Bone { parent, standard, ds: None, rest: [pos[0], pos[1], pos[2], 0.0, 0.0, 0.0] };
        // 15 core humanoid bones + 1 unpaired finger on l_hand (idx 8) + 1 cloth on spine (idx 1)
        let bones = vec![
            b(None, Some(0), [0.0, 9.0, 0.0]),       // 0: pelvis
            b(Some(0), Some(1), [0.0, 2.0, 0.0]),    // 1: spine (0,11,0)
            b(Some(1), Some(2), [0.0, 4.0, 0.0]),    // 2: head (0,15,0)
            b(Some(1), Some(3), [-1.3, 3.0, 0.0]),   // 3: r_upper_arm (-1.3,14,0)
            b(Some(3), Some(4), [-0.8, -3.0, 0.0]),  // 4: r_forearm (-2.1,11,0)
            b(Some(4), Some(5), [-0.2, -2.0, 0.0]),  // 5: r_hand (-2.3,9,0)
            b(Some(1), Some(7), [1.3, 3.0, 0.0]),    // 6: l_upper_arm (1.3,14,0)
            b(Some(6), Some(8), [0.8, -3.0, 0.0]),   // 7: l_forearm (2.1,11,0)
            b(Some(7), Some(9), [0.2, -2.0, 0.0]),   // 8: l_hand (2.3,9,0)
            b(Some(0), Some(11), [-1.0, 0.0, 0.0]),  // 9: r_thigh (-1,9,0)
            b(Some(9), Some(12), [0.0, -4.5, 0.0]),  // 10: r_calf (-1,4.5,0)
            b(Some(10), Some(13), [0.0, -3.0, 0.0]), // 11: r_foot (-1,1.5,0)
            b(Some(0), Some(14), [1.0, 0.0, 0.0]),   // 12: l_thigh (1,9,0)
            b(Some(12), Some(15), [0.0, -4.5, 0.0]), // 13: l_calf (1,4.5,0)
            b(Some(13), Some(16), [0.0, -3.0, 0.0]), // 14: l_foot (1,1.5,0)
            b(Some(8), Some(30), [0.0, -0.5, 0.1]),  // 15: unpaired finger on l_hand
            b(Some(1), Some(45), [0.0, 0.5, -1.0]),  // 16: unpaired cloth on spine
        ];
        let rest_k: Vec<Key> = bones.iter().map(|x| x.rest.map(f64::from)).collect();
        let rest_w = world_spm2(&bones, &rest_k);

        // Build DS rest matrices matching the PS2 rest positions (Biped head frame: +X=up, +Y=left, -Z=forward).
        let mut ds_rel = [IDENTITY; 21];
        for &(std, slot) in &DS_TO_PS2_STD {
            let bi = bones.iter().position(|x| x.standard == Some(std)).unwrap();
            ds_rel[slot] = rest_w[bi];
        }
        ds_rel[8] = [[0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 15.0], [0.0, 0.0, -1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

        // 1. Rest pose: exact match on all 17 bones (including unpaired finger & cloth).
        let got_rest = retarget_ds_bones(&bones, &ds_rel).unwrap();
        for (i, (g, w)) in got_rest.iter().zip(&rest_w).enumerate() {
            for r in 0..4 {
                for c in 0..4 {
                    assert!((g[r][c] - w[r][c]).abs() < 1e-9, "bone {i} [{r}][{c}]: got {} want {}", g[r][c], w[r][c]);
                }
            }
        }

        // 2. Swing left leg forward (+Z) by 45 deg around X at the hip: foot should track DS foot closely.
        let ang = std::f64::consts::FRAC_PI_4;
        let (s, c) = ang.sin_cos();
        let hip = mat_pos(&ds_rel[4]);
        let swing_x = |p: Vec3| -> Vec3 {
            let d = sub3(p, hip);
            [hip[0] + d[0], hip[1] + c * d[1] + s * d[2], hip[2] - s * d[1] + c * d[2]]
        };
        let calf_sw = swing_x(mat_pos(&ds_rel[5]));
        let foot_sw = swing_x(mat_pos(&ds_rel[6]));
        ds_rel[5][0][3] = calf_sw[0];
        ds_rel[5][1][3] = calf_sw[1];
        ds_rel[5][2][3] = calf_sw[2];
        ds_rel[6][0][3] = foot_sw[0];
        ds_rel[6][1][3] = foot_sw[1];
        ds_rel[6][2][3] = foot_sw[2];

        let got_step = retarget_ds_bones(&bones, &ds_rel).unwrap();
        let l_foot_got = mat_pos(&got_step[14]);
        let foot_err = dot3(sub3(l_foot_got, foot_sw), sub3(l_foot_got, foot_sw)).sqrt();
        assert!(foot_err < 1e-9, "left foot should track swung DS leg, err={foot_err}");

        // Finger remains rigidly attached to l_hand.
        let finger_dist = dot3(sub3(mat_pos(&got_step[15]), mat_pos(&got_step[8])), sub3(mat_pos(&got_step[15]), mat_pos(&got_step[8]))).sqrt();
        assert!((finger_dist - (0.5f64.hypot(0.1))).abs() < 1e-9);

        // 3. Non-humanoid (no pelvis std 0) returns None.
        assert!(retarget_ds_bones(&[b(None, None, [0.0; 3])], &ds_rel).is_none());
    }

    #[test]
    fn apply_ds_head_rot_aligns_head_and_descendants_within_tolerance() {
        let b = |parent: Option<u16>, standard: Option<u16>, pos: [f32; 3]| crate::spm2::Bone { parent, standard, ds: None, rest: [pos[0], pos[1], pos[2], 0.0, 0.0, 0.0] };
        let bones = vec![
            b(None, Some(0), [0.0, 9.0, 0.0]),     // 0: pelvis
            b(Some(0), Some(1), [0.0, 2.0, 0.0]),  // 1: spine
            b(Some(1), Some(2), [0.0, 4.0, 0.0]),  // 2: head (0,15,0)
            b(Some(2), Some(50), [0.0, 1.2, 0.5]), // 3: head child (hat/hair)
        ];
        let rest_k: Vec<Key> = bones.iter().map(|x| x.rest.map(f64::from)).collect();
        let mut world = world_spm2(&bones, &rest_k);

        // Rotate DS head by yaw +35 deg around Y, then pitch -20 deg around X.
        let yaw = 35.0f64.to_radians();
        let pitch = (-20.0f64).to_radians();
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let ry: Mat3 = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
        let rx: Mat3 = [[1.0, 0.0, 0.0], [0.0, cp, -sp], [0.0, sp, cp]];
        let r_turn = mul3(&ry, &rx);
        let biped_rest: Mat3 = [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]];
        let ds_head = mat_from_rp(&mul3(&r_turn, &biped_rest), [0.0, 15.0, 0.0]);

        // Before overlay: angular diff should be significant (~39.7 deg).
        let before_err = head_angle_diff_deg(&bones, &world, &ds_head).unwrap();
        assert!(before_err > 35.0 && before_err < 45.0, "unexpected before_err={before_err}");

        // Pure yaw check: 30 deg yaw alone should report exactly 30 deg.
        let (s30, c30) = 30.0f64.to_radians().sin_cos();
        let ds_yaw30 = mat_from_rp(&mul3(&[[c30, 0.0, s30], [0.0, 1.0, 0.0], [-s30, 0.0, c30]], &biped_rest), [0.0, 15.0, 0.0]);
        assert!((head_angle_diff_deg(&bones, &world, &ds_yaw30).unwrap() - 30.0).abs() < 1e-6);

        // Apply overlay: angular diff drops to ~0 deg, head pos preserved, child rotates rigidly around head.
        assert!(apply_ds_head_rot(&bones, &mut world, &ds_head));
        let after_err = head_angle_diff_deg(&bones, &world, &ds_head).unwrap();
        assert!(after_err < 1e-6, "after_err={after_err}");
        assert_eq!(mat_pos(&world[2]), [0.0, 15.0, 0.0]);
        let child_off = sub3(mat_pos(&world[3]), mat_pos(&world[2]));
        let want_off = mul3v(&r_turn, [0.0, f64::from(1.2f32), f64::from(0.5f32)]);
        for a in 0..3 {
            assert!((child_off[a] - want_off[a]).abs() < 1e-9, "child axis {a}: got {} want {}", child_off[a], want_off[a]);
        }
    }

    #[test]
    fn ds_node_to_ps2_std_maps_hand_and_head_attachment_nodes() {
        let b = |standard: Option<u16>| crate::spm2::Bone { parent: None, standard, ds: None, rest: [0.0; 6] };
        let bones = vec![b(Some(0)), b(Some(2)), b(Some(5)), b(Some(9))];
        assert_eq!(ds_node_to_ps2_std(16), Some(5)); // Bip01_R_Hand -> r_hand
        assert_eq!(ds_node_to_ps2_std(12), Some(9)); // Bip01_L_Hand -> l_hand
        assert_eq!(ds_node_to_ps2_std(8), Some(2)); // Bip01_Head -> head
        assert_eq!(ds_node_to_ps2_std(0), None); // world_root
        assert_eq!(attach_bone_index(&bones, 16), Some(2));
        assert_eq!(attach_bone_index(&bones, 12), Some(3));
        assert_eq!(attach_bone_index(&bones, 7), Some(1)); // Bip01_Neck -> head
        assert_eq!(attach_bone_index(&bones, 20), None);
    }
}
