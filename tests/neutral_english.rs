//! English words never address or talk about the reader: no you, your, we, our, I, this or these.

use std::fs;
use std::path::Path;

const BANNED: [&str; 12] = ["you", "your", "yours", "yourself", "i", "we", "our", "ours", "my", "this", "these", "let"];

fn strip_placeables(line: &str) -> String {
    let (mut out, mut depth) = (String::new(), 0);
    for c in line.chars() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn english_words_hold_none_of_the_banned_words() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang/en");
    let mut found = Vec::new();
    let mut files = 0;
    for entry in fs::read_dir(&dir).unwrap().flatten() {
        files += 1;
        let text = fs::read_to_string(entry.path()).unwrap();
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with('#')) {
            let line = strip_placeables(line);
            let value = line.split_once('=').map_or(line.as_str(), |(_, v)| v);
            for word in value.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
                if BANNED.iter().any(|b| word.eq_ignore_ascii_case(b)) {
                    found.push(format!("{}:{}: {word}", entry.file_name().to_string_lossy(), n + 1));
                }
            }
        }
    }
    assert!(files >= 2, "read no English words files");
    assert!(found.is_empty(), "banned words in English: {found:#?}");
}
