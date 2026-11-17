//! No message key in Welcome's word files may exist in Trindle's own, since both install into one folder.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn keys(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "ftl") {
            for line in fs::read_to_string(&path).unwrap_or_default().lines() {
                if let Some((k, _)) = line.split_once('=') {
                    let k = k.trim();
                    if !k.is_empty() && !k.starts_with(['#', '-', '[', '*', '.']) && !k.contains(char::is_whitespace) {
                        out.push((k.to_string(), path.display().to_string()));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn no_welcome_key_is_also_a_trindle_key() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let theirs_dir = here.join("../trindle/share/lang/en");
    if !theirs_dir.is_dir() {
        eprintln!("skipped: ../trindle is not beside this folder");
        return;
    }
    let theirs: HashSet<String> = keys(&theirs_dir).into_iter().map(|(k, _)| k).collect();
    assert!(!theirs.is_empty(), "read no keys from Trindle's words");
    let mut clashes = Vec::new();
    for lang in fs::read_dir(here.join("share/lang")).unwrap().flatten() {
        for (k, file) in keys(&lang.path()) {
            if theirs.contains(&k) {
                clashes.push(format!("{k} in {file}"));
            }
        }
    }
    assert!(clashes.is_empty(), "keys also in Trindle's words: {clashes:?}");
}
