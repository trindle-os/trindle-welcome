//! No test reads the real clock: tests pass times in and count steps. A timing run is `#[ignore]`d and only run by hand.

use std::path::{Path, PathBuf};

const CLOCK: [&str; 5] = ["Instant::now", "SystemTime::now", "thread::sleep", ".elapsed()", "Local::now"];

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let path = e.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|x| x == "rs") {
            found.push(path);
        }
    }
}

/// The test code of a file: all of a test file, or the `#[cfg(test)]` module of any other.
fn test_code(path: &Path, text: &str) -> String {
    let name = path.file_name().unwrap().to_string_lossy();
    if name.starts_with("tests") || path.components().any(|c| c.as_os_str() == "tests") {
        return text.to_string();
    }
    text.find("#[cfg(test)]\nmod tests {").map_or(String::new(), |at| text[at..].to_string())
}

/// Each test, and the code between tests, without the `#[ignore]`d timing runs.
fn counted(code: &str) -> Vec<&str> {
    let mut parts = code.split("#[test]");
    let mut kept = vec![parts.next().unwrap_or("")];
    for part in parts {
        let body_end = part.find("\n}\n").map_or(part.len(), |e| e + 3);
        if !part.trim_start().starts_with("#[ignore") {
            kept.push(&part[..body_end]);
        }
        kept.push(&part[body_end..]);
    }
    kept
}

#[test]
fn no_test_reads_the_real_clock() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("tests"), &mut files);
    let me = root.join("tests/no_real_clock.rs");
    let mut wrong = Vec::new();
    for path in files.iter().filter(|p| **p != me) {
        let text = std::fs::read_to_string(path).unwrap();
        for part in counted(&test_code(path, &text)) {
            for word in CLOCK.iter().filter(|w| part.contains(*w)) {
                wrong.push(format!("{}: {word}", path.strip_prefix(root).unwrap().display()));
            }
        }
    }
    assert!(files.len() > 20, "only {} files found", files.len());
    assert!(wrong.is_empty(), "tests read the real clock:\n{}", wrong.join("\n"));
}
