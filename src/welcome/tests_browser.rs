//! Tests for Firefox being first among the browsers and ticked from the start of the first tour, and for what its tick does.

use std::path::PathBuf;

use super::browser::FIREFOX;
use super::later::{Kept, Wish};
use super::pages::first_apps;
use super::*;

const BRAVE: &str = "com.brave.Browser";

fn scratch(tag: &str) -> PathBuf {
    let dir = crate::common::test_home::scratch_home().join(format!("browser-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn tour(dir: &std::path::Path, first: bool, other: bool) -> Welcome {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.settings = dir.join("trindle");
    w.kept = Some(Kept::under(dir));
    w.first = first;
    w.other_browser = other;
    w.meet_browser();
    w.go_to(PAGES.iter().position(|p| *p == Page::Apps).expect("the apps page"));
    w
}

fn list(ids: &[&str]) -> Option<HashMap<String, (String, String)>> {
    Some(ids.iter().map(|i| (i.to_string(), ("user".to_string(), "1".to_string()))).collect())
}

fn picked(w: &Welcome) -> Vec<&str> {
    w.picked.iter().map(String::as_str).collect()
}

fn wish(dir: &std::path::Path) -> Wish {
    Kept::under(dir).wish()
}

fn installs(w: &Welcome) -> Vec<Vec<String>> {
    w.asked.iter().filter_map(|a| if let Ask::Install(ids) = a { Some(ids.clone()) } else { None }).collect()
}

#[test]
fn firefox_is_first_and_the_other_browsers_follow_in_name_order() {
    let names: Vec<&str> = first_apps()[0].2.iter().map(|(_, name)| *name).collect();
    assert_eq!(names[0], "Firefox");
    assert!(names[1..].is_sorted(), "{names:?}");
}

#[test]
fn the_first_tour_has_firefox_ticked_and_noted_at_once() {
    let dir = scratch("first");
    let mut w = tour(&dir, true, false);
    assert_eq!(picked(&w), [FIREFOX], "before anything has been read");
    assert_eq!(wish(&dir), Wish::Wanted(0), "so closing it the next moment still ends with a browser");
    w.found_installed(None);
    assert_eq!(picked(&w), [FIREFOX], "a failed look changes nothing");
    w.found_installed(list(&[]));
    assert!(w.view().said().contains(&"Chosen: Firefox.".to_string()));
    w.update(Msg::Main);
    assert_eq!((w.main_words(), w.enter().is_none()), ("Install the chosen apps", true), "Enter never installs");
    assert!(installs(&w).is_empty());
    w.update(Msg::Main);
    assert_eq!(installs(&w), [vec![FIREFOX.to_string()]]);
    w.installed_now(false, "no".into());
    assert_eq!(wish(&dir), Wish::Wanted(0), "one that failed is still wanted");
    w.update(Msg::Retry);
    w.installed_now(true, String::new());
    assert_eq!(wish(&dir), Wish::Done);
}

#[test]
fn unticked_firefox_is_refused_there_and_then_and_ticked_again_is_wanted() {
    let dir = scratch("untick");
    let mut w = tour(&dir, true, false);
    w.update(Msg::Pick(FIREFOX.into()));
    assert!(picked(&w).is_empty());
    assert_eq!(wish(&dir), Wish::Refused);
    w.found_installed(list(&[]));
    assert!(picked(&w).is_empty(), "it stays so");
    w.update(Msg::Main);
    assert_eq!(w.main_words(), "Next");
    w.update(Msg::Pick(FIREFOX.into()));
    assert_eq!(wish(&dir), Wish::Wanted(0));
    w.update(Msg::Pick(FIREFOX.into()));
    drop(w);
    assert!(picked(&tour(&dir, false, false)).is_empty(), "nor does the tour opened again tick it");
}

#[test]
fn both_pages_of_apps_say_the_apps_are_flatpaks_from_flathub() {
    for page in [Page::Apps, Page::MoreApps] {
        for desk in [Desk::Bar, Desk::Ring(1)] {
            let says = page.sentence(desk);
            assert!(says.contains("Flatpak") && says.contains("Flathub"), "{page:?}: {says}");
        }
    }
}

#[test]
fn another_browser_ticked_beside_it_means_both() {
    let dir = scratch("both");
    let mut w = tour(&dir, true, false);
    w.update(Msg::Pick(BRAVE.into()));
    w.found_installed(list(&[]));
    assert_eq!(picked(&w), [BRAVE, FIREFOX]);
    assert_eq!(wish(&dir), Wish::Wanted(0));
}

#[test]
fn a_computer_with_a_browser_or_a_tour_opened_again_has_none_ticked() {
    let dir = scratch("there");
    assert!(picked(&tour(&dir, true, true)).is_empty(), "a program from elsewhere is a browser");
    assert!(picked(&tour(&dir, false, false)).is_empty(), "opened again");
    assert_eq!(wish(&dir), Wish::Unasked);
    for there in [BRAVE, FIREFOX] {
        let dir = scratch("there-flatpak");
        let mut w = tour(&dir, true, false);
        w.found_installed(list(&[there]));
        assert!(picked(&w).is_empty(), "{there}");
        assert_eq!(wish(&dir), Wish::Done, "{there}");
    }
}

#[test]
fn without_flatpak_nothing_is_wanted_until_it_is_switched_on() {
    let dir = scratch("flatpak");
    let mut w = Welcome::new(None, false);
    (w.kept, w.first, w.flatpak) = (Some(Kept::under(&dir)), true, false);
    w.meet_browser();
    assert_eq!((picked(&w).len(), wish(&dir)), (0, Wish::Unasked));
    w.update(Msg::FlatpakDone(true, None));
    assert_eq!((picked(&w), wish(&dir)), (vec![FIREFOX], Wish::Wanted(0)));
}

#[test]
fn a_catalogue_without_firefox_leaves_it_unticked() {
    let mut w = tour(&scratch("catalogue"), true, false);
    w.found_catalogue([BRAVE.to_string()].into_iter().collect(), HashMap::new());
    assert!(picked(&w).is_empty(), "never one the page does not show");
}

fn unticking(dir: &std::path::Path, also: Option<&str>) -> Welcome {
    Kept::under(dir).change(|_| Wish::Done);
    let mut w = tour(dir, false, false);
    w.found_installed(list(&[FIREFOX]));
    assert!(w.view().said().contains(&"button: Firefox, chosen".to_string()), "{:?}", w.view().said());
    w.update(Msg::Pick(FIREFOX.into()));
    if let Some(also) = also {
        w.update(Msg::Pick(also.into()));
    }
    w.update(Msg::Main);
    w
}

#[test]
fn unticked_firefox_comes_off_only_once_the_browser_in_its_place_is_in() {
    let dir = scratch("swap");
    let mut w = unticking(&dir, Some(BRAVE));
    assert!(w.view().said().contains(&"Chosen: Brave. Firefox will be removed.".to_string()));
    w.update(Msg::Main);
    assert_eq!(installs(&w), [vec![BRAVE.to_string()]]);
    w.installed_now(false, "no".into());
    assert!(!w.going, "the new one did not go in, so nobody is left with none");
    w.update(Msg::Retry);
    assert!(w.installed_now(true, String::new()), "now it comes off");
    w.taken_off(None);
    assert!(!w.installed.contains(FIREFOX) && w.installed.contains(BRAVE));
    assert_eq!(wish(&dir), Wish::Refused);
}

#[test]
fn firefox_comes_off_only_when_told_and_a_failure_says_why() {
    let dir = scratch("off");
    let mut w = unticking(&dir, None);
    assert_eq!(w.main_words(), "Remove Firefox");
    for leave in [Msg::Next, Msg::Close] {
        w.update(leave);
        assert!(!w.asked.contains(&Ask::TakeOff), "leaving takes nothing off");
    }
    let mut w = unticking(&dir, None);
    w.update(Msg::Pick(FIREFOX.into()));
    assert_eq!(w.main_words(), "Next", "ticked again, it stays");
    let mut w = unticking(&dir, None);
    w.online = false;
    w.update(Msg::Main);
    assert!(w.asked.contains(&Ask::TakeOff), "it needs no network");
    w.taken_off(Some("Busy.".into()));
    assert!(w.installed.contains(FIREFOX));
    assert!(w.view().said().contains(&"Trindle couldn't remove Firefox. Busy.".to_string()));
}

#[test]
fn a_failed_removal_is_shown_after_an_install_too() {
    let mut w = unticking(&scratch("both-ways"), Some(BRAVE));
    w.update(Msg::Main);
    w.installed_now(true, String::new());
    w.taken_off(Some("Busy.".into()));
    assert!(w.view().said().contains(&"Trindle couldn't remove Firefox. Busy.".to_string()), "{:?}", w.view().said());
}

impl super::install::Tour for Rc<RefCell<Welcome>> {
    fn tell<R>(&self, call: impl FnOnce(&mut Welcome) -> R) -> Option<R> {
        Some(call(&mut self.borrow_mut()))
    }
}

#[test]
fn firefox_still_comes_off_when_the_window_closes_while_the_new_browser_goes_in() {
    let dir = scratch("closed");
    let mut w = unticking(&dir, Some(BRAVE));
    w.update(Msg::Main);
    let events = Loop::new();
    run::hand_back_to(&events);
    let tour = Rc::new(RefCell::new(w));
    super::install::install(&tour, &["sleep", "0.2"], &["sleep", "0.2"], &events);
    events.quit();
    events.run();
    let w = tour.borrow();
    assert!(w.installed.contains(BRAVE), "{:?}", w.install);
    assert!(!w.going && !w.installed.contains(FIREFOX), "it was told off, so it is off before the program ends");
    assert_eq!(wish(&dir), Wish::Refused);
}

#[test]
fn unticking_firefox_that_went_in_meanwhile_takes_it_off() {
    let dir = scratch("meanwhile");
    Kept::under(&dir).change(|_| Wish::Wanted(1));
    let mut w = tour(&dir, false, false);
    w.found_installed(list(&[]));
    assert_eq!(picked(&w), [FIREFOX]);
    Kept::under(&dir).change(super::later::went_in);
    w.update(Msg::Pick(FIREFOX.into()));
    assert_eq!(wish(&dir), Wish::Done, "a refusal here would hide that it is in");
    assert!(w.asked.contains(&Ask::Look));
    w.found_installed(list(&[FIREFOX]));
    assert!(w.view().said().contains(&"button: Choose Firefox".to_string()), "{:?}", w.view().said());
    w.update(Msg::Main);
    assert_eq!(w.main_words(), "Remove Firefox");
    w.update(Msg::Main);
    assert!(w.asked.contains(&Ask::TakeOff));
}

#[test]
fn firefox_installed_for_everyone_is_not_taken_off_here() {
    let mut w = tour(&scratch("system"), false, false);
    w.found_installed(Some([(FIREFOX.to_string(), ("system".to_string(), "1".to_string()))].into_iter().collect()));
    w.update(Msg::Pick(FIREFOX.into()));
    assert!(!w.goes);
    assert!(w.view().said().contains(&"Installed".to_string()));
}

#[test]
fn a_program_whose_launcher_opens_https_links_is_a_browser() {
    let dir = scratch("launchers");
    let at = |name: &str, launcher: &str| -> PathBuf {
        let apps = dir.join(name).join("applications");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(apps.join("one.desktop"), launcher).unwrap();
        dir.join(name)
    };
    let editor = at("editor", "[Desktop Entry]\nName=Editor\nMimeType=text/html;text/plain;\n");
    let handler = at("handler", "[Desktop Entry]\nName=Mail\nComment=x-scheme-handler/https\nMimeType=x-scheme-handler/https-other;\n");
    let browser = at("browser", "[Desktop Entry]\nName=Browser\nExec=browser %U\nMimeType=text/html;x-scheme-handler/http;x-scheme-handler/https;\n");
    let linked = dir.join("linked");
    std::fs::create_dir_all(linked.join("applications")).unwrap();
    std::os::unix::fs::symlink(browser.join("applications/one.desktop"), linked.join("applications/two.desktop")).unwrap();
    assert!(!browser::opens_links(&[editor.clone(), handler, dir.join("missing")]));
    assert!(browser::opens_links(&[editor.clone(), browser]));
    assert!(browser::opens_links(&[editor, linked]), "Flatpak's launchers are links");
}
