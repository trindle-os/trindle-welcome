//! What Welcome tells the toolkit about itself.

use crate::toolkit::host::{Act, Host};
use crate::toolkit::ui::Labels;
use trindle_toolkit::common::files::{home, read_env, trindle_conf};

struct Welcome;

pub(crate) const FLATPAK_SWITCH: &str = "trindle-welcome-flatpak-on";

pub(crate) const FIREWALL_CHOICE: &str = "trindle-welcome-firewall";

const OWN_ICONS: &str = "Trindle-Circle";

fn setting(key: &str) -> String {
    read_env(&trindle_conf()).get(key).cloned().unwrap_or_default()
}

const OWN_HELPERS: &str = ".local/state/trindle/own-helpers";

fn reader_on() -> bool {
    reader_marked(&home().join(OWN_HELPERS))
}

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

pub extern "C" fn set() {
    crate::toolkit::host::set(&Welcome);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_welcome_shows_no_version() {
        assert_eq!(Welcome.version(), None);
    }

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
