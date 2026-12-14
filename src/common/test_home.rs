//! No test touches the person's real home: before any test runs, HOME and the XDG folders point into a scratch folder of this test process, so every path worked out from them (settings, reports waiting, the done mark, caches) is there too, whoever works it out.

use std::path::PathBuf;

/// The scratch home of this test process, under the target folder, which is never the person's own data.
pub fn scratch_home() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-home").join(std::process::id().to_string())
}

/// Runs before `main`, while the process has one thread, so no test sees the real home. The real one is kept as REAL_HOME for the tests that read it on purpose.
extern "C" fn isolate() {
    if let (Some(real), None) = (std::env::var_os("HOME"), std::env::var_os("REAL_HOME")) {
        std::env::set_var("REAL_HOME", real);
    }
    let home = scratch_home();
    let _ = std::fs::create_dir_all(&home);
    std::env::set_var("HOME", &home);
    for (var, under) in [("XDG_CONFIG_HOME", ".config"), ("XDG_DATA_HOME", ".local/share"), ("XDG_CACHE_HOME", ".cache"), ("XDG_STATE_HOME", ".local/state")] {
        std::env::set_var(var, home.join(under));
    }
    // SAFETY: registers a plain function with no arguments.
    unsafe { libc::atexit(remove) };
}

/// The folder is named by process, so a child that ends removes only its own.
extern "C" fn remove() {
    let _ = std::fs::remove_dir_all(scratch_home());
}

#[used]
#[link_section = ".init_array"]
static ISOLATE_BEFORE_MAIN: extern "C" fn() = isolate;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::files::{cache_home, config_home, config_path, data_home, home, trindle_conf, trindle_config};

    #[test]
    fn no_path_of_the_person_is_in_the_real_home_during_tests() {
        let real = PathBuf::from(std::env::var_os("REAL_HOME").or_else(|| std::env::var_os("HOME")).expect("the real home is kept as REAL_HOME while tests run"));
        let scratch = scratch_home();
        let worked_out = [
            ("home", home()), ("config_home", config_home()), ("data_home", data_home()), ("cache_home", cache_home()),
            ("config_path", config_path("welcome-done")), ("trindle_config", trindle_config()), ("trindle_conf", trindle_conf()),
            ("reports", crate::common::reports::pending_dir()), ("state", home().join(".local/state")),
        ];
        for (what, path) in worked_out {
            assert!(path.starts_with(&scratch), "{what} is {path:?}, not in the scratch home {scratch:?}");
            assert!(!path.starts_with(real.join(".local")) && !path.starts_with(real.join(".config")) && !path.starts_with(real.join(".cache")), "{what} is in the real home {real:?}");
        }
        assert_ne!(home(), real);
    }
}
