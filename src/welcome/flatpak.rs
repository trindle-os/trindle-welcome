//! Flatpak, which every app offered needs.

use std::rc::Rc;

use crate::common::run;
use crate::host::FLATPAK_SWITCH;
use crate::toolkit::{t, theme};
use crate::toolkit::tiles::{standard_ring_with, tile_head};
use crate::toolkit::ui::{App, Shown};
use crate::toolkit::window::persons_own;
use crate::toolkit::widget::{card, column, form_label, label, Length, Node, row, space, switch, Tone};

use super::{ADMIN, Ask, Msg, read_apps, refused, Welcome};

const CARD: f32 = 360.0;

const CONTROL: f32 = 34.0;

#[cfg(not(test))]
pub(super) fn there() -> bool {
    run::find("flatpak").is_some()
}

#[cfg(test)]
pub(super) fn there() -> bool {
    true
}

pub(super) fn switch_on(shown: &Rc<Shown<Welcome>>) {
    let w = Rc::downgrade(shown);
    run::capture(&["pkexec", ADMIN, "flatpak-on"], None, move |ok, _, err| {
        let Some(shown) = w.upgrade() else { return };
        let on = there();
        let why = (!ok || !on).then(|| refused(&err, t!("welcome-flatpak-not-on")));
        shown.change(|s| s.update(Msg::FlatpakDone(on, why)));
        if on {
            read_apps(&shown);
        }
    });
}

pub(super) fn look(shown: &Rc<Shown<Welcome>>) {
    if shown.with(|s| s.flatpak_came(there())) {
        shown.change(|s| s.update(Msg::FlatpakDone(true, None)));
        read_apps(shown);
    }
}

impl Welcome {
    pub(super) fn without_flatpak(&self) -> bool {
        !self.flatpak && self.here().kinds().is_some()
    }

    pub(super) fn flatpak_came(&self, there: bool) -> bool {
        there && !self.flatpak && !self.turning
    }

    pub(super) fn turn_flatpak_on(&mut self) {
        if !persons_own(FLATPAK_SWITCH) || self.flatpak || self.turning {
            return;
        }
        if !self.online {
            self.flatpak_said = Some(t!("welcome-offline").to_string());
            return;
        }
        self.turning = true;
        self.flatpak_said = None;
        self.ask(Ask::FlatpakOn);
    }

    pub(super) fn flatpak_done(&mut self, on: bool, why: Option<String>) {
        self.flatpak = on;
        self.turning = false;
        self.flatpak_said = why.filter(|_| !on);
        self.meet_browser();
    }

    pub(super) fn flatpak_off(&self) -> Node<Msg> {
        let head = tile_head("package-x-generic-symbolic", t!("welcome-flatpak-off"), Vec::new());
        let control = if self.turning {
            standard_ring_with(None, None, CONTROL).width(Length::Shrink)
        } else {
            switch(false, t!("welcome-flatpak-switch"), |_| Msg::TurnFlatpakOn)
        };
        let turn = row(vec![form_label(t!("welcome-flatpak-switch")).width(Length::Fill), control])
            .gap(theme::sheet().gap).height(Length::Fixed(CONTROL));
        let why = label(self.flatpak_said.clone().unwrap_or_default()).tone(Tone::Problem).cut().width(Length::Fill);
        let body = column(vec![head, label(t!("welcome-flatpak-needed")).width(Length::Fill), turn, why]).gap(theme::sheet().gap);
        let middle = row(vec![space().width(Length::Fill), card(body).width(Length::Fixed(CARD)), space().width(Length::Fill)]).gap(0.0);
        column(vec![space().height(Length::Fill), middle, space().height(Length::Fill)]).gap(0.0).height(Length::Fill)
    }
}
