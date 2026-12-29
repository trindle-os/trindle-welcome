//! A browser for a computer that has none.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::common::files::data_home;
use crate::common::run;
use crate::toolkit::event::Loop;
use crate::toolkit::t;

use super::install::Tour;
use super::later::Wish;
use super::pages::first_apps;
use super::{Ask, refused, Welcome};

pub(super) const FIREFOX: &str = "org.mozilla.firefox";

const LINKS: &str = "x-scheme-handler/https";
const MOST: usize = 2000;
const LONGEST: u64 = 1 << 16;

pub(super) fn places() -> Vec<PathBuf> {
    let system = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let mut dirs = vec![data_home(), data_home().join("flatpak/exports/share"), "/var/lib/flatpak/exports/share".into()];
    dirs.extend(std::env::split_paths(&system));
    dirs
}

pub(super) fn opens_links(places: &[PathBuf]) -> bool {
    places.iter().filter_map(|dir| std::fs::read_dir(dir.join("applications")).ok())
        .flat_map(|files| files.flatten().take(MOST))
        .any(|f| f.path().extension().is_some_and(|x| x == "desktop") && is_for_links(&f.path()))
}

fn is_for_links(launcher: &Path) -> bool {
    if !std::fs::metadata(launcher).is_ok_and(|m| m.is_file()) {
        return false;
    }
    let mut text = Vec::new();
    let _ = std::fs::File::open(launcher).map(|f| f.take(LONGEST).read_to_end(&mut text));
    String::from_utf8_lossy(&text).lines().filter_map(|l| l.strip_prefix("MimeType="))
        .any(|kinds| kinds.split(';').any(|k| k.trim() == LINKS))
}

pub(super) fn is_browser(id: &str) -> bool {
    first_apps()[0].2.iter().any(|(b, _)| *b == id)
}

pub(super) fn take_off(tour: &impl Tour, argv: &[&str], events: &Loop) {
    let (hold, tour) = (events.hold(), tour.clone());
    run::capture(argv, None, move |ok, _, err| {
        tour.tell(|s| s.taken_off((!ok).then(|| refused(&err, t!("welcome-flatpak-refused")))));
        drop(hold);
    });
}

impl Welcome {
    pub(super) fn meet_browser(&mut self) {
        let Some(kept) = self.kept.as_ref().filter(|_| self.flatpak) else { return };
        self.standing = match kept.wish() {
            Wish::Wanted(_) => true,
            Wish::Unasked if self.first && !self.other_browser => {
                self.fresh = matches!(kept.change(|w| if w == Wish::Unasked { Wish::Wanted(0) } else { w }), Wish::Wanted(_));
                self.fresh
            }
            _ => false,
        };
        if self.standing {
            self.picked.insert(FIREFOX.into());
        }
    }

    fn wish(&self, to: impl FnOnce(Wish) -> Wish) {
        if let Some(kept) = &self.kept {
            kept.change(to);
        }
    }

    pub(super) fn found_installed(&mut self, list: Option<HashMap<String, (String, String)>>) {
        let Some(list) = list else { return };
        self.own_firefox = list.get(FIREFOX).is_some_and(|(whose, _)| whose == "user");
        self.installed = list.into_keys().collect();
        let had = self.fresh && !self.pressed && !self.installing() && self.installed.iter().any(|id| is_browser(id));
        self.goes &= self.own_firefox;
        if had || self.installed.contains(FIREFOX) {
            self.picked.remove(FIREFOX);
            self.wish(super::later::went_in);
        }
    }

    pub(super) fn found_catalogue(&mut self, known: HashSet<String>, icons: HashMap<String, PathBuf>) {
        self.icons = icons;
        self.picked.retain(|id| known.contains(id));
        self.known = Some(known);
    }

    pub(super) fn can_take_off(&self, id: &str) -> bool {
        id == FIREFOX && self.own_firefox && self.installed.contains(FIREFOX)
    }

    pub(super) fn firefox_pressed(&mut self) {
        self.pressed = true;
        self.goes = false;
        let Some(kept) = self.kept.as_ref().filter(|_| self.standing) else { return };
        if self.picked.contains(FIREFOX) {
            kept.change(|_| Wish::Wanted(0));
        } else if kept.change(|w| if w == Wish::Done { w } else { Wish::Refused }) == Wish::Done {
            self.goes = true;
            self.ask(Ask::Look);
        }
    }

    pub(super) fn begin_take_off(&mut self) {
        self.goes = false;
        self.going = true;
        self.browser_said = None;
    }

    pub(super) fn taken_off(&mut self, why: Option<String>) {
        self.going = false;
        if why.is_none() {
            self.installed.remove(FIREFOX);
            self.own_firefox = false;
            self.wish(|_| Wish::Refused);
        }
        self.browser_said = why;
    }
}
