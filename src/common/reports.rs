//! The mark that help with fixing Trindle is on or off, and the reports waiting to be sent.

use std::path::{Path, PathBuf};

use super::files::home;

pub const OFFER_KEY: &str = "report_offer";

pub fn pending_dir() -> PathBuf {
    home().join(".local/state/trindle/reports")
}

pub fn forget_pending(dir: &Path) -> usize {
    let mut n = 0;
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if f.path().extension().is_some_and(|e| e == "json") && std::fs::remove_file(f.path()).is_ok() {
            n += 1;
        }
    }
    n
}
