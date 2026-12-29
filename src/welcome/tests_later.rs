//! Tests for Firefox going in after the tour, on a made-up computer.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::later::{finish, Computer, Kept, Wish};

fn scratch(tag: &str) -> PathBuf {
    let dir = crate::common::test_home::scratch_home().join(format!("later-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn wanted(dir: &Path) -> Kept {
    let kept = Kept::under(dir);
    kept.change(|_| Wish::Wanted(0));
    kept
}

fn launcher(dir: &Path) -> PathBuf {
    dir.join("autostart/trindle-welcome-browser.desktop")
}

struct Made<'a> {
    flatpak: bool,
    offline: Cell<u32>,
    has: Option<bool>,
    works: bool,
    did: RefCell<Vec<&'static str>>,
    during: Box<dyn Fn() + 'a>,
}

fn made<'a>() -> Made<'a> {
    Made { flatpak: true, offline: Cell::new(0), has: Some(false), works: true, did: RefCell::default(), during: Box::new(|| {}) }
}

impl Computer for Made<'_> {
    fn flatpak(&self) -> bool {
        self.flatpak
    }
    fn online(&self) -> bool {
        self.offline.get() == 0
    }
    fn has_firefox(&self) -> Option<bool> {
        self.has
    }
    fn install(&self) -> bool {
        self.did.borrow_mut().push("install");
        (self.during)();
        self.works
    }
    fn remove(&self) -> bool {
        self.did.borrow_mut().push("remove");
        true
    }
    fn wait(&self, _: Duration) -> bool {
        self.did.borrow_mut().push("wait");
        self.offline.set(self.offline.get().saturating_sub(1));
        true
    }
}

#[test]
fn it_waits_for_a_network_goes_in_once_and_is_a_favourite() {
    let dir = scratch("network");
    let kept = wanted(&dir);
    let text = std::fs::read_to_string(launcher(&dir)).expect("started again at the next login while it is wanted");
    assert!(text.contains("\nExec=trindle-welcome --browser\n") && text.contains("\nName=Install Firefox\n"), "{text}");
    let c = Made { offline: Cell::new(2), ..made() };
    finish(&kept, &c);
    assert_eq!(*c.did.borrow(), ["wait", "wait", "install"]);
    assert_eq!(kept.wish(), Wish::Done);
    assert!(!launcher(&dir).exists());
    assert!(std::fs::read_to_string(dir.join("trindle/favourites")).unwrap().contains("org.mozilla.firefox.desktop"));
    let again = made();
    finish(&kept, &again);
    assert!(again.did.borrow().is_empty(), "removed later, it stays away");
}

#[test]
fn nothing_goes_in_unless_it_is_wanted() {
    for wish in [Wish::Unasked, Wish::Done, Wish::Refused, Wish::GivenUp] {
        let dir = scratch("settled");
        let kept = Kept::under(&dir);
        kept.change(|_| wish);
        assert_eq!(kept.wish(), wish, "it reads back");
        let c = made();
        finish(&kept, &c);
        assert!(c.did.borrow().is_empty() && !launcher(&dir).exists(), "{wish:?}");
    }
    let dir = scratch("damaged");
    std::fs::create_dir_all(dir.join("trindle")).unwrap();
    for text in ["wanted", "wanted -1", "wanted 1 2", "yes", "\u{0}"] {
        std::fs::write(dir.join("trindle/welcome-browser"), text).unwrap();
        assert_eq!(Kept::under(&dir).wish(), Wish::Done, "{text:?}");
    }
}

#[test]
fn a_no_given_while_it_goes_in_takes_it_off_again() {
    let dir = scratch("no");
    let kept = wanted(&dir);
    let c = Made { during: Box::new(|| { Kept::under(&dir).change(|_| Wish::Refused); }), ..made() };
    finish(&kept, &c);
    assert_eq!(*c.did.borrow(), ["install", "remove"]);
    assert_eq!(kept.wish(), Wish::Refused);
    assert!(!dir.join("trindle/favourites").exists());
}

#[test]
fn one_that_never_goes_in_is_tried_twice_a_login_and_then_given_up() {
    let dir = scratch("never");
    let kept = wanted(&dir);
    let c = Made { works: false, has: None, ..made() };
    finish(&kept, &c);
    assert_eq!(*c.did.borrow(), ["install", "wait", "install"]);
    assert_eq!(kept.wish(), Wish::Wanted(2));
    assert!(launcher(&dir).exists(), "again at the next login");
    for _ in 0..10 {
        finish(&kept, &c);
    }
    assert_eq!(c.did.borrow().iter().filter(|d| **d == "install").count(), 10);
    assert_eq!(kept.wish(), Wish::GivenUp);
    assert!(!launcher(&dir).exists());
}

#[test]
fn one_already_in_is_done_and_without_flatpak_nothing_is_tried() {
    let dir = scratch("in");
    let kept = wanted(&dir);
    let c = Made { has: Some(true), ..made() };
    finish(&kept, &c);
    assert!(c.did.borrow().is_empty());
    assert_eq!(kept.wish(), Wish::Done);
    let kept = wanted(&dir);
    let c = Made { flatpak: false, ..made() };
    finish(&kept, &c);
    assert!(c.did.borrow().is_empty());
    assert_eq!(kept.wish(), Wish::Wanted(0));
}

#[test]
fn a_launcher_taken_out_of_the_login_list_stays_out_while_it_is_tried() {
    let dir = scratch("taken-out");
    let kept = wanted(&dir);
    std::fs::remove_file(launcher(&dir)).unwrap();
    finish(&kept, &Made { works: false, ..made() });
    assert!(!launcher(&dir).exists());
}

#[test]
fn flatpaks_list_is_read_with_whose_each_app_is() {
    let list = crate::store::catalogue::installed_in("org.mozilla.firefox\tuser\t1\ncom.brave.Browser\tsystem\t2\n\n");
    assert_eq!((list.len(), list["org.mozilla.firefox"].0.as_str(), list["com.brave.Browser"].0.as_str()), (2, "user", "system"));
}
