//! Enter on the step that asks to connect, and on the page that installs, as the window hears it.

use trindle_common::wifi::{parse, Joined};

use crate::toolkit::input::{Button, Mods};
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;

use super::*;

const PASSWORD_BOX: &str = "welcome:wifi-password";
const HOME: &str = "John Smith's Wi-Fi";

/// Welcome with its window: every key and press goes the way the toolkit sends it.
struct Window {
    app: Welcome,
    ui: Ui<Msg>,
}

impl Window {
    fn offline() -> Window {
        let mut app = Welcome::new(None, false);
        app.moving = false;
        app.online = false;
        let ui = Ui::new(app.view(), Theme::chosen());
        let mut window = Window { app, ui };
        window.drawn();
        assert_eq!(window.ui.keyboard_on().as_deref(), Some("main"), "Next has the keyboard as Welcome opens");
        window.go_to(Page::Apps);
        assert!(window.app.connect);
        window.near();
        window
    }

    fn go_to(&mut self, page: Page) {
        let at = PAGES.iter().position(|p| *p == page).unwrap();
        self.app.go_to(at - 1);
        self.app.go_to(at);
        self.drawn();
    }

    fn near(&mut self) {
        self.told(Msg::Wifi(WifiMsg::Seen(parse("enabled\n#adapters\n1\n#saved\n#near\n:81:WPA2:John Smith's Wi-Fi\n:52::Example library\n"))));
    }

    fn drawn(&mut self) {
        let look = theme::welcome();
        self.ui.set_view(self.app.view());
        self.ui.lay_at(look.width as u32, look.height as u32);
    }

    fn told(&mut self, msg: Msg) {
        self.app.update(msg);
        self.drawn();
    }

    fn heard(&mut self, input: Input) {
        let msgs = match self.app.intercept_with(&input, self.ui.keyboard()) {
            Some(m) => vec![m],
            None => self.ui.input(&input, self.app.began).messages,
        };
        msgs.into_iter().for_each(|m| self.app.update(m));
        self.drawn();
    }

    fn key(&mut self, sym: Keysym, text: Option<&str>) {
        self.heard(Input::Key { sym, text: text.map(str::to_string), mods: Mods::default(), repeat: false });
    }

    fn typed(&mut self, words: &str) {
        words.chars().for_each(|c| self.key(Keysym::from_char(c), Some(&c.to_string())));
    }

    fn enter(&mut self) {
        self.key(Keysym::Return, None);
    }

    fn click(&mut self, x: f32, y: f32) {
        self.heard(Input::PointerMove { x, y });
        self.heard(Input::Press { button: Button::Left, x, y });
        self.heard(Input::Release { button: Button::Left, x, y });
    }

    fn joins(&self) -> Vec<String> {
        self.app.asked.iter().filter_map(|a| match a {
            Ask::WifiJoin(name, Some(p)) => Some(format!("{name}: {}", p.0.as_str())),
            _ => None,
        }).collect()
    }
}

/// A password is asked for, the step is left and come back to, and the password is typed there.
#[test]
fn enter_joins_after_leaving_the_step_and_coming_back() {
    type Leave = fn(&mut Window);
    let ways: [(&str, Leave); 2] = [
        ("skipped and back", |w| {
            w.told(Msg::Main);
            assert!(w.app.ended);
            w.told(Msg::Back);
        }),
        ("back and forward", |w| {
            w.told(Msg::Back);
            w.go_to(Page::Apps);
        }),
    ];
    for (way, leave) in ways {
        let mut w = Window::offline();
        w.told(Msg::Wifi(WifiMsg::Connect(HOME.into())));
        assert_eq!(w.ui.keyboard_on().as_deref(), Some(PASSWORD_BOX), "{way}: the first time");
        leave(&mut w);
        assert!(w.app.connect, "{way}");
        w.near();
        w.told(Msg::Wifi(WifiMsg::Connect(HOME.into())));
        assert_eq!(w.ui.keyboard_on().as_deref(), Some(PASSWORD_BOX), "{way}: the box has the keyboard again");
        w.typed("river");
        w.enter();
        assert_eq!(w.joins(), [format!("{HOME}: river")], "{way}");
        assert!(w.app.connect && !w.app.ended, "{way}: still on the step while it joins");
    }
}

/// A password typed is joined with by Enter, even when a press beside the box took the keyboard from it.
#[test]
fn enter_joins_after_a_press_beside_the_box() {
    let mut w = Window::offline();
    w.told(Msg::Wifi(WifiMsg::Connect(HOME.into())));
    w.typed("river");
    w.click(4.0, 4.0);
    assert!(w.app.wifi.typing.is_some());
    w.enter();
    assert_eq!(w.joins(), [format!("{HOME}: river")]);
    assert!(w.app.connect && !w.app.ended);
}

/// Enter on the step never skips it, whatever the Wi-Fi is doing, unless Skip itself has the keyboard.
#[test]
fn enter_skips_the_step_only_on_the_skip_button() {
    let mut w = Window::offline();
    let stays = |w: &mut Window, when: &str| {
        w.enter();
        assert!(w.app.connect && !w.app.ended, "{when}");
    };
    stays(&mut w, "only the list");
    w.told(Msg::Wifi(WifiMsg::Connect(HOME.into())));
    stays(&mut w, "an empty password");
    assert!(w.joins().is_empty() && w.app.wifi.typing.is_some());
    w.typed("river");
    w.enter();
    stays(&mut w, "joining");
    stays(&mut w, "joining, pressed again");
    assert_eq!(w.joins().len(), 1, "joined once");
    w.told(Msg::Wifi(WifiMsg::Joined(HOME.into(), Joined::WrongPassword)));
    assert_eq!(w.ui.keyboard_on().as_deref(), Some(PASSWORD_BOX), "asked again, in the box");
    w.told(Msg::Wifi(WifiMsg::Cancel));
    stays(&mut w, "the box put away");
    w.told(Msg::Wifi(WifiMsg::Joined("Example library".into(), Joined::Failed("Error".into()))));
    stays(&mut w, "not joined");
    w.ui.keyboard_to(view::SKIP_KEY);
    w.key(Keysym::Shift_L, None);
    w.enter();
    assert!(w.app.ended, "Skip pressed from the keyboard");
}

/// Picked apps are installed by the button, not by an Enter meant for nothing in particular.
#[test]
fn enter_installs_only_on_the_install_button() {
    let mut w = Window::offline();
    w.app.connect = false;
    w.app.online = true;
    w.go_to(Page::MoreApps);
    let id = "org.videolan.VLC".to_string();
    w.told(Msg::Pick(id.clone()));
    assert_eq!(w.app.main_words(), t!("welcome-install"));
    w.enter();
    assert!(w.app.here() == Page::MoreApps && w.app.picked.contains(&id), "nothing is installed");
    w.ui.keyboard_to(view::INSTALL_KEY);
    w.key(Keysym::Shift_L, None);
    w.enter();
    assert!(w.app.here() != Page::MoreApps && w.app.picked.is_empty(), "Install pressed from the keyboard");
}

/// After a wrong password, and after leaving and coming back with the box asked again, Enter joins and nothing else.
#[test]
fn enter_joins_after_a_failed_try() {
    let mut w = Window::offline();
    w.told(Msg::Wifi(WifiMsg::Connect(HOME.into())));
    w.typed("wrong");
    w.enter();
    w.told(Msg::Wifi(WifiMsg::Joined(HOME.into(), Joined::WrongPassword)));
    assert_eq!(w.ui.keyboard_on().as_deref(), Some(PASSWORD_BOX), "asked again, in the box");
    w.typed("river");
    w.enter();
    assert_eq!(w.joins(), [format!("{HOME}: wrong"), format!("{HOME}: river")]);
    w.told(Msg::Wifi(WifiMsg::Joined(HOME.into(), Joined::WrongPassword)));
    w.told(Msg::Back);
    w.go_to(Page::Apps);
    w.near();
    w.told(Msg::Wifi(WifiMsg::Connect(HOME.into())));
    w.typed("lake");
    w.enter();
    assert_eq!(w.joins().last().map(String::as_str), Some("John Smith's Wi-Fi: lake"));
    assert!(w.app.connect && !w.app.ended, "still on the step");
}
