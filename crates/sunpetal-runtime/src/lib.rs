//! Runtime of statically recompiled Nintendo DS programs: the Rust side of the ABI
//! that generated C code calls (docs/ABI.md, include/sunpetal_abi.h).
pub mod abi;
#[cfg(feature = "debug-tools")]
pub mod audio_render;
pub mod bios;
#[cfg(feature = "debug-tools")]
pub mod console;
pub mod dialogmodel;
#[cfg(feature = "debug-tools")]
pub mod dialogue;
#[cfg(feature = "debug-tools")]
pub mod evn;
pub mod interp;
pub mod machine;
pub mod nativearm9;
pub mod nativecam;
pub mod nativecamera;
pub mod nativechar;
pub mod nativedialog;
pub mod nativedraw;
pub mod nativeend;
pub mod nativeflag;
pub mod nativefont;
pub mod nativefx;
pub mod nativeinput;
pub mod nativeload;
pub mod nativemath;
pub mod nativeov1;
pub mod nativeov3;
pub mod nativeov4;
pub mod nativeov5;
pub mod nativeov6;
pub mod nativeroom;
pub mod nativesave;
pub mod nativesound;
pub mod nativestep;
pub mod nativetext;
pub mod nativethin;
pub mod nativeui;
#[cfg(feature = "debug-tools")]
pub mod nativewalk;
pub mod nativeworld;
pub mod nds;
pub mod savefile;
#[cfg(feature = "debug-tools")]
pub mod scene;
pub mod sched;
#[cfg(feature = "debug-tools")]
pub mod script;
#[cfg(feature = "debug-tools")]
pub mod scriptvm;
pub mod selftest;
pub mod services;
pub mod ultaudio;
pub mod ultface;
pub mod ultlight;
pub mod ultpost;
pub mod ultvideo;
pub use sunpetal_data::nitrofs;
#[cfg(feature = "debug-tools")]
pub mod session;

pub use abi::{modules, ArmModule, Cpu};
pub use machine::{machine, Hardware, Machine, NoHardware};

use std::ffi::CStr;

/// The generated module called `name` (`ARM9`, `ARM9_OV1`, `ARM7`, ...).
pub fn module(name: &str) -> Option<&'static ArmModule> {
    modules().into_iter().find(|m| unsafe { CStr::from_ptr(m.name) }.to_bytes() == name.as_bytes())
}

/// Calls the recompiled function at `key` (address, bit 0 for Thumb) of the active module of
/// `cpu.cpu` with the registers as they are; the function returns to `cpu.r[14]`.
pub fn call(cpu: &mut Cpu, key: u32) {
    unsafe { services::arm_call(cpu, key) }
}
