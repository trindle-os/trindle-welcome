//! The few pieces the Welcome shares with Trindle: the install icon's name and a list of names in words.

use crate::toolkit::t;

pub const INSTALL_ICON: &str = "folder-download-symbolic";

/// Names in a sentence: "a, b and c".
pub fn in_words(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => t!("welcome-settings-common-and", rest = rest.join(t!("welcome-settings-common-list-comma")), last = last),
    }
}
