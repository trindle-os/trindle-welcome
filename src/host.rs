//! What Welcome tells the toolkit about itself: its words and the person's choices, read from the files Trindle keeps them in.

use crate::toolkit::host::{Act, Host};
use crate::toolkit::ui::Labels;
use trindle_toolkit::common::files::{home, read_env, trindle_conf};

struct Welcome;

/// The Flatpak switch: it starts a step as administrator, so only the person's own press does it.
pub(crate) const FLATPAK_SWITCH: &str = "trindle-welcome-flatpak-on";

/// The firewall choice, which starts a step as administrator in the same way.
pub(crate) const FIREWALL_CHOICE: &str = "trindle-welcome-firewall";

/// Trindle's own icon set, as the main program names it, so the Welcome's
/// icons are drawn even before Trindle has pointed GTK's setting at its theme.
const OWN_ICONS: &str = "Trindle-Circle";

fn setting(key: &str) -> String {
    read_env(&trindle_conf()).get(key).cloned().unwrap_or_default()
}

/// Where Trindle keeps the marks of its own helpers, under the home folder: the name its `common/own_helpers.rs` writes.
const OWN_HELPERS: &str = ".local/state/trindle/own-helpers";

fn reader_on() -> bool {
    reader_marked(&home().join(OWN_HELPERS))
}

/// Whether the marks file has the screen reader's line.
fn reader_marked(file: &std::path::Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|t| t.lines().any(|l| l.trim() == "screen-reader"))
}

impl Host for Welcome {
    fn labels(&self) -> Labels {
        if reader_on() {
            Labels::Always
        } else if setting("labels_stay") == "on" {
            Labels::WhilePointing
        } else {
            Labels::Brief
        }
    }

    fn own_icon_set(&self) -> Option<&'static str> {
        Some(OWN_ICONS)
    }

    fn moving(&self) -> bool {
        std::env::var("TRINDLE_DRAWING").ok().as_deref() != Some("light")
    }

    fn asks_only_the_person(&self, _name: &str) -> bool {
        false
    }

    fn act(&self, act: &str) -> Act {
        if act == FLATPAK_SWITCH || act == FIREWALL_CHOICE { Act::PersonsOwn } else { Act::Unknown }
    }

    fn reader_switched_on(&self) -> bool {
        reader_on()
    }

    fn words(&self) -> &'static [(&'static str, &'static str)] {
        include!(concat!(env!("OUT_DIR"), "/english.rs"))
    }

    fn language(&self) -> Option<String> {
        Some(setting("language")).filter(|s| !s.trim().is_empty())
    }
}

/// Gives the toolkit Welcome's answers. Called before `main`, and so before every test.
pub extern "C" fn set() {
    crate::toolkit::host::set(&Welcome);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Welcome is a first-run tour, not an app: its window shows no version.
    #[test]
    fn the_welcome_shows_no_version() {
        assert_eq!(Welcome.version(), None);
    }

    /// A rename once turned the file's name into one nothing writes, so the tour never knew the screen reader was on.
    #[test]
    fn the_screen_reader_is_found_in_the_file_trindle_writes() {
        assert_eq!(OWN_HELPERS, ".local/state/trindle/own-helpers");
        let dir = std::env::temp_dir().join(format!("trindle-welcome-own-helpers-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("own-helpers");
        assert!(!reader_marked(&file), "no file, no screen reader");
        std::fs::write(&file, "on-screen-keyboard\n").unwrap();
        assert!(!reader_marked(&file));
        std::fs::write(&file, "on-screen-keyboard\nscreen-reader\n").unwrap();
        assert!(reader_marked(&file));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
