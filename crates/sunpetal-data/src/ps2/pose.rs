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
    if cnt == 0 {
        return new.to_vec();
    }
    let w = f64::from(cnt) / f64::from(SYNTH_FRAMES);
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
    bones
        .iter()
        .map(|b| Joint {
            is_bone_ref: false,
            key_no: 0,
            child: -1,
            next: -1,
            standard_joint: b.standard.map_or(-1, |s| s as i16),
            init_key: b.rest,
        })
        .collect()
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
}
