//! What each page of the tour looks like.

use crate::toolkit::picture::Drawn;
use crate::toolkit::{t, theme};
use crate::toolkit::tiles::{empty_state, standard_ring_with};
use crate::toolkit::widget::{button, card, choice, column, drawing, form_label, headline, label, lead, Length, main_action, Node, note, page_title, row, space, Tone};

use super::{Install, MainAct, Msg, pictures, Welcome};
use super::pages::{know_cards, Desk, Kinds, Level, level_topics, marks, name_of, named, Page, plugin_points, Point, reports_question, sheet_rows};
use super::pictures::{Photo, Pic};

pub(super) const PART_GAP: f32 = 16.0;

const FOOT: f32 = 34.0;

pub(super) const SKIP_KEY: &str = "skip";
pub(super) const INSTALL_KEY: &str = "install";

const ROW_GAP: f32 = 8.0;

const BUTTON: f32 = 34.0;

const NAME_LEAST: f32 = 80.0;

const ICON_LEAST: f32 = 16.0;

const PLUGIN_ICON: f32 = 32.0;

const BADGE: f32 = 32.0;

const SIGN: f32 = 72.0;

const LEVEL_WORDS: f32 = 254.0;

pub(super) const LEVEL_PICTURE_LEAST: f32 = 62.0;

const BESIDE: f32 = 0.37;

const TYPED: (f32, f32) = (84.0, 176.0);

const UNDER_TYPED: f32 = 300.0;

const OPEN_BESIDE: f32 = 0.6;

const SWATCH: (f32, f32) = (28.0, 14.0);

pub(super) fn no_plugins_yet() -> &'static str {
    t!("welcome-plugins-none")
}

fn picture(words: &str, paint: impl Fn(&mut tiny_skia::PixmapMut, &crate::toolkit::widget::Pen) + 'static) -> Node<Msg> {
    card(drawing((240.0, 160.0), words, paint).width(Length::Fill).height(Length::Fill)).height(Length::Fill)
}

fn shot(photo: Photo, points: &[Point]) -> Node<Msg> {
    let at = marks(points);
    let drawn = Drawn::default();
    picture(photo.words(), move |c, p| pictures::shot(c, p, photo, &at, &drawn))
}

fn badge(icon: &'static str, number: Option<usize>, across: f32) -> Node<Msg> {
    drawing((across, across), "", move |canvas, pen| {
        let (t, s) = (pen.theme, pen.scale);
        let side = across * s;
        let (x, y) = ((canvas.width() as f32 - side) / 2.0, (canvas.height() as f32 - side) / 2.0);
        let r = crate::toolkit::widget::Rect { x, y, w: side, h: side };
        let corner = theme::corner_px(theme::Part::Badge, side, s);
        match number {
            Some(n) => {
                crate::toolkit::ui::fill(canvas, r, corner, t.accent);
                pictures::numeral(canvas, pen, n, (x + side / 2.0, y + side / 2.0), side * 0.5, t.on_accent);
            }
            None => {
                crate::toolkit::ui::fill(canvas, r, corner, t.bg);
                let inner = (side * 0.5).round();
                let _ = pen.icons.draw(canvas, icon, (x + (side - inner) / 2.0).round() as i32, (y + (side - inner) / 2.0).round() as i32, inner as u32, 1, t.fg);
            }
        }
    })
}

fn point_row(p: &Point, number: Option<usize>) -> Node<Msg> {
    row(vec![badge(p.icon, number, BADGE),
             column(vec![form_label(p.head), note(p.line).width(Length::Fill)]).gap(2.0).width(Length::Fill)])
        .gap(14.0).height(Length::Fill)
}

fn points(points: &[Point], foot: Vec<Node<Msg>>) -> Node<Msg> {
    let mut n = 0;
    let mut rows: Vec<Node<Msg>> = points.iter().map(|p| {
        let number = p.at.map(|_| {
            n += 1;
            n
        });
        point_row(p, number)
    }).collect();
    rows.extend(foot);
    card(column(rows).gap(theme::sheet().gap)).height(Length::Fill)
}

fn typed_points(said: &[Point], bar: bool, room: f32) -> Node<Msg> {
    let Some((find, rest)) = said.split_first() else { return points(said, Vec::new()) };
    let side = (room - UNDER_TYPED).floor().clamp(TYPED.0, TYPED.1);
    let shown = drawing((TYPED.0, TYPED.0), "", move |c, p| if bar { pictures::typed_menu(c, p) } else { pictures::typed_ring(c, p) })
        .width(Length::Fixed(side)).height(Length::Fixed(side));
    let head = if side > TYPED.0 { lead(find.head) } else { form_label(find.head) };
    let mut words = vec![head.width(Length::Fill)];
    if !find.line.is_empty() {
        words.push(note(find.line).width(Length::Fill));
    }
    let mut rows = vec![row(vec![shown, column(words).gap(2.0).width(Length::Fill)]).gap(14.0)];
    rows.extend(rest.chunks(2).map(|two| {
        row(two.iter().map(|p| point_row(p, None).width(Length::Fill)).collect()).gap(ROW_GAP)
    }));
    card(column(rows).gap(ROW_GAP)).height(Length::Fill)
}

impl Welcome {
    fn clock(&self) -> impl Fn() -> Option<f32> + 'static {
        let (began, moving, held) = (self.began, self.moving, self.held);
        move || moving.then(|| held.unwrap_or_else(|| began.elapsed().as_secs_f32() % theme::welcome().run))
    }

    pub(super) fn tile(&self) -> f32 {
        let look = theme::welcome();
        let room = self.body_height() - 2.0 * theme::sheet().card_padding - theme::sheet().badge - theme::sheet().gap;
        (room / 5.0).floor().clamp(look.tile_least, look.tile)
    }

    pub(super) fn body_height(&self) -> f32 {
        self.size.1 - 2.0 * theme::sheet().page_padding - theme::welcome().header - 2.0 * PART_GAP - FOOT
    }

    fn beside(&self) -> f32 {
        let room = self.size.0 - 2.0 * theme::sheet().page_padding - theme::bento().gap;
        let share = if self.here() == Page::Ring { OPEN_BESIDE } else { BESIDE };
        (room * share / 4.0).round() * 4.0
    }

    pub(super) fn row_width(&self) -> f32 {
        let across = self.size.0 - 2.0 * theme::sheet().page_padding - 3.0 * theme::bento().gap;
        across / 4.0 - 2.0 * theme::sheet().card_padding - 2.0 * theme::sheet().snug_padding
    }

    pub(super) fn animating(&self) -> bool {
        (self.moving && self.here().moves(self.desk())) || (self.turning && self.without_flatpak()) || matches!(self.install, Install::Running(_, share, _) if share <= 0.0)
    }

    pub(super) fn view_page(&self) -> Node<Msg> {
        let page = self.here();
        let said = page.points(self.desk());
        match page {
            Page::Level => self.level_page(),
            Page::Style => self.style_page(),
            Page::Hello => self.pair(self.hello_picture(&said), points(&said, Vec::new())),
            Page::Files => self.pair(shot(Photo::Folders, &said), points(&said, Vec::new())),
            Page::Software => self.pair(shot(Photo::Apps, &said), points(&said, Vec::new())),
            Page::Snapshots => self.pair(shot(Photo::Snapshots, &said), points(&said, Vec::new())),
            Page::Ring => self.pair(self.open_ring(), typed_points(&said, self.bar, self.body_height())),
            Page::Admin => {
                let wall = Drawn::default();
                self.pair(picture(pictures::admin_words(), move |c, p| pictures::admin(c, p, &wall)), points(&said, Vec::new()))
            }
            Page::Marks => self.marks_page(&said),
            Page::Words => {
                let open = row(vec![note(t!("welcome-words-where")).width(Length::Fill),
                                    button("preferences-desktop-locale-symbolic", t!("welcome-words-open")).on_press(Msg::Words)]).gap(12.0);
                let rows = sheet_rows();
                self.pair(picture(pictures::sheet_words(), move |c, p| pictures::sheet(c, p, &rows)), points(&said, vec![open]))
            }
            Page::Reports => self.reports_page(&said),
            Page::Firewall => self.firewall_page(&said),
            Page::Apps | Page::MoreApps => self.picker(page.kinds().unwrap_or_default()),
            Page::Plugins => self.plugins(),
            Page::Know => know_page(self.desk()),
        }
    }

    fn pair(&self, shown: Node<Msg>, beside: Node<Msg>) -> Node<Msg> {
        row(vec![shown.width(Length::Fill), beside.width(Length::Fixed(self.beside()))])
            .gap(theme::bento().gap).height(Length::Fill)
    }

    fn level_page(&self) -> Node<Msg> {
        let cards = Level::ALL.into_iter().map(|l| {
            let (icon, name, line) = l.card();
            let (head, list, count) = match l {
                Level::New => (t!("welcome-level-adds"), level_topics(l, self.desk()), t!("welcome-level-pages", n = l.pages())),
                Level::Linux => (t!("welcome-level-shows"), level_topics(l, self.desk()), t!("welcome-level-pages", n = l.pages())),
                Level::Trindle => (t!("welcome-level-closes"), vec![t!("welcome-level-again")], String::new()),
            };
            let mut inside = vec![note(head)];
            inside.extend(list.into_iter().map(|t| form_label(t).width(Length::Fill)));
            let topics = card(column(inside).gap(8.0)).snug().flat().height(Length::Fill);
            let shown = drawing((SIGN, SIGN), name, move |c, p| pictures::level(c, p, icon))
                .width(Length::Fill).height(Length::Fixed(self.level_picture()));
            let body = column(vec![shown, lead(name), label(line).width(Length::Fill), topics, note(count)])
                .gap(theme::sheet().gap);
            card(body).height(Length::Fill).current(self.level == l).on_press(Msg::Level(l))
        }).collect();
        row(cards).gap(theme::bento().gap).height(Length::Fill)
    }

    fn style_page(&self) -> Node<Msg> {
        let (ring, bar) = (Drawn::default(), Drawn::default());
        let ring = drawing((240.0, 160.0), Photo::Ring.words(), move |c, p| pictures::shot(c, p, Photo::Ring, &[], &ring));
        let bar = drawing((240.0, 160.0), pictures::bar_shot_words(), move |c, p| pictures::bar_shot(c, p, &[], &bar));
        let cards = [(false, ring, t!("welcome-style-ring"), t!("welcome-style-ring-line")),
                     (true, bar, t!("welcome-style-bar"), t!("welcome-style-bar-line"))].into_iter().map(|(is_bar, shown, name, line)| {
            let body = column(vec![shown.width(Length::Fill).height(Length::Fill), lead(name), label(line).width(Length::Fill)])
                .gap(theme::sheet().gap);
            card(body).height(Length::Fill).current(self.bar == is_bar).on_press(Msg::Style(is_bar))
        }).collect();
        row(cards).gap(theme::bento().gap).height(Length::Fill)
    }

    pub(super) fn view_offline(&self) -> Node<Msg> {
        let head = column(vec![page_title(t!("welcome-offline-title")), headline(t!("welcome-offline-line")).width(Length::Fill)]).gap(4.0);
        column(vec![head, space().height(Length::Fill), self.foot()]).gap(PART_GAP).padding(theme::sheet().page_padding)
    }

    fn level_picture(&self) -> f32 {
        (self.body_height() - LEVEL_WORDS).floor().max(LEVEL_PICTURE_LEAST)
    }

    fn hello_picture(&self, said: &[Point]) -> Node<Msg> {
        if !self.bar {
            return shot(Photo::Ring, said);
        }
        let (wall, marks) = (Drawn::default(), marks(said));
        picture(pictures::bar_shot_words(), move |c, p| pictures::bar_shot(c, p, &marks, &wall))
    }

    fn open_ring(&self) -> Node<Msg> {
        let wall = Drawn::default();
        if self.bar {
            return picture(pictures::open_bar_words(), move |c, p| pictures::open_bar(c, p, &wall));
        }
        let (t, clicks, ring) = (self.clock(), self.clicks, Drawn::default());
        picture(Photo::Wallpaper.words(), move |c, p| pictures::open_ring(c, p, t(), clicks, &wall, &ring))
    }

    fn marks_page(&self, said: &[Point]) -> Node<Msg> {
        use crate::common::in_use::Kind;
        let wall = Drawn::default();
        let shown = picture(pictures::marks_words(), move |c, p| pictures::marks(c, p, &wall));
        let mut key: Vec<Node<Msg>> = vec![form_label(t!("welcome-marks-key"))];
        key.extend(Kind::ALL.into_iter().map(|kind| {
            row(vec![drawing(SWATCH, "", move |c, p| pictures::swatch(c, p, kind)), label(kind.spoken(&[])).width(Length::Fill)]).gap(12.0)
        }));
        self.pair(shown, points(said, vec![column(key).gap(6.0)]))
    }

    fn reports_page(&self, said: &[Point]) -> Node<Msg> {
        let answer = choice(vec![t!("welcome-reports-yes").to_string(), t!("welcome-reports-no").to_string()], usize::from(!self.reports),
                            t!("welcome-reports-choice"), |i| Msg::Reports(i == 0));
        let ask = column(vec![form_label(reports_question()).width(Length::Fill), answer, note(t!("welcome-reports-settings"))]).gap(theme::sheet().gap);
        self.pair(shot(Photo::Report, &[]), points(said, vec![ask]))
    }

    fn firewall_page(&self, said: &[Point]) -> Node<Msg> {
        let answer = choice(vec![t!("welcome-firewall-yes").to_string(), t!("welcome-firewall-no").to_string()], usize::from(!self.firewall),
                            t!("welcome-firewall-choice"), |i| Msg::Firewall(i == 0));
        let mut ask = vec![form_label(t!("welcome-firewall-question")).width(Length::Fill), answer];
        if let Some(why) = &self.firewall_said {
            ask.push(label(why.clone()).tone(Tone::Problem).width(Length::Fill));
        }
        ask.push(note(t!("welcome-firewall-settings")));
        self.pair(shot(Photo::Firewall, &[]), points(said, vec![column(ask).gap(theme::sheet().gap)]))
    }

    fn picker(&self, kinds: Kinds) -> Node<Msg> {
        if !self.flatpak {
            return self.flatpak_off();
        }
        let cards = kinds.iter().map(|(kind, icon, apps)| {
            let offered = self.offered(apps);
            let body = if offered.is_empty() {
                empty_state(t!("welcome-kind-empty"), None)
            } else {
                let rows = offered.into_iter().enumerate().map(|(i, (id, name))| self.app_row(id, name, i % 2 == 1)).collect();
                column(rows).gap(0.0)
            };
            let head = crate::toolkit::tiles::tile_head(*icon, *kind, Vec::new());
            card(column(vec![head, body]).gap(theme::sheet().gap)).height(Length::Fill)
        }).collect();
        row(cards).gap(theme::bento().gap).height(Length::Fill)
    }

    fn app_row(&self, id: &str, name: &str, band: bool) -> Node<Msg> {
        let tile = self.tile();
        let ticks = self.can_take_off(id);
        let installed = self.installed.contains(id) && !ticks;
        let going = matches!(&self.install, Install::Running(ids, ..) if ids.iter().any(|i| i == id));
        let picked = if ticks { !self.goes && !self.going } else { self.picked.contains(id) };
        let busy = self.installing() || self.going;
        let icon = self.row_icon_size(tile).map(|size| self.app_icon(id, name, size));
        let end = if installed {
            note(t!("welcome-app-installed"))
        } else if going {
            note(t!("welcome-app-installing"))
        } else {
            let b = button(if picked { crate::toolkit::common::ui::TICK_ICON } else { "list-add-symbolic" }, if picked { t!("welcome-app-picked", name = name) } else { t!("welcome-app-pick", name = name) })
                .on(picked);
            if busy { b.off(true) } else { b.on_press(Msg::Pick(id.to_string())) }
        };
        let mut parts: Vec<Node<Msg>> = icon.into_iter().collect();
        parts.push(label(name).cut().width(Length::Fill));
        parts.push(end);
        let inner = row(parts).gap(ROW_GAP);
        let glows = matches!(&self.install, Install::Done(ids) if ids.iter().any(|i| i == id));
        let c = if glows {
            card(inner).snug().glow(self.glow)
        } else if band {
            inner.banded()
        } else {
            card(inner).snug().flat()
        };
        let c = c.height(Length::Fixed(tile));
        if installed || going || busy {
            return c;
        }
        c.on_press(Msg::Pick(id.to_string()))
    }

    pub(super) fn row_icon_size(&self, tile: f32) -> Option<f32> {
        let spare = self.row_width() - BUTTON - 2.0 * ROW_GAP - NAME_LEAST;
        let size = spare.min(tile - 12.0).min(32.0);
        (size >= ICON_LEAST).then_some(size)
    }

    fn app_icon(&self, id: &str, name: &str, size: f32) -> Node<Msg> {
        let icon = self.icons.get(id).cloned().unwrap_or_else(|| own_icon(id)).to_string_lossy().into_owned();
        let name = name.to_string();
        drawing((size, size), "", move |canvas, pen| {
            let px = (size * pen.scale).round() as u32;
            let drawn = pen.icons.draw(canvas, &icon, 0, 0, px, 1, pen.theme.fg).is_some();
            if !drawn {
                pictures::letter(canvas, pen, &name);
            }
        })
    }

    fn plugins(&self) -> Node<Msg> {
        let rows: Vec<Node<Msg>> = self.plugins.iter().map(|o| {
            let (file, name) = (o.icon.as_ref().map(|i| i.to_string_lossy().into_owned()), o.name.clone());
            let icon = drawing((PLUGIN_ICON, PLUGIN_ICON), "", move |canvas, pen| {
                let px = (PLUGIN_ICON * pen.scale).round() as u32;
                let drawn = file.as_ref().is_some_and(|f| pen.icons.draw(canvas, f, 0, 0, px, 1, pen.theme.fg).is_some());
                if !drawn {
                    pictures::letter(canvas, pen, &name);
                }
            });
            row(vec![icon, column(vec![form_label(o.name.clone()), note(o.line.clone()).cut().width(Length::Fill)]).gap(2.0).width(Length::Fill)])
                .gap(14.0)
        }).collect();
        let now = if rows.is_empty() {
            note(no_plugins_yet()).width(Length::Fill)
        } else {
            let mut list = vec![note(t!("welcome-plugins-now"))];
            list.extend(rows);
            column(list).gap(8.0)
        };
        let open = row(vec![space().width(Length::Fill),
                            button("view-app-grid-symbolic", t!("welcome-plugins-open")).on_press(Msg::Plugins)]).gap(12.0);
        self.pair(shot(Photo::Plugins, &[]), points(&plugin_points(), vec![now, open]))
    }

    pub(super) fn foot(&self) -> Node<Msg> {
        let mut items = vec![button("window-close-symbolic", t!("welcome-close")).on_press(Msg::Close)];
        if self.page > 0 {
            items.push(button("go-previous-symbolic", t!("welcome-back")).on_press(Msg::Back));
        }
        items.push(self.status().width(Length::Fill));
        let words = self.main_words();
        let installing = self.main_act() == MainAct::Install;
        let icon = match self.main_act() {
            MainAct::Install if self.picked.is_empty() => "user-trash-symbolic",
            MainAct::Install => crate::common::ui::INSTALL_ICON,
            MainAct::Leave => "window-close-symbolic",
            _ => "go-next-symbolic",
        };
        let blocked = installing && !self.online && !self.picked.is_empty();
        let main = main_action(icon, words).on_press(Msg::Main).off(blocked);
        items.push(match self.main_act() {
            MainAct::Skip => main.key(SKIP_KEY),
            MainAct::Install => main.key(INSTALL_KEY),
            _ => main.key("main").first(),
        });
        row(items).gap(theme::sheet().gap).height(Length::Fixed(FOOT))
    }

    pub(super) fn status(&self) -> Node<Msg> {
        let names = |ids: &[String]| named(&ids.iter().map(|i| name_of(i)).collect::<Vec<_>>());
        match &self.install {
            Install::Running(ids, share, left) => {
                let words = match left {
                    Some(l) => t!("welcome-installing-left", names = names(ids), left = l),
                    None => t!("welcome-installing", names = names(ids)),
                };
                let known = (*share > 0.0).then_some(*share);
                let figure = known.map(|v| format!("{}%", (v * 100.0).round()));
                row(vec![standard_ring_with(known, figure, 34.0).width(Length::Shrink),
                         label(words).cut().width(Length::Fill)])
                    .gap(theme::sheet().gap)
            }
            Install::Idle | Install::Done(_) if self.browser_said.is_some() => {
                let why = self.browser_said.as_deref().unwrap_or_default();
                label(t!("welcome-browser-kept", why = why)).tone(Tone::Problem).cut()
            }
            Install::Done(ids) => {
                let (n, names) = (ids.len(), names(ids));
                label(if self.bar { t!("welcome-installed-bar", n = n, names = names) } else { t!("welcome-installed", n = n, names = names) }).cut()
            }
            Install::Failed(_, why) => row(vec![
                label(t!("welcome-failed", why = why)).tone(Tone::Problem).cut().width(Length::Fill),
                button("view-refresh-symbolic", t!("welcome-retry")).on_press(Msg::Retry).off(!self.online),
            ]).gap(theme::sheet().gap),
            Install::Idle if self.here().kinds().is_some() && (self.goes || self.going) => {
                let goes = t!("welcome-browser-goes");
                if self.picked.is_empty() {
                    return label(goes).cut();
                }
                let ids: Vec<String> = self.picked.iter().cloned().collect();
                label(format!("{} {goes}", t!("welcome-chosen", names = names(&ids)))).cut()
            }
            Install::Idle if !self.online && self.here().kinds().is_some() => row(vec![
                label(t!("welcome-offline")).cut().width(Length::Fill),
                button("network-wireless-symbolic", t!("welcome-connect-button")).on_press(Msg::Connect),
            ]).gap(theme::sheet().gap),
            Install::Idle if !self.picked.is_empty() && self.here().kinds().is_some() => {
                let ids: Vec<String> = self.picked.iter().cloned().collect();
                label(t!("welcome-chosen", names = names(&ids))).cut()
            }
            Install::Idle if self.here() == Page::Level => label(Page::Level.sentence(self.desk())).cut(),
            Install::Idle => space(),
        }
    }
}

fn know_page(desk: Desk) -> Node<Msg> {
    let tile = |&(pic, icon, head, line): &(Pic, &'static str, &'static str, &'static str)| {
        let drawn = Drawn::default();
        let shown = drawing((160.0, 60.0), pic.words(), move |c, p| pictures::know(c, p, pic, &drawn))
            .width(Length::Fill).height(Length::Fill);
        let words = row(vec![badge(icon, None, BADGE),
                             column(vec![form_label(head), note(line).width(Length::Fill)]).gap(2.0).width(Length::Fill)]).gap(14.0);
        card(column(vec![shown, words]).gap(theme::sheet().gap)).height(Length::Fill)
    };
    let gap = theme::bento().gap;
    let rows = know_cards(desk).chunks(2).map(|c| row(c.iter().map(tile).collect()).gap(gap).height(Length::Fill)).collect();
    column(rows).gap(gap).height(Length::Fill)
}

pub(super) const OWN_ICONS: &str = "/usr/share/trindle-welcome/app-icons";

pub(super) fn own_icon(id: &str) -> std::path::PathBuf {
    std::path::Path::new(OWN_ICONS).join(format!("{id}.png"))
}
