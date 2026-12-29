//! Installing the apps picked, from Flathub for this person alone, and telling the window how far it has got.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::common::run;
use crate::toolkit::t;
use crate::toolkit::event::Loop;
use crate::toolkit::ui::Shown;

use super::browser::{take_off, FIREFOX};
use super::{Ask, favourites, later, Install, Welcome};

pub(super) trait Tour: Clone + 'static {
    fn tell<R>(&self, call: impl FnOnce(&mut Welcome) -> R) -> Option<R>;
}

impl Tour for Weak<Shown<Welcome>> {
    fn tell<R>(&self, call: impl FnOnce(&mut Welcome) -> R) -> Option<R> {
        let mut said = None;
        self.upgrade()?.change(|s| said = Some(call(s)));
        said
    }
}

pub(super) fn install(tour: &impl Tour, argv: &[&str], remove: &'static [&'static str], events: &Loop) {
    let job = RefCell::new(crate::store::progress::Job::default());
    let trouble = Rc::new(RefCell::new(String::new()));
    let (w, t) = (tour.clone(), trouble.clone());
    let on_line = move |line: &str| {
        let heard = job.borrow_mut().heard(line);
        match heard {
            Some(at) => {
                let left = job.borrow().left(at).map(crate::store::progress::left_in_words);
                w.tell(|s| s.progress(at.share as f32, left));
            }
            None if !line.trim().is_empty() => *t.borrow_mut() = line.trim().to_string(),
            None => {}
        }
    };
    let (hold, tour, events) = (events.hold(), tour.clone(), events.clone());
    run::stream(&run::line_by_line(argv), on_line, move |ok| {
        let why = trouble.borrow().clone();
        let why = if why.is_empty() { t!("welcome-flatpak-refused").into() } else { why };
        if tour.tell(|s| s.installed_now(ok, why)) == Some(true) {
            take_off(&tour, remove, &events);
        }
        drop(hold);
    });
}

impl Welcome {
    pub(super) fn installing(&self) -> bool {
        matches!(self.install, Install::Running(..))
    }

    pub(super) fn begin(&mut self, ids: Vec<String>) {
        self.browser_said = None;
        self.install = Install::Running(ids.clone(), 0.0, None);
        self.ask(Ask::Install(ids));
    }

    pub(super) fn retry(&mut self) {
        if !self.online {
            return;
        }
        if let Install::Failed(ids, _) = std::mem::replace(&mut self.install, Install::Idle) {
            self.begin(ids);
        }
    }

    pub(super) fn pick(&mut self, id: &str) {
        if !self.flatpak || self.installing() || self.going {
            return;
        }
        if self.can_take_off(id) {
            self.goes = !self.goes;
        } else if self.installed.contains(id) {
            return;
        } else if !self.picked.remove(id) {
            self.picked.insert(id.to_string());
        }
        self.browser_said = None;
        if matches!(self.install, Install::Done(_)) {
            self.install = Install::Idle;
        }
        if id == FIREFOX && !self.installed.contains(id) {
            self.firefox_pressed();
        }
    }

    pub(super) fn progress(&mut self, share: f32, left: Option<String>) {
        if let Install::Running(_, at, words) = &mut self.install {
            *at = share.clamp(0.0, 1.0);
            *words = left;
        }
    }

    pub(super) fn installed_now(&mut self, ok: bool, trouble: String) -> bool {
        let Install::Running(ids, ..) = std::mem::replace(&mut self.install, Install::Idle) else { return false };
        if ok {
            self.installed.extend(ids.iter().cloned());
            self.glow += 1;
            favourites::add_browsers(&self.settings, &ids);
            if ids.iter().any(|id| id == FIREFOX) {
                self.own_firefox = true;
                if let Some(kept) = &self.kept {
                    kept.change(later::went_in);
                }
            }
            self.install = Install::Done(ids);
            if self.goes {
                self.begin_take_off();
                return true;
            }
        } else {
            self.install = Install::Failed(ids, trouble);
        }
        false
    }
}
