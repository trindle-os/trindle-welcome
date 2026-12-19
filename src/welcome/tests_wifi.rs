//! Tests for joining Wi-Fi on the step that asks to connect.

use trindle_common::wifi::{parse, Joined};

use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;
use crate::toolkit::widget::{Tone, What};

use super::*;

const NEAR: &str = "enabled\n#adapters\n1\n#saved\nExample cafe\n#near\n\
    :81:WPA2:John Smith's Wi-Fi\n:64:WPA2:Example cafe\n:52::Example library\n:30:WPA1 WPA2:Example office\n:12:WPA2:Example flat 4\n";

/// Offline, gone forward to the apps: the step asking to connect, with the
/// networks above read.
fn on_the_step(out: &str) -> Welcome {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = false;
    let apps = PAGES.iter().position(|p| *p == Page::Apps).unwrap();
    w.go_to(apps - 1);
    w.go_to(apps);
    assert!(w.connect && w.asked.contains(&Ask::WifiLook(true)), "the step opens looking afresh");
    w.update(Msg::Wifi(WifiMsg::Seen(parse(out))));
    w
}

/// What the password box hands over: a secret that is wiped when dropped.
fn typed(words: &str) -> crate::toolkit::widget::SecretText {
    crate::toolkit::widget::SecretText::new(words)
}

fn red(w: &Welcome) -> Vec<String> {
    fn find(n: &Node<Msg>, red: &mut Vec<String>) {
        if let What::Label { text, tone: Tone::Problem, .. } = &n.what {
            red.push(text.clone());
        }
        n.items().iter().for_each(|i| find(i, red));
    }
    let mut out = Vec::new();
    find(&w.view(), &mut out);
    out
}

fn place(said: &[String], words: &str) -> usize {
    said.iter().position(|s| s.contains(words)).unwrap_or_else(|| panic!("{words} not in {said:?}"))
}

#[test]
fn the_networks_are_listed_strongest_first_with_the_ways_out() {
    let w = on_the_step(NEAR);
    let said = w.view().said();
    let at: Vec<usize> = ["John Smith's Wi-Fi", "Example cafe", "Example library", "Example office", "Example flat 4"]
        .iter().map(|n| place(&said, n)).collect();
    assert!(at.windows(2).all(|p| p[0] < p[1]), "{said:?}");
    for words in [t!("welcome-wifi-cable"), t!("welcome-connect-choose"), t!("welcome-connect-skip")] {
        place(&said, words);
    }
}

#[test]
fn the_password_box_opens_under_the_network_pressed() {
    let mut w = on_the_step(NEAR);
    assert!(!w.view().said().iter().any(|s| s.contains(t!("welcome-wifi-password"))));
    w.update(Msg::Wifi(WifiMsg::Connect("Example office".into())));
    let said = w.view().said();
    let boxed = place(&said, t!("welcome-wifi-password"));
    assert!(place(&said, "Example office") < boxed && boxed < place(&said, "Example flat 4"), "{said:?}");
    assert!(!w.asked.iter().any(|a| matches!(a, Ask::WifiJoin(..))), "nothing is joined before the password");
    w.update(Msg::Wifi(WifiMsg::Join));
    assert!(w.wifi.typing.is_some(), "an empty password is not sent");
    let before = w.wifi.turn;
    w.update(Msg::Wifi(WifiMsg::Cancel));
    assert!(w.wifi.typing.is_none());
    w.update(Msg::Wifi(WifiMsg::Connect("Example office".into())));
    assert!(w.wifi.turn > before, "the box takes the keys again");
    assert_eq!(w.intercept_with(&Input::Key { sym: Keysym::Escape, text: None, mods: Default::default(), repeat: false },
                                Keyboard::default()).map(|m| format!("{m:?}")), Some(format!("{:?}", Msg::Wifi(WifiMsg::Cancel))),
               "Escape puts the box away instead of closing Welcome");
}

#[test]
fn open_and_saved_networks_join_without_a_password() {
    for name in ["Example library", "Example cafe"] {
        let mut w = on_the_step(NEAR);
        w.update(Msg::Wifi(WifiMsg::Connect(name.into())));
        assert!(w.wifi.typing.is_none());
        assert_eq!(w.asked.last(), Some(&Ask::WifiJoin(name.into(), None)));
    }
}

#[test]
fn joining_shows_the_spinner_and_never_prints_the_password() {
    let mut w = on_the_step(NEAR);
    w.update(Msg::Wifi(WifiMsg::Connect("John Smith's Wi-Fi".into())));
    w.update(Msg::Wifi(WifiMsg::Typed(typed("hunter22"))));
    w.update(Msg::Wifi(WifiMsg::Join));
    assert!(matches!(w.asked.last(), Some(Ask::WifiJoin(n, Some(p))) if n == "John Smith's Wi-Fi" && p.0.as_str() == "hunter22"));
    assert!(!format!("{:?}", w.asked).contains("hunter22"));
    assert!(!format!("{:?}", WifiMsg::Typed(typed("hunter22"))).contains("hunter22"));
    assert!(w.wifi.typing.is_none() && !w.wants_wifi(), "the list is left alone while joining");
    let said = w.view().said();
    assert!(place(&said, "John Smith's Wi-Fi") < place(&said, t!("welcome-wifi-joining")), "{said:?}");
    let mut spinners = 0;
    fn count(n: &Node<Msg>, k: &mut usize) {
        *k += usize::from(matches!(n.what, What::Spinner { .. }));
        n.items().iter().for_each(|i| count(i, k));
    }
    count(&w.view(), &mut spinners);
    assert_eq!(spinners, 1);
}

#[test]
fn a_wrong_password_is_said_in_red_and_asked_again() {
    let mut w = on_the_step(NEAR);
    w.update(Msg::Wifi(WifiMsg::Connect("John Smith's Wi-Fi".into())));
    w.update(Msg::Wifi(WifiMsg::Typed(typed("wrong"))));
    w.update(Msg::Wifi(WifiMsg::Join));
    w.update(Msg::Wifi(WifiMsg::Joined("John Smith's Wi-Fi".into(), Joined::WrongPassword)));
    assert_eq!(red(&w), [t!("welcome-wifi-wrong-password")]);
    assert!(matches!(&w.wifi.typing, Some((n, text, true)) if n == "John Smith's Wi-Fi" && text.is_empty()));
    assert!(w.connect, "still on the step");
    w.update(Msg::Wifi(WifiMsg::Joined("Example library".into(), Joined::Failed("Error".into()))));
    assert!(red(&w).contains(&t!("welcome-wifi-failed", name = "Example library")));
}

#[test]
fn a_failed_join_says_why_in_the_rings_short_words_with_the_name() {
    let mut w = on_the_step(NEAR);
    for (err, said) in [("Error: Connection activation failed: (11) Connection activation failed: Timeout expired", t!("welcome-wifi-failed-timed-out", name = "Example library")),
                        ("Error: No network with SSID 'Example library' found.", t!("welcome-wifi-failed-weak", name = "Example library"))] {
        w.update(Msg::Wifi(WifiMsg::Joined("Example library".into(), Joined::Failed(err.into()))));
        assert!(red(&w).contains(&said), "{err}: {:?}", red(&w));
    }
    assert!(t!("welcome-wifi-failed-timed-out", name = "Example library").ends_with("Timed out."));
}

#[test]
fn joined_goes_on_to_the_apps_at_once() {
    let mut w = on_the_step(NEAR);
    let apps = PAGES.iter().position(|p| *p == Page::Apps).unwrap();
    w.update(Msg::Wifi(WifiMsg::Connect("Example library".into())));
    w.update(Msg::Wifi(WifiMsg::Joined("Example library".into(), Joined::Yes)));
    assert!(!w.connect && w.online && w.page == apps);
    assert!(w.wifi.seen.is_none(), "the step's state goes with it");
}

#[test]
fn no_wifi_says_so_and_wifi_off_can_be_turned_on() {
    let w = on_the_step("enabled\n#adapters\n0\n#saved\n#near\n");
    let said = w.view().said().join("\n");
    assert!(said.contains(t!("welcome-wifi-none")) && said.contains(t!("welcome-wifi-cable")) && !said.contains(t!("welcome-wifi-turn-on")));

    let mut w = on_the_step("disabled\n#adapters\n1\n#saved\n#near\n");
    let said = w.view().said().join("\n");
    assert!(said.contains(t!("welcome-wifi-off")) && said.contains(t!("welcome-wifi-turn-on")), "{said}");
    w.update(Msg::Wifi(WifiMsg::On));
    assert_eq!(w.asked.last(), Some(&Ask::WifiOn));
    assert!(w.view().said().join("\n").contains(t!("welcome-wifi-looking")));
    w.update(Msg::Network);
    assert_eq!(w.asked.last(), Some(&Ask::Network), "Settings' network page is still there");
}

#[test]
fn hostile_names_never_reach_the_page() {
    let w = on_the_step("enabled\n#adapters\n1\n#near\n:90:WPA2:Evil\u{202e}gpj\n:80:WPA2:--ask\n:70:WPA2:Fine\n");
    let said = w.view().said().join("\n");
    assert!(said.contains("Fine") && !said.contains("Evil") && !said.contains("--ask"));
}

/// The step fits the smallest window and the house size, with networks and
/// the password box open with its red line, and with no Wi-Fi.
#[test]
fn the_step_fits_every_window_size() {
    let look = theme::welcome();
    let many = ":90:WPA2:Example network 0\n:89:WPA2:Example network 1\n:88:WPA2:Example network 2\n";
    for (width, height) in [(look.least_width, look.least_height), (look.width, look.height), (1600.0, 1000.0)] {
        for out in [format!("enabled\n#adapters\n1\n#near\n{many}"), "disabled\n#adapters\n1\n".into(), "enabled\n#adapters\n0\n".into()] {
            let mut w = on_the_step(&out);
            w.resized(width, height);
            if let Some(first) = w.wifi.seen.as_ref().and_then(|s| s.near.first()).map(|n| n.ssid.clone()) {
                w.update(Msg::Wifi(WifiMsg::Connect(first.clone())));
                w.update(Msg::Wifi(WifiMsg::Joined(first, Joined::WrongPassword)));
            }
            let needs = Ui::new(w.view(), Theme::new(false, "#fbc711")).natural_height(width);
            assert!(needs <= height, "needs {needs} points at {width} by {height}");
        }
    }
}

/// Pictures of the step, light and dark, into the folder WELCOME_SHOTS names:
/// `WELCOME_SHOTS=dir cargo test -- --ignored pictures_of_the_wifi_step`.
#[test]
#[ignore]
fn pictures_of_the_wifi_step() {
    let Some(dir) = std::env::var_os("WELCOME_SHOTS").map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let (ww, wh) = window_size((1280.0, 800.0));
    let shoot = |w: &Welcome, dark: bool, file: &str| {
        let mut ui = Ui::new(w.view(), Theme::new(!dark, &crate::common::style::accent()));
        let mut px = tiny_skia::Pixmap::new(ww as u32, wh as u32).expect("pixmap");
        ui.paint(&mut px.as_mut(), 1.0);
        px.save_png(dir.join(format!("welcome-wifi-{file}-{}.png", if dark { "dark" } else { "light" }))).expect("saved");
    };
    for dark in [false, true] {
        let mut w = on_the_step(NEAR);
        w.resized(ww, wh);
        shoot(&w, dark, "list");
        w.update(Msg::Wifi(WifiMsg::Connect("John Smith's Wi-Fi".into())));
        w.update(Msg::Wifi(WifiMsg::Typed(typed("secret"))));
        shoot(&w, dark, "password");
        w.update(Msg::Wifi(WifiMsg::Join));
        shoot(&w, dark, "joining");
        w.update(Msg::Wifi(WifiMsg::Joined("John Smith's Wi-Fi".into(), Joined::WrongPassword)));
        shoot(&w, dark, "wrong-password");
        for (name, out) in [("off", "disabled\n#adapters\n1\n"), ("none", "enabled\n#adapters\n0\n")] {
            let mut w = on_the_step(out);
            w.resized(ww, wh);
            shoot(&w, dark, name);
        }
        let mut w = Welcome::new(None, false);
        w.moving = false;
        w.resized(ww, wh);
        shoot(&w, dark, "first-page");
    }
    let look = theme::welcome();
    let (lw, lh) = (look.least_width, look.least_height);
    for dark in [false, true] {
        let mut w = Welcome::new(None, false);
        w.moving = false;
        w.resized(lw, lh);
        let mut ui = Ui::new(w.view(), Theme::new(!dark, &crate::common::style::accent()));
        let mut px = tiny_skia::Pixmap::new(lw as u32, lh as u32).expect("pixmap");
        ui.paint(&mut px.as_mut(), 1.0);
        px.save_png(dir.join(format!("welcome-wifi-first-page-least-{}.png", if dark { "dark" } else { "light" }))).expect("saved");
    }
}

/// The first page's three answers each have a large picture, all one size,
/// named for the screen reader by the answer.
#[test]
fn each_answer_on_the_first_page_has_a_picture_of_one_size() {
    let look = theme::welcome();
    for (width, height) in [(look.least_width, look.least_height), (look.width, look.height)] {
        let mut w = Welcome::new(None, false);
        w.moving = false;
        w.resized(width, height);
        let mut sizes = Vec::new();
        fn find(n: &Node<Msg>, sizes: &mut Vec<(String, crate::toolkit::widget::Length)>) {
            if let What::Drawing { tip, .. } = &n.what {
                if !tip.is_empty() {
                    sizes.push((tip.clone(), n.height));
                }
            }
            n.items().iter().for_each(|i| find(i, sizes));
        }
        find(&w.view(), &mut sizes);
        let names: Vec<&str> = super::pages::Level::ALL.iter().map(|l| l.card().1).collect();
        assert_eq!(sizes.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), names);
        assert!(sizes.iter().all(|(_, h)| *h == sizes[0].1), "{sizes:?}");
        assert!(matches!(sizes[0].1, crate::toolkit::widget::Length::Fixed(h) if h >= view::LEVEL_PICTURE_LEAST), "{sizes:?}");
    }
}
