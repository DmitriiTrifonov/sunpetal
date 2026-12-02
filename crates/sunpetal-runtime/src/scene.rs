//! The scene frame (K-228, `docs/NATIVE-RENDER-SEAM.md`): what the game gave the 3D engine in one frame, one level
//! above the polygons — camera and the models drawn (which model and mesh, which bone slot, where, how many
//! polygons). Read from the running machine; nothing is changed. The seam a free camera and the PS2 models
//! work at, instead of patches on the GX stream.
use crate::nds::debug;

pub const VIEW: u32 = 0x0207_1108; // 4x3, 1.19.12 (`nativecam.rs`)
pub const PROJ: u32 = 0x0207_10C4; // 4x4

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneItem {
    /// The DS model and mesh names; `None`: polygons whose source is not a known file (a batch not sent by DMA).
    pub model: Option<(String, String)>,
    pub mesh: u16,
    /// The matrix-stack slot of the last MTX_RESTORE before it: the bone of a skinned model (255: none).
    pub slot: u8,
    pub polys: u32,
    /// The position matrix (view * model) at its first batch, 4x4, 1.19.12.
    pub pos: [i32; 16],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneFrame {
    pub view: [i32; 12],
    pub proj: [i32; 16],
    pub items: Vec<SceneItem>,
    /// The frame's 3D stream in pieces (Э4.2.2), empty unless the capture is on (`set_capture`).
    pub stream: Vec<Piece>,
}

/// The 3D engine's state as a display list from a file begins (Э4.2.2): what the game's code set before it. A list
/// itself only sends geometry and picks bones (`MTX_RESTORE`); everything else is here (`docs/NATIVE-RENDER-SEAM.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchState {
    pub mtx_mode: u32,
    /// Projection, position, vector (normals), texture matrices, 4x4, 1.19.12.
    pub proj: [i32; 16],
    pub pos: [i32; 16],
    pub vec: [i32; 16],
    pub tex: [i32; 16],
    /// The position and vector stacks' 32 slots (the bones `MTX_RESTORE` picks), and the stack pointer.
    pub stk_pos: Vec<[i32; 16]>,
    pub stk_vec: Vec<[i32; 16]>,
    pub sp_pos: u32,
    /// `POLYGON_ATTR` (as it goes to the next BEGIN_VTXS), `TEXIMAGE_PARAM`, `PLTT_BASE`.
    pub attr: u32,
    pub tex_param: u32,
    pub pltt_base: u32,
    /// Diffuse, ambient, specular, emission; the vertex colour; the 4 lights' vectors and colours.
    pub material: [[u8; 3]; 4],
    pub color: [u8; 3],
    pub light_vec: [[i32; 3]; 4],
    pub light_col: [[u8; 3]; 4],
    pub shine_table_on: bool,
    /// The last vertex (`VTX_DIFF` and the rest build on it), normal and texture coordinates, as given and as used.
    pub vtx: [i16; 3],
    pub normal: [i16; 3],
    pub raw_tc: [i16; 2],
    pub tc: [i16; 2],
}

/// Э4.2.3: the frame's lists replayed alone, each against what it gave in the stream.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Replay {
    /// The frame's polygons, those of its lists, those the replay gave the same.
    pub polys: usize,
    pub list_polys: usize,
    pub same_polys: usize,
    pub lists: usize,
    pub same: usize,
    /// The lists that differ: address, polygons in the stream, polygons replayed, the first that differs.
    pub differ: Vec<(u32, usize, usize, usize)>,
}

/// A piece of the frame's stream (Э4.2.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// Words a DMA sent from `start` on, and the state at the first: a model file's display list, `model` naming it.
    /// `polys`: the frame's first polygon the piece gave (they run to the next piece's).
    /// `data`: the words as they came (a list from a file is the file's; the rest is whatever the DMA read).
    List { start: u32, words: u32, model: Option<(String, String)>, state: Box<BatchState>, polys: u32, data: Vec<u32> },
    /// Commands the game's code wrote itself: (command, parameters). `begins`: for each `BEGIN_VTXS` among them,
    /// the FIFO words that followed it (up to 6) — a short list the code copied out of a file, known by them.
    Raw { cmds: Vec<(u8, Vec<u32>)>, polys: u32, begins: Vec<Vec<u32>> },
}

impl Piece {
    pub fn polys(&self) -> u32 {
        match self {
            Piece::List { polys, .. } | Piece::Raw { polys, .. } => *polys,
        }
    }
}

static CAPTURE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Turns the stream's capture on or off (from the next frame built); also on with `SUNPETAL_SCENE_CAPTURE=1`.
pub fn set_capture(on: bool) {
    CAPTURE.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn capturing() -> bool {
    static ENV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    CAPTURE.load(std::sync::atomic::Ordering::Relaxed)
        || *ENV.get_or_init(|| std::env::var_os("SUNPETAL_SCENE_CAPTURE").is_some_and(|v| v == "1"))
        || render_mode() != RenderMode::Off
}

/// Э4.2.4, `SUNPETAL_SCENE_RENDER`: the frame's polygon lists rebuilt from its stream (`1`), or rebuilt and only
/// compared with the stream's, the differences counted on stderr (`check`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderMode {
    Off,
    On,
    Check,
}

pub fn render_mode() -> RenderMode {
    static MODE: std::sync::OnceLock<RenderMode> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("SUNPETAL_SCENE_RENDER").as_deref() {
        Ok("1") => RenderMode::On,
        Ok("check") => RenderMode::Check,
        _ => RenderMode::Off,
    })
}

fn words<const N: usize>(addr: u32) -> [i32; N] {
    let b = debug::peek(addr, N * 4).unwrap_or_else(|| vec![0; N * 4]);
    std::array::from_fn(|i| i32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]))
}

impl SceneFrame {
    /// The frame the 3D engine draws now.
    pub fn capture() -> SceneFrame {
        let items = debug::frame_models()
            .into_iter()
            .map(|(m, polys, slot, pos)| SceneItem { mesh: m.as_ref().map_or(0, |m| m.mesh), model: m.map(|m| (m.model, m.mesh_name)), slot, polys, pos })
            .collect();
        SceneFrame { view: words(VIEW), proj: words(PROJ), items, stream: debug::frame_stream() }
    }

    /// Of the stream: (lists from a file, lists with a model's name, raw pieces, words in lists, raw commands).
    pub fn stream_counts(&self) -> (usize, usize, usize, u32, usize) {
        let mut c = (0, 0, 0, 0, 0);
        for p in &self.stream {
            match p {
                Piece::List { words, model, .. } => {
                    c.0 += 1;
                    c.1 += model.is_some() as usize;
                    c.3 += words;
                }
                Piece::Raw { cmds, .. } => {
                    c.2 += 1;
                    c.4 += cmds.len();
                }
            }
        }
        c
    }

    /// FNV-1a over everything in the frame: equal frames, equal hashes.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut eat = |b: &[u8]| {
            for x in b {
                h = (h ^ *x as u64).wrapping_mul(0x100_0000_01b3);
            }
        };
        for v in self.view.iter().chain(self.proj.iter()) {
            eat(&v.to_le_bytes());
        }
        for it in &self.items {
            if let Some((a, b)) = &it.model {
                eat(a.as_bytes());
                eat(b"\0");
                eat(b.as_bytes());
            }
            eat(&[0, it.slot]);
            eat(&it.mesh.to_le_bytes());
            eat(&it.polys.to_le_bytes());
            for v in &it.pos {
                eat(&v.to_le_bytes());
            }
        }
        for p in &self.stream {
            match p {
                Piece::List { start, words, model, state, polys, .. } => {
                    eat(&[1]);
                    eat(&polys.to_le_bytes());
                    eat(&start.to_le_bytes());
                    eat(&words.to_le_bytes());
                    if let Some((a, b)) = model {
                        eat(a.as_bytes());
                        eat(b"\0");
                        eat(b.as_bytes());
                    }
                    eat(format!("{:?}", state).as_bytes());
                }
                Piece::Raw { cmds, polys, .. } => {
                    eat(&[2]);
                    eat(&polys.to_le_bytes());
                    for (c, p) in cmds {
                        eat(&[*c]);
                        for v in p {
                            eat(&v.to_le_bytes());
                        }
                    }
                }
            }
        }
        h
    }

    /// Polygons that belong to a known model.
    pub fn named_polys(&self) -> u32 {
        self.items.iter().filter(|i| i.model.is_some()).map(|i| i.polys).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_follows_every_field() {
        let item = SceneItem { model: Some(("a".into(), "b".into())), mesh: 1, slot: 2, polys: 3, pos: [0; 16] };
        let f = SceneFrame { view: [0; 12], proj: [0; 16], items: vec![item.clone()], stream: vec![] };
        let mut g = f.clone();
        assert_eq!(f.hash(), g.hash());
        g.items[0].pos[15] = 4096;
        assert_ne!(f.hash(), g.hash());
        g = f.clone();
        g.view[0] = 1;
        assert_ne!(f.hash(), g.hash());
        assert_eq!(f.named_polys(), 3);
    }

    #[test]
    fn the_stream_counts_and_hashes_its_pieces() {
        let state = BatchState {
            mtx_mode: 2,
            proj: [0; 16],
            pos: [0; 16],
            vec: [0; 16],
            tex: [0; 16],
            stk_pos: vec![[0; 16]; 32],
            stk_vec: vec![[0; 16]; 32],
            sp_pos: 0,
            attr: 0,
            tex_param: 0,
            pltt_base: 0,
            material: [[0; 3]; 4],
            color: [31; 3],
            light_vec: [[0; 3]; 4],
            light_col: [[0; 3]; 4],
            shine_table_on: false,
            vtx: [0; 3],
            normal: [0; 3],
            raw_tc: [0; 2],
            tc: [0; 2],
        };
        let list = Piece::List { start: 0x0210_0000, words: 40, model: Some(("room".into(), "m0".into())), state: Box::new(state), polys: 0, data: vec![0; 40] };
        let raw = Piece::Raw { cmds: vec![(0x29, vec![0x1F00_00C0]), (0x40, vec![0])], polys: 0, begins: vec![vec![]] };
        let f = SceneFrame { view: [0; 12], proj: [0; 16], items: vec![], stream: vec![raw, list] };
        assert_eq!(f.stream_counts(), (1, 1, 1, 40, 2));
        let mut g = f.clone();
        if let Piece::List { state, .. } = &mut g.stream[1] {
            state.attr = 1;
        }
        assert_ne!(f.hash(), g.hash(), "the state is part of the frame");
    }
}
