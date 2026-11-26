//! The switches of the native modules (docs/NATIVE-ENGINE-PLAN.md). `SUNPETAL_NATIVE=1` turns them all on, together; a
//! module's own variable overrides it (`SUNPETAL_NATIVE_LOAD=0` leaves that one to the game, `=1` takes it alone).
//! Off by default in the runtime (tools, tests: the ARM code is the parity reference); the app turns the umbrella on by
//! `set_default(true)` (K-247, the author's word 2026-11-26), and `SUNPETAL_NATIVE=0` still takes it back to ARM.

use std::sync::atomic::{AtomicBool, Ordering};

static DEFAULT: AtomicBool = AtomicBool::new(false);

/// What `SUNPETAL_NATIVE` means when it is not set: the app says on, the tools leave it off.
pub fn set_default(on: bool) {
    DEFAULT.store(on, Ordering::Relaxed);
}

/// Whether the module whose variable is `name` is on.
pub fn on(name: &str) -> bool {
    match std::env::var(name) {
        Ok(v) if v == "1" => true,
        Ok(v) if v == "0" => false,
        _ => all(),
    }
}

/// `SUNPETAL_NATIVE=1`: every module on; `=0` every module off; unset: the default (`set_default`).
pub fn all() -> bool {
    match std::env::var("SUNPETAL_NATIVE") {
        Ok(v) if v == "1" => true,
        Ok(v) if v == "0" => false,
        _ => DEFAULT.load(Ordering::Relaxed),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_modules_follow_the_umbrella_unless_set() {
        // one test body: the environment is the process's
        std::env::remove_var("SUNPETAL_NATIVE");
        std::env::remove_var("SUNPETAL_NATIVE_T1");
        assert!(!super::on("SUNPETAL_NATIVE_T1"));
        std::env::set_var("SUNPETAL_NATIVE", "1");
        assert!(super::on("SUNPETAL_NATIVE_T1"));
        std::env::set_var("SUNPETAL_NATIVE_T1", "0");
        assert!(!super::on("SUNPETAL_NATIVE_T1"));
        std::env::remove_var("SUNPETAL_NATIVE");
        std::env::set_var("SUNPETAL_NATIVE_T1", "1");
        assert!(super::on("SUNPETAL_NATIVE_T1"));
        std::env::remove_var("SUNPETAL_NATIVE_T1");
        // the app's default: on unless the umbrella says 0
        super::set_default(true);
        assert!(super::on("SUNPETAL_NATIVE_T1"));
        std::env::set_var("SUNPETAL_NATIVE", "0");
        assert!(!super::on("SUNPETAL_NATIVE_T1"));
        std::env::remove_var("SUNPETAL_NATIVE");
        super::set_default(false);
        assert!(!super::on("SUNPETAL_NATIVE_T1"));
    }
}
