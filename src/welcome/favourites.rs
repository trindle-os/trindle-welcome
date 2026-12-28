//! The desktop's Favourites, which the ring and the bar show.

use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use crate::common::files::{read_small, write_text};

use super::pages::first_apps;

const LIST: &str = "favourites";
const ADDED: &str = "welcome-favourited";
const MOST: usize = 12;
const HEADER: &str = "# Trindle ring favourites, in order round the ring from twelve o'clock.";
const HEADER_MARK: &str = "# Trindle ring favo";
const STARTING: [&str; 2] = ["trindle-folders.desktop", "trindle-drives.desktop"];
const RENAMED: [(&str, &str); 3] = [
    ("trindle-disks.desktop", "trindle-drives.desktop"),
    ("trindle-store.desktop", "trindle-apps.desktop"),
    ("trindle-files.desktop", "trindle-folders.desktop"),
];

pub(super) fn add_browsers(dir: &Path, installed: &[String]) {
    let browsers = first_apps().swap_remove(0).2;
    let launchers: Vec<String> = installed.iter().filter(|id| browsers.iter().any(|(b, _)| b == id))
        .map(|id| format!("{id}.desktop")).collect();
    if !launchers.is_empty() {
        let _ = add(dir, &launchers);
    }
}

fn read(file: &Path) -> Result<String> {
    if std::fs::symlink_metadata(file).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(Error::new(ErrorKind::InvalidInput, "a link is not followed"));
    }
    read_small(file)
}

fn listed(text: &str) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let id = RENAMED.iter().find(|(old, _)| *old == line).map_or(line, |(_, new)| new);
        if !ids.iter().any(|i| i == id) {
            ids.push(id.to_string());
        }
    }
    if !text.lines().any(|l| l.starts_with(HEADER_MARK)) {
        for (n, start) in STARTING.iter().enumerate() {
            if !ids.iter().any(|i| i == start) {
                ids.insert(n.min(ids.len()), start.to_string());
            }
        }
    }
    ids
}

fn add(dir: &Path, launchers: &[String]) -> Result<()> {
    let (list, note) = (dir.join(LIST), dir.join(ADDED));
    let (mut ids, before) = (listed(&read(&list)?), read(&note)?);
    let mut added = before.clone();
    let mut changed = false;
    for launcher in launchers {
        if before.lines().any(|l| l == launcher) {
            continue;
        }
        if !ids.contains(launcher) {
            if ids.len() >= MOST {
                continue;
            }
            ids.push(launcher.clone());
            changed = true;
        }
        added = format!("{added}{launcher}\n");
    }
    write_text(&note, &added)?;
    if changed {
        let text: String = std::iter::once(HEADER).chain(ids.iter().map(String::as_str)).flat_map(|l| [l, "\n"]).collect();
        if let Err(e) = write_text(&list, &text) {
            write_text(&note, &before)?;
            return Err(e);
        }
    }
    Ok(())
}
