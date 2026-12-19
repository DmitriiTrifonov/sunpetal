//! DS movie playback seam (У8.5, `docs/ULTIMATE-IMPORT.md`): intercepts the ARM9 movie engine
//! entry points (`MOVIE_START` `0x0202_05A9` and `MOVIE_STOP` `0x0202_0921`, Thumb), which are
//! called by both the boot/intro overlay (`arm9_ov6`) and the `<PLAYMOVIE>` overlay (`arm9_ov5`)
//! in both ARM and `SUNPETAL_NATIVE=1` modes.
//!
//! Emits [`MovieEvent::Start`] / [`MovieEvent::End`] to the registered sink and, when
//! `SUNPETAL_VIDEO_LOG=1`, logs `[video] <name> start|end vb=<N> path=<P>` to stderr.
use crate::abi::Cpu;
use crate::services::{call_original, mem_read8};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// ARM9 movie player entry points (Thumb entry keys, shared by `arm9_ov5` and `arm9_ov6`).
const MOVIE_START: u32 = 0x0202_05A9;
const MOVIE_STOP: u32 = 0x0202_0921;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MovieEvent {
    Start {
        /// Full DS ROM path passed to `MOVIE_START` (e.g. `"Move/movie00.vx"`).
        path: String,
        /// Short stem name (e.g. `"movie00"`).
        name: String,
        /// Movie work struct pointer in ARM9 RAM (pairs `Start` with `End`).
        work: u32,
    },
    End {
        path: String,
        name: String,
        work: u32,
    },
}

pub type MovieSink = Box<dyn FnMut(u64, MovieEvent) + Send>;

static SINK: OnceLock<Mutex<Option<MovieSink>>> = OnceLock::new();
static ACTIVE: OnceLock<Mutex<HashMap<u32, (String, String)>>> = OnceLock::new();

fn sink_cell() -> &'static Mutex<Option<MovieSink>> {
    SINK.get_or_init(|| Mutex::new(None))
}

fn active_map() -> &'static Mutex<HashMap<u32, (String, String)>> {
    ACTIVE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Whether `SUNPETAL_ULT_VIDEO` is enabled (`1`, or any value other than empty/`0`).
pub fn enabled() -> bool {
    std::env::var("SUNPETAL_ULT_VIDEO").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// Whether `SUNPETAL_VIDEO_LOG` is enabled (`1`, or any value other than empty/`0`).
pub fn log_enabled() -> bool {
    std::env::var("SUNPETAL_VIDEO_LOG").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// Whether a movie event sink is currently registered.
pub fn has_sink() -> bool {
    sink_cell().lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_some()
}

/// Whether the movie hooks should be installed at boot.
pub fn wanted() -> bool {
    enabled() || log_enabled() || has_sink()
}

/// Registers (or clears) the movie event callback.
pub fn set_sink(sink: Option<MovieSink>) {
    *sink_cell().lock().unwrap_or_else(std::sync::PoisonError::into_inner) = sink;
}

/// Clears active movie tracking (e.g. on reboot).
pub fn reset() {
    active_map().lock().unwrap_or_else(std::sync::PoisonError::into_inner).clear();
}

/// Extracts the short lowercase stem name from a DS movie path (e.g. `"Move/movie00.vx"` -> `"movie00"`).
pub fn movie_name(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = base.strip_suffix(".vx").or_else(|| base.strip_suffix(".VX")).unwrap_or(base);
    stem.to_ascii_lowercase()
}

/// Installs the `MOVIE_START` and `MOVIE_STOP` observer hooks. Returns the number of hooks.
pub fn install() -> usize {
    reset();
    crate::machine(|m| {
        m.override_fn(9, MOVIE_START, movie_start_hook);
        m.override_fn(9, MOVIE_STOP, movie_stop_hook);
    });
    2
}

fn emit(vb: u64, ev: MovieEvent) {
    if log_enabled() {
        match &ev {
            MovieEvent::Start { path, name, work } => {
                eprintln!("[video] {} start vb={} path={} work={:#010x}", name, vb, path, work);
            }
            MovieEvent::End { path, name, work } => {
                eprintln!("[video] {} end vb={} path={} work={:#010x}", name, vb, path, work);
            }
        }
    }
    let mut guard = sink_cell().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(sink) = guard.as_mut() {
        sink(vb, ev);
    }
}

unsafe fn read_cstr(c: *mut Cpu, mut addr: u32, max_len: usize) -> String {
    if addr == 0 {
        return String::new();
    }
    let mut bytes = Vec::new();
    for _ in 0..max_len {
        let b = (mem_read8(c, addr) & 0xFF) as u8;
        if b == 0 {
            break;
        }
        bytes.push(b);
        addr = addr.wrapping_add(1);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Records a movie start from `MOVIE_START` (`r1 = work`, `r2 = path_ptr`).
/// Called both from the ARM observer hook and from native `nativearm9::part0::fn_020205a8`.
pub(crate) unsafe fn note_start(c: *mut Cpu) {
    if !wanted() {
        return;
    }
    let work = (*c).r[1];
    let path_ptr = (*c).r[2];
    let path = read_cstr(c, path_ptr, 128);
    let name = movie_name(&path);
    let vb = crate::nds::vblanks();
    active_map().lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(work, (path.clone(), name.clone()));
    emit(vb, MovieEvent::Start { path, name, work });
}

unsafe extern "C" fn movie_start_hook(c: *mut Cpu) {
    note_start(c);
    call_original(c, MOVIE_START);
}

unsafe extern "C" fn movie_stop_hook(c: *mut Cpu) {
    let work = (*c).r[0];
    let vb = crate::nds::vblanks();
    let active = active_map().lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&work);
    call_original(c, MOVIE_STOP);
    if let Some((path, name)) = active {
        emit(vb, MovieEvent::End { path, name, work });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movie_name_extracts_lowercase_stem() {
        assert_eq!(movie_name("Move/movie00.vx"), "movie00");
        assert_eq!(movie_name("/Move/movie01.VX"), "movie01");
        assert_eq!(movie_name("Move\\movie_pda52.vx"), "movie_pda52");
        assert_eq!(movie_name("movie00"), "movie00");
    }
}
