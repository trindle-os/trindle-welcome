//! Tests for the Welcome on a desktop with the bottom bar instead of the ring.

use std::collections::BTreeMap;

use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;

use super::*;
use super::pages::{know_cards, Desk, Point};
use super::pictures::{self, Pic};

fn with(bar: bool) -> Welcome {
    let mut w = Welcome::new(None, bar);
    w.moving = false;
    w.clicks = 1;
    w
}

fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric()).any(|w| w.eq_ignore_ascii_case(word))
}

fn line(p: &Point) -> String {
    format!("{} {}", p.head, p.line)
}

fn everything(bar: bool) -> String {
    let mut w = with(bar);
    let desk = w.desk();
    let mut all = if bar { vec![pictures::bar_shot_words().to_string(), pictures::open_bar_words().to_string()] } else { Vec::new() };
    all.extend(know_cards(desk).iter().flat_map(|(pic, _, head, line)| [pic.words().to_string(), head.to_string(), line.to_string()]));
    w.install = Install::Done(vec!["org.videolan.VLC".into(), "org.gimp.GIMP".into()]);
    all.push(w.status().said().join("\n"));
    w.install = Install::Done(vec!["org.videolan.VLC".into()]);
    all.push(w.status().said().join("\n"));
    w.install = Install::Idle;
    for (n, page) in PAGES.iter().enumerate().filter(|(_, p)| **p != Page::Style) {
        w.go_to(n);
        all.push(page.spoken(n + 1, PAGES.len(), desk));
        all.extend(page.points(desk).iter().map(line));
        all.push(w.view().said().join("\n"));
    }
    all.join("\n")
}

#[test]
fn with_the_bar_no_word_names_the_ring_and_with_the_ring_none_names_the_bar() {
    let bar = everything(true);
    assert!(!has_word(&bar, "ring"), "the bar's pages name the ring:\n{bar}");
    assert!(bar.contains("menu") && bar.contains("the bar"), "the bar's pages speak of the menu and the bar");
    assert!(!bar.to_lowercase().contains("bottom bar"), "its name is Bar:\n{bar}");
    let ring = everything(false);
    assert!(!ring.to_lowercase().contains("the bar") && !has_word(&ring, "bar"), "the ring's pages name the bar:\n{ring}");
    assert!(has_word(&ring, "ring"));
}

#[test]
fn the_bar_has_its_own_pages_for_the_first_two_and_the_ring_keeps_its_words() {
    let (ring, bar) = (Desk::Ring(1), Desk::Bar);
    assert_eq!(Page::Ring.title(ring), "Open the ring");
    assert_eq!(Page::Ring.title(bar), "Open the menu");
    assert_eq!(Page::Ring.sentence(Desk::Ring(2)), t!("welcome-sentence-ring-two"));
    assert_eq!(Page::Ring.sentence(bar), t!("welcome-sentence-ring-bar"));
    assert_eq!(Page::Hello.sentence(ring), "Everything needed is in one circle, called the ring.");
    assert_ne!(Page::Hello.sentence(bar), Page::Hello.sentence(ring));
    for page in PAGES {
        if !matches!(page, Page::Hello | Page::Ring | Page::Know) {
            assert_eq!(page.sentence(bar), page.sentence(ring), "{page:?} is the same on both desktops");
            assert_eq!(page.points(bar), page.points(ring), "{page:?} has the same points on both");
        }
    }
    let spoken = Page::Ring.spoken(4, 16, bar);
    assert!(spoken.contains("Open the menu") && spoken.contains(Page::Ring.sentence(bar)), "{spoken}");
}

#[test]
fn the_bars_marks_are_on_its_pictures_places_and_each_has_a_number() {
    let points = Page::Hello.points(Desk::Bar);
    let marks = pages::marks(&points);
    assert_eq!(marks, [pictures::BAR_APPS, pictures::BAR_SWITCHES, pictures::BAR_TIME, pictures::BAR_MENU_BUTTON]);
    assert!(marks.iter().all(|(x, y)| (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y)));
    assert_eq!(points.len(), Page::Hello.points(Desk::Ring(1)).len(), "as many points as the ring's");
    assert!(Page::Ring.points(Desk::Bar).iter().all(|p| p.at.is_none()), "the open page has icons, not marks");
}

#[test]
fn the_good_to_know_card_shows_the_ring_shot_or_the_bars_end() {
    let [.., ring, _] = know_cards(Desk::Ring(1));
    let [.., bar, _] = know_cards(Desk::Bar);
    assert_eq!(ring.0, Pic::Shot(pictures::Photo::KnowRing));
    assert_eq!(bar.0, Pic::BarEnd);
    assert!(ring.2.contains("ring") && bar.2.contains("bar"));
}

#[test]
fn the_page_that_opens_the_ring_shows_nothing_that_moves_with_the_bar() {
    let mut w = with(true);
    w.moving = true;
    w.go_to(at_page(Page::Ring));
    assert!(!w.animating());
    let mut w = with(false);
    w.moving = true;
    w.go_to(at_page(Page::Ring));
    assert!(w.animating());
}

fn at_page(page: Page) -> usize {
    PAGES.iter().position(|p| *p == page).expect("a page")
}

#[test]
fn every_page_fits_its_window_and_every_picture_has_words_with_either_desktop() {
    use crate::toolkit::widget::What;
    fn check(n: &Node<Msg>, page: Page) {
        if let What::Drawing { size, tip, .. } = &n.what {
            assert!(size.0 < 100.0 || !tip.is_empty(), "a picture on {page:?} has no words");
        }
        n.items().iter().for_each(|i| check(i, page));
    }
    let look = theme::welcome();
    for bar in [false, true] {
        let mut w = with(bar);
        w.installed = ["org.mozilla.firefox".to_string()].into_iter().collect();
        w.picked = ["org.gimp.GIMP".to_string()].into_iter().collect();
        for (width, height) in [(look.least_width, look.least_height), (look.width, look.height), (1600.0, 1000.0)] {
            w.resized(width, height);
            for (n, page) in PAGES.iter().enumerate() {
                w.go_to(n);
                check(&w.view(), *page);
                let needs = Ui::new(w.view(), Theme::new(false, "#fbc711")).natural_height(width);
                assert!(needs <= height, "bar {bar}: {page:?} needs {needs} points at {width} by {height}");
            }
        }
    }
}

#[test]
fn the_drawn_bar_has_its_icons_at_the_real_bars_ends() {
    let side = |right: bool| pictures::BAR_ICONS.iter().filter(|(x, _)| if right { *x > pictures::BAR_WINDOW.1 } else { *x < pictures::BAR_WINDOW.0 })
        .map(|(_, icon)| *icon).collect::<Vec<_>>();
    assert_eq!(side(false), ["starred-symbolic", "applications-utilities-symbolic"]);
    assert_eq!(side(true), ["edit-paste-symbolic", "preferences-system-notifications-symbolic", "software-update-available-symbolic"]);
}

#[test]
fn the_bars_pictures_are_drawn_at_every_size_in_both_looks() {
    let mut w = with(true);
    for light in [false, true] {
        for (size, scale) in [((1040u32, 680u32), 1.0f32), ((908, 612), 1.0), ((1040, 680), 1.75)] {
            w.resized(size.0 as f32, size.1 as f32);
            for page in [Page::Hello, Page::Ring, Page::Know] {
                w.go_to(at_page(page));
                let mut px = tiny_skia::Pixmap::new((size.0 as f32 * scale) as u32, (size.1 as f32 * scale) as u32).unwrap();
                Ui::new(w.view(), Theme::new(light, "#fbc711")).paint(&mut px.as_mut(), scale);
                let first = px.pixels()[0];
                assert!(px.pixels().iter().any(|p| *p != first), "{page:?} is drawn at {size:?}, light {light}");
            }
        }
    }
}

#[test]
fn the_desktop_is_the_bar_only_when_the_setting_says_bar() {
    let conf = |v: Option<&str>| v.map(|v| BTreeMap::from([("ring_style".to_string(), v.to_string())])).unwrap_or_default();
    assert!(bar_in(&conf(Some("bar"))));
    for other in [None, Some("ring"), Some("Bar"), Some(""), Some("bar ")] {
        assert!(!bar_in(&conf(other)), "{other:?} is the ring");
    }
    assert_eq!(with(true).desk(), Desk::Bar);
    assert_eq!(with(false).desk(), Desk::Ring(1));
}

#[test]
fn closing_the_first_tour_greets_with_the_ring_and_with_the_bar_starts_nothing() {
    assert_eq!(greeting(true, false), Some(&["trindle-ring"][..]));
    assert_eq!(greeting(true, true), None, "the menu stays shut");
    assert_eq!(greeting(false, false), None, "a later tour opens nothing");
    assert_eq!(greeting(false, true), None);
}

#[test]
fn a_chosen_style_is_kept_and_the_desktop_takes_it_at_once() {
    for bar in [true, false] {
        let mut told = Vec::new();
        choose_style(bar, |argv| told.extend(argv.iter().map(|a| a.to_string())));
        assert_eq!((bar_chosen(), told), (bar, vec!["trindle-ring".to_string(), "--restyle".into()]));
    }
}

const RING_ONLY: [&str; 5] = ["ring", "circle", "edge", "round", "middle"];

#[test]
fn with_ring_style_bar_in_the_settings_no_page_speaks_only_of_the_ring() {
    let conf = BTreeMap::from([("ring_style".to_string(), "bar".to_string())]);
    assert!(bar_in(&conf));
    let all = everything(bar_in(&conf));
    let text: String = all.lines().filter(|l| !l.contains("half circle") && !l.starts_with("Top middle")).collect::<Vec<_>>().join("\n");
    for word in RING_ONLY {
        assert!(!has_word(&text, word), "a page with the bar names the ring's {word:?}:\n{text}");
    }
    let mut w = with(bar_in(&conf));
    for (n, page) in PAGES.iter().enumerate() {
        w.go_to(n);
        let shown = w.desk() == Desk::Bar;
        assert!(shown, "{page:?} is shown for the ring");
    }
    assert_eq!(know_cards(w.desk())[2].0, Pic::BarEnd);
}

fn pictured(n: &Node<Msg>, words: &str) -> bool {
    use crate::toolkit::widget::What;
    let large = |i: &Node<Msg>| matches!(i.what, What::Drawing { size, .. } if size.0 >= 64.0 && i.items().is_empty());
    (n.items().iter().any(large) && n.said().iter().any(|s| s == words)) && !n.items().iter().any(|i| i.items().iter().any(large))
        || n.items().iter().any(|i| pictured(i, words))
}

#[test]
fn typing_to_find_comes_first_on_its_page_with_a_picture_in_each_desktops_own_words() {
    let (ring, bar) = (t!("welcome-ring-type"), t!("welcome-ring-type-bar"));
    for (is_bar, mine, theirs) in [(false, ring, bar), (true, bar, ring)] {
        let mut w = with(is_bar);
        w.go_to(at_page(Page::Ring));
        let said = w.view().said();
        assert!(said.iter().all(|s| s != theirs), "the other desktop's words: {said:?}");
        let at = |words: &str| said.iter().position(|s| s == words).unwrap_or_else(|| panic!("{words:?} is not said: {said:?}"));
        let points = Page::Ring.points(w.desk());
        assert_eq!(points[0].head, mine);
        for later in &points[1..] {
            assert!(at(mine) < at(later.head), "{mine:?} comes after {:?}", later.head);
        }
        assert!(pictured(&w.view(), mine), "no picture with {mine:?}");
    }
}

#[test]
fn the_page_with_typing_to_find_fits_in_every_language() {
    use crate::toolkit::lang::{english, with_catalogue, Bundle, Catalogue};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("share/lang");
    let look = theme::welcome();
    let mut languages = 0;
    for dir in std::fs::read_dir(root).unwrap().flatten() {
        let tag = dir.file_name().to_string_lossy().into_owned();
        let text: String = std::fs::read_dir(dir.path()).unwrap().flatten()
            .map(|f| std::fs::read_to_string(f.path()).unwrap() + "\n").collect();
        with_catalogue(Catalogue::new(Bundle::from_text(&tag, &text), english()), || {
            for bar in [false, true] {
                let mut w = with(bar);
                w.go_to(at_page(Page::Ring));
                for (width, height) in [(look.least_width, look.least_height), (look.width, look.height), (1600.0, 1000.0)] {
                    w.resized(width, height);
                    let needs = Ui::new(w.view(), Theme::new(false, "#fbc711")).natural_height(width);
                    assert!(needs <= height, "{tag}, bar {bar}: {needs} points at {width} by {height}");
                }
            }
        });
        languages += 1;
    }
    assert!(languages >= 17, "{languages} languages");
}

#[test]
fn the_points_under_the_picture_sit_as_close_as_their_columns_from_the_top() {
    use crate::toolkit::widget::Rect;
    let look = theme::welcome();
    for bar in [false, true] {
        for (width, height) in [(look.least_width, look.least_height), (look.width, look.height), (1600.0, 1000.0)] {
            let mut w = with(bar);
            w.go_to(at_page(Page::Ring));
            w.resized(width, height);
            let mut ui = Ui::new(w.view(), Theme::chosen());
            let _: Vec<(String, Rect)> = ui.places_at_scale((width as u32, height as u32), 1.0);
            let nodes = ui.access("").nodes;
            let at = |words: &str| nodes.iter().filter(|(_, n)| n.label() == Some(words) || n.value() == Some(words))
                .find_map(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("no place for {words:?}"));
            let points = Page::Ring.points(w.desk());
            let rows: Vec<_> = points[1..].chunks(2).map(|two| {
                let top = two.iter().map(|p| at(p.head).y0).fold(f64::MAX, f64::min);
                let low = two.iter().map(|p| at(p.line).y1).fold(0.0, f64::max);
                (top, low)
            }).collect();
            assert!(rows.len() > 1, "{rows:?}");
            let across = at(points[2].head).x0 - 14.0 - 32.0 - at(points[1].line).x1;
            for pair in rows.windows(2) {
                let down = pair[1].0 - pair[0].1;
                assert!((down - across).abs() <= 1.0, "bar {bar}: {down} between rows, {across} between columns at {width} by {height}");
            }
            if height >= 1000.0 {
                let spare = f64::from(height) - rows[rows.len() - 1].1;
                assert!(spare > 200.0, "bar {bar}: only {spare} left under the last row");
            }
        }
    }
}
