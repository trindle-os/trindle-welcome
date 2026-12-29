//! Firefox after the tour.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::common::files::{home, read_small, trindle_config, write_text};
use crate::common::run;
use crate::store::catalogue::{add_flathub, installed_in, REMOTE};
use crate::toolkit::t;

use super::browser::FIREFOX;
use super::favourites;

const NOTE: &str = "welcome-browser";
const LAUNCHER: &str = "trindle-welcome-browser.desktop";
const TRIES_NOW: u32 = 2;
const TRIES: u32 = 10;
const BETWEEN_TRIES: Duration = Duration::from_secs(300);
const NETWORK_LOOK: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Wish {
    Unasked,
    Wanted(u32),
    Done,
    Refused,
    GivenUp,
}

impl Wish {
    fn read(text: &str) -> Wish {
        match text.trim() {
            "" => Wish::Unasked,
            "refused" => Wish::Refused,
            "given up" => Wish::GivenUp,
            other => other.strip_prefix("wanted ").and_then(|n| n.parse().ok()).map_or(Wish::Done, Wish::Wanted),
        }
    }

    fn text(self) -> String {
        match self {
            Wish::Unasked => String::new(),
            Wish::Wanted(n) => format!("wanted {n}\n"),
            Wish::Done => "done\n".into(),
            Wish::Refused => "refused\n".into(),
            Wish::GivenUp => "given up\n".into(),
        }
    }
}

#[derive(Clone)]
pub(super) struct Kept {
    settings: PathBuf,
    login: PathBuf,
}

struct Held(#[allow(dead_code)] File);

fn lock(file: &Path, wait: bool) -> Option<Held> {
    let _ = std::fs::create_dir_all(file.parent()?);
    let f = std::os::unix::fs::OpenOptionsExt::custom_flags(File::options().write(true).create(true).truncate(false), libc::O_NOFOLLOW)
        .open(file).ok()?;
    // SAFETY: flock on a descriptor held open here.
    let got = unsafe { libc::flock(f.as_raw_fd(), if wait { libc::LOCK_EX } else { libc::LOCK_EX | libc::LOCK_NB }) } == 0;
    got.then_some(Held(f))
}

impl Kept {
    pub(super) fn here() -> Kept {
        Kept { settings: trindle_config(), login: home().join(".config/autostart") }
    }

    #[cfg(test)]
    pub(super) fn under(dir: &Path) -> Kept {
        Kept { settings: dir.join("trindle"), login: dir.join("autostart") }
    }

    pub(super) fn wish(&self) -> Wish {
        match read_small(&self.settings.join(NOTE)) {
            Ok(text) => Wish::read(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Wish::Unasked,
            Err(_) => Wish::Done,
        }
    }

    pub(super) fn change(&self, to: impl FnOnce(Wish) -> Wish) -> Wish {
        let Some(_held) = lock(&self.settings.join("welcome-browser.lock"), true) else { return self.wish() };
        let was = self.wish();
        let now = to(was);
        if now != was && write_text(&self.settings.join(NOTE), &now.text()).is_err() {
            return was;
        }
        let launcher = self.login.join(LAUNCHER);
        match (was, now) {
            (Wish::Wanted(_), Wish::Wanted(_)) => {}
            (_, Wish::Wanted(_)) => {
                let _ = write_text(&launcher, &launcher_text());
            }
            _ => {
                let _ = std::fs::remove_file(&launcher);
            }
        }
        now
    }
}

fn launcher_text() -> String {
    format!("[Desktop Entry]\nType=Application\nName={}\nIcon=web-browser-symbolic\nExec=trindle-welcome --browser\nTryExec=trindle-welcome\nX-Trindle-Delay=20\n",
            t!("welcome-browser-login"))
}

pub(super) trait Computer {
    fn flatpak(&self) -> bool;
    fn online(&self) -> bool;
    fn has_firefox(&self) -> Option<bool>;
    fn install(&self) -> bool;
    fn remove(&self) -> bool;
    fn wait(&self, long: Duration) -> bool;
}

struct Real;

fn quietly(argv: &[&str]) -> bool {
    let Some(program) = argv.first().and_then(|p| run::find(p)) else { return false };
    Command::new(program).args(&argv[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .status().is_ok_and(|s| s.success())
}

pub(super) const INSTALL: [&str; 6] = ["flatpak", "install", "--user", "-y", "--or-update", REMOTE];
pub(super) const REMOVE: [&str; 5] = ["flatpak", "uninstall", "--user", "-y", FIREFOX];

impl Computer for Real {
    fn flatpak(&self) -> bool {
        run::find("flatpak").is_some()
    }

    fn online(&self) -> bool {
        crate::common::online()
    }

    fn has_firefox(&self) -> Option<bool> {
        let out = Command::new(run::find("flatpak")?).args(&crate::store::catalogue::LIST[1..]).stdin(Stdio::null()).output().ok()?;
        out.status.success().then(|| installed_in(&String::from_utf8_lossy(&out.stdout)).contains_key(FIREFOX))
    }

    fn install(&self) -> bool {
        let add = add_flathub(REMOTE);
        quietly(&add.iter().map(String::as_str).collect::<Vec<_>>());
        let mut argv = INSTALL.to_vec();
        argv.push(FIREFOX);
        quietly(&crate::common::gentle::argv(&argv))
    }

    fn remove(&self) -> bool {
        quietly(&REMOVE)
    }

    fn wait(&self, long: Duration) -> bool {
        std::thread::sleep(long);
        true
    }
}

pub(super) fn finish(kept: &Kept, computer: &dyn Computer) {
    let mut now = 0;
    loop {
        let Wish::Wanted(before) = kept.wish() else { return };
        if !computer.flatpak() {
            return;
        }
        if !computer.online() {
            if computer.wait(NETWORK_LOOK) { continue } else { return }
        }
        if before >= TRIES {
            kept.change(|w| if matches!(w, Wish::Wanted(_)) { Wish::GivenUp } else { w });
            return;
        }
        let there = computer.has_firefox() == Some(true);
        if !there {
            kept.change(|w| if let Wish::Wanted(n) = w { Wish::Wanted(n + 1) } else { w });
        }
        if there || computer.install() {
            if kept.change(went_in) == Wish::Refused {
                if !there {
                    computer.remove();
                }
            } else {
                favourites::add_browsers(&kept.settings, &[FIREFOX.to_string()]);
            }
            return;
        }
        now += 1;
        if now >= TRIES_NOW || !computer.wait(BETWEEN_TRIES) {
            return;
        }
    }
}

pub(super) fn went_in(wish: Wish) -> Wish {
    if matches!(wish, Wish::Wanted(_)) { Wish::Done } else { wish }
}

pub(super) fn main() -> i32 {
    let kept = Kept::here();
    if let Some(_one) = lock(&kept.settings.join("welcome-browser-work.lock"), false) {
        finish(&kept, &Real);
    }
    0
}

pub(super) fn go_on() {
    if !matches!(Kept::here().wish(), Wish::Wanted(_)) {
        return;
    }
    if let Some(program) = run::find("trindle-welcome") {
        let e = std::os::unix::process::CommandExt::exec(Command::new(program).arg("--browser"));
        eprintln!("trindle-welcome: could not go on to the browser: {e}");
    }
}
