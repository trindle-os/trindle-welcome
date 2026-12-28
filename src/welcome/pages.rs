//! The pages of the tour and what each offers: the apps on the first pages, the cards of what is worth knowing, and how far the person has got.

use crate::toolkit::t;

use super::plugins::Offer;
use super::Offered;

/// The apps offered, by kind, as (kind, its icon, [(Flathub id, name)]).
/// Nothing is picked to begin with; once Flathub's catalogue is read, an app
/// not in it is left out. App names are names, not words.
pub(super) type Kinds = Vec<(&'static str, &'static str, Vec<(&'static str, &'static str)>)>;

pub(super) fn first_apps() -> Kinds {
    vec![
        (t!("welcome-kind-browser"), "web-browser-symbolic",
         vec![("com.brave.Browser", "Brave"), ("org.chromium.Chromium", "Chromium"), ("org.mozilla.firefox", "Firefox"),
           ("io.gitlab.librewolf-community", "LibreWolf"), ("app.zen_browser.zen", "Zen")]),
        (t!("welcome-kind-email"), "mail-send-symbolic",
         vec![("eu.betterbird.Betterbird", "Betterbird"), ("org.gnome.Geary", "Geary"), ("org.mozilla.thunderbird", "Thunderbird")]),
        (t!("welcome-kind-chat"), "system-users-symbolic",
         vec![("com.discordapp.Discord", "Discord"), ("org.signal.Signal", "Signal"), ("org.telegram.desktop", "Telegram")]),
        (t!("welcome-kind-office"), "x-office-document-symbolic",
         vec![("org.libreoffice.LibreOffice", "LibreOffice"), ("org.onlyoffice.desktopeditors", "ONLYOFFICE")]),
    ]
}

pub(super) fn more_apps() -> Kinds {
    vec![
        (t!("welcome-kind-media"), "audio-x-generic-symbolic",
         vec![("io.github.celluloid_player.Celluloid", t!("welcome-app-video-player")), ("io.mpv.Mpv", "mpv"), ("com.spotify.Client", "Spotify"), ("org.videolan.VLC", "VLC")]),
        (t!("welcome-kind-pictures"), "image-x-generic-symbolic",
         vec![("org.gimp.GIMP", "GIMP"), ("org.inkscape.Inkscape", "Inkscape"), ("org.kde.krita", "Krita"), ("org.gnome.Loupe", t!("welcome-app-image-viewer"))]),
        (t!("welcome-kind-notes"), "document-edit-symbolic",
         vec![("md.obsidian.Obsidian", "Obsidian"), ("org.keepassxc.KeePassXC", "KeePassXC")]),
        (t!("welcome-kind-pdf"), "document-open-symbolic",
         vec![("org.gnome.Papers", t!("welcome-app-document-viewer")), ("com.github.xournalpp.xournalpp", "Xournal++")]),
    ]
}

/// How many plugins the Plugins page shows: the first few the catalogue
/// offers, whatever they are. None is named here.
const PLUGINS_SHOWN: usize = 3;

/// The first few plugins of a catalogue, as the page shows them.
pub(super) fn offered(offers: &[Offer]) -> Vec<Offered> {
    offers.iter().take(PLUGINS_SHOWN)
        .map(|o| Offered { icon: o.icon.clone(), name: o.name.clone(), line: o.summary.clone() })
        .collect()
}

/// One point beside a page's picture: where its number sits on the
/// picture, as shares of its width and height, or none when it has no
/// place there and shows its icon instead; its head and its line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Point {
    pub at: Option<(f32, f32)>,
    pub icon: &'static str,
    pub head: &'static str,
    pub line: &'static str,
}

const fn marked(x: f32, y: f32, icon: &'static str, head: &'static str, line: &'static str) -> Point {
    Point { at: Some((x, y)), icon, head, line }
}

const fn plain(icon: &'static str, head: &'static str, line: &'static str) -> Point {
    Point { at: None, icon, head, line }
}

/// Where a page's numbered marks sit on its picture, in the order they are
/// numbered.
pub(super) fn marks(points: &[Point]) -> Vec<(f32, f32)> {
    points.iter().filter_map(|p| p.at).collect()
}

/// What the desktop has: the ring, which the edge opens with this many
/// clicks, or the bottom bar, whose menu a button or the Super key opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Desk {
    Ring(u8),
    Bar,
}

impl Desk {
    pub(super) fn bar(self) -> bool {
        self == Desk::Bar
    }
}

/// The ring's message, or the bar's when the desktop has the bar.
macro_rules! either {
    ($desk:expr, $ring:literal, $bar:literal) => {
        if $desk.bar() { t!($bar) } else { t!($ring) }
    };
}

/// The ring, as it is: what each numbered part is.
fn ring_points() -> Vec<Point> {
    vec![
        marked(0.86, 0.37, "view-app-grid-symbolic", t!("welcome-hello-apps"), t!("welcome-hello-apps-line")),
        marked(0.675, 0.445, "audio-volume-high-symbolic", t!("welcome-hello-switches"), t!("welcome-hello-switches-line")),
        marked(0.325, 0.53, "preferences-system-time-symbolic", t!("welcome-hello-time"), t!("welcome-hello-time-line")),
        marked(0.56, 0.676, "view-app-grid-symbolic", t!("welcome-hello-all"), t!("welcome-hello-all-line")),
    ]
}

/// The bottom bar and its open menu: what each numbered part is, in the
/// order of the ring's, on the same places as the picture draws them.
fn bar_points() -> Vec<Point> {
    use super::pictures::{BAR_APPS, BAR_MENU_BUTTON, BAR_SWITCHES, BAR_TIME};
    vec![
        marked(BAR_APPS.0, BAR_APPS.1, "view-app-grid-symbolic", t!("welcome-hello-apps"), t!("welcome-hello-apps-line-bar")),
        marked(BAR_SWITCHES.0, BAR_SWITCHES.1, "audio-volume-high-symbolic", t!("welcome-hello-switches-bar"), t!("welcome-hello-switches-line-bar")),
        marked(BAR_TIME.0, BAR_TIME.1, "preferences-system-time-symbolic", t!("welcome-hello-time"), t!("welcome-hello-time-line-bar")),
        marked(BAR_MENU_BUTTON.0, BAR_MENU_BUTTON.1, "view-app-grid-symbolic", t!("welcome-hello-all"), t!("welcome-hello-all-line-bar")),
    ]
}

/// Finding an app by typing, first and with its own picture; then opening
/// the menu by its button or by the key, and closing it.
fn open_menu_points() -> Vec<Point> {
    vec![
        plain("input-keyboard-symbolic", t!("welcome-ring-type-bar"), t!("welcome-ring-type-line-bar")),
        plain("input-mouse-symbolic", t!("welcome-ring-menu-bar"), t!("welcome-ring-menu-line-bar")),
        plain("input-keyboard-symbolic", t!("welcome-ring-super"), t!("welcome-ring-super-line")),
        plain("window-close-symbolic", t!("welcome-ring-close"), t!("welcome-ring-close-line")),
    ]
}

/// Finding any app by typing, first and with its own picture; then opening
/// the ring by the edge, with the clicks the edge is set to, or by the key,
/// and closing it.
fn open_points(clicks: u8) -> Vec<Point> {
    let (click, line) = if clicks > 1 {
        (t!("welcome-ring-click-two"), t!("welcome-ring-click-line"))
    } else {
        (t!("welcome-ring-click-one"), t!("welcome-ring-click-line"))
    };
    vec![
        plain("input-keyboard-symbolic", t!("welcome-ring-type"), ""),
        plain("input-mouse-symbolic", t!("welcome-ring-edge"), t!("welcome-ring-edge-line")),
        plain("input-mouse-symbolic", click, line),
        plain("input-keyboard-symbolic", t!("welcome-ring-super"), t!("welcome-ring-super-line")),
        plain("window-close-symbolic", t!("welcome-ring-close"), t!("welcome-ring-close-line")),
    ]
}

/// Files and folders, as any Linux desktop has them, marked on Folders.
fn files_points() -> Vec<Point> {
    vec![
        marked(0.25, 0.079, "go-home-symbolic", t!("welcome-files-home"), t!("welcome-files-home-line")),
        marked(0.90, 0.135, "view-reveal-symbolic", t!("welcome-files-hidden"), t!("welcome-files-hidden-line")),
        marked(0.115, 0.634, "drive-removable-media-symbolic", t!("welcome-files-drives"), t!("welcome-files-drives-line")),
        marked(0.085, 0.268, "user-trash-symbolic", t!("welcome-files-trash"), t!("welcome-files-trash-line")),
    ]
}

/// Where software comes from on Linux, marked on Apps.
fn software_points() -> Vec<Point> {
    vec![
        marked(0.56, 0.05, "system-search-symbolic", t!("welcome-software-search"), t!("welcome-software-search-line")),
        marked(0.775, 0.521, "list-add-symbolic", t!("welcome-software-install"), t!("welcome-software-install-line")),
        marked(0.175, 0.191, "software-update-available-symbolic", t!("welcome-software-updates"), t!("welcome-software-updates-line")),
        plain("package-x-generic-symbolic", t!("welcome-software-exe"), t!("welcome-software-exe-line")),
    ]
}

/// Plugins: where they are and what each may do.
pub(super) fn plugin_points() -> Vec<Point> {
    vec![
        plain("view-app-grid-symbolic", t!("welcome-plugins-in-apps"), t!("welcome-plugins-in-apps-line")),
        plain("security-high-symbolic", t!("welcome-plugins-allowed"), t!("welcome-plugins-allowed-line")),
    ]
}

/// What each answer to the first question shows: the page names it adds
/// for someone new to Linux, a few of Trindle's own for someone who knows
/// Linux, and nothing for someone who knows Trindle.
pub(super) fn level_topics(level: Level, desk: Desk) -> Vec<&'static str> {
    match level {
        Level::New => PAGES.iter().filter(|p| p.mark() == Mark::LinuxBasics).map(|p| p.title(desk)).collect(),
        Level::Linux => [Page::Ring, Page::Apps, Page::Plugins, Page::Snapshots].iter().map(|p| p.title(desk)).collect(),
        Level::Trindle => Vec::new(),
    }
}

/// Why the computer sometimes asks for a password.
fn admin_points() -> Vec<Point> {
    vec![
        plain("dialog-password-symbolic", t!("welcome-admin-why"), t!("welcome-admin-why-line")),
        plain("system-lock-screen-symbolic", t!("welcome-admin-who"), t!("welcome-admin-who-line")),
        plain("dialog-information-symbolic", t!("welcome-admin-not"), t!("welcome-admin-not-line")),
        plain("dialog-warning-symbolic", t!("welcome-admin-care"), t!("welcome-admin-care-line")),
    ]
}

/// Crash reports: what a report holds and what it never does.
pub(super) fn report_points() -> Vec<Point> {
    vec![
        plain("avatar-default-symbolic", t!("welcome-reports-anon"), t!("welcome-reports-anon-line")),
        plain("security-high-symbolic", t!("welcome-reports-private"), t!("welcome-reports-private-line")),
    ]
}

/// The firewall: what it does on, that ports are then closed, and where to
/// open one.
pub(super) fn firewall_points() -> Vec<Point> {
    vec![
        plain("security-high-symbolic", t!("welcome-firewall-on"), t!("welcome-firewall-on-line")),
        plain("network-wired-symbolic", t!("welcome-firewall-ports"), t!("welcome-firewall-ports-line")),
    ]
}

/// The marks at the top of the screen: where they are, and what a mark says.
fn marks_points() -> Vec<Point> {
    vec![
        marked(0.0, 0.0, "dialog-information-symbolic", t!("welcome-marks-where"), t!("welcome-marks-where-line")),
    ]
}

/// Snapshots, marked on Settings' Snapshots page.
fn snapshot_points() -> Vec<Point> {
    vec![
        marked(0.012, 0.319, "document-revert-symbolic", t!("welcome-snap-taken"), t!("welcome-snap-taken-line")),
        marked(0.27, 0.339, "edit-undo-symbolic", t!("welcome-snap-back"), t!("welcome-snap-back-line")),
        marked(0.325, 0.837, "camera-photo-symbolic", t!("welcome-snap-take"), t!("welcome-snap-take-line")),
        plain("system-reboot-symbolic", t!("welcome-snap-boot"), t!("welcome-snap-boot-line")),
    ]
}

/// Your own words: changing what Trindle says.
fn words_points() -> Vec<Point> {
    vec![
        plain("document-edit-symbolic", t!("welcome-words-change"), t!("welcome-words-change-line")),
        plain("document-send-symbolic", t!("welcome-words-share"), t!("welcome-words-share-line")),
        plain("preferences-desktop-locale-symbolic", t!("welcome-words-all"), t!("welcome-words-all-line")),
    ]
}

/// The made-up rows of the word sheet: what Trindle says, in this
/// language, and words someone typed instead.
pub(super) fn sheet_rows() -> [(&'static str, &'static str); 3] {
    [
        (t!("welcome-start"), t!("welcome-words-sheet-start")),
        (t!("welcome-install"), t!("welcome-words-sheet-install")),
        (t!("welcome-close"), t!("welcome-words-sheet-close")),
    ]
}

/// Good to know: a screenshot of where each thing is, an icon and a few words.
pub(super) fn know_cards(desk: Desk) -> [(super::pictures::Pic, &'static str, &'static str, &'static str); 4] {
    use super::pictures::{Photo, Pic};
    let (picture, head, line) = if desk.bar() {
        (Pic::BarEnd, t!("welcome-know-ring-bar"), t!("welcome-know-ring-line-bar"))
    } else {
        (Pic::Shot(Photo::KnowRing), t!("welcome-know-ring"), t!("welcome-know-ring-line"))
    };
    [
        (Pic::Shot(Photo::KnowBoxes), "package-x-generic-symbolic", t!("welcome-know-boxes"), t!("welcome-know-boxes-line")),
        (Pic::Shot(Photo::KnowUpdates), "software-update-available-symbolic", t!("welcome-know-updates"), t!("welcome-know-updates-line")),
        (picture, "emblem-system-symbolic", head, line),
        (Pic::Shot(Photo::KnowHelp), "help-about-symbolic", t!("welcome-know-help"), t!("welcome-know-help-line")),
    ]
}

/// How much the person knows, asked on the first page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Every page.
    New,
    /// Only what is Trindle's own.
    Linux,
    /// None: the tour closes.
    Trindle,
}

impl Level {
    pub(super) const ALL: [Level; 3] = [Level::New, Level::Linux, Level::Trindle];

    pub(super) fn card(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Level::New => ("face-smile-symbolic", t!("welcome-level-new"), t!("welcome-level-new-line")),
            Level::Linux => ("utilities-terminal-symbolic", t!("welcome-level-linux"), t!("welcome-level-linux-line")),
            Level::Trindle => ("trindle-ring-symbolic", t!("welcome-level-trindle"), t!("welcome-level-trindle-line")),
        }
    }

    /// How many pages this answer shows, the question's own included;
    /// none for someone who has used Trindle, as the tour closes.
    pub(super) fn pages(self) -> usize {
        match self {
            Level::New => PAGES.len(),
            Level::Linux => PAGES.iter().filter(|p| p.mark() == Mark::Trindle).count(),
            Level::Trindle => 0,
        }
    }
}

/// What a page is about: what any Linux desktop does, which a person who
/// has used Linux skips, or what is Trindle's own, which is always shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    LinuxBasics,
    Trindle,
}

/// The pages, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Level,
    Style,
    Hello,
    Ring,
    Files,
    Software,
    Admin,
    Apps,
    MoreApps,
    Plugins,
    Reports,
    Firewall,
    Marks,
    Snapshots,
    Words,
    Know,
}

pub(super) const PAGES: [Page; 16] = [
    Page::Level, Page::Style, Page::Hello, Page::Ring, Page::Files, Page::Software, Page::Admin, Page::Apps, Page::MoreApps, Page::Plugins,
    Page::Reports, Page::Firewall, Page::Marks, Page::Snapshots, Page::Words, Page::Know,
];

/// The one plain question about crash reports, asked once, here.
pub fn reports_question() -> &'static str {
    t!("welcome-reports-question")
}

/// The window's name, and the first page's title.
pub(super) fn title() -> &'static str {
    t!("welcome-title")
}

impl Page {
    /// The mark every page carries. A page must be given one here to exist.
    pub fn mark(self) -> Mark {
        match self {
            Page::Files | Page::Software | Page::Admin => Mark::LinuxBasics,
            Page::Level | Page::Style | Page::Hello | Page::Ring | Page::Apps | Page::MoreApps | Page::Plugins | Page::Reports | Page::Firewall | Page::Marks
            | Page::Snapshots | Page::Words | Page::Know => Mark::Trindle,
        }
    }

    pub(super) fn title(self, desk: Desk) -> &'static str {
        match self {
            Page::Level => t!("welcome-page-level"),
            Page::Style => t!("welcome-page-style"),
            Page::Files => t!("welcome-page-files"),
            Page::Software => t!("welcome-page-software"),
            Page::Admin => t!("welcome-page-admin"),
            Page::Snapshots => t!("welcome-page-snapshots"),
            Page::Words => t!("welcome-page-words"),
            Page::Hello => title(),
            Page::Ring => either!(desk, "welcome-page-ring", "welcome-page-ring-bar"),
            Page::Apps => t!("welcome-page-apps"),
            Page::MoreApps => t!("welcome-page-more-apps"),
            Page::Plugins => t!("welcome-page-plugins"),
            Page::Reports => t!("welcome-page-reports"),
            Page::Firewall => t!("welcome-page-firewall"),
            Page::Marks => t!("welcome-page-marks"),
            Page::Know => t!("welcome-page-know"),
        }
    }

    /// The one plain sentence under the page's name.
    pub(super) fn sentence(self, desk: Desk) -> &'static str {
        match self {
            Page::Ring if desk.bar() => t!("welcome-sentence-ring-bar"),
            Page::Ring if matches!(desk, Desk::Ring(clicks) if clicks > 1) => t!("welcome-sentence-ring-two"),
            Page::Level => t!("welcome-sentence-level"),
            Page::Style => t!("welcome-sentence-style"),
            Page::Files => t!("welcome-sentence-files"),
            Page::Software => t!("welcome-sentence-software"),
            Page::Admin => t!("welcome-sentence-admin"),
            Page::Snapshots => t!("welcome-sentence-snapshots"),
            Page::Words => t!("welcome-sentence-words"),
            Page::Hello => either!(desk, "welcome-sentence-hello", "welcome-sentence-hello-bar"),
            Page::Ring => t!("welcome-sentence-ring-one"),
            Page::Apps => t!("welcome-sentence-apps"),
            Page::MoreApps => t!("welcome-sentence-more-apps"),
            Page::Plugins => t!("welcome-sentence-plugins"),
            Page::Reports => t!("welcome-sentence-reports-plain"),
            Page::Firewall => t!("welcome-sentence-firewall"),
            Page::Marks => t!("welcome-sentence-marks"),
            Page::Know => t!("welcome-sentence-know"),
        }
    }

    /// Where the page is in the tour and its words, as the screen reader
    /// reads them when it opens.
    pub(super) fn spoken(self, n: usize, total: usize, desk: Desk) -> String {
        t!("welcome-page-spoken", title = self.title(desk), n = n, total = total, sentence = self.sentence(desk))
    }

    /// The apps a picking page offers.
    pub(super) fn kinds(self) -> Option<Kinds> {
        match self {
            Page::Apps => Some(first_apps()),
            Page::MoreApps => Some(more_apps()),
            _ => None,
        }
    }

    /// The points beside its picture; none for a page of its own make.
    pub(super) fn points(self, desk: Desk) -> Vec<Point> {
        match (self, desk) {
            (Page::Hello, Desk::Bar) => bar_points(),
            (Page::Hello, _) => ring_points(),
            (Page::Ring, Desk::Bar) => open_menu_points(),
            (Page::Ring, Desk::Ring(clicks)) => open_points(clicks),
            (Page::Files, _) => files_points(),
            (Page::Software, _) => software_points(),
            (Page::Admin, _) => admin_points(),
            (Page::Marks, _) => marks_points(),
            (Page::Snapshots, _) => snapshot_points(),
            (Page::Words, _) => words_points(),
            (Page::Reports, _) => report_points(),
            (Page::Firewall, _) => firewall_points(),
            (Page::Level | Page::Style | Page::Apps | Page::MoreApps | Page::Plugins | Page::Know, _) => Vec::new(),
        }
    }

    /// Whether its picture moves: the ring's opening does; the bar's menu is shown open.
    pub(super) fn moves(self, desk: Desk) -> bool {
        self == Page::Ring && !desk.bar()
    }
}

/// Every app offered, as (id, name).
pub(super) fn every_app() -> impl Iterator<Item = (&'static str, &'static str)> {
    first_apps().into_iter().chain(more_apps()).flat_map(|(_, _, apps)| apps)
}

pub(super) fn name_of(id: &str) -> String {
    every_app().find(|(i, _)| *i == id).map(|(_, n)| n.to_string()).unwrap_or_else(|| id.to_string())
}

/// Names a few apps the way a person says them; a long list ends with how
/// many more, so the foot never runs to a third line.
pub(super) fn named(names: &[String]) -> String {
    if names.len() <= 3 {
        return crate::common::ui::in_words(names);
    }
    t!("welcome-named-more", first = &names[0], second = &names[1], more = names.len() - 2)
}
