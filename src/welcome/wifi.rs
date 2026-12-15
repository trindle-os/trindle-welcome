//! The step asking to connect: the Wi-Fi networks near by, joined right there.

use trindle_common::wifi::{signal_level, why, Joined, Net, Seen, Why};
use zeroize::Zeroizing;

use crate::toolkit::{t, theme};
use crate::toolkit::tiles::empty_picture;
use crate::toolkit::widget::{banded_list, button, card, column, headline, icon_image, label, Length, Node, note,
                             page_title, quiet_action, row, scroll, secret_entry, SecretText, space, spinner, Tone};

use super::{Ask, Msg, Welcome};
use super::view::PART_GAP;

const ROW_GAP: f32 = 8.0;

const JOIN_ICON: &str = "network-transmit-receive-symbolic";

/// A password on its way to nmcli; never printed.
#[derive(Clone, PartialEq)]
pub struct Password(pub Zeroizing<String>);

impl std::fmt::Debug for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Password(..)")
    }
}

#[derive(Clone, Debug)]
pub enum WifiMsg {
    Seen(Seen),
    Connect(String),
    Typed(SecretText),
    Join,
    Cancel,
    Joined(String, Joined),
    On,
}

#[derive(Default)]
pub(super) struct WifiStep {
    /// Wi-Fi as last read; None until the first read is back.
    pub seen: Option<Seen>,
    pub reading: bool,
    /// The network whose password is being typed, what is typed, and
    /// whether the last one tried was wrong.
    pub typing: Option<(String, Zeroizing<String>, bool)>,
    pub joining: Option<String>,
    /// The network that could not be joined, for a reason other than its password.
    pub failed: Option<(String, Why)>,
    /// Moves on each time the password box opens, so it takes the keys.
    pub turn: u32,
}

impl WifiStep {
    /// Forgets the step, but not `turn`: the window gives a box the keyboard only for a higher
    /// number than the last, so from 0 again the box would show without it.
    pub(super) fn leave(&mut self) {
        *self = WifiStep { turn: self.turn, ..WifiStep::default() };
    }
}

/// The networks already listed keep their places, so a row does not move
/// under the pointer; new ones follow, strongest first.
fn keep_order(old: &[Net], near: &mut [Net]) {
    near.sort_by_key(|n| old.iter().position(|o| o.ssid == n.ssid).unwrap_or(usize::MAX));
}

impl Welcome {
    /// Reads Wi-Fi now, looking afresh first when `rescan`.
    pub(super) fn look_wifi(&mut self, rescan: bool) {
        self.wifi.reading = true;
        self.ask(Ask::WifiLook(rescan));
    }

    /// Whether Wi-Fi should be read again: the step shows and nothing is
    /// being typed, joined or read.
    pub(super) fn wants_wifi(&self) -> bool {
        let w = &self.wifi;
        self.connect && !w.reading && w.typing.is_none() && w.joining.is_none()
    }

    pub(super) fn wifi_update(&mut self, msg: WifiMsg) {
        match msg {
            WifiMsg::Seen(mut seen) => {
                self.wifi.reading = false;
                if let Some(old) = &self.wifi.seen {
                    keep_order(&old.near, &mut seen.near);
                }
                self.wifi.seen = Some(seen);
            }
            WifiMsg::Connect(ssid) => {
                self.wifi.failed = None;
                let asks = self.wifi.seen.as_ref().is_some_and(|s| s.near.iter().any(|n| n.ssid == ssid && s.asks(n)));
                if asks {
                    self.ask_password(ssid, false);
                } else {
                    self.join(ssid, None);
                }
            }
            WifiMsg::Typed(text) => {
                if let Some((_, typed, _)) = &mut self.wifi.typing {
                    *typed = Zeroizing::new(text.to_string());
                }
            }
            WifiMsg::Join => match self.wifi.typing.take() {
                Some((ssid, text, _)) if !text.is_empty() => self.join(ssid, Some(Password(text))),
                kept => self.wifi.typing = kept,
            },
            WifiMsg::Cancel => self.wifi.typing = None,
            WifiMsg::Joined(ssid, how) => self.joined(ssid, how),
            WifiMsg::On => {
                if let Some(seen) = &mut self.wifi.seen {
                    seen.on = true;
                }
                self.wifi.reading = true;
                self.ask(Ask::WifiOn);
            }
        }
    }

    fn ask_password(&mut self, ssid: String, wrong: bool) {
        self.wifi.turn += 1;
        self.wifi.typing = Some((ssid, Zeroizing::new(String::new()), wrong));
    }

    fn join(&mut self, ssid: String, password: Option<Password>) {
        self.wifi.joining = Some(ssid.clone());
        self.ask(Ask::WifiJoin(ssid, password));
    }

    /// Joined, the step goes on at once; a wrong password is asked for again.
    fn joined(&mut self, ssid: String, how: Joined) {
        self.wifi.joining = None;
        match how {
            Joined::Yes => self.set_online(true),
            Joined::WrongPassword => self.ask_password(ssid, true),
            Joined::Failed(err) => self.wifi.failed = Some((ssid, why(&err))),
        }
    }

    /// The step asking to connect: the networks near by, a cable as the
    /// other way, and Settings' network page. The foot's main button skips it.
    pub(super) fn view_connect(&self) -> Node<Msg> {
        let head = column(vec![page_title(t!("welcome-connect-title")), headline(t!("welcome-connect-line")).width(Length::Fill)]).gap(4.0);
        let other = row(vec![
            note(t!("welcome-wifi-cable")).width(Length::Fill),
            button("preferences-system-network-symbolic", t!("welcome-connect-choose")).on_press(Msg::Network).key("choose"),
        ]).gap(theme::sheet().gap);
        let body = column(vec![self.networks().height(Length::Fill), other]).gap(theme::sheet().gap);
        column(vec![head, card(body).height(Length::Fill), self.foot()]).gap(PART_GAP).padding(theme::sheet().page_padding)
    }

    fn networks(&self) -> Node<Msg> {
        let middle = |n: Node<Msg>| column(vec![space(), n.height(Length::Shrink), space()]);
        let looking = || middle(row(vec![space(), spinner(), note(t!("welcome-wifi-looking")), space()]).gap(ROW_GAP));
        let Some(seen) = &self.wifi.seen else { return looking() };
        if seen.adapters == 0 {
            return middle(empty_picture("network-wireless-disabled-symbolic", t!("welcome-wifi-none"), None));
        }
        if !seen.on {
            let on = quiet_action("network-wireless-symbolic", t!("welcome-wifi-turn-on")).on_press(Msg::Wifi(WifiMsg::On)).key("wifi-on");
            return middle(empty_picture("network-wireless-disabled-symbolic", t!("welcome-wifi-off"), Some(on)));
        }
        if seen.near.is_empty() {
            return looking();
        }
        let mut list = vec![column(banded_list(seen.near.iter().map(|n| self.net_row(n)).collect())).gap(0.0)];
        if let Some((ssid, cause)) = &self.wifi.failed {
            let said = match cause {
                Why::Time => t!("welcome-wifi-failed-timed-out", name = ssid),
                Why::Refused => t!("welcome-wifi-failed-refused", name = ssid),
                Why::Weak => t!("welcome-wifi-failed-weak", name = ssid),
                _ => t!("welcome-wifi-failed", name = ssid),
            };
            list.push(label(said).tone(Tone::Problem).width(Length::Fill));
        }
        scroll("welcome:wifi", column(list).gap(theme::sheet().gap)).height(Length::Fixed(self.list_room()))
    }

    /// The room the list scrolls in: the card less its padding and the line
    /// about a cable under it.
    fn list_room(&self) -> f32 {
        let k = theme::sheet();
        (self.body_height() - 2.0 * k.card_padding - k.gap - k.button).floor()
    }

    /// A network: its signal, its name, a lock if it has a password, and
    /// Connect; the password box under it while it is asked for.
    fn net_row(&self, n: &Net) -> Node<Msg> {
        let size = theme::sheet().icon;
        let mut line = vec![icon_image(format!("network-wireless-signal-{}-symbolic", signal_level(n.signal)), size, Tone::Plain),
                            label(n.ssid.clone()).cut().width(Length::Fill)];
        if n.secured {
            line.push(icon_image("changes-prevent-symbolic", size, Tone::Calm));
        }
        let ssid = n.ssid.clone();
        if self.wifi.joining.as_deref() == Some(n.ssid.as_str()) {
            line.push(spinner());
            line.push(note(t!("welcome-wifi-joining")).polite());
        } else if n.inuse {
            line.push(note(t!("welcome-wifi-connected")));
        } else {
            let tip = t!("welcome-wifi-connect", name = &n.ssid);
            line.push(button(JOIN_ICON, tip).on_press(Msg::Wifi(WifiMsg::Connect(ssid))).off(self.wifi.joining.is_some()));
        }
        let line = row(line).gap(ROW_GAP);
        match &self.wifi.typing {
            Some((s, text, wrong)) if *s == n.ssid => self.password_under(line, text, *wrong),
            _ => line,
        }
    }

    /// The network's row with its password asked for right under it, as
    /// wide as the list, and the way to join or not.
    fn password_under(&self, line: Node<Msg>, text: &Zeroizing<String>, wrong: bool) -> Node<Msg> {
        let typed = secret_entry(text, t!("welcome-wifi-password"), |t| Msg::Wifi(WifiMsg::Typed(t)))
            .key("welcome:wifi-password").grab(self.wifi.turn).width(Length::Fill)
            .on_submit(Msg::Wifi(WifiMsg::Join));
        let mut items = vec![line, row(vec![
            typed,
            button("window-close-symbolic", t!("welcome-wifi-cancel")).on_press(Msg::Wifi(WifiMsg::Cancel)),
            button(JOIN_ICON, t!("welcome-wifi-join")).on_press(Msg::Wifi(WifiMsg::Join)),
        ]).gap(ROW_GAP)];
        if wrong {
            items.push(label(t!("welcome-wifi-wrong-password")).tone(Tone::Problem).width(Length::Fill));
        }
        column(items).gap(ROW_GAP).on_escape(Msg::Wifi(WifiMsg::Cancel))
    }
}
