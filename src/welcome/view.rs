//! What each page of the tour looks like: a picture on the left that fills
//! its card, the points it shows on the right, the apps to pick, and the
//! foot with its status.

use crate::toolkit::picture::Drawn;
use crate::toolkit::{t, theme};
use crate::toolkit::tiles::{empty_state, standard_ring_with};
use crate::toolkit::widget::{button, card, choice, column, drawing, form_label, headline, label, lead, Length, main_action, Node, note, page_title, row, space, Tone};

use super::{Install, MainAct, Msg, pictures, Welcome};
use super::pages::{know_cards, Desk, Kinds, Level, level_topics, marks, name_of, named, Page, plugin_points, Point, reports_question, sheet_rows};
use super::pictures::{Photo, Pic};

/// The room between the page's top words, its cards and its foot.
pub(super) const PART_GAP: f32 = 16.0;

/// The foot's height: a button's.
const FOOT: f32 = 34.0;

pub(super) const SKIP_KEY: &str = "skip";
pub(super) const INSTALL_KEY: &str = "install";

/// The room between the parts of an app's row, a round button's width, and
/// the least room a name is given before its icon makes way.
const ROW_GAP: f32 = 8.0;

const BUTTON: f32 = 34.0;

const NAME_LEAST: f32 = 80.0;

const ICON_LEAST: f32 = 16.0;

/// A plugin's icon on its row.
const PLUGIN_ICON: f32 = 32.0;

/// A point's badge: its number, or its icon, on a rounded square.
const BADGE: f32 = 32.0;

/// The big sign on the cards of the first and last pages.
const SIGN: f32 = 72.0;

/// The room an answer's words take on the first page at the least window;
/// its picture has the rest, so the cards hold no empty band.
const LEVEL_WORDS: f32 = 254.0;

/// The least height of an answer's picture.
pub(super) const LEVEL_PICTURE_LEAST: f32 = 62.0;

/// How much of the width the card of points beside a picture takes.
const BESIDE: f32 = 0.37;

/// The side of the picture of typing to find at the least window, and at most. Its own size stays under 100,
/// so its words beside it speak for it; it grows into the height the other points leave.
const TYPED: (f32, f32) = (84.0, 176.0);

/// The height the other points of the open page keep below that picture.
const UNDER_TYPED: f32 = 300.0;

/// The card of points on the open page, wider so that its five points fit.
const OPEN_BESIDE: f32 = 0.6;

/// A swatch in the key of the marks.
const SWATCH: (f32, f32) = (28.0, 14.0);

/// Said in the plugins' card while there are none to show.
pub(super) fn no_plugins_yet() -> &'static str {
    t!("welcome-plugins-none")
}

/// A picture filling its card.
fn picture(words: &str, paint: impl Fn(&mut tiny_skia::PixmapMut, &crate::toolkit::widget::Pen) + 'static) -> Node<Msg> {
    card(drawing((240.0, 160.0), words, paint).width(Length::Fill).height(Length::Fill)).height(Length::Fill)
}

/// A screenshot with the numbered marks of its points.
fn shot(photo: Photo, points: &[Point]) -> Node<Msg> {
    let at = marks(points);
    let drawn = Drawn::default();
    picture(photo.words(), move |c, p| pictures::shot(c, p, photo, &at, &drawn))
}

/// A sign on a rounded square of the page's colour: an icon, or a number in
/// the highlight.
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

/// One point: its badge, head and line.
fn point_row(p: &Point, number: Option<usize>) -> Node<Msg> {
    row(vec![badge(p.icon, number, BADGE),
             column(vec![form_label(p.head), note(p.line).width(Length::Fill)]).gap(2.0).width(Length::Fill)])
        .gap(14.0).height(Length::Fill)
}

/// A page's points, spread down the card so it holds no empty band;
/// anything else, such as a button, at its foot.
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

/// The card of the open page: typing to find first and across the card, with
/// a picture of it in the ring or the bar's menu, then the other points two
/// to a line, so that all of them fit the least window. The rows are set from
/// the top, as far apart as the two columns.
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
    /// How far into its run the page's picture is, in seconds, worked out
    /// as it is painted; None when it is still.
    fn clock(&self) -> impl Fn() -> Option<f32> + 'static {
        let (began, moving, held) = (self.began, self.moving, self.held);
        move || moving.then(|| held.unwrap_or_else(|| began.elapsed().as_secs_f32() % theme::welcome().run))
    }

    /// How tall an app's row is, so five fit the room left at this height: the
    /// page's room less a card's padding, its head and the gap under it.
    pub(super) fn tile(&self) -> f32 {
        let look = theme::welcome();
        let room = self.body_height() - 2.0 * theme::sheet().card_padding - theme::sheet().badge - theme::sheet().gap;
        (room / 5.0).floor().clamp(look.tile_least, look.tile)
    }

    /// The room between the page's top words and its foot, in points; the
    /// top words are given the sheet's room though a sentence takes less.
    pub(super) fn body_height(&self) -> f32 {
        self.size.1 - 2.0 * theme::sheet().page_padding - theme::welcome().header - 2.0 * PART_GAP - FOOT
    }

    /// How wide the card beside a page's picture is, in whole fours of points.
    fn beside(&self) -> f32 {
        let room = self.size.0 - 2.0 * theme::sheet().page_padding - theme::bento().gap;
        let share = if self.here() == Page::Ring { OPEN_BESIDE } else { BESIDE };
        (room * share / 4.0).round() * 4.0
    }

    /// How wide an app's row is inside its card, in points: the window less
    /// its page padding and the room between four cards, a fourth of that,
    /// less a card's padding and a band's.
    pub(super) fn row_width(&self) -> f32 {
        let across = self.size.0 - 2.0 * theme::sheet().page_padding - 3.0 * theme::bento().gap;
        across / 4.0 - 2.0 * theme::sheet().card_padding - 2.0 * theme::sheet().snug_padding
    }

    /// Whether something on this page is drawn again every frame: a moving
    /// picture, or the ring turning while the end of an install is unknown.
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

    /// A picture and the card of its points beside it.
    fn pair(&self, shown: Node<Msg>, beside: Node<Msg>) -> Node<Msg> {
        row(vec![shown.width(Length::Fill), beside.width(Length::Fixed(self.beside()))])
            .gap(theme::bento().gap).height(Length::Fill)
    }

    /// The question, with its three answers each a card: a big sign, its
    /// name and what it shows, then a box of the pages it adds or shows,
    /// and how many pages that is. Every card is laid out alike, so their
    /// parts line up. The whole card is pressed, and the answer chosen is lit.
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

    /// The ring or the bar, each a card with a picture of it, its name and what it is; the one the desktop has is lit.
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

    /// The end shown when the connection was skipped: what is missing, and the foot to close or go back.
    pub(super) fn view_offline(&self) -> Node<Msg> {
        let head = column(vec![page_title(t!("welcome-offline-title")), headline(t!("welcome-offline-line")).width(Length::Fill)]).gap(4.0);
        column(vec![head, space().height(Length::Fill), self.foot()]).gap(PART_GAP).padding(theme::sheet().page_padding)
    }

    /// How tall each answer's picture on the first page is: the page's room
    /// less its words', the same for all three.
    fn level_picture(&self) -> f32 {
        (self.body_height() - LEVEL_WORDS).floor().max(LEVEL_PICTURE_LEAST)
    }

    /// The first page's picture: the ring as it is, or the bar with its menu open, each with its numbered marks.
    fn hello_picture(&self, said: &[Point]) -> Node<Msg> {
        if !self.bar {
            return shot(Photo::Ring, said);
        }
        let (wall, marks) = (Drawn::default(), marks(said));
        picture(pictures::bar_shot_words(), move |c, p| pictures::bar_shot(c, p, &marks, &wall))
    }

    /// With the ring, the pointer opening it at the edge, with as many clicks as the edge is set to, and the Super
    /// key doing the same; with the bar, its menu open, the pointer on the menu button and the Super key under it.
    fn open_ring(&self) -> Node<Msg> {
        let wall = Drawn::default();
        if self.bar {
            return picture(pictures::open_bar_words(), move |c, p| pictures::open_bar(c, p, &wall));
        }
        let (t, clicks, ring) = (self.clock(), self.clicks, Drawn::default());
        picture(Photo::Wallpaper.words(), move |c, p| pictures::open_ring(c, p, t(), clicks, &wall, &ring))
    }

    /// The marks at the top of the screen, and the key of what each colour
    /// means, from the one table Settings shows too.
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

    /// Crash reports: the report window, what a report never holds, and the
    /// question, its answer already yes until the person says no.
    fn reports_page(&self, said: &[Point]) -> Node<Msg> {
        let answer = choice(vec![t!("welcome-reports-yes").to_string(), t!("welcome-reports-no").to_string()], usize::from(!self.reports),
                            t!("welcome-reports-choice"), |i| Msg::Reports(i == 0));
        let ask = column(vec![form_label(reports_question()).width(Length::Fill), answer, note(t!("welcome-reports-settings"))]).gap(theme::sheet().gap);
        self.pair(shot(Photo::Report, &[]), points(said, vec![ask]))
    }

    /// The firewall: what it does, and the question, its answer as the
    /// computer is now (off on a new computer). Choosing asks for the
    /// administrator's password; if that does not go through, the answer
    /// goes back and says why in red under it.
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

    /// Each kind of app in a card of its own, its apps in banded rows.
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

    /// One app: its icon, its name, and the round + that picks it, filled in
    /// the highlight once it is picked. The whole row presses as well.
    fn app_row(&self, id: &str, name: &str, band: bool) -> Node<Msg> {
        let tile = self.tile();
        let installed = self.installed.contains(id);
        let going = matches!(&self.install, Install::Running(ids, ..) if ids.iter().any(|i| i == id));
        let picked = self.picked.contains(id);
        let icon = self.row_icon_size(tile).map(|size| self.app_icon(id, name, size));
        let end = if installed {
            note(t!("welcome-app-installed"))
        } else if going {
            note(t!("welcome-app-installing"))
        } else {
            let b = button("list-add-symbolic", if picked { t!("welcome-app-picked", name = name) } else { t!("welcome-app-pick", name = name) })
                .on(picked);
            if self.installing() { b.off(true) } else { b.on_press(Msg::Pick(id.to_string())) }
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
        if installed || going || self.installing() {
            return c;
        }
        c.on_press(Msg::Pick(id.to_string()))
    }

    /// The icon's side: as large as the row spares once the name has its
    /// least room, none only when even the smallest would cut the name short.
    pub(super) fn row_icon_size(&self, tile: f32) -> Option<f32> {
        let spare = self.row_width() - BUTTON - 2.0 * ROW_GAP - NAME_LEAST;
        let size = spare.min(tile - 12.0).min(32.0);
        (size >= ICON_LEAST).then_some(size)
    }

    /// The app's own icon from Flathub's catalogue, else the one the Welcome
    /// carries, so it shows offline too; else its first letter on a colour
    /// of its own.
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

    /// Apps' Plugins page as it is, and beside it where plugins are and
    /// what each may do, then the plugins on offer now, read from the
    /// catalogue, and the way to that page. Until the catalogue is read, or
    /// with no way to it, the card says where plugins are found.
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
            MainAct::Install => crate::common::ui::INSTALL_ICON,
            MainAct::Leave => "window-close-symbolic",
            _ => "go-next-symbolic",
        };
        let blocked = installing && !self.online;
        let main = main_action(icon, words).on_press(Msg::Main).off(blocked);
        // Skip and Install have keys of their own, so the keyboard does not pass to them from Next and an Enter press them unasked.
        items.push(match self.main_act() {
            MainAct::Skip => main.key(SKIP_KEY),
            MainAct::Install => main.key(INSTALL_KEY),
            _ => main.key("main").first(),
        });
        row(items).gap(theme::sheet().gap).height(Length::Fixed(FOOT))
    }

    /// How the install is going, in the foot, where it shows on every page.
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
            Install::Done(ids) => {
                let (n, names) = (ids.len(), names(ids));
                label(if self.bar { t!("welcome-installed-bar", n = n, names = names) } else { t!("welcome-installed", n = n, names = names) }).cut()
            }
            Install::Failed(_, why) => row(vec![
                label(t!("welcome-failed", why = why)).tone(Tone::Problem).cut().width(Length::Fill),
                button("view-refresh-symbolic", t!("welcome-retry")).on_press(Msg::Retry).off(!self.online),
            ]).gap(theme::sheet().gap),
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

/// Good to know: four cards, two by two, each a screenshot of where the
/// thing is, filling the card, and under it a sign, a head and its line.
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

/// Where the Welcome's own copy of each app's icon is installed.
pub(super) const OWN_ICONS: &str = "/usr/share/trindle-welcome/app-icons";

/// The Welcome's own copy of an app's icon.
pub(super) fn own_icon(id: &str) -> std::path::PathBuf {
    std::path::Path::new(OWN_ICONS).join(format!("{id}.png"))
}
