//! Tests for the apps pages where Flatpak is not installed.

use crate::toolkit::widget::What;

use super::*;
use super::pages::every_app;

fn without() -> Welcome {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.flatpak = false;
    w
}

fn at(page: Page) -> usize {
    PAGES.iter().position(|p| *p == page).expect("a page")
}

fn said(w: &Welcome) -> String {
    w.view().said().join("\n")
}

fn switches(n: &Node<Msg>) -> usize {
    usize::from(matches!(n.what, What::Switch { .. })) + n.items().iter().map(switches).sum::<usize>()
}

#[test]
fn without_flatpak_neither_apps_page_offers_an_app_and_the_card_says_why() {
    for page in [Page::Apps, Page::MoreApps] {
        let mut w = without();
        w.go_to(at(page));
        let words = said(&w);
        assert!(words.contains("Flatpak is off") && words.contains("Apps offered here need Flatpak."), "{words}");
        assert!(every_app().all(|(_, name)| !words.contains(&format!("Choose {name}"))), "{words}");
        assert_eq!(switches(&w.view()), 1, "one control turns it on");
        assert!(!words.contains(page.sentence(w.desk())), "{words}");
        let heard: Vec<&String> = w.asked.iter().filter_map(|a| match a { Ask::Say(s) => Some(s), _ => None }).collect();
        assert!(heard.last().is_some_and(|s| s.contains("need Flatpak") && !s.contains(page.sentence(w.desk()))), "{heard:?}");
    }
}

#[test]
fn without_flatpak_nothing_is_picked_or_installed_and_next_goes_on() {
    let mut w = without();
    w.go_to(at(Page::Apps));
    w.update(Msg::Pick("com.brave.Browser".into()));
    assert!(w.picked.is_empty());
    w.update(Msg::Main);
    assert_eq!(w.here(), Page::MoreApps);
    assert_eq!(w.main_words(), "Next");
    w.update(Msg::Main);
    assert_eq!(w.page, at(Page::MoreApps) + 1);
    assert!(!w.asked.iter().any(|a| matches!(a, Ask::Install(_))));
}

#[test]
fn with_flatpak_the_apps_pages_offer_their_apps_and_no_card() {
    let mut w = without();
    w.flatpak = true;
    w.go_to(at(Page::Apps));
    let words = said(&w);
    assert!(words.contains("Choose Brave") && words.contains(Page::Apps.sentence(w.desk())), "{words}");
    assert!(!words.contains(t!("welcome-flatpak-off")) && !words.contains(t!("welcome-flatpak-needed")), "{words}");
    assert_eq!(switches(&w.view()), 0);
}

#[test]
fn the_switch_asks_once_and_the_list_shows_when_flatpak_is_on() {
    let mut w = without();
    w.go_to(at(Page::Apps));
    w.update(Msg::TurnFlatpakOn);
    w.update(Msg::TurnFlatpakOn);
    assert_eq!(w.asked.iter().filter(|a| **a == Ask::FlatpakOn).count(), 1);
    assert!(!w.flatpak_came(true), "its own step says when it is done");
    w.update(Msg::FlatpakDone(false, Some("Request dismissed".into())));
    assert!(said(&w).contains("Request dismissed") && switches(&w.view()) == 1, "{}", said(&w));
    assert!(w.flatpak_came(true) && !w.flatpak_came(false), "switched on in Apps");
    w.update(Msg::FlatpakDone(true, None));
    assert!(said(&w).contains("Choose Brave"), "{}", said(&w));
}

#[test]
fn a_press_that_is_not_the_persons_own_starts_nothing() {
    use crate::toolkit::window::{with_named, with_press};
    let mut w = without();
    w.go_to(at(Page::Apps));
    with_named(true, Some(7), || with_press(Some(8), || w.update(Msg::TurnFlatpakOn)));
    with_named(true, Some(7), || w.update(Msg::TurnFlatpakOn));
    assert!(!w.turning && !w.asked.contains(&Ask::FlatpakOn), "a made-up press asked for the step");
    with_named(true, Some(7), || with_press(Some(7), || w.update(Msg::TurnFlatpakOn)));
    assert!(w.turning && w.asked.contains(&Ask::FlatpakOn), "the person's own press was refused");
}

#[test]
fn offline_the_switch_asks_for_no_password_and_says_why() {
    let mut w = without();
    w.page = at(Page::Apps);
    w.online = false;
    w.update(Msg::TurnFlatpakOn);
    assert!(!w.asked.contains(&Ask::FlatpakOn));
    assert_eq!(w.flatpak_said.as_deref(), Some("Connect to the internet to install apps."));
}

#[test]
fn without_flatpak_the_catalogue_is_not_read() {
    let mut w = without();
    w.online = false;
    assert!(!w.wants_catalogue(true));
}
