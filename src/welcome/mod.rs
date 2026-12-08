//! trindle-welcome.

mod pages;
mod view;
mod install;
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
use crate::toolkit::widget::{column, headline, Length, Node, note, page_title, row};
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
    Network,
    WifiLook(bool),
    WifiJoin(String, Option<Password>),
    WifiOn,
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
    Network,
    Wifi(WifiMsg),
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
    connect_asked: bool,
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
            connect_asked: false,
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
        online && !self.online && self.known.is_none() && !self.reading
    }

    fn set_online(&mut self, online: bool) {
        self.online = online;
        if self.connect && online {
            self.leave_connect();
        }
    }

    fn leave_connect(&mut self) {
        self.wifi = WifiStep::default();
        match self.connect_then.take() {
            Some(page) => {
                self.connect = false;
                self.go_to(page);
            }
            None => self.ask(Ask::Close),
        }
    }

    fn finish(&mut self) {
        if self.online || self.connect || self.connect_asked {
            self.ask(Ask::Close);
            return;
        }
        self.connect = true;
        self.ask(Ask::Say(connect_spoken(self.pages().len())));
        self.look_wifi(true);
    }

    fn go_to(&mut self, page: usize) {
        let total = self.pages().len();
        let page = page.min(total - 1);
        if page == self.page {
            return;
        }
        if page > self.page && !self.online && !self.connect_asked && self.pages()[page] == Page::Apps {
            self.connect_asked = true;
            self.connect = true;
            self.connect_then = Some(page);
            self.ask(Ask::Say(connect_spoken(total)));
            self.look_wifi(true);
            return;
        }
        self.page = page;
        self.began = Instant::now();
        self.ask(Ask::Say(self.here().spoken(page + 1, total, self.desk())));
    }

    fn offered(&self, apps: &'static [(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        apps.iter().copied().filter(|(id, _)| self.known.as_ref().is_none_or(|k| k.contains(*id))).collect()
    }

    fn main_words(&self) -> &'static str {
        match self.main_act() {
            MainAct::Install => t!("welcome-install"),
            MainAct::Start => t!("welcome-start"),
            MainAct::Skip => t!("welcome-connect-skip"),
            MainAct::Next => t!("welcome-next"),
        }
    }

    fn main_act(&self) -> MainAct {
        match self.here() {
            Page::MoreApps if !self.picked.is_empty() && !self.installing() => MainAct::Install,
            _ if self.connect => MainAct::Skip,
            Page::Know => MainAct::Start,
            _ => MainAct::Next,
        }
    }

    fn main(&mut self) {
        match self.main_act() {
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
            MainAct::Skip => self.leave_connect(),
            MainAct::Next => self.go_to(self.page + 1),
        }
    }
}

impl App for Welcome {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Next => self.go_to(self.page + 1),
            Msg::Back if self.connect => {
                self.connect = false;
                self.connect_then = None;
                self.wifi = WifiStep::default();
            }
            Msg::Back => self.go_to(self.page.saturating_sub(1)),
            Msg::Main => self.main(),
            Msg::Close => self.ask(Ask::Close),
            Msg::Pick(id) => self.pick(&id),
            Msg::Plugins => self.ask(Ask::Plugins),
            Msg::Level(l) => self.know(l),
            Msg::Words => self.ask(Ask::Words),
            Msg::Network => self.ask(Ask::Network),
            Msg::Wifi(m) => self.wifi_update(m),
            Msg::Reports(yes) => {
                self.reports = yes;
                self.ask(Ask::Reports(yes));
            }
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
        }
    }

    fn view(&self) -> Node<Msg> {
        if self.connect {
            return self.view_connect();
        }
        let page = self.here();
        let step = t!("welcome-step", n = self.page + 1, total = self.pages().len());
        let head = column(vec![
            row(vec![page_title(page.title(self.desk())).width(Length::Fill), note(step)]).gap(theme::sheet().gap),
            headline(page.sentence(self.desk())).width(Length::Fill),
        ]).gap(4.0);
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
            Keysym::Return | Keysym::KP_Enter if !at.keys => Some(Msg::Main),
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
    let app = Welcome::new(Some(post.clone()), bar_chosen());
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

const FIREWALL_ON: &str = "/etc/trindle/firewall-on";
const ADMIN: &str = "/usr/lib/trindle/libexec/trindle-admin";

fn firewall_on() -> bool {
    std::path::Path::new(FIREWALL_ON).exists()
}

fn firewall_failed(err: &str) -> String {
    let e = err.trim();
    if e.is_empty() { t!("welcome-firewall-not-changed").to_string() } else { e.lines().last().unwrap_or(e).to_string() }
}

fn reports_on() -> bool {
    let conf = crate::common::files::read_env(&crate::common::files::trindle_conf());
    conf.get(crate::common::reports::OFFER_KEY).is_none_or(|v| v != "off")
}

fn bar_chosen() -> bool {
    bar_in(&crate::common::files::read_env(&crate::common::files::trindle_conf()))
}

fn bar_in(conf: &std::collections::BTreeMap<String, String>) -> bool {
    conf.get(crate::common::STYLE).is_some_and(|v| v == crate::common::BAR)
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
        Ask::Install(ids) => install(shown, ids, events),
        Ask::Plugins => {
            spawn(&["trindle-apps", "--page", "plugins"]);
        }
        Ask::Network => {
            spawn(&["trindle-settings", "--panel", "network"]);
        }
        Ask::Seen => mark_done(),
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
                let why = (!ok).then(|| firewall_failed(&err));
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
    let w = Rc::downgrade(shown);
    catalogue::installed(move |list| {
        if let Some(shown) = w.upgrade() {
            shown.change(|s| s.installed = list.into_keys().collect());
        }
    });
    read_catalogue(shown);
    let w = Rc::downgrade(shown);
    crate::common::run::on_thread(
        plugins::gather,
        move |offers| {
            if let Some(shown) = w.upgrade() {
                shown.change(|s| s.plugins = offered(&offers));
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
                s.icons = every_app().filter_map(|(id, _)| apps.get(id)?.icon.clone().map(|p| (id.to_string(), p))).collect();
                s.known = Some(apps.into_keys().collect());
            }
        });
    });
}

fn keep_looking(shown: &Rc<Shown<Welcome>>, events: &Loop) {
    let w = Rc::downgrade(shown);
    events.every(Duration::from_secs(3), move || match w.upgrade() {
        Some(shown) => {
            let online = crate::common::online();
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
    let first = args.iter().any(|a| a == "--first");
    let events = Loop::new();
    let Ok(bus) = crate::toolkit::bus::Bus::session(&events) else {
        let Some(_shown) = start(&events, first) else { return 1 };
        events.run();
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
    drop(kept);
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
