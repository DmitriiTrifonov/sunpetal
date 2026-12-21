//! The game's data, shared by the runtime and the data builder: the ROM's file system, the LZ10
//! compression, the dialogue scripts and the translation that goes into them (docs/TRANSLATION-RECON.md).
pub mod anim;
pub mod audio;
pub mod catalog;
pub mod container;
pub mod delta;
pub mod dsrom;
pub mod fingerprint;
pub mod fontgen;
pub mod lz10;
pub mod models;
pub mod modpack;
pub mod nftr;
pub mod nitrofs;
pub mod pack2d;
pub mod ps2;
pub mod report;
pub mod script;
pub mod spm2;
pub mod tools;
pub mod translate;
pub mod video;
