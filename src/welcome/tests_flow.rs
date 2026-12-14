//! Tests for the choice of ring or bar, the way to connect before the apps, and the end without a connection.

use super::*;
use super::pages::name_of;

fn offline() -> Welcome {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.online = false;
    w
}

fn at(page: Page) -> usize {
    PAGES.iter().position(|p| *p == page).expect("a page")
}

fn said(w: &Welcome) -> String {
    w.view().said().join("\n")
}

#[test]
fn the_second_page_offers_the_ring_or_the_bar_and_writes_the_choice() {
    assert_eq!(PAGES[1], Page::Style);
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.go_to(1);
    let words = said(&w);
    assert!(words.contains("Ring") && words.contains("Bar"), "{words}");
    assert!(w.asked.iter().all(|a| !matches!(a, Ask::Style(_))), "nothing is chosen by looking");
    w.update(Msg::Style(true));
    assert!(w.bar && w.desk() == Desk::Bar, "the pages that follow speak of the bar");
    assert_eq!(w.asked.iter().rfind(|a| matches!(a, Ask::Style(_))), Some(&Ask::Style(true)));
    assert_eq!(w.here(), Page::Hello, "a choice goes on");
    w.go_to(1);
    w.update(Msg::Style(false));
    assert!(!w.bar && w.asked.contains(&Ask::Style(false)));
}

#[test]
fn the_choice_is_kept_under_the_settings_own_key_and_read_back_the_same_way() {
    let dir = std::env::temp_dir().join(format!("trindle-welcome-style-{}", std::process::id()));
    let file = dir.join("trindle.conf");
    std::fs::create_dir_all(&dir).unwrap();
    for bar in [true, false] {
        crate::common::files::update_env(&file, &[(crate::common::STYLE, Some(style_value(bar)))]).unwrap();
        assert_eq!(bar_in(&crate::common::files::read_env(&file)), bar);
    }
    assert_eq!(style_value(true), "bar");
    assert_eq!(style_value(false), "ring");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn going_back_from_the_connect_page_and_on_again_shows_it_again() {
    let mut w = offline();
    let apps = at(Page::Apps);
    w.go_to(apps - 1);
    w.go_to(apps);
    assert!(w.connect);
    w.update(Msg::Back);
    assert!(!w.connect && w.page == apps - 1);
    w.update(Msg::Next);
    assert!(w.connect && w.page == apps - 1, "the connect page came back");
    w.update(Msg::Next);
    assert!(w.connect && w.page == apps - 1, "Next on the connect page does not slip past it");
}

#[test]
fn an_apps_page_with_no_connection_has_a_connect_button_that_opens_the_connect_page() {
    let mut w = offline();
    w.page = at(Page::Apps);
    assert!(said(&w).contains("Connect"), "{}", said(&w));
    w.update(Msg::Connect);
    assert!(w.connect && w.asked.contains(&Ask::WifiLook(true)));
    w.set_online(true);
    assert!(!w.connect && w.page == at(Page::Apps), "a connection comes back to the page it left");
}

#[test]
fn skipping_the_connection_ends_the_welcome_and_says_nothing_of_which_apps_there_are() {
    let mut w = offline();
    w.installed = ["org.mozilla.firefox".to_string()].into_iter().collect();
    let apps = at(Page::Apps);
    w.go_to(apps - 1);
    w.go_to(apps);
    w.update(Msg::Main);
    assert!(!w.connect && w.page != apps, "no apps are shown without a connection");
    assert!(!w.asked.contains(&Ask::Close), "the end is read before it closes");
    let words = said(&w);
    assert!(words.contains("To install apps, connect to the internet"), "{words}");
    assert!(!words.contains("There is no") && !words.contains("yet"), "the tour opened again has apps installed: {words}");
    assert_eq!(w.main_words(), "Close");
    w.update(Msg::Back);
    assert!(w.connect, "back is the connect page");
    w.update(Msg::Main);
    w.update(Msg::Main);
    assert_eq!(w.asked.last(), Some(&Ask::Close));
}

#[test]
fn each_app_with_a_code_name_is_shown_by_its_role() {
    for (id, role) in [("org.gnome.Loupe", "Image viewer"), ("org.gnome.Papers", "Document viewer"),
                       ("io.github.celluloid_player.Celluloid", "Video player")] {
        assert_eq!(name_of(id), role);
    }
    let all: String = pages::every_app().map(|(_, n)| n).collect::<Vec<_>>().join("\n");
    assert!(!all.contains("Loupe") && !all.contains("Papers") && !all.contains("Celluloid"), "{all}");
}

/// Pictures of the new pages into the folder WELCOME_SHOTS names:
/// `WELCOME_SHOTS=dir cargo test -- --ignored pictures_of_the_flow_pages`.
#[test]
#[ignore]
fn pictures_of_the_flow_pages() {
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::Ui;
    let Some(dir) = std::env::var_os("WELCOME_SHOTS").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let (ww, wh) = window_size((1280.0, 800.0));
    let shoot = |w: &Welcome, file: &str| {
        let mut ui = Ui::new(w.view(), Theme::new(false, &crate::common::style::accent()));
        let mut px = tiny_skia::Pixmap::new(ww as u32, wh as u32).expect("pixmap");
        ui.paint(&mut px.as_mut(), 1.0);
        px.save_png(dir.join(format!("welcome-{file}.png"))).expect("saved");
    };
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w.resized(ww, wh);
    w.go_to(1);
    shoot(&w, "style");
    let mut w = offline();
    w.resized(ww, wh);
    w.page = at(Page::Apps);
    shoot(&w, "apps-offline");
    w.page = at(Page::Apps) - 1;
    w.go_to(at(Page::Apps));
    w.update(Msg::Main);
    shoot(&w, "no-apps");
}
