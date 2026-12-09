//! American English (share/lang/en-US) holds only the lines that differ from the British English in share/lang/en.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use trindle_toolkit::lang::{folder_files, load, tags_of, Bundle, Catalogue};

/// Beginnings of the British words the American folder replaces, and whole words that are British alone.
const BRITISH_STARTS: [&str; 22] = ["colour", "licence", "grey", "favour", "centre", "aeroplane", "cancell", "catalogue", "dialogue", "behaviour", "travell",
                                    "labell", "organis", "recognis", "minimis", "maximis", "customis", "initialis", "synchronis", "personalis", "authoris", "optimis"];
const BRITISH_WORDS: [&str; 7] = ["bin", "tick", "ticks", "whilst", "amongst", "towards", "learnt"];

fn lang_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang")
}

/// The words of each message in the `.ftl` files of `dir`, by key, without the names of values.
fn message_words(dir: &str) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    for (_, text) in folder_files(&lang_dir().join(dir)) {
        let mut key = None;
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=').filter(|(k, _)| !k.is_empty() && !k.starts_with(char::is_whitespace) && !k.starts_with('#')) {
                key = Some(k.trim().to_string());
                all.insert(k.trim().to_string(), v.to_string());
            } else if let (Some(k), true) = (&key, line.starts_with(char::is_whitespace)) {
                all.get_mut(k).unwrap().push_str(&format!("\n{line}"));
            }
        }
    }
    all.values_mut().for_each(|v| {
        let mut out = String::new();
        let mut rest = v.as_str();
        while let Some(i) = rest.find('$') {
            out.push_str(&rest[..i]);
            let tail = &rest[i + 1..];
            rest = &tail[tail.find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).unwrap_or(tail.len())..];
        }
        out.push_str(rest);
        *v = out;
    });
    all
}

/// The British form `text` holds, if any.
fn british(text: &str) -> Option<String> {
    let low = text.to_lowercase();
    low.split(|c: char| !c.is_alphabetic()).find(|w| BRITISH_STARTS.iter().any(|b| w.starts_with(b)) || BRITISH_WORDS.contains(w)).map(str::to_string)
}

#[test]
fn the_american_folder_has_no_british_form_and_only_keys_english_has() {
    let (en, us) = (message_words("en"), message_words("en-US"));
    assert!(!us.is_empty(), "the American folder holds lines");
    for (key, words) in &us {
        assert!(en.contains_key(key), "en-US has {key}, which en does not");
        assert!(british(words).is_none(), "en-US {key} has the British form {:?}", british(words));
        assert_ne!(words, &en[key], "en-US {key} is the same as English, so it need not be there");
    }
}

#[test]
fn every_english_line_with_a_british_form_has_an_american_line() {
    let (en, us) = (message_words("en"), message_words("en-US"));
    let missing: Vec<_> = en.iter().filter(|(k, w)| british(w).is_some() && !us.contains_key(*k)).map(|(k, _)| k.as_str()).collect();
    assert!(missing.is_empty(), "English lines with a British form and no en-US line: {missing:?}");
}

#[test]
fn the_british_check_sees_the_forms_and_leaves_ordinary_words() {
    assert_eq!(british("What each colour means").as_deref(), Some("colour"));
    assert_eq!(british("Couldn't read the catalogue.").as_deref(), Some("catalogue"));
    assert_eq!(british("Empty the bin").as_deref(), Some("bin"));
    assert!(british("Raise the noise, otherwise promise").is_none());
}

/// What the Welcome shows for `key` when the person's language is `locale`.
fn shown(locale: &str, key: &str) -> &'static str {
    let english: Vec<(String, String)> = folder_files(&lang_dir().join("en"));
    let files: Vec<(&str, &str)> = english.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    Catalogue::new(load(&tags_of(locale), &[lang_dir()]), Bundle::from_files("en", &files)).plain(key)
}

#[test]
fn english_uk_and_english_us_each_show_their_own_spelling_and_us_falls_back_to_english() {
    assert_eq!(shown("en_GB.UTF-8", "welcome-marks-key"), "What each colour means");
    assert_eq!(shown("en_US.UTF-8", "welcome-marks-key"), "What each color means");
    assert_eq!(shown("en_US.UTF-8", "welcome-plugins-now"), "Available now", "a line en-US lacks is English");
}
