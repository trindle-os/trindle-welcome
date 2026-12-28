//! Tests for the first-run welcome pages.

use crate::toolkit::input::Mods;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;
use crate::toolkit::widget::What;

use super::*;
use crate::toolkit::widget::Tone;
use super::pages::{first_apps, more_apps, named};
use super::plugins::Offer;
use super::view::no_plugins_yet;

fn welcome() -> Welcome {
    let mut w = Welcome::new(None, false);
    w.moving = false;
    w
}

fn key(sym: Keysym) -> Input {
    Input::Key { sym, text: None, mods: Mods::default(), repeat: false }
}

fn at(page: Page) -> usize {
    PAGES.iter().position(|p| *p == page).expect("a page")
}

/// What the page says and names, in reading order.
fn said(w: &Welcome) -> Vec<String> {
    w.view().said()
}

#[test]
fn the_pages_step_forward_and_back_and_stop_at_the_ends() {
    let mut w = welcome();
    w.update(Msg::Back);
    assert_eq!(w.page, 0, "nothing before the first page");
    for n in 1..PAGES.len() {
        w.update(Msg::Next);
        assert_eq!(w.page, n);
    }
    w.update(Msg::Next);
    assert_eq!(w.page, PAGES.len() - 1, "nothing after the last page");
    w.update(Msg::Back);
    assert_eq!(w.here(), Page::Words);
    assert!(w.asked.iter().any(|a| matches!(a, Ask::Say(s) if s.starts_with("Ring or bar. Step 2 of 16."))));
}

#[test]
fn the_main_pill_moves_on_and_the_last_one_starts_trindle() {
    let mut w = welcome();
    assert_eq!(w.main_words(), "Next");
    for _ in 0..PAGES.len() - 1 {
        w.update(Msg::Main);
    }
    assert_eq!(w.here(), Page::Know);
    assert_eq!(w.main_words(), "Start using Trindle");
    w.update(Msg::Main);
    assert_eq!(w.asked.last(), Some(&Ask::Close));
}

#[test]
fn keys_move_through_the_pages_and_escape_closes() {
    let w = welcome();
    let free = Keyboard::default();
    let on_widget = Keyboard { keys: true, ..Keyboard::default() };
    let on_arrows = Keyboard { keys: true, arrows: true, ..Keyboard::default() };
    let got = |input: Input, kb: Keyboard| format!("{:?}", w.intercept_with(&input, kb));
    assert_eq!(got(key(Keysym::Right), free), "Some(Next)");
    assert_eq!(got(key(Keysym::Page_Down), on_widget), "Some(Next)");
    assert_eq!(got(key(Keysym::Left), free), "Some(Back)");
    assert_eq!(got(key(Keysym::Return), free), "Some(Main)");
    assert_eq!(got(key(Keysym::Escape), on_arrows), "Some(Close)");
    assert_eq!(got(key(Keysym::Return), on_widget), "None");
    assert_eq!(got(key(Keysym::Right), on_arrows), "None");
    let ctrl = Input::Key { sym: Keysym::Right, text: None, mods: Mods { ctrl: true, ..Mods::default() }, repeat: false };
    assert_eq!(got(ctrl, free), "None");
}

#[test]
fn apps_picked_on_both_pages_install_with_one_press() {
    let mut w = welcome();
    w.go_to(at(Page::Apps));
    assert_eq!(w.main_words(), "Next", "picking happens on two pages, so the first only moves on");
    w.update(Msg::Pick("org.mozilla.firefox".into()));
    w.update(Msg::Pick("org.signal.Signal".into()));
    w.update(Msg::Pick("org.signal.Signal".into()));
    assert_eq!(w.picked.iter().collect::<Vec<_>>(), ["org.mozilla.firefox"], "a second press unpicks");
    w.update(Msg::Main);
    assert_eq!(w.here(), Page::MoreApps);
    w.update(Msg::Pick("org.videolan.VLC".into()));
    assert_eq!(w.main_words(), "Install the chosen apps");
    w.update(Msg::Main);
    let ids = vec!["org.mozilla.firefox".to_string(), "org.videolan.VLC".to_string()];
    assert!(w.asked.contains(&Ask::Install(ids.clone())));
    assert_eq!(w.here(), Page::Plugins, "the tour carries on while they download");
    assert!(w.installing());
    w.update(Msg::Pick("org.gimp.GIMP".into()));
    assert!(w.picked.is_empty());
    w.progress(0.5, Some("about a minute left".into()));
    assert!(said(&w).contains(&"Installing Firefox and VLC, about a minute left.".to_string()));
    w.installed_now(true, String::new());
    assert!(w.installed.contains("org.videolan.VLC"));
    assert_eq!(w.glow, 1, "their tiles glow");
    assert!(said(&w).contains(&"Firefox and VLC are in the ring now.".to_string()));
}

#[test]
fn nothing_picked_means_nothing_to_install() {
    let mut w = welcome();
    w.go_to(at(Page::MoreApps));
    assert_eq!(w.main_words(), "Next");
    w.update(Msg::Main);
    assert!(!w.asked.iter().any(|a| matches!(a, Ask::Install(_))));
}

#[test]
fn offline_the_install_waits_and_says_why() {
    let mut w = welcome();
    w.online = false;
    w.go_to(at(Page::MoreApps));
    w.update(Msg::Pick("org.gimp.GIMP".into()));
    w.update(Msg::Main);
    assert!(!w.asked.iter().any(|a| matches!(a, Ask::Install(_))));
    assert_eq!(w.here(), Page::MoreApps);
    assert!(said(&w).contains(&"Connect to the internet to install apps.".to_string()));
    w.online = true;
    w.update(Msg::Main);
    assert!(w.asked.contains(&Ask::Install(vec!["org.gimp.GIMP".into()])));
}

#[test]
fn a_failed_install_is_said_in_red_and_the_apps_can_be_picked_again() {
    let mut w = welcome();
    w.go_to(at(Page::MoreApps));
    w.update(Msg::Pick("org.gimp.GIMP".into()));
    w.update(Msg::Main);
    w.installed_now(false, "No remote refs found for org.gimp.GIMP.".into());
    assert!(!w.installed.contains("org.gimp.GIMP"));
    let view = w.view();
    let mut red = Vec::new();
    fn find(n: &Node<Msg>, red: &mut Vec<String>) {
        if let What::Label { text, tone: Tone::Problem, .. } = &n.what {
            red.push(text.clone());
        }
        n.items().iter().for_each(|i| find(i, red));
    }
    find(&view, &mut red);
    assert_eq!(red, ["Trindle couldn't install the apps. No remote refs found for org.gimp.GIMP."]);
    w.go_to(at(Page::MoreApps));
    w.update(Msg::Pick("org.gimp.GIMP".into()));
    assert!(w.picked.contains("org.gimp.GIMP"));
}

#[test]
fn apps_already_installed_show_as_installed_and_cannot_be_picked() {
    let mut w = welcome();
    w.installed = ["org.mozilla.firefox".to_string()].into_iter().collect();
    w.go_to(at(Page::Apps));
    let words = said(&w);
    let firefox = words.iter().position(|s| s == "Firefox").expect("Firefox is offered");
    assert_eq!(words[firefox + 1], "Installed");
    assert!(!words.contains(&"button: Choose Firefox".to_string()));
    assert!(words.contains(&"button: Choose Brave".to_string()));
    w.update(Msg::Pick("org.mozilla.firefox".into()));
    assert!(w.picked.is_empty());
}

#[test]
fn only_apps_in_flathubs_catalogue_are_offered_once_it_is_read() {
    let mut w = welcome();
    w.go_to(at(Page::Apps));
    assert!(said(&w).contains(&"Zen".to_string()), "before the catalogue, every app shows");
    w.known = Some(every_app().map(|(id, _)| id.to_string()).filter(|id| id != "app.zen_browser.zen").collect());
    assert!(!said(&w).contains(&"Zen".to_string()));
    assert!(said(&w).contains(&"Brave".to_string()));
}

/// Every node of a page, depth first.
fn walk(n: &Node<Msg>, each: &mut impl FnMut(&Node<Msg>)) {
    each(n);
    n.items().iter().for_each(|i| walk(i, each));
}

#[test]
fn every_page_has_its_name_one_sentence_and_its_step() {
    let mut w = welcome();
    for (n, page) in PAGES.iter().enumerate() {
        w.go_to(n);
        let words = said(&w);
        let first = if *page == Page::Level { t!("welcome-beta-heading") } else { page.title(w.desk()) };
        assert_eq!(words[0], first);
        assert!(words.contains(&format!("Step {} of {}", n + 1, PAGES.len())), "{page:?} says its step");
        let sentence = page.sentence(w.desk());
        assert!(words.contains(&sentence.to_string()), "{page:?} says its sentence");
        assert!(!sentence.trim_end_matches('.').contains(". "), "{page:?}: one sentence, not two");
        assert!(sentence.len() <= 72, "{page:?}: short enough to stay on one line");
        for tip in ["Close", "Back"] {
            assert!(!words.contains(&tip.to_string()), "{page:?} has a caption {tip}");
        }
    }
    assert!(said(&w).contains(&"button: Close".to_string()) && said(&w).contains(&"button: Back".to_string()));
}

/// The picked tile is shown by its filled + only: no card is lit.
#[test]
fn a_picked_app_is_shown_by_its_button_alone() {
    let mut w = welcome();
    w.go_to(at(Page::Apps));
    w.update(Msg::Pick("com.brave.Browser".into()));
    let mut filled = Vec::new();
    let mut lit = 0;
    walk(&w.view(), &mut |n| {
        if n.lit > 0.0 {
            lit += 1;
        }
        if let What::Button { tip, on: Some(true), .. } = &n.what {
            filled.push(tip.clone());
        }
    });
    assert_eq!(lit, 0, "no card has a lit edge");
    assert_eq!(filled, ["Brave, chosen"]);
}

#[test]
fn each_kind_of_app_is_a_card_with_a_head() {
    let mut w = welcome();
    for (page, kinds) in [(Page::Apps, first_apps()), (Page::MoreApps, more_apps())] {
        w.go_to(at(page));
        let words = said(&w);
        for (kind, _, apps) in kinds {
            let head = words.iter().position(|s| s == kind).unwrap_or_else(|| panic!("{kind} has a head"));
            assert_eq!(words[head + 1], apps[0].1, "{kind}'s first app follows its head");
        }
    }
}

/// While apps go in, the standard ring with its percentage is in the foot,
/// and it turns without a number until the first word comes back.
#[test]
fn install_progress_is_the_standard_ring_in_the_foot() {
    let mut w = welcome();
    w.go_to(at(Page::MoreApps));
    w.update(Msg::Pick("org.videolan.VLC".into()));
    w.update(Msg::Main);
    assert!(w.animating(), "the ring turns while the end is unknown");
    assert!(!said(&w).iter().any(|s| s.ends_with('%')));
    w.progress(0.4, None);
    assert!(!w.animating());
    assert!(said(&w).contains(&"40%".to_string()));
}

#[test]
fn a_failed_install_can_be_tried_again_with_the_same_apps() {
    let mut w = welcome();
    w.go_to(at(Page::MoreApps));
    w.update(Msg::Pick("org.gimp.GIMP".into()));
    w.update(Msg::Main);
    w.installed_now(false, "No remote refs found.".into());
    assert!(said(&w).contains(&"button: Try again".to_string()));
    w.asked.clear();
    w.update(Msg::Retry);
    assert!(w.asked.contains(&Ask::Install(vec!["org.gimp.GIMP".into()])));
    assert!(w.installing());
}

/// No picture is one of those taken before beta 5, which had old names, an old look or a laptop's name in them.
#[test]
fn no_picture_is_from_before_beta_5() {
    const OLD: [u64; 9] = [
        0x658cd2324b76520c,
        0x294bf05870988eb1,
        0xfae66077ca9490b1,
        0x06d345f403cb3ce5,
        0x9f2836c774388910,
        0xf6ffbc8b5a6ac5b3,
        0x0347e6ecfa3a77c5,
        0x4911a028836fa17a,
        0xebb666b0aa15ff74,
    ];
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/pictures");
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let sum = std::fs::read(entry.path()).unwrap().iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
        assert!(!OLD.contains(&sum), "{:?} is an old picture", entry.file_name());
    }
}

/// Every big picture tells the screen reader what it shows.
#[test]
fn every_picture_has_words() {
    fn check(n: &Node<Msg>, page: Page) {
        if let What::Drawing { size, tip, .. } = &n.what {
            assert!(size.0 < 100.0 || !tip.is_empty(), "a picture on {page:?} has no words");
        }
        n.items().iter().for_each(|i| check(i, page));
    }
    let mut w = welcome();
    for (n, page) in PAGES.iter().enumerate() {
        w.go_to(n);
        check(&w.view(), *page);
    }
}

/// No page ever scrolls: each fits the smallest window it is laid out for,
/// and the house size.
#[test]
fn every_page_fits_without_scrolling() {
    let look = theme::welcome();
    let mut w = welcome();
    w.installed = ["org.mozilla.firefox".to_string()].into_iter().collect();
    w.picked = ["org.gimp.GIMP".to_string()].into_iter().collect();
    for (width, height) in [(look.least_width, look.least_height), (look.width, look.height), (1600.0, 1000.0)] {
        w.resized(width, height);
        for (n, page) in PAGES.iter().enumerate() {
            w.go_to(n);
            let ui = Ui::new(w.view(), Theme::new(false, "#fbc711"));
            let needs = ui.natural_height(width);
            assert!(needs <= height, "{:?} needs {needs} points at {width} by {height}", page);
        }
    }
}

#[test]
fn the_window_fits_the_screen() {
    assert_eq!(window_size((1280.0, 800.0)), (1040.0, 680.0));
    assert_eq!(window_size((2256.0 / 1.75, 1504.0 / 1.75)), (1040.0, 680.0));
    let (w, h) = window_size((1920.0 / 1.75, 1080.0 / 1.75));
    assert!(w <= 1920.0 / 1.75 && h + 32.0 <= 1080.0 / 1.75, "{w} by {h}");
    assert!(h >= theme::welcome().least_height);
}

#[test]
fn a_long_list_of_apps_ends_with_how_many_more() {
    let n = |v: &[&str]| named(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(n(&["Firefox"]), "Firefox");
    assert_eq!(n(&["Firefox", "VLC", "GIMP"]), "Firefox, VLC and GIMP");
    assert_eq!(n(&["Firefox", "VLC", "GIMP", "Krita"]), "Firefox, VLC and 2 more");
}

#[test]
fn shown_once_then_from_all_apps() {
    assert!(config_path(DONE).ends_with("trindle/welcome-done"), "the same mark Apps' Get started page kept");
    let dir = std::env::temp_dir().join(format!("trindle-welcome-{}", std::process::id()));
    let mark = dir.join("trindle").join(DONE);
    mark_done_at(&mark);
    assert!(mark.is_file());
    let _ = std::fs::remove_dir_all(&dir);
    let entry = include_str!("../../share/applications/trindle-welcome.desktop");
    assert!(entry.contains("\nExec=trindle-welcome\n") && entry.contains("\nName=Welcome\n"));
    assert!(!entry.contains("NoDisplay"));
}

/// Paints every page, as the window shows it on a 1280 by 800 screen and on
/// a Framework's 2256 by 1504 at 175%, into the folder WELCOME_SHOTS names; with WELCOME_BAR set, as a desktop with
/// the bottom bar shows them.
#[test]
#[ignore]
fn pictures_of_every_page() {
    let Some(dir) = std::env::var_os("WELCOME_SHOTS").map(PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    for (name, screen, scale) in [("1280x800", (1280.0, 800.0), 1.0), ("2256x1504-175", (2256.0 / 1.75, 1504.0 / 1.75), 1.75),
                                  ("least", (908.0, 612.0), 1.0)] {
        let (ww, wh) = window_size(screen);
        let mut w = welcome();
        w.moving = std::env::var_os("WELCOME_MOVING").is_some();
        w.bar = std::env::var_os("WELCOME_BAR").is_some();
        w.installed = ["org.mozilla.firefox".to_string()].into_iter().collect();
        w.picked = ["org.videolan.VLC".to_string(), "com.brave.Browser".to_string()].into_iter().collect();
        w.resized(ww, wh);
        let place = crate::common::files::home().join(".local/share/flatpak/appstream/flathub/x86_64/active");
        if let Ok(apps) = catalogue::parse(&place) {
            w.icons = every_app().filter_map(|(id, _)| apps.get(id)?.icon.clone().map(|p| (id.to_string(), p))).collect();
        }
        let shoot = |w: &Welcome, file: PathBuf| {
            let mut ui = Ui::new(w.view(), Theme::chosen());
            let (pw, ph) = ((ww * scale).round() as u32, (wh * scale).round() as u32);
            let mut px = tiny_skia::Pixmap::new(pw, ph).expect("pixmap");
            ui.paint(&mut px.as_mut(), scale);
            let rgba: Vec<u8> = px.pixels().iter().flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            }).collect();
            image::save_buffer_with_format(&file, &rgba, pw, ph, image::ExtendedColorType::Rgba8, image::ImageFormat::Png)
                .expect("saved");
        };
        for (n, page) in PAGES.iter().enumerate() {
            w.go_to(n);
            shoot(&w, dir.join(format!("welcome-{}-{:?}-{name}.png", n + 1, page).to_lowercase()));
            if page.moves(w.desk()) && scale == 1.0 && std::env::var_os("WELCOME_MOMENTS").is_some() {
                w.moving = true;
                for t in [0.8, 1.5, 1.7, 2.4, 3.2, 3.9, 4.6, 6.6] {
                    w.held = Some(t);
                    shoot(&w, dir.join(format!("moment-{:?}-{t}.png", page).to_lowercase()));
                }
                w.moving = false;
                w.held = None;
            }
        }
        w.go_to(at(Page::Plugins));
        w.picked.clear();
        w.install = Install::Running(vec!["com.brave.Browser".into(), "org.videolan.VLC".into()], 0.4,
                                     Some("about 2 minutes left".into()));
        shoot(&w, dir.join(format!("welcome-installing-{name}.png")));
        w.installed_now(true, String::new());
        w.go_to(at(Page::MoreApps));
        shoot(&w, dir.join(format!("welcome-installed-{name}.png")));
    }
}

#[test]
fn the_plugins_page_shows_what_the_catalogue_offers_and_names_none_itself() {
    let offer = |n: &str| Offer { name: n.into(), summary: format!("{n} does a thing."), icon: None };
    let mut w = welcome();
    w.go_to(at(Page::Plugins));
    let before = said(&w).join("\n");
    assert!(before.contains(no_plugins_yet()), "{before}");
    w.plugins = offered(&["One", "Two", "Three", "Four"].map(offer));
    let after = said(&w).join("\n");
    for n in ["One", "Two", "Three"] {
        assert!(after.contains(&format!("{n} does a thing.")), "{after}");
    }
    assert!(!after.contains("Four") && !after.contains(no_plugins_yet()), "{after}");
}

/// Nothing once painted Welcome for the table of pairs. Every page of it,
/// with plugins offered on theirs, is painted in the dark look and the
/// light with each of the twenty highlights; every word and icon really
/// drawn must stand its floor from the colour really under it and be a
/// pair the table of pairs holds.
#[test]
fn welcome_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::drawn;
    let offer = |n: &str| Offer { name: n.into(), summary: format!("{n} does a thing."), icon: None };
    let mut bar = Welcome::new(None, true);
    bar.moving = false;
    let both = std::cell::RefCell::new([welcome(), bar]);
    both.borrow_mut().iter_mut().for_each(|w| w.plugins = offered(&["One", "Two", "Three"].map(offer)));
    drawn::none(drawn::in_every_look("Welcome", 60, || {
        let mut pix = tiny_skia::Pixmap::new(1100, 760).unwrap();
        for w in both.borrow_mut().iter_mut() {
            for page in 0..PAGES.len() {
                w.go_to(page);
                drawn::page(&format!("page {} of Welcome", page + 1));
                let mut ui = Ui::new(w.view(), Theme::for_page("welcome"));
                ui.paint(&mut pix.as_mut(), 1.0);
            }
        }
    }));
}

#[test]
fn the_marks_page_shows_each_kind_with_its_words_and_where_the_marks_are() {
    use crate::common::in_use::Kind;
    let mut w = welcome();
    w.go_to(at(Page::Marks));
    let words = said(&w);
    for kind in Kind::ALL {
        assert!(words.contains(&kind.spoken(&[])), "{kind:?} is said");
    }
    assert!(words.contains(&t!("welcome-marks-key").to_string()));
    assert!(words.contains(&t!("welcome-marks-where").to_string()));
    assert!(pictures::marks_words().contains("half circles"), "the marks are half circles now, not dots");
}

/// The three sizes the page is shown at: 1280 by 800, 175 per cent of a
/// 2256 by 1504 screen, and the least the window goes to.
fn marks_sizes() -> Vec<((u32, u32), f32, &'static str)> {
    let look = theme::welcome();
    let size = |screen: (f32, f32)| {
        let w = window_size(screen);
        (w.0 as u32, w.1 as u32)
    };
    let least = (look.least_width as u32, look.least_height as u32);
    vec![(size((1280.0, 800.0)), 1.0, "1280x800"), (size((2256.0 / 1.75, 1504.0 / 1.75)), 1.75, "2256x1504-175"), (least, 1.0, "least")]
}

fn paint_marks(size: (u32, u32), scale: f32, light: bool) -> tiny_skia::Pixmap {
    let mut w = welcome();
    w.size = (size.0 as f32, size.1 as f32);
    w.go_to(at(Page::Marks));
    let mut ui = Ui::new(w.view(), Theme::new(light, &crate::common::style::accent()));
    let mut pix = tiny_skia::Pixmap::new((size.0 as f32 * scale) as u32, (size.1 as f32 * scale) as u32).unwrap();
    ui.paint(&mut pix.as_mut(), scale);
    pix
}

/// The picture holds the marks, drawn in each kind's colour from the one
/// table, at every size and in either look.
#[test]
fn the_marks_are_drawn_in_the_tables_colours_at_every_size() {
    use crate::common::in_use::Kind;
    for light in [false, true] {
        for (size, scale, name) in marks_sizes() {
            let pix = paint_marks(size, scale, light);
            for kind in [Kind::Microphone, Kind::Camera, Kind::Screen] {
                let (r, g, b) = kind.colour_in(light);
                let want = [(r * 255.0).round() as i32, (g * 255.0).round() as i32, (b * 255.0).round() as i32];
                let found = pix.pixels().iter().any(|p| p.alpha() == 255
                    && [p.red() as i32, p.green() as i32, p.blue() as i32].iter().zip(want).all(|(a, b)| (a - b).abs() <= 3));
                assert!(found, "{name} light {light}: {kind:?} is drawn in its colour");
            }
        }
    }
}

/// Pictures of the page for looking at: `cargo test -- --ignored shoot_the_marks`,
/// TRINDLE_SHOTS the folder.
#[test]
#[ignore]
fn shoot_the_marks() {
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/shots-marks".into()));
    std::fs::create_dir_all(&out).unwrap();
    for (size, scale, name) in marks_sizes() {
        for (light, look) in [(false, "dark"), (true, "light")] {
            paint_marks(size, scale, light).save_png(out.join(format!("welcome-marks-{name}-{look}.png"))).unwrap();
        }
    }
}

#[test]
fn the_dots_are_said_in_help_as_on_screen() {
    use crate::common::in_use::Kind;
    let help = crate::common::help_pages::page("in-use-dots");
    for kind in Kind::ALL {
        assert!(help.contains(&kind.spoken(&[])), "Help says {kind:?}");
    }
    assert!(help.contains("<!-- screenshot: in-use-dots-") || help.contains("img/in-use-dots-key.png"));
    assert!(!help.contains("Under a favourite"), "Help puts no dots under a favourite");
}

#[test]
fn the_first_page_asks_how_much_you_know() {
    let w = welcome();
    assert_eq!(w.here(), Page::Level);
    let said = said(&w).join("|");
    for level in Level::ALL {
        assert!(said.contains(level.card().1), "{level:?} is offered by its words");
    }
}

#[test]
fn new_to_linux_sees_every_page() {
    let mut w = welcome();
    w.update(Msg::Level(Level::New));
    assert_eq!(w.pages(), PAGES.to_vec());
    assert_eq!(w.here(), Page::Style, "the answer moves on");
}

#[test]
fn used_linux_skips_every_linux_basics_page_and_keeps_the_rest() {
    let mut w = welcome();
    w.update(Msg::Level(Level::Linux));
    let shown = w.pages();
    assert!(shown.iter().all(|p| p.mark() == Mark::Trindle));
    for p in PAGES.iter().filter(|p| p.mark() == Mark::Trindle) {
        assert!(shown.contains(p), "{p:?} is Trindle's own and always shown");
    }
    for own in [Page::Ring, Page::Marks, Page::Plugins, Page::Snapshots, Page::Words, Page::Know] {
        assert!(shown.contains(&own), "{own:?}");
    }
    assert_eq!(w.here(), Page::Style);
    w.update(Msg::Next);
    assert!(said(&w).contains(&format!("Step 3 of {}", shown.len())), "the step count follows the pages shown");
    for _ in 0..shown.len() {
        w.update(Msg::Next);
    }
    assert_eq!(w.here(), Page::Know);
    assert_eq!(w.main_words(), "Start using Trindle");
}

#[test]
fn used_trindle_closes_the_tour_and_marks_it_seen() {
    let mut w = welcome();
    w.update(Msg::Level(Level::Trindle));
    assert_eq!(w.asked, vec![Ask::Seen, Ask::Close]);
    assert_eq!(w.page, 0, "it does not go on");
}

/// The compiler makes every page give a mark; this checks both marks are in use and each page is listed once.
#[test]
fn every_page_is_listed_once_and_both_marks_are_used() {
    let mut seen = Vec::new();
    for p in PAGES.iter() {
        assert!(!seen.contains(&p), "{p:?} is listed twice");
        seen.push(p);
    }
    assert!(PAGES.iter().any(|p| p.mark() == Mark::LinuxBasics) && PAGES.iter().any(|p| p.mark() == Mark::Trindle));
}

#[test]
fn your_own_words_is_a_page_with_a_way_to_settings_and_a_help_page() {
    let mut w = welcome();
    w.go_to(at(Page::Words));
    let said = said(&w);
    assert!(said.contains(&"Custom words".to_string()));
    assert!(said.iter().any(|s| s == "button: Open Region and language"));
    w.update(Msg::Words);
    assert_eq!(w.asked.last(), Some(&Ask::Words));
    let help = crate::common::help_pages::page("own-words");
    assert!(help.lines().any(|l| l == "title: Changing Trindle's words"), "Help has the own-words page");
    assert!(help.contains("Region and language"), "it says where in Settings");
    assert!(help.lines().any(|l| l.starts_with("## ")), "it has something to read");
}

#[test]
fn every_app_row_shows_its_icon_at_the_usual_and_the_least_window() {
    for screen in [(1280.0, 800.0), (908.0, 612.0)] {
        let (ww, wh) = window_size(screen);
        let mut w = welcome();
        w.resized(ww, wh);
        let size = w.row_icon_size(w.tile());
        assert!(size.is_some_and(|s| s >= 16.0), "no room for an icon at {screen:?}: row {}", w.row_width());
    }
}

#[test]
fn an_app_whose_own_id_ends_in_desktop_keeps_its_icon_in_the_catalogue() {
    let dir = std::env::temp_dir().join(format!("trindle-welcome-icons-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("icons/128x128")).unwrap();
    std::fs::write(dir.join("icons/128x128/org.telegram.desktop.png"), b"x").unwrap();
    std::fs::write(dir.join("appstream.xml"), r#"<components>
        <component type="desktop-application"><id>org.telegram.desktop</id><name>Telegram</name>
          <icon type="cached" width="128" height="128">org.telegram.desktop.png</icon></component>
        <component type="desktop-application"><id>org.old.Thing.desktop</id><name>Thing</name></component></components>"#).unwrap();
    let apps = catalogue::parse(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(apps.get("org.telegram.desktop").is_some_and(|a| a.icon.is_some()));
    assert!(apps.contains_key("org.old.Thing"));
}

/// The firewall page, for looking at: `cargo test -- --ignored shoot_the_firewall_page`.
#[test]
#[ignore]
fn shoot_the_firewall_page() {
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/shots".into()));
    std::fs::create_dir_all(&out).unwrap();
    let mut w = welcome();
    w.size = (1100.0, 720.0);
    w.firewall = false;
    w.go_to(at(Page::Firewall));
    let mut ui = Ui::new(w.view(), Theme::new(false, &crate::common::style::accent()));
    let mut pix = tiny_skia::Pixmap::new(1100, 720).unwrap();
    ui.paint(&mut pix.as_mut(), 1.0);
    pix.save_png(out.join("welcome-firewall.png")).unwrap();
}

/// Opened offline, the apps have no icons yet; when the internet comes the
/// catalogue is read again, once, and never while a read is under way.
#[test]
fn the_catalogue_is_read_again_when_the_internet_comes() {
    let mut w = welcome();
    w.online = false;
    assert!(w.wants_catalogue(true), "the internet came and the catalogue was never read");
    assert!(!w.wants_catalogue(false), "still offline");
    w.reading = true;
    assert!(!w.wants_catalogue(true), "a read is under way");
    w.reading = false;
    w.known = Some(Default::default());
    assert!(!w.wants_catalogue(true), "the catalogue is already read");
    w.known = None;
    w.online = true;
    assert!(!w.wants_catalogue(true), "it was online already");
}

/// Every app offered has its own icon in the Welcome, a real PNG, and the
/// package installs them where the Welcome looks; so the apps show their
/// icons offline, before Flathub's catalogue is read.
#[test]
fn every_app_offered_carries_its_own_icon() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (id, _) in every_app() {
        let file = here.join("share/app-icons").join(format!("{id}.png"));
        let bytes = std::fs::read(&file).unwrap_or_else(|_| panic!("no icon for {id}"));
        assert!(bytes.starts_with(b"\x89PNG"), "{id} is not a PNG");
        assert!(super::view::own_icon(id).starts_with(super::view::OWN_ICONS));
    }
    let deb = std::fs::read_to_string(here.join("packaging/build-deb.sh")).unwrap();
    assert!(deb.contains(&format!("$stage{}", super::view::OWN_ICONS)), "the package does not install the icons");
}

/// Offline, going forward to the apps shows the way to connect first, every
/// time; a connection goes on to the apps and Skip ends the tour.
#[test]
fn offline_the_way_to_connect_comes_before_the_apps() {
    let mut w = welcome();
    w.online = false;
    let apps = at(Page::Apps);
    w.go_to(apps - 1);
    w.go_to(apps);
    assert!(w.connect, "the apps came without the way to connect");
    assert_ne!(w.page, apps);
    w.update(Msg::Main);
    assert!(!w.connect && w.ended && w.page != apps, "Skip ends the tour: no apps without a connection");

    let mut w = welcome();
    w.online = false;
    w.go_to(apps - 1);
    w.go_to(apps);
    w.set_online(true);
    assert!(!w.connect && w.page == apps, "a connection did not go on to the apps");

    let mut w = welcome();
    w.online = true;
    w.go_to(apps - 1);
    w.go_to(apps);
    assert!(!w.connect && w.page == apps, "online, the way to connect showed");
}

/// Pictures of the choose-apps page with Flatpak on and off, into the folder WELCOME_SHOTS names.
#[test]
#[ignore]
fn shoot_the_apps_page_with_flatpak_on_and_off() {
    let Some(dir) = std::env::var_os("WELCOME_SHOTS").map(PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let (ww, wh) = window_size((1280.0, 800.0));
    let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/app-icons");
    for (on, name) in [(true, "apps-flatpak-on"), (false, "apps-flatpak-off")] {
        let mut w = welcome();
        w.flatpak = on;
        w.icons = every_app().map(|(id, _)| (id.to_string(), icons.join(format!("{id}.png")))).collect();
        w.resized(ww, wh);
        w.go_to(at(Page::Apps));
        let mut ui = Ui::new(w.view(), Theme::new(false, "#fbc711"));
        let mut pix = tiny_skia::Pixmap::new(ww as u32, wh as u32).unwrap();
        ui.paint(&mut pix.as_mut(), 1.0);
        pix.save_png(dir.join(format!("{name}.png"))).unwrap();
    }
}
