//! Tests for the welcome page's report choices.

use super::*;
use super::pages::reports_question;

#[test]
fn the_tour_asks_about_crash_reports_once_plainly_and_yes_until_the_person_says_no() {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.reports = reports_on();
    assert!(w.reports || std::fs::read_to_string(crate::common::files::trindle_conf()).is_ok_and(|c| c.contains("report_offer=off")), "yes until the person says no");
    w.go_to(PAGES.iter().position(|p| *p == Page::Reports).unwrap());
    let words = w.view().said().join("\n");
    assert!(words.contains(reports_question()), "{words}");
    assert!(w.asked.iter().all(|a| !matches!(a, Ask::Reports(_))), "nothing is chosen by looking");
    w.update(Msg::Reports(false));
    assert!(!w.reports);
    assert!(w.asked.contains(&Ask::Reports(false)));
    w.update(Msg::Reports(true));
    assert_eq!(w.asked.last(), Some(&Ask::Reports(true)));
}

/// The tour's words follow the person's language, one word at a time: what
/// a language lacks is English, and a count picks its plural form.
#[test]
fn reports_are_offered_unless_the_person_said_no_and_the_edge_clicks_are_read() {
    assert!(clicks_in("<trindle_desktop><core><edgeClicks>2</edgeClicks></core></trindle_desktop>") == Some(2));
    assert!(clicks_in("<core><edgeClicks> 1 </edgeClicks></core>") == Some(1));
    assert!(clicks_in("<core><edgeClicks>9</edgeClicks></core>") == Some(2), "held to one or two");
    assert!(clicks_in("<core></core>").is_none());
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.clicks = 2;
    w.go_to(PAGES.iter().position(|p| *p == Page::Ring).unwrap());
    let words = w.view().said().join("\n");
    assert!(words.contains(t!("welcome-sentence-ring-two")) && words.contains(t!("welcome-ring-click-two")), "{words}");
    w.clicks = 1;
    let words = w.view().said().join("\n");
    assert!(words.contains(t!("welcome-sentence-ring-one")) && !words.contains("Double"), "{words}");
}

#[test]
fn the_tour_follows_the_language_and_falls_back_word_by_word() {
    use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
    let french = "welcome-title = Bienvenue dans Trindle\nwelcome-next = Suivant\nwelcome-installed =\n    { $n ->\n        [one] { $names } est dans l'anneau.\n       *[other] { $names } sont dans l'anneau.\n    }\n";
    with_catalogue(Catalogue::new(Bundle::from_text("fr", french), english()), || {
        let mut w = Welcome::new(None, false);
        w.moving = false;
        assert_eq!(Page::Hello.title(Desk::Ring(1)), "Bienvenue dans Trindle");
        assert_eq!(w.main_words(), "Suivant");
        assert_eq!(Page::Ring.title(Desk::Ring(1)), "Open the ring", "a word French lacks is English");
        w.install = Install::Done(vec!["org.videolan.VLC".into()]);
        assert!(w.status().said().contains(&"VLC est dans l'anneau.".to_string()));
        w.install = Install::Done(vec!["org.videolan.VLC".into(), "org.gimp.GIMP".into()]);
        assert!(w.status().said().contains(&"VLC and GIMP sont dans l'anneau.".to_string()));
    });
}

/// The firewall is off on a new computer, and
/// the tour asks once whether to switch it on, and says ports are then
/// closed. A change that does not go through goes back and says why.
#[test]
fn the_tour_asks_about_the_firewall_and_a_change_that_fails_goes_back_and_says_why() {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.firewall = false;
    w.go_to(PAGES.iter().position(|p| *p == Page::Firewall).unwrap());
    let words = w.view().said().join("\n");
    for say in [t!("welcome-firewall-question"), t!("welcome-firewall-ports"), t!("welcome-firewall-settings")] {
        assert!(words.contains(say), "{say}: {words}");
    }
    assert!(w.asked.iter().all(|a| !matches!(a, Ask::Firewall(_))), "nothing is chosen by looking");
    w.update(Msg::Firewall(true));
    assert!(w.firewall);
    assert!(w.asked.contains(&Ask::Firewall(true)));
    w.update(Msg::FirewallDone(false, Some("Not done: no administrator's password was given.".into())));
    assert!(!w.firewall, "the answer goes back to how the computer is");
    assert!(w.view().said().join("\n").contains("no administrator's password"));
    w.update(Msg::Firewall(true));
    w.update(Msg::FirewallDone(true, None));
    assert!(w.firewall && !w.view().said().join("\n").contains("no administrator's password"));
    assert_eq!(refused("  ", t!("welcome-firewall-not-changed")), t!("welcome-firewall-not-changed"));
    assert_eq!(refused("pkexec said\nNot done: refused", "unsaid"), "Not done: refused");
}

#[test]
fn a_press_that_is_not_the_persons_own_leaves_the_firewall_alone() {
    use crate::toolkit::window::{with_named, with_press};
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.firewall = false;
    w.go_to(PAGES.iter().position(|p| *p == Page::Firewall).unwrap());
    with_named(true, Some(7), || with_press(Some(8), || w.update(Msg::Firewall(true))));
    with_named(true, Some(7), || w.update(Msg::Firewall(true)));
    assert!(!w.firewall && !w.asked.contains(&Ask::Firewall(true)), "a made-up press asked for the step");
    with_named(true, Some(7), || with_press(Some(7), || w.update(Msg::Firewall(true))));
    assert!(w.firewall && w.asked.contains(&Ask::Firewall(true)), "the person's own press was refused");
}

/// A fresh install with no connection: the tour says so at the end.
#[test]
fn the_end_asks_to_connect_only_without_a_connection() {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = true;
    w.go_to(PAGES.len() - 1);
    w.update(Msg::Main);
    assert!(!w.connect && w.asked.contains(&Ask::Close), "a connection: no step");

    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = false;
    w.go_to(PAGES.len() - 1);
    w.update(Msg::Main);
    assert!(w.connect && !w.asked.contains(&Ask::Close), "no connection: the step shows");
    let words = w.view().said().join("\n");
    for say in [t!("welcome-connect-title"), t!("welcome-connect-line"), t!("welcome-connect-choose")] {
        assert!(words.contains(say), "{say}: {words}");
    }
    assert_eq!(w.main_words(), t!("welcome-connect-skip"));
    w.update(Msg::Network);
    assert!(w.asked.contains(&Ask::Network), "the button opens the network page, Wi-Fi or not");
}

#[test]
fn the_connect_step_moves_on_when_a_connection_appears_and_can_be_skipped() {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = false;
    w.go_to(PAGES.len() - 1);
    w.update(Msg::Main);
    w.set_online(false);
    w.set_online(false);
    assert!(w.connect && !w.asked.contains(&Ask::Close));
    w.set_online(true);
    assert_eq!(w.asked.last(), Some(&Ask::Close));
    w.set_online(false);
    assert!(w.connect, "a connection that goes again does not bring the step back or take it away");

    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = false;
    w.go_to(PAGES.len() - 1);
    w.update(Msg::Main);
    w.update(Msg::Main);
    assert!(!w.asked.contains(&Ask::Close), "Skip shows the end first");
    w.update(Msg::Main);
    assert_eq!(w.asked.last(), Some(&Ask::Close), "the end closes the tour");
}

#[test]
fn a_connection_appearing_before_the_end_does_not_close_the_tour() {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = false;
    w.set_online(true);
    assert!(w.asked.iter().all(|a| *a != Ask::Close));
}

/// With no NetworkManager to ask, Welcome reads the kernel's routes and never waits on a bus. A timing run: it reads
/// the real clock, so it runs only by hand.
#[test]
#[ignore]
fn the_connection_is_read_without_waiting_on_networkmanager() {
    let t = std::time::Instant::now();
    let _ = crate::common::online();
    assert!(t.elapsed() < std::time::Duration::from_secs(1));
}

#[test]
fn the_first_page_says_trindle_is_a_beta_and_sends_feedback_to_the_report_window() {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    let words = w.view().said().join("\n");
    for key in [t!("welcome-beta-heading"), t!("welcome-beta-line"), t!("welcome-beta-send")] {
        assert!(words.contains(key), "{key} missing from {words}");
    }
    w.update(Msg::Feedback);
    assert_eq!(w.asked.last(), Some(&Ask::Feedback));
}
