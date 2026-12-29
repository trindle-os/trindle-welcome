//! trindle-welcome.

mod browser;
mod favourites;
mod flatpak;
mod pages;
mod view;
mod install;
mod later;
mod plugins;
mod wifi;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use install::install;
use pages::{every_app, Desk, Level, Mark, offered, Page, PAGES, title};
use view::PART_GAP;
use wifi::{Password, WifiMsg, WifiStep};

use crate::common::files::config_path;
use crate::common::run::{self, spawn};
use crate::store::catalogue;
use crate::toolkit::{t, theme};
use crate::toolkit::event::{Flow, Loop, Post};
use crate::toolkit::input::{Input, Keysym};
use crate::toolkit::ui::{App, Keyboard, Shown};
use crate::toolkit::widget::{column, headline, quiet_action, Length, Node, note, page_title, row, space};
use crate::toolkit::window::{Display, Kind};

pub(crate) mod pictures;

const NAME: &str = "org.trindle.Welcome";

const PATH: &str = "/org/trindle/Welcome";

const XML: &str = r#"<interface name="org.trindle.Welcome"><method name="Show"/></interface>"#;

const DONE: &str = "welcome-done";

pub fn mark_done() {
    mark_done_at(&config_path(DONE));
}

fn mark_done_at(f: &std::path::Path) {
    if let Some(dir) = f.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(f, format!("{}\n", t!("welcome-done-file-note")));
}

#[derive(Clone, Debug, PartialEq)]
enum Install {
    Idle,
    Running(Vec<String>, f32, Option<String>),
    Done(Vec<String>),
    Failed(Vec<String>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MainAct {
    Install,
    Start,
    Next,
    Skip,
    Leave,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Install(Vec<String>),
    Close,
    Plugins,
    Reports(bool),
    Firewall(bool),
    Say(String),
    Seen,
    Words,
    Feedback,
    Network,
    WifiLook(bool),
    WifiJoin(String, Option<Password>),
    WifiOn,
    Style(bool),
    FlatpakOn,
    TakeOff,
    Look,
}

#[derive(Clone, Debug)]
pub enum Msg {
    Next,
    Back,
    Main,
    Close,
    Pick(String),
    Plugins,
    Reports(bool),
    Firewall(bool),
    FirewallDone(bool, Option<String>),
    Retry,
    Level(Level),
    Words,
    Feedback,
    Network,
    Wifi(WifiMsg),
    Style(bool),
    Connect,
    TurnFlatpakOn,
    FlatpakDone(bool, Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
struct Offered {
    icon: Option<PathBuf>,
    name: String,
    line: String,
}

pub struct Welcome {
    page: usize,
    level: Level,
    picked: BTreeSet<String>,
    kept: Option<later::Kept>,
    first: bool,
    other_browser: bool,
    standing: bool,
    fresh: bool,
    pressed: bool,
    own_firefox: bool,
    goes: bool,
    going: bool,
    browser_said: Option<String>,
    flatpak: bool,
    turning: bool,
    flatpak_said: Option<String>,
    settings: PathBuf,
    installed: HashSet<String>,
    known: Option<HashSet<String>>,
    icons: HashMap<String, PathBuf>,
    reading: bool,
    plugins: Vec<Offered>,
    install: Install,
    reports: bool,
    firewall: bool,
    firewall_said: Option<String>,
    clicks: u8,
    bar: bool,
    glow: u32,
    online: bool,
    connect: bool,
    connect_then: Option<usize>,
    ended: bool,
    wifi: WifiStep,
    began: Instant,
    held: Option<f32>,
    moving: bool,
    size: (f32, f32),
    post: Option<Post<Ask>>,
    asked: Vec<Ask>,
}

impl Welcome {
    fn new(post: Option<Post<Ask>>, bar: bool) -> Welcome {
        let look = theme::welcome();
        Welcome {
            page: 0,
            level: Level::New,
            picked: BTreeSet::new(),
            kept: None,
            first: false,
            other_browser: false,
            standing: false,
            fresh: false,
            pressed: false,
            own_firefox: false,
            goes: false,
            going: false,
            browser_said: None,
            flatpak: flatpak::there(),
            turning: false,
            flatpak_said: None,
            settings: crate::common::files::trindle_config(),
            installed: HashSet::new(),
            known: None,
            reading: false,
            icons: HashMap::new(),
            plugins: Vec::new(),
            install: Install::Idle,
            reports: reports_on(),
            firewall: firewall_on(),
            firewall_said: None,
            clicks: edge_clicks(),
            bar,
            glow: 0,
            online: true,
            connect: false,
            connect_then: None,
            ended: false,
            wifi: WifiStep::default(),
            began: Instant::now(),
            held: None,
            moving: crate::common::moving(),
            size: (look.width, look.height),
            post,
            asked: Vec::new(),
        }
    }

    fn desk(&self) -> Desk {
        if self.bar { Desk::Bar } else { Desk::Ring(self.clicks) }
    }

    fn ask(&mut self, a: Ask) {
        match &self.post {
            Some(p) => {
                p.send(a);
            }
            None => self.asked.push(a),
        }
    }

    fn pages(&self) -> Vec<Page> {
        PAGES.into_iter().filter(|p| self.level == Level::New || p.mark() == Mark::Trindle).collect()
    }

    fn here(&self) -> Page {
        self.pages()[self.page]
    }

    fn choose_style(&mut self, bar: bool) {
        self.bar = bar;
        self.ask(Ask::Style(bar));
        self.go_to(self.page + 1);
    }

    fn know(&mut self, level: Level) {
        self.level = level;
        if level == Level::Trindle {
            self.ask(Ask::Seen);
            self.ask(Ask::Close);
        } else {
            self.go_to(self.page + 1);
        }
    }

    fn wants_catalogue(&self, online: bool) -> bool {
        self.flatpak && online && !self.online && self.known.is_none() && !self.reading
    }

    fn set_online(&mut self, online: bool) {
        self.online = online;
        if self.connect && online {
            self.leave_connect();
        }
    }

    fn leave_connect(&mut self) {
        self.wifi.leave();
        match self.connect_then.take() {
            Some(page) => {
                self.connect = false;
                self.go_to(page);
            }
            None => self.ask(Ask::Close),
        }
    }

    fn begin_connect(&mut self, then: Option<usize>) {
        self.connect = true;
        self.ended = false;
        self.connect_then = then;
        self.ask(Ask::Say(connect_spoken(self.pages().len())));
        self.look_wifi(true);
    }

    fn skip_connect(&mut self) {
        self.wifi.leave();
        self.connect = false;
        self.ended = true;
        self.ask(Ask::Say(offline_spoken()));
    }

    fn back_to_connect(&mut self) {
        let then = self.connect_then;
        self.begin_connect(then);
    }

    fn finish(&mut self) {
        if self.online || self.connect || self.ended {
            self.ask(Ask::Close);
            return;
        }
        self.begin_connect(None);
    }

    fn go_to(&mut self, page: usize) {
        let total = self.pages().len();
        let page = page.min(total - 1);
        if page == self.page {
            return;
        }
        if page > self.page && !self.online && !self.connect && self.pages()[page] == Page::Apps {
            self.begin_connect(Some(page));
            return;
        }
        self.page = page;
        self.began = Instant::now();
        self.ask(Ask::Say(self.spoken()));
    }

    fn spoken(&self) -> String {
        let (page, n, total) = (self.here(), self.page + 1, self.pages().len());
        if self.without_flatpak() {
            return t!("welcome-page-spoken", title = page.title(self.desk()), n = n, total = total, sentence = t!("welcome-flatpak-needed"));
        }
        page.spoken(n, total, self.desk())
    }

    fn offered(&self, apps: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        apps.iter().copied().filter(|(id, _)| self.known.as_ref().is_none_or(|k| k.contains(*id))).collect()
    }

    fn main_words(&self) -> &'static str {
        match self.main_act() {
            MainAct::Install if self.picked.is_empty() => t!("welcome-browser-remove"),
            MainAct::Install => t!("welcome-install"),
            MainAct::Start => t!("welcome-start"),
            MainAct::Skip => t!("welcome-connect-skip"),
            MainAct::Leave => t!("welcome-close"),
            MainAct::Next => t!("welcome-next"),
        }
    }

    fn main_act(&self) -> MainAct {
        match self.here() {
            _ if self.ended => MainAct::Leave,
            _ if self.connect => MainAct::Skip,
            Page::MoreApps if (!self.picked.is_empty() || self.goes) && !self.installing() && !self.going => MainAct::Install,
            Page::Know => MainAct::Start,
            _ => MainAct::Next,
        }
    }

    fn enter(&self) -> Option<Msg> {
        match self.main_act() {
            MainAct::Skip => self.wifi.typing.is_some().then_some(Msg::Wifi(WifiMsg::Join)),
            MainAct::Install => None,
            _ => Some(Msg::Main),
        }
    }

    fn main(&mut self) {
        match self.main_act() {
            MainAct::Install if self.picked.is_empty() => {
                self.begin_take_off();
                self.ask(Ask::TakeOff);
                self.go_to(self.page + 1);
            }
            MainAct::Install => {
                if !self.online {
                    return;
                }
                let ids: Vec<String> = self.picked.iter().cloned().collect();
                self.picked.clear();
                self.begin(ids);
                self.go_to(self.page + 1);
            }
            MainAct::Start => self.finish(),
            MainAct::Skip => self.skip_connect(),
            MainAct::Leave => self.ask(Ask::Close),
            MainAct::Next => self.go_to(self.page + 1),
        }
    }
}

impl App for Welcome {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Next if self.connect || self.ended => {}
            Msg::Next => self.go_to(self.page + 1),
            Msg::Back if self.ended => self.back_to_connect(),
            Msg::Back if self.connect => {
                self.connect = false;
                self.connect_then = None;
                self.wifi.leave();
            }
            Msg::Back => self.go_to(self.page.saturating_sub(1)),
            Msg::Main => self.main(),
            Msg::Close => self.ask(Ask::Close),
            Msg::Pick(id) => self.pick(&id),
            Msg::Plugins => self.ask(Ask::Plugins),
            Msg::Level(l) => self.know(l),
            Msg::Words => self.ask(Ask::Words),
            Msg::Feedback => self.ask(Ask::Feedback),
            Msg::Network => self.ask(Ask::Network),
            Msg::Wifi(m) => self.wifi_update(m),
            Msg::Style(bar) => self.choose_style(bar),
            Msg::Connect => self.begin_connect(Some(self.page)),
            Msg::Reports(yes) => {
                self.reports = yes;
                self.ask(Ask::Reports(yes));
            }
            Msg::Firewall(_) if !crate::toolkit::window::persons_own(crate::host::FIREWALL_CHOICE) => {}
            Msg::Firewall(yes) => {
                self.firewall = yes;
                self.firewall_said = None;
                self.ask(Ask::Firewall(yes));
            }
            Msg::FirewallDone(on, why) => {
                self.firewall = on;
                self.firewall_said = why;
            }
            Msg::Retry => self.retry(),
            Msg::TurnFlatpakOn => self.turn_flatpak_on(),
            Msg::FlatpakDone(on, why) => self.flatpak_done(on, why),
        }
    }

    fn view(&self) -> Node<Msg> {
        if self.connect {
            return self.view_connect();
        }
        if self.ended {
            return self.view_offline();
        }
        let page = self.here();
        let step = t!("welcome-step", n = self.page + 1, total = self.pages().len());
        let head = if page == Page::Level {
            column(vec![
                row(vec![page_title(t!("welcome-beta-heading")).width(Length::Fill),
                         quiet_action("mail-send-symbolic", t!("welcome-beta-send")).on_press(Msg::Feedback), note(step)]).gap(theme::sheet().gap),
                headline(t!("welcome-beta-line")).width(Length::Fill),
            ]).gap(4.0)
        } else {
            column(vec![
                row(vec![page_title(page.title(self.desk())).width(Length::Fill), note(step)]).gap(theme::sheet().gap),
                if self.without_flatpak() { space() } else { headline(page.sentence(self.desk())).width(Length::Fill) },
            ]).gap(4.0)
        };
        column(vec![head, self.view_page().height(Length::Fill), self.foot()])
            .gap(PART_GAP).padding(theme::sheet().page_padding)
    }

    fn intercept_with(&self, input: &Input, at: Keyboard) -> Option<Msg> {
        let Input::Key { sym, mods, .. } = input else { return None };
        if mods.ctrl || mods.alt || mods.logo {
            return None;
        }
        match *sym {
            Keysym::Escape if self.connect && self.wifi.typing.is_some() => Some(Msg::Wifi(WifiMsg::Cancel)),
            Keysym::Escape => Some(Msg::Close),
            Keysym::Right | Keysym::Page_Down if !at.arrows => Some(Msg::Next),
            Keysym::Left | Keysym::Page_Up if !at.arrows => Some(Msg::Back),
            Keysym::Return | Keysym::KP_Enter if !at.keys => self.enter(),
            _ => None,
        }
    }

    fn resized(&mut self, w: f32, h: f32) -> bool {
        let before = self.tile();
        self.size = (w, h);
        self.tile() != before
    }
}

pub fn window_size(screen: (f32, f32)) -> (f32, f32) {
    let look = theme::welcome();
    let w = look.width.min(screen.0 - 48.0).max(look.least_width.min(screen.0));
    let h = look.height.min(screen.1 - 72.0).max(look.least_height.min(screen.1 - 40.0));
    (w.floor(), h.floor())
}

fn start(events: &Loop, first: bool) -> Option<Rc<Shown<Welcome>>> {
    let gone = events.clone();
    let display = Display::connect(events, move || gone.quit())?;
    run::hand_back_to(events);
    if first {
        mark_done();
    }
    let slot: Rc<RefCell<Weak<Shown<Welcome>>>> = Rc::new(RefCell::new(Weak::new()));
    let closed = Rc::new(std::cell::Cell::new(false));
    let (s, ev, c) = (slot.clone(), events.clone(), closed.clone());
    let post = events.post(move |a: Ask| {
        let Some(shown) = s.borrow().upgrade() else { return };
        answer(a, &shown, &ev, first, &c);
    });
    let mut app = Welcome::new(Some(post.clone()), bar_chosen());
    app.kept = Some(later::Kept::here());
    app.first = first;
    app.other_browser = first && browser::opens_links(&browser::places());
    app.meet_browser();
    let screen = display.places().first().map(|p| (p[2] as f32, p[3] as f32)).unwrap_or((1280.0, 800.0));
    let (w, h) = window_size(screen);
    let kind = Kind::Window { title: title().into(), app_id: NAME.into() };
    let shown = Rc::new(Shown::open(events, &display, kind, (w as u32, h as u32), app)?);
    *slot.borrow_mut() = Rc::downgrade(&shown);
    let p = post.clone();
    shown.window.on_close(move || {
        p.send(Ask::Close);
    });
    read_what_is_there(&shown);
    keep_looking(&shown, events);
    shown.change(|s| s.set_online(crate::common::online()));
    let (p, desk) = shown.with(|s| (s.here(), s.desk()));
    shown.announce(&p.spoken(1, PAGES.len(), desk));
    Some(shown)
}

fn connect_spoken(total: usize) -> String {
    t!("welcome-page-spoken", title = t!("welcome-connect-title"), n = total, total = total, sentence = t!("welcome-connect-line"))
}

fn offline_spoken() -> String {
    format!("{}. {}", t!("welcome-offline-title"), t!("welcome-offline-line"))
}

const FIREWALL_ON: &str = "/etc/trindle/firewall-on";
const ADMIN: &str = "/usr/lib/trindle/libexec/trindle-admin";

fn firewall_on() -> bool {
    std::path::Path::new(FIREWALL_ON).exists()
}

fn refused(err: &str, unsaid: &str) -> String {
    err.trim().lines().last().unwrap_or(unsaid).to_string()
}

fn reports_on() -> bool {
    let conf = crate::common::files::read_env(&crate::common::files::trindle_conf());
    conf.get(crate::common::reports::OFFER_KEY).is_none_or(|v| v != "off")
}

fn bar_chosen() -> bool {
    bar_in(&crate::common::files::read_env(&crate::common::files::trindle_conf()))
}

fn style_value(bar: bool) -> &'static str {
    if bar { crate::common::BAR } else { crate::common::RING }
}

fn bar_in(conf: &std::collections::BTreeMap<String, String>) -> bool {
    conf.get(crate::common::STYLE).is_some_and(|v| v == crate::common::BAR)
}

fn choose_style(bar: bool, start: impl FnOnce(&[&str])) {
    if crate::common::set_setting(crate::common::STYLE, style_value(bar)).is_ok() {
        start(&["trindle-ring", "--restyle"]);
    }
}

fn greeting(first: bool, bar: bool) -> Option<&'static [&'static str]> {
    (first && !bar).then_some(&["trindle-ring"])
}

fn edge_clicks() -> u8 {
    let own = crate::common::files::trindle_config().join("shortcuts.xml");
    let everyone = std::path::PathBuf::from(SHORTCUTS);
    let found = [own, everyone].iter().find_map(|f| clicks_in(&crate::common::files::read_text(f)));
    found.unwrap_or(1)
}

const SHORTCUTS: &str = "/usr/share/trindle/desktop/shortcuts.xml";

fn clicks_in(xml: &str) -> Option<u8> {
    let from = xml.find("<edgeClicks>")? + "<edgeClicks>".len();
    let to = from + xml[from..].find("</edgeClicks>")?;
    xml[from..to].trim().parse::<u8>().ok().map(|n| n.clamp(1, 2))
}

fn answer(a: Ask, shown: &Rc<Shown<Welcome>>, events: &Loop, first: bool, closed: &std::cell::Cell<bool>) {
    match a {
        Ask::Install(ids) => {
            let mut argv = later::INSTALL.to_vec();
            argv.extend(ids.iter().map(String::as_str));
            install(&Rc::downgrade(shown), &crate::common::gentle::argv(&argv), &later::REMOVE, events);
        }
        Ask::Plugins => {
            spawn(&["trindle-apps", "--page", "plugins"]);
        }
        Ask::Network => {
            spawn(&["trindle-settings", "--panel", "network"]);
        }
        Ask::Seen => mark_done(),
        Ask::Feedback => {
            spawn(&["trindle-report"]);
        }
        Ask::Words => {
            spawn(&["trindle-settings", "--panel", "region"]);
        }
        Ask::Reports(yes) => {
            if crate::common::set_setting(crate::common::reports::OFFER_KEY, if yes { "on" } else { "off" }).is_ok() && !yes {
                crate::common::reports::forget_pending(&crate::common::reports::pending_dir());
            }
        }
        Ask::Firewall(yes) => {
            let w = Rc::downgrade(shown);
            run::capture(&["pkexec", ADMIN, "firewall", if yes { "on" } else { "off" }], None, move |ok, _, err| {
                let Some(shown) = w.upgrade() else { return };
                let why = (!ok).then(|| refused(&err, t!("welcome-firewall-not-changed")));
                shown.change(|s| s.update(Msg::FirewallDone(firewall_on(), why)));
            });
        }
        Ask::WifiLook(rescan) => wifi_told(shown, move || {
            if rescan {
                trindle_common::wifi::rescan();
            }
            WifiMsg::Seen(trindle_common::wifi::look())
        }),
        Ask::WifiJoin(ssid, password) => wifi_told(shown, move || {
            let how = trindle_common::wifi::join(&ssid, password.as_ref().map(|p| p.0.as_str()));
            WifiMsg::Joined(ssid, how)
        }),
        Ask::WifiOn => wifi_told(shown, || {
            trindle_common::wifi::power(true);
            WifiMsg::Seen(trindle_common::wifi::look())
        }),
        Ask::Style(bar) => choose_style(bar, |argv| {
            spawn(argv);
        }),
        Ask::FlatpakOn => flatpak::switch_on(shown),
        Ask::TakeOff => browser::take_off(&Rc::downgrade(shown), &later::REMOVE, events),
        Ask::Look => read_installed(shown),
        Ask::Say(words) => shown.announce(&words),
        Ask::Close => {
            if closed.replace(true) {
                return;
            }
            if let Some(greet) = greeting(first, shown.with(|s| s.bar)) {
                spawn(greet);
            }
            shown.window.set_visible(false);
            events.quit();
        }
    }
}

fn wifi_told(shown: &Rc<Shown<Welcome>>, work: impl FnOnce() -> WifiMsg + Send + 'static) {
    let w = Rc::downgrade(shown);
    run::on_thread(work, move |m| {
        if let Some(shown) = w.upgrade() {
            shown.change(|s| s.update(Msg::Wifi(m)));
        }
    });
}

fn read_what_is_there(shown: &Rc<Shown<Welcome>>) {
    if shown.with(|s| s.flatpak) {
        read_apps(shown);
    }
    let w = Rc::downgrade(shown);
    crate::common::run::on_thread(
        plugins::gather,
        move |offers| {
            if let Some(shown) = w.upgrade() {
                shown.change(|s| s.plugins = offered(&offers));
            }
        });
}

fn read_apps(shown: &Rc<Shown<Welcome>>) {
    read_installed(shown);
    read_catalogue(shown);
}

fn read_installed(shown: &Rc<Shown<Welcome>>) {
    let w = Rc::downgrade(shown);
    catalogue::installed(move |list| {
        if let Some(shown) = w.upgrade() {
            shown.change(|s| s.found_installed(list));
        }
    });
}

fn read_catalogue(shown: &Rc<Shown<Welcome>>) {
    shown.change(|s| s.reading = true);
    let w = Rc::downgrade(shown);
    catalogue::load(move |apps, _| {
        let Some(shown) = w.upgrade() else { return };
        shown.change(|s| {
            s.reading = false;
            if let Some(apps) = apps {
                let icons = every_app().filter_map(|(id, _)| apps.get(id)?.icon.clone().map(|p| (id.to_string(), p))).collect();
                s.found_catalogue(apps.into_keys().collect(), icons);
            }
        });
    });
}

fn keep_looking(shown: &Rc<Shown<Welcome>>, events: &Loop) {
    let w = Rc::downgrade(shown);
    events.every(Duration::from_secs(3), move || match w.upgrade() {
        Some(shown) => {
            let online = crate::common::online();
            flatpak::look(&shown);
            if shown.with(|s| s.wants_catalogue(online)) {
                read_catalogue(&shown);
            }
            if shown.with(|s| s.online != online) {
                shown.change(|s| s.set_online(online));
            }
            if shown.with(|s| s.wants_wifi()) {
                shown.change(|s| s.look_wifi(false));
            }
            Flow::Continue
        }
        None => Flow::Stop,
    });
    let w = Rc::downgrade(shown);
    events.every(FRAME, move || match w.upgrade() {
        Some(shown) => {
            if shown.with(|s| s.animating()) && shown.window.seen() {
                shown.window.redraw();
            }
            Flow::Continue
        }
        None => Flow::Stop,
    });
}

const FRAME: Duration = Duration::from_millis(33);

pub fn main(args: Vec<String>) -> i32 {
    if args.iter().any(|a| a == "--browser") {
        return later::main();
    }
    let first = args.iter().any(|a| a == "--first");
    let events = Loop::new();
    let Ok(bus) = crate::toolkit::bus::Bus::session(&events) else {
        let Some(shown) = start(&events, first) else { return 1 };
        events.run();
        drop(shown);
        later::go_on();
        return 0;
    };
    let kept = Rc::new(RefCell::new(None));
    let (ev, b, k) = (events.clone(), bus.clone(), kept.clone());
    let (ev2, b2, ev3) = (ev.clone(), b.clone(), ev.clone());
    crate::toolkit::once::claim(&bus, &events, NAME, PATH, move || {
        let Some(shown) = start(&ev, first) else {
            ev.quit();
            return;
        };
        let w = Rc::downgrade(&shown);
        let served = b.serve(PATH, crate::toolkit::bus::Offer {
            name: NAME.into(),
            xml: XML.into(),
            call: Box::new(move |asked| {
                if let Some(shown) = w.upgrade() {
                    shown.window.raise();
                }
                asked.reply(&());
            }),
            props: Box::new(crate::toolkit::bus::Props::new),
            set: None,
        }).ok();
        let raise = crate::toolkit::once::serve_window(&b, PATH, &shown.window).ok();
        *k.borrow_mut() = Some((shown, served, raise));
    }, move || {
        b2.call(NAME, PATH, NAME).method("Show", &(), false, Some(Duration::from_secs(2)), &ev2, move |_| ev3.quit());
    });
    events.run();
    let showed = kept.borrow().is_some();
    drop(kept);
    if showed {
        later::go_on();
    }
    0
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_bar;

#[cfg(test)]
mod tests_reports;

#[cfg(test)]
mod tests_wifi;

#[cfg(test)]
mod tests_flow;

#[cfg(test)]
mod tests_foot;

#[cfg(test)]
mod tests_enter;

#[cfg(test)]
mod tests_browser;

#[cfg(test)]
mod tests_later;

#[cfg(test)]
mod tests_flatpak;

#[cfg(test)]
mod tests_favourites;
