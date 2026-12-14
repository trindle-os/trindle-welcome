//! The English sheets use the words other desktops use (Trindle's spec/english-style.md, rule 15): space and maximum, not "room"; nothing that gives up, goes, stays, wants or lets go. Every message of the English sheets is read, comments skipped.

use std::path::Path;

/// Phrases that never belong in the English, found as whole words, whatever the case.
const BANNED: [&str; 30] = [
    "room for", "make room", "making room", "no room", "has room", "have room", "much work", "for good", "gave up", "gives up",
    "let go", "in a moment", "left it where", "stay where", "stays as it is", "where should they go",
    "just now", "very welcome", "strangers", "wouldn't install", "wants to", "waits there", "router refused", "good to know", "done for now", "ask me", "the trash", "trash", "yes, ask", "under crash reports",
];

/// Messages that may hold a banned phrase: (key, phrase, why). None yet.
const ALLOWED: &[(&str, &str, &str)] = &[];

/// Whether `phrase` stands in `line` as whole words.
fn found(line: &str, phrase: &str) -> bool {
    let lower = line.to_lowercase();
    lower.match_indices(phrase).any(|(at, _)| {
        let before = lower[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let after = lower[at + phrase.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        before && after
    })
}

/// The lines of the messages in a sheet, each with its key.
fn lines_of(text: &str) -> Vec<(String, String)> {
    let mut key = String::new();
    let mut out = Vec::new();
    for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
        if !line.starts_with(char::is_whitespace) {
            if let Some((k, v)) = line.split_once('=') {
                key = k.trim().to_string();
                out.push((key.clone(), v.to_string()));
            }
        } else {
            out.push((key.clone(), line.to_string()));
        }
    }
    out
}

#[test]
fn the_english_sheets_hold_none_of_the_banned_phrases() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang/en");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "ftl")).collect();
    files.sort();
    assert!(files.len() >= 2, "read no English sheets");
    let mut bad = Vec::new();
    for file in files {
        let name = file.file_name().unwrap().to_string_lossy().to_string();
        for (key, words) in lines_of(&std::fs::read_to_string(&file).unwrap()) {
            for phrase in BANNED.iter().filter(|p| found(&words, p)) {
                if !ALLOWED.iter().any(|(k, p, _)| *k == key && p == phrase) {
                    bad.push(format!("{name}: {key}: \"{phrase}\""));
                }
            }
        }
    }
    assert!(bad.is_empty(), "the English uses words other desktops do not (rule 15): {bad:#?}");
}

#[test]
fn a_banned_phrase_is_found_only_as_whole_words() {
    assert!(found("The middle has room for 12.", "room for"));
    assert!(found("Deletes it FOR GOOD.", "for good"));
    assert!(!found("A roomy view for goods.", "room for"));
    assert!(lines_of("# has room for\nkey = fine\n    more words\n").iter().all(|(k, _)| k == "key"));
}
