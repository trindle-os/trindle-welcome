//! Tests for adding a browser installed from the Welcome to the desktop's Favourites, in a scratch settings folder.

use std::path::{Path, PathBuf};

use super::*;

const HEADER: &str = "# Trindle ring favourites, in order round the ring from twelve o'clock.\n";
const BRAVE: &str = "com.brave.Browser.desktop";

fn scratch(tag: &str) -> PathBuf {
    let dir = crate::common::test_home::scratch_home().join(format!("favourites-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// A whole install of `ids` in a Welcome opened afresh, as the window goes through it.
fn install_in(dir: &Path, ids: &[&str], ok: bool) {
    let mut w = Welcome::new(None, false);
    w.settings = dir.to_path_buf();
    w.begin(ids.iter().map(|i| i.to_string()).collect());
    w.installed_now(ok, String::new());
}

fn list(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("favourites")).unwrap_or_default()
}

fn keep(dir: &Path, text: &str) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join("favourites"), text).unwrap();
}

#[test]
fn a_browser_is_added_once_after_the_entries_already_there() {
    let dir = scratch("once");
    keep(&dir, &format!("{HEADER}b.desktop\na.desktop\n"));
    install_in(&dir, &["com.brave.Browser"], true);
    install_in(&dir, &["com.brave.Browser"], true);
    assert_eq!(list(&dir), format!("{HEADER}b.desktop\na.desktop\n{BRAVE}\n"));
}

#[test]
fn a_browser_taken_off_stays_off() {
    let dir = scratch("off");
    install_in(&dir, &["com.brave.Browser"], true);
    keep(&dir, &format!("{HEADER}a.desktop\n"));
    install_in(&dir, &["com.brave.Browser", "org.mozilla.firefox"], true);
    assert_eq!(list(&dir), format!("{HEADER}a.desktop\norg.mozilla.firefox.desktop\n"));
}

#[test]
fn a_list_not_yet_written_keeps_the_starting_favourites() {
    let dir = scratch("new");
    install_in(&dir, &["com.brave.Browser"], true);
    assert_eq!(list(&dir), format!("{HEADER}trindle-folders.desktop\ntrindle-drives.desktop\n{BRAVE}\n"));
}

#[test]
fn an_app_that_is_no_browser_and_a_failed_install_add_nothing() {
    let dir = scratch("other");
    install_in(&dir, &["org.signal.Signal", "org.gimp.GIMP"], true);
    install_in(&dir, &["com.brave.Browser"], false);
    assert!(!dir.join("favourites").exists());
}

#[test]
fn a_full_list_is_left_alone() {
    let dir = scratch("full");
    let full: String = std::iter::once(HEADER.to_string()).chain((0..12).map(|n| format!("app{n}.desktop\n"))).collect();
    keep(&dir, &full);
    install_in(&dir, &["com.brave.Browser"], true);
    assert_eq!(list(&dir), full);
    keep(&dir, HEADER);
    install_in(&dir, &["com.brave.Browser"], true);
    assert_eq!(list(&dir), format!("{HEADER}{BRAVE}\n"), "one that found no room is added when there is some");
}

#[test]
fn a_linked_list_or_note_is_refused() {
    for linked in ["favourites", "welcome-favourited"] {
        let dir = scratch(linked);
        std::fs::create_dir_all(&dir).unwrap();
        let elsewhere = dir.join("elsewhere");
        std::fs::write(&elsewhere, HEADER).unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join(linked)).unwrap();
        install_in(&dir, &["com.brave.Browser"], true);
        assert_eq!(std::fs::read_to_string(&elsewhere).unwrap(), HEADER);
        assert!(std::fs::symlink_metadata(dir.join(linked)).unwrap().file_type().is_symlink());
        assert!(!list(&dir).contains(BRAVE));
    }
}
