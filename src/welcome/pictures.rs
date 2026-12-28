//! The Welcome's pictures: real screenshots of Trindle with numbered marks
//! that match the points beside them, the ring opening on a screen, the
//! administrator password window, the in-use marks at the top of the
//! screen and a sheet of changed words; with the bottom bar, the bar and its
//! open menu drawn in place of the ring's screenshots. A picture that teaches a movement
//! plays it once a run and then rests; with movement turned off it shows
//! the finished moment, still.

use std::cell::RefCell;
use std::rc::Rc;

use image::DynamicImage;
use tiny_skia::{FillRule, PathBuilder, PixmapMut, Stroke, Transform};

use crate::toolkit::t;
use crate::toolkit::colour::{Colour, paint};
use crate::toolkit::motion::Ease;
use crate::toolkit::picture::Drawn;
use crate::toolkit::text::Style;
use crate::toolkit::theme::{self, Theme};
use crate::toolkit::ui::{fill, rounded};
use crate::toolkit::widget::{Pen, Rect};

/// A screenshot the Welcome carries inside itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Photo {
    Ring,
    Wallpaper,
    Folders,
    Apps,
    Plugins,
    Snapshots,
    Report,
    Firewall,
    KnowBoxes,
    KnowUpdates,
    KnowRing,
    KnowHelp,
}

/// What a Good to know card shows: a screenshot, or the right end of the bottom bar drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pic {
    Shot(Photo),
    BarEnd,
}

impl Pic {
    pub fn words(self) -> &'static str {
        match self {
            Pic::Shot(p) => p.words(),
            Pic::BarEnd => t!("welcome-picture-know-ring-bar"),
        }
    }
}

/// How many decoded screenshots are kept at once: the last page holds four.
const KEPT: usize = 4;

thread_local! {
    static DECODED: RefCell<Vec<(Photo, Rc<DynamicImage>)>> = const { RefCell::new(Vec::new()) };
}

impl Photo {
    fn bytes(self) -> &'static [u8] {
        match self {
            Photo::Ring => include_bytes!("../../share/pictures/ring.png"),
            Photo::Wallpaper => include_bytes!("../../share/pictures/wallpaper.jpg"),
            Photo::Folders => include_bytes!("../../share/pictures/folders.png"),
            Photo::Apps => include_bytes!("../../share/pictures/apps.png"),
            Photo::Plugins => include_bytes!("../../share/pictures/plugins.png"),
            Photo::Snapshots => include_bytes!("../../share/pictures/snapshots.png"),
            Photo::Report => include_bytes!("../../share/pictures/report.png"),
            Photo::Firewall => include_bytes!("../../share/pictures/firewall.png"),
            Photo::KnowBoxes => include_bytes!("../../share/pictures/know-boxes.png"),
            Photo::KnowUpdates => include_bytes!("../../share/pictures/know-updates.png"),
            Photo::KnowRing => include_bytes!("../../share/pictures/know-ring.png"),
            Photo::KnowHelp => include_bytes!("../../share/pictures/know-help.png"),
        }
    }

    /// The screenshot, decoded the first time it is asked for; only the
    /// last few are kept, so the pages already passed hold no memory.
    pub fn image(self) -> Option<Rc<DynamicImage>> {
        DECODED.with_borrow_mut(|kept| {
            if let Some(i) = kept.iter().position(|(p, _)| *p == self) {
                let e = kept.remove(i);
                let img = e.1.clone();
                kept.push(e);
                return Some(img);
            }
            let img = Rc::new(image::load_from_memory(self.bytes()).ok()?);
            if kept.len() >= KEPT {
                kept.remove(0);
            }
            kept.push((self, img.clone()));
            Some(img)
        })
    }

    /// What the screen reader hears for it.
    pub fn words(self) -> &'static str {
        match self {
            Photo::Ring => t!("welcome-picture-ring-shot"),
            Photo::Wallpaper => t!("welcome-picture-ring-open"),
            Photo::Folders => t!("welcome-picture-folders"),
            Photo::Apps => t!("welcome-picture-apps"),
            Photo::Plugins => t!("welcome-picture-plugins-shot"),
            Photo::Snapshots => t!("welcome-picture-snapshots"),
            Photo::Report => t!("welcome-picture-report"),
            Photo::Firewall => t!("welcome-picture-firewall"),
            Photo::KnowBoxes => t!("welcome-picture-know-boxes"),
            Photo::KnowUpdates => t!("welcome-picture-know-updates"),
            Photo::KnowRing => t!("welcome-picture-know-ring"),
            Photo::KnowHelp => t!("welcome-picture-know-help"),
        }
    }
}

pub fn bar_shot_words() -> &'static str {
    t!("welcome-picture-ring-shot-bar")
}

pub fn open_bar_words() -> &'static str {
    t!("welcome-picture-ring-open-bar")
}

pub fn admin_words() -> &'static str {
    t!("welcome-picture-admin")
}

pub fn marks_words() -> &'static str {
    t!("welcome-picture-marks")
}

pub fn sheet_words() -> &'static str {
    t!("welcome-picture-sheet")
}

fn circle(canvas: &mut PixmapMut, (x, y): (f32, f32), r: f32, c: Colour) {
    if let Some(path) = PathBuilder::from_circle(x, y, r.max(0.1)) {
        canvas.fill_path(&path, &paint(c), FillRule::Winding, Transform::identity(), None);
    }
}

fn with_alpha(c: Colour, a: f32) -> Colour {
    Colour { a: c.a * a.clamp(0.0, 1.0), ..c }
}

fn words(canvas: &mut PixmapMut, pen: &Pen, text: &str, at: (f32, f32), size: f32, weight: u16, ink: Colour) {
    let style = Style { weight, ..Style::new(size) };
    let layout = pen.fonts.layout(text, &style, None);
    pen.fonts.draw(canvas, &layout, (at.0 - layout.width / 2.0).round(), (at.1 - layout.height / 2.0).round(), ink);
}

/// Words from `at` as their top left, at `font` (size, weight), wrapped to
/// `wide`; hands back how tall they came out.
fn written(canvas: &mut PixmapMut, pen: &Pen, text: &str, at: (f32, f32), font: (f32, u16), wide: f32, ink: Colour) -> f32 {
    let (size, weight) = font;
    let style = Style { weight, ..Style::new(size) };
    let layout = pen.fonts.layout(text, &style, Some(wide.max(1.0)));
    pen.fonts.draw(canvas, &layout, at.0.round(), at.1.round(), ink);
    layout.height
}

/// Words that start at `at.0` and are centred on `at.1`, at `font` (size,
/// weight), made smaller if they would be wider than `room`.
fn fitted(canvas: &mut PixmapMut, pen: &Pen, text: &str, at: (f32, f32), font: (f32, u16), room: f32, ink: Colour) {
    let (size, weight) = font;
    let wide = pen.fonts.layout(text, &Style { weight, ..Style::new(size) }, None).width;
    let size = if wide > room { (size * room / wide).max(8.0 * pen.scale) } else { size };
    let style = Style { weight, ..Style::new(size) };
    let layout = pen.fonts.layout(text, &style, None);
    pen.fonts.draw(canvas, &layout, at.0.round(), (at.1 - layout.height / 2.0).round(), ink);
}

/// How far `t` seconds is through the stretch from `from` to `to`, eased.
fn between(t: f32, from: f32, to: f32, ease: Ease) -> f32 {
    if to <= from {
        return if t >= to { 1.0 } else { 0.0 };
    }
    ease.at((t - from) / (to - from))
}

/// How open something is that opens over `open` and closes over `close`.
fn opened(t: f32, open: (f32, f32), close: (f32, f32)) -> f32 {
    between(t, open.0, open.1, Ease::Out) * (1.0 - between(t, close.0, close.1, Ease::Cubic))
}

fn lerp(a: (f32, f32), b: (f32, f32), k: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

/// The largest rectangle of `aspect` (width over height) that fits `room`,
/// centred in it.
fn fit(room: Rect, aspect: f32) -> Rect {
    let (mut w, mut h) = (room.w, room.w / aspect);
    if h > room.h {
        h = room.h;
        w = h * aspect;
    }
    Rect { x: room.x + (room.w - w) / 2.0, y: room.y + (room.h - h) / 2.0, w, h }
}

fn whole(canvas: &PixmapMut) -> Rect {
    Rect { x: 0.0, y: 0.0, w: canvas.width() as f32, h: canvas.height() as f32 }
}

/// Paints with everything kept inside `r`, its corners rounded by `round`.
fn clipped(canvas: &mut PixmapMut, r: Rect, round: f32, draw: impl FnOnce(&mut PixmapMut)) {
    let (w, h) = (canvas.width(), canvas.height());
    let Some(mut mask) = tiny_skia::Mask::new(w, h) else { return draw(canvas) };
    if let Some(path) = rounded(r, round) {
        mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    }
    let Some(mut layer) = tiny_skia::Pixmap::new(w, h) else { return draw(canvas) };
    draw(&mut layer.as_mut());
    canvas.draw_pixmap(0, 0, layer.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), Some(&mask));
}

/// A screenshot as large as `room` allows, its corners rounded and edged
/// in the card's line. Hands back where it went.
fn photo_in(canvas: &mut PixmapMut, pen: &Pen, photo: Photo, room: Rect, drawn: &Drawn) -> Option<Rect> {
    let img = photo.image()?;
    let at = fit(room, img.width() as f32 / img.height().max(1) as f32);
    let round = 10.0 * pen.scale;
    clipped(canvas, at, round, |c| drawn.draw(c, &img, at.x.round() as i32, at.y.round() as i32, at.w.round() as u32, at.h.round() as u32));
    if let Some(path) = rounded(at, round).filter(|_| !matches!(photo, Photo::Ring | Photo::KnowRing)) {
        let line = Stroke { width: pen.scale.max(1.0), ..Stroke::default() };
        canvas.stroke_path(&path, &paint(pen.theme.raised), &line, Transform::identity(), None);
    }
    Some(at)
}

/// A numbered mark: the number on a rounded square of the highlight,
/// edged in the page's colour so it stands off any screenshot.
pub fn number(canvas: &mut PixmapMut, pen: &Pen, n: usize, at: (f32, f32), r: f32) {
    let (t, s) = (pen.theme, pen.scale);
    let edge = 2.0 * s;
    let outer = Rect { x: at.0 - r - edge, y: at.1 - r - edge, w: 2.0 * (r + edge), h: 2.0 * (r + edge) };
    fill(canvas, outer, theme::corner_px(theme::Part::Badge, outer.w, s), t.bg);
    let inner = Rect { x: at.0 - r, y: at.1 - r, w: 2.0 * r, h: 2.0 * r };
    fill(canvas, inner, theme::corner_px(theme::Part::Badge, inner.w, s), t.accent);
    numeral(canvas, pen, n, at, r * 1.1, t.on_accent);
}

/// A number centred on `at`, `size` pixels high, in the heading's weight.
pub fn numeral(canvas: &mut PixmapMut, pen: &Pen, n: usize, at: (f32, f32), size: f32, ink: Colour) {
    words(canvas, pen, &n.to_string(), at, size, theme::sheet().heading.1, ink);
}

/// The radius of a numbered mark.
pub const MARK: f32 = 13.0;

/// A screenshot with its numbered marks, each at a share of its width and
/// height, so they land on the same spot at any size.
pub fn shot(canvas: &mut PixmapMut, pen: &Pen, photo: Photo, marks: &[(f32, f32)], drawn: &Drawn) {
    let Some(at) = photo_in(canvas, pen, photo, whole(canvas), drawn) else { return };
    for (i, (x, y)) in marks.iter().enumerate() {
        number(canvas, pen, i + 1, (at.x + at.w * x, at.y + at.h * y), MARK * pen.scale);
    }
}

/// An answer's picture on the first page: its sign, large and in the
/// highlight, on a panel of the page's colour filling the room.
pub fn level(canvas: &mut PixmapMut, pen: &Pen, icon: &str) {
    let (t, r) = (pen.theme, whole(canvas));
    fill(canvas, r, theme::corner_px(theme::Part::Badge, r.w.min(r.h), pen.scale), t.bg);
    let whole_scale = pen.scale.ceil().max(1.0);
    let side = (r.w.min(r.h) * LEVEL_SIGN / whole_scale).floor().max(1.0);
    let px = side * whole_scale;
    let _ = pen.icons.draw(canvas, icon, ((r.w - px) / 2.0).round() as i32, ((r.h - px) / 2.0).round() as i32,
                           side as u32, whole_scale as u32, t.accent);
}

/// How much of its panel's shorter side an answer's sign takes.
const LEVEL_SIGN: f32 = 0.6;

/// The pointer, its tip at `at`, `unit` pixels to a point of its drawing.
fn pointer(canvas: &mut PixmapMut, t: &Theme, at: (f32, f32), unit: f32) {
    let shape = [(0.0, 0.0), (0.0, 17.0), (4.2, 13.2), (7.2, 19.6), (9.6, 18.6), (6.7, 12.2), (12.2, 12.2)];
    let mut pb = PathBuilder::new();
    for (i, (x, y)) in shape.iter().enumerate() {
        let (px, py) = (at.0 + x * unit, at.1 + y * unit);
        if i == 0 { pb.move_to(px, py) } else { pb.line_to(px, py) }
    }
    pb.close();
    let Some(path) = pb.finish() else { return };
    canvas.fill_path(&path, &paint(t.fg), FillRule::Winding, Transform::identity(), None);
    let line = Stroke { width: (unit * 1.2).max(1.0), line_join: tiny_skia::LineJoin::Round, ..Stroke::default() };
    canvas.stroke_path(&path, &paint(t.bg), &line, Transform::identity(), None);
}

/// A click spreading out from `at`, `k` of the way through.
fn ripple(canvas: &mut PixmapMut, t: &Theme, at: (f32, f32), k: f32, unit: f32) {
    if k <= 0.0 || k >= 1.0 {
        return;
    }
    circle(canvas, at, unit * (4.0 + 18.0 * k), with_alpha(t.accent, 0.7 * (1.0 - k)));
}

/// A key with `label` on it, pressed `down` of the way.
fn key(canvas: &mut PixmapMut, pen: &Pen, r: Rect, label: &str, down: f32) {
    let (t, s) = (pen.theme, pen.scale);
    fill(canvas, r, 8.0 * s, theme::mix(t.raised, t.accent, down));
    let ink = theme::mix(t.fg, t.on_accent, down);
    words(canvas, pen, label, (r.x + r.w / 2.0, r.y + r.h / 2.0), (r.h * 0.36).min(18.0 * s), theme::sheet().heading.1, ink);
}

/// The open-the-ring page's moment `t` seconds into its run, or its
/// finished moment when `t` is None: how far the pointer has gone to the
/// edge, how open the ring is, how far the click has spread, how far the
/// Super key is pressed, and how many clicks have been made.
fn ring_moment(t: Option<f32>, clicks: u8) -> (f32, f32, f32, f32) {
    match t {
        None => (1.0, 1.0, 0.0, 0.0),
        Some(t) => {
            let go = between(t, 0.3, 1.4, Ease::Cubic) * (1.0 - between(t, 3.0, 3.6, Ease::Cubic));
            let opens = if clicks > 1 { 1.95 } else { 1.55 };
            let by_click = opened(t, (opens, opens + 0.55), (2.9, 3.3));
            let by_key = opened(t, (4.0, 4.5), (5.6, 6.0));
            let press = opened(t, (3.8, 3.95), (4.25, 4.45));
            let ring = |from: f32| if (from..from + 0.45).contains(&t) { (t - from) / 0.45 } else { 0.0 };
            let click = if clicks > 1 { ring(1.4).max(ring(1.65)) } else { ring(1.4) };
            (go, by_click.max(by_key), click, press)
        }
    }
}

/// The open-the-ring page: Trindle's own wallpaper on a screen; the pointer
/// goes to the top edge and clicks (twice, when the edge is set to a double
/// click), and the real ring opens in the middle; then the Super key, drawn
/// under the screen, opens it again.
pub fn open_ring(canvas: &mut PixmapMut, pen: &Pen, t: Option<f32>, clicks: u8, wall: &Drawn, ring: &Drawn) {
    let (th, s) = (pen.theme, pen.scale);
    let all = whole(canvas);
    let key_h = (all.h * 0.13).clamp(28.0 * s, 52.0 * s);
    let room = Rect { h: all.h - key_h - 14.0 * s, ..all };
    let Some(glass) = photo_in(canvas, pen, Photo::Wallpaper, room, wall) else { return };
    let (go, open, click, press) = ring_moment(t, clicks);
    if open > 0.001 {
        clipped(canvas, glass, 10.0 * s, |c| {
            fill(c, glass, 0.0, with_alpha(th.bg, 0.5 * open));
            if let Some(img) = Photo::Ring.image() {
                let side = glass.h * 0.86 * (0.88 + 0.12 * open);
                let (x, y) = (glass.x + (glass.w - side) / 2.0, glass.y + (glass.h - side) / 2.0);
                let mut layer = tiny_skia::Pixmap::new(c.width(), c.height());
                if let Some(layer) = layer.as_mut() {
                    ring.draw(&mut layer.as_mut(), &img, x.round() as i32, y.round() as i32, side.round() as u32, side.round() as u32);
                    let lp = tiny_skia::PixmapPaint { opacity: open, ..tiny_skia::PixmapPaint::default() };
                    c.draw_pixmap(0, 0, layer.as_ref(), &lp, Transform::identity(), None);
                }
            }
        });
    }
    let unit = (glass.h / 220.0).max(0.6 * s);
    let home = (glass.x + glass.w * 0.18, glass.y + glass.h * 0.78);
    let edge = (glass.x + glass.w * 0.72, glass.y + 1.0);
    let at = lerp(home, edge, go);
    clipped(canvas, glass, 10.0 * s, |c| ripple(c, th, at, click, unit));
    pointer(canvas, th, at, unit);
    let kw = key_h * 2.6;
    key(canvas, pen, Rect { x: all.x + (all.w - kw) / 2.0, y: all.y + all.h - key_h, w: kw, h: key_h }, "Super", press);
}

/// Where the bar picture's numbered marks sit, as shares of the screen it draws: the apps in the menu, its
/// sliders and switches, the time at the right end of the bar, and the menu button at the left end.
pub const BAR_APPS: (f32, f32) = (0.676, 0.44);
pub const BAR_SWITCHES: (f32, f32) = (0.29, 0.45);
pub const BAR_TIME: (f32, f32) = (BAR_CLOCK, 0.83);
pub const BAR_MENU_BUTTON: (f32, f32) = (BAR_MENU_X, 0.83);

/// The bar's top, the menu's left, right and top, the menu button's and the clock's places, as shares of the screen.
const BAR_TOP: f32 = 0.90;
const MENU: (f32, f32, f32) = (0.08, 0.85, 0.30);
const BAR_MENU_X: f32 = 0.04;
const BAR_CLOCK: f32 = 0.90;

/// A rectangle of the screen `glass`, from shares of its width and height.
fn part(glass: Rect, (x0, y0): (f32, f32), (x1, y1): (f32, f32)) -> Rect {
    Rect { x: glass.x + glass.w * x0, y: glass.y + glass.h * y0, w: glass.w * (x1 - x0), h: glass.h * (y1 - y0) }
}

/// An icon centred on `at`, `side` pixels across.
fn sign(canvas: &mut PixmapMut, pen: &Pen, icon: &str, at: (f32, f32), side: f32, ink: Colour) {
    let px = side.round().max(1.0);
    let _ = pen.icons.draw(canvas, icon, (at.0 - px / 2.0).round() as i32, (at.1 - px / 2.0).round() as i32, px as u32, 1, ink);
}

/// The open menu's left column: two sliders, then three switches.
fn bar_menu_controls(c: &mut PixmapMut, pen: &Pen, glass: Rect) {
    let (t, s) = (pen.theme, pen.scale);
    for (y, share) in [(0.40, 0.7), (0.50, 0.4)] {
        let track = part(glass, (0.11, y), (0.29, y));
        let track = Rect { y: track.y - 2.5 * s, h: 5.0 * s, ..track };
        fill(c, track, 2.5 * s, t.raised);
        fill(c, Rect { w: track.w * share, ..track }, 2.5 * s, t.accent);
        circle(c, (track.x + track.w * share, track.y + track.h / 2.0), 6.0 * s, t.fg);
    }
    let side = glass.h * 0.075;
    let switches = [("audio-input-microphone-symbolic", true), ("bluetooth-active-symbolic", false), ("network-wireless-symbolic", true)];
    for (i, (icon, on)) in switches.into_iter().enumerate() {
        let r = Rect { x: glass.x + glass.w * 0.11 + i as f32 * side * 1.3, y: glass.y + glass.h * 0.62, w: side, h: side };
        fill(c, r, 8.0 * s, if on { t.accent } else { t.raised });
        sign(c, pen, icon, (r.x + side / 2.0, r.y + side / 2.0), side * 0.6, if on { t.on_accent } else { t.fg });
    }
}

/// The open menu: its left column, a thin line, and the apps as a grid of tiles with names.
fn bar_menu(c: &mut PixmapMut, pen: &Pen, glass: Rect) {
    let (t, s) = (pen.theme, pen.scale);
    let menu = part(glass, (MENU.0, MENU.2), (MENU.1, BAR_TOP + 0.03));
    fill(c, menu, 14.0 * s, t.panel);
    bar_menu_controls(c, pen, glass);
    let line = part(glass, (0.32, 0.36), (0.32, 0.84));
    fill(c, Rect { w: s.max(1.0), ..line }, 0.0, t.raised);
    let grid = part(glass, (0.34, 0.36), (0.82, 0.84));
    let (cell_w, cell_h) = (grid.w / 5.0, grid.h / 3.0);
    let tile = cell_h.min(cell_w) * 0.5;
    for i in 0..15 {
        let (col, row) = ((i % 5) as f32, (i / 5) as f32);
        let (cx, cy) = (grid.x + cell_w * (col + 0.5), grid.y + cell_h * (row + 0.5));
        fill(c, Rect { x: cx - tile / 2.0, y: cy - tile * 0.7, w: tile, h: tile }, 8.0 * s, theme::pair()[i % 2]);
        fill(c, Rect { x: cx - tile * 0.4, y: cy + tile * 0.45, w: tile * 0.8, h: 3.0 * s }, 1.5 * s, t.muted);
    }
}

/// One button of the bar: its icon, on a backing when it is the one pressed.
fn bar_button(c: &mut PixmapMut, pen: &Pen, at: (f32, f32), side: f32, icon: &str, pressed: bool) {
    if pressed {
        fill(c, Rect { x: at.0 - side / 2.0, y: at.1 - side / 2.0, w: side, h: side }, 8.0 * pen.scale, pen.theme.raised);
    }
    sign(c, pen, icon, at, side * 0.62, pen.theme.fg);
}

/// The bar along the foot: the menu button, favourites, one window's button, the tools, the clock and power.
fn bar_strip(c: &mut PixmapMut, pen: &Pen, glass: Rect) {
    let (t, s) = (pen.theme, pen.scale);
    let strip = part(glass, (0.0, BAR_TOP), (1.0, 1.0));
    fill(c, strip, 0.0, t.panel);
    let menu = part(glass, (MENU.0, BAR_TOP), (MENU.1, BAR_TOP));
    fill(c, Rect { h: s.max(1.0), ..menu }, 0.0, t.raised);
    let (side, cy) = (strip.h * 0.72, strip.y + strip.h / 2.0);
    let x = |share: f32| glass.x + glass.w * share;
    bar_button(c, pen, (x(BAR_MENU_X), cy), side, "view-app-grid-symbolic", true);
    for k in 0..3 {
        let r = Rect { x: x(0.09) + k as f32 * side * 1.35 - side * 0.3, y: cy - side * 0.3, w: side * 0.6, h: side * 0.6 };
        fill(c, r, 6.0 * s, theme::pair()[k % 2]);
    }
    let window = Rect { x: x(0.30), y: cy - side / 2.0, w: glass.w * 0.28, h: side };
    fill(c, window, 8.0 * s, t.raised);
    fill(c, Rect { x: window.x + side * 0.4, y: cy - side * 0.2, w: side * 0.4, h: side * 0.4 }, 4.0 * s, theme::pair()[1]);
    fill(c, Rect { x: window.x + side * 1.0, y: cy - 1.5 * s, w: window.w * 0.4, h: 3.0 * s }, 1.5 * s, t.muted);
    let tools = ["preferences-system-symbolic", "system-software-install-symbolic", "power-profile-performance-symbolic", "preferences-system-notifications-symbolic"];
    for (i, icon) in tools.into_iter().enumerate() {
        bar_button(c, pen, (x(0.68 + 0.05 * i as f32), cy), side, icon, false);
    }
    let (w, bar) = (glass.w * 0.06, 3.0 * s);
    fill(c, Rect { x: x(BAR_CLOCK) - w / 2.0, y: cy - side * 0.2 - bar / 2.0, w, h: bar }, bar / 2.0, t.fg);
    fill(c, Rect { x: x(BAR_CLOCK) - w * 0.35, y: cy + side * 0.2 - bar / 2.0, w: w * 0.7, h: bar }, bar / 2.0, t.muted);
    bar_button(c, pen, (x(0.965), cy), side, "system-shutdown-symbolic", false);
}

/// The bar and its open menu on a screen, kept inside the screen's rounded corners.
fn bar_screen(canvas: &mut PixmapMut, pen: &Pen, glass: Rect) {
    clipped(canvas, glass, 10.0 * pen.scale, |c| {
        bar_menu(c, pen, glass);
        bar_strip(c, pen, glass);
    });
}

/// The first page with the bar: Trindle's wallpaper with the bar along its foot and its menu open, numbered
/// marks at the shares of the screen the bar's parts are drawn at.
pub fn bar_shot(canvas: &mut PixmapMut, pen: &Pen, marks: &[(f32, f32)], wall: &Drawn) {
    let Some(glass) = photo_in(canvas, pen, Photo::Wallpaper, whole(canvas), wall) else { return };
    bar_screen(canvas, pen, glass);
    for (i, (x, y)) in marks.iter().enumerate() {
        number(canvas, pen, i + 1, (glass.x + glass.w * x, glass.y + glass.h * y), MARK * pen.scale);
    }
}

/// The open-the-menu page: the screen as `bar_shot` draws it, the pointer on the menu button, and the Super
/// key under the screen. Still, as the menu is shown open.
pub fn open_bar(canvas: &mut PixmapMut, pen: &Pen, wall: &Drawn) {
    let (th, s) = (pen.theme, pen.scale);
    let all = whole(canvas);
    let key_h = (all.h * 0.13).clamp(28.0 * s, 52.0 * s);
    let room = Rect { h: all.h - key_h - 14.0 * s, ..all };
    let Some(glass) = photo_in(canvas, pen, Photo::Wallpaper, room, wall) else { return };
    bar_screen(canvas, pen, glass);
    let unit = (glass.h / 220.0).max(0.6 * s);
    pointer(canvas, th, (glass.x + glass.w * BAR_MENU_X, glass.y + glass.h * (BAR_TOP + 1.0) / 2.0), unit);
    let kw = key_h * 2.6;
    key(canvas, pen, Rect { x: all.x + (all.w - kw) / 2.0, y: all.y + all.h - key_h, w: kw, h: key_h }, "Super", 0.0);
}

/// The right end of the bar, close up: the tools, with Settings and Apps in the highlight, then the clock and power.
pub fn bar_end(canvas: &mut PixmapMut, pen: &Pen) {
    let (t, s) = (pen.theme, pen.scale);
    let all = whole(canvas);
    let h = (all.h * 0.6).min(all.w * 0.12);
    let strip = Rect { y: all.y + (all.h - h) / 2.0, h, ..all };
    fill(canvas, strip, 12.0 * s, t.bg);
    let (side, step, cy) = (h * 0.62, strip.w / 8.0, strip.y + h / 2.0);
    let tools = ["preferences-system-symbolic", "system-software-install-symbolic", "power-profile-performance-symbolic", "drive-harddisk-symbolic"];
    for (i, icon) in tools.into_iter().enumerate() {
        let at = (strip.x + step * (0.7 + i as f32), cy);
        let lit = i < 2;
        if lit {
            fill(canvas, Rect { x: at.0 - side / 2.0, y: at.1 - side / 2.0, w: side, h: side }, 8.0 * s, t.accent);
        }
        sign(canvas, pen, icon, at, side * 0.6, if lit { t.on_accent } else { t.fg });
    }
    let (w, bar) = (step * 1.1, 3.0 * s);
    let clock = strip.x + step * 5.2;
    fill(canvas, Rect { x: clock - w / 2.0, y: cy - side * 0.2 - bar / 2.0, w, h: bar }, bar / 2.0, t.fg);
    fill(canvas, Rect { x: clock - w * 0.35, y: cy + side * 0.2 - bar / 2.0, w: w * 0.7, h: bar }, bar / 2.0, t.muted);
    sign(canvas, pen, "system-shutdown-symbolic", (strip.x + step * 7.0, cy), side * 0.6, t.fg);
}

/// The letters of the typing example, and the one app of it that matches them: Apps is always installed.
const TYPED: (&str, &str) = ("ap", "Apps");

/// A square of the typing example: lit with the Apps icon and its name under it, or dimmed.
fn found(canvas: &mut PixmapMut, pen: &Pen, at: (f32, f32), side: f32, lit: bool) {
    let t = pen.theme;
    let r = Rect { x: at.0 - side / 2.0, y: at.1 - side / 2.0, w: side, h: side };
    let corner = theme::corner_px(theme::Part::Badge, side, pen.scale);
    if !lit {
        fill(canvas, r, corner, with_alpha(t.raised, 0.6));
        circle(canvas, at, side * 0.16, with_alpha(t.muted, 0.35));
        return;
    }
    fill(canvas, r, corner, t.accent);
    sign(canvas, pen, "system-software-install-symbolic", at, side * 0.68, t.on_accent);
    let size = (side * 0.46).max(10.0 * pen.scale);
    words(canvas, pen, TYPED.1, (at.0, r.y + side + size * 0.75), size, theme::sheet().heading.1, t.fg);
}

/// Typing with the ring open: the letters in its middle, the match lit and the other places dimmed.
pub fn typed_ring(canvas: &mut PixmapMut, pen: &Pen) {
    let (t, all) = (pen.theme, whole(canvas));
    let (cx, cy, d) = (all.w / 2.0, all.h / 2.0, all.w.min(all.h));
    fill(canvas, all, theme::corner_px(theme::Part::Badge, d, pen.scale), t.bg);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        found(canvas, pen, (cx + d * 0.37 * a.sin(), cy - d * 0.37 * a.cos()), d * if k == 0 { 0.22 } else { 0.18 }, k == 0);
    }
    words(canvas, pen, TYPED.0, (cx, cy + d * 0.07), d * 0.25, theme::sheet().page_title.1, t.fg);
}

/// Typing with the bar's menu open: the letters where its left column was, the match lit and the rest dimmed.
pub fn typed_menu(canvas: &mut PixmapMut, pen: &Pen) {
    let (t, all) = (pen.theme, whole(canvas));
    let d = all.w.min(all.h);
    fill(canvas, all, theme::corner_px(theme::Part::Badge, d, pen.scale), t.bg);
    words(canvas, pen, TYPED.0, (all.w * 0.19, all.h / 2.0), d * 0.25, theme::sheet().page_title.1, t.fg);
    fill(canvas, part(all, (0.37, 0.12), (0.38, 0.88)), 0.0, t.raised);
    for i in 0..4 {
        let at = (all.w * (0.56 + 0.27 * (i % 2) as f32), all.h * (0.26 + 0.48 * (i / 2) as f32));
        found(canvas, pen, at, d * 0.21, i == 0);
    }
}

/// A Good to know card's picture: a screenshot, or the bar's right end drawn.
pub fn know(canvas: &mut PixmapMut, pen: &Pen, pic: Pic, drawn: &Drawn) {
    match pic {
        Pic::Shot(photo) => shot(canvas, pen, photo, &[], drawn),
        Pic::BarEnd => bar_end(canvas, pen),
    }
}

/// One of the in-use marks: a half circle hung from `top`, its flat side
/// on the screen's top edge, in its kind's colour.
fn half_circle(canvas: &mut PixmapMut, (x, top): (f32, f32), r: f32, c: Colour) {
    let mut pb = PathBuilder::new();
    pb.move_to(x - r, top);
    let k = 0.552_284_8 * r;
    pb.cubic_to(x - r, top + k, x - k, top + r, x, top + r);
    pb.cubic_to(x + k, top + r, x + r, top + k, x + r, top);
    pb.close();
    if let Some(path) = pb.finish() {
        canvas.fill_path(&path, &paint(c), FillRule::Winding, Transform::identity(), None);
    }
}

pub fn kind_colour(kind: crate::common::in_use::Kind, light: bool) -> Colour {
    let (r, g, b) = kind.colour_in(light);
    Colour { r: r as f32, g: g as f32, b: b as f32, a: 1.0 }
}

/// A key's swatch: the kind's half circle, its flat side at the top.
pub fn swatch(canvas: &mut PixmapMut, pen: &Pen, kind: crate::common::in_use::Kind) {
    let (w, h) = (canvas.width() as f32, canvas.height() as f32);
    let r = (w / 2.0).min(h);
    half_circle(canvas, (w / 2.0, (h - r) / 2.0), r, kind_colour(kind, pen.theme.light));
}

/// The marks page: the top of a screen, close up, with Trindle's
/// wallpaper and a window under it, and three marks hung from the middle
/// of the top edge.
pub fn marks(canvas: &mut PixmapMut, pen: &Pen, wall: &Drawn) {
    use crate::common::in_use::Kind;
    let (t, s) = (pen.theme, pen.scale);
    let Some(glass) = photo_in(canvas, pen, Photo::Wallpaper, whole(canvas), wall) else { return };
    let shown = [Kind::Microphone, Kind::Camera, Kind::Screen];
    let r = glass.w * 0.045;
    clipped(canvas, glass, 10.0 * s, |c| {
        let win = Rect { x: glass.x + glass.w * 0.08, y: glass.y + glass.h * 0.3, w: glass.w * 0.84, h: glass.h };
        fill(c, win, 14.0 * s, t.panel);
        fill(c, Rect { h: glass.h * 0.12, ..win }, 14.0 * s, t.raised);
        let gap = r * 0.55;
        let span = shown.len() as f32 * 2.0 * r + (shown.len() - 1) as f32 * gap;
        for (i, kind) in shown.into_iter().enumerate() {
            let x = glass.x + (glass.w - span) / 2.0 + r + i as f32 * (2.0 * r + gap);
            half_circle(c, (x, glass.y), r, kind_colour(kind, t.light));
        }
        fill(c, Rect { h: 2.0 * s, ..glass }, 0.0, t.raised);
        let span_end = glass.x + (glass.w + span) / 2.0;
        number(c, pen, 1, (span_end + r * 1.4, glass.y + r * 0.9), MARK * s);
    });
}

/// The your-own-words page: a sheet with what Trindle says on the left and
/// your words on the right, its first row being changed.
pub fn sheet(canvas: &mut PixmapMut, pen: &Pen, rows: &[(&str, &str)]) {
    let (t, s) = (pen.theme, pen.scale);
    let all = whole(canvas);
    let pad = 16.0 * s;
    let head = 40.0 * s;
    let row_h = ((all.h - head - 2.0 * pad) / rows.len().max(1) as f32).min(64.0 * s);
    let table = Rect { x: all.x, y: all.y, w: all.w, h: head + row_h * rows.len() as f32 + 2.0 * pad };
    let table = Rect { y: all.y + (all.h - table.h) / 2.0, ..table };
    fill(canvas, table, 12.0 * s, t.bg);
    let mid = table.x + table.w / 2.0;
    let size = theme::sheet().text.0 * s;
    fitted(canvas, pen, t!("welcome-words-sheet-said"), (table.x + pad, table.y + pad + head / 2.0), (size, 600), table.w / 2.0 - 2.0 * pad, t.muted);
    fitted(canvas, pen, t!("welcome-words-sheet-yours"), (mid + pad, table.y + pad + head / 2.0), (size, 600), table.w / 2.0 - 2.0 * pad, t.muted);
    for (i, (said, yours)) in rows.iter().enumerate() {
        let y = table.y + pad + head + i as f32 * row_h;
        let band = Rect { x: table.x + pad / 2.0, y, w: table.w - pad, h: row_h - 6.0 * s };
        fill(canvas, band, 8.0 * s, if i % 2 == 0 { t.panel } else { t.bg });
        let cy = y + (row_h - 6.0 * s) / 2.0;
        fitted(canvas, pen, said, (table.x + pad, cy), (size, 400), table.w / 2.0 - 2.0 * pad, t.fg);
        let yours_box = Rect { x: mid + pad / 2.0, y: y + 6.0 * s, w: table.w / 2.0 - pad, h: row_h - 18.0 * s };
        if i == 0 {
            fill(canvas, yours_box, 6.0 * s, t.bg);
            if let Some(path) = rounded(yours_box, 6.0 * s) {
                canvas.stroke_path(&path, &paint(t.accent), &Stroke { width: 1.5 * s, ..Stroke::default() }, Transform::identity(), None);
            }
            let wide = pen.fonts.layout(yours, &Style::new(size), None).width;
            let caret = Rect { x: mid + pad + wide + 3.0 * s, y: cy - size * 0.6, w: 1.5 * s, h: size * 1.2 };
            fill(canvas, caret, 0.0, t.fg);
        }
        fitted(canvas, pen, yours, (mid + pad, cy), (size, 600), table.w / 2.0 - 2.0 * pad, t.fg);
    }
}

/// The administrator password window as Trindle draws it, over a dimmed
/// screen: its head, what is asked for, the password box with dots, and
/// Cancel and Allow.
pub fn admin(canvas: &mut PixmapMut, pen: &Pen, wall: &Drawn) {
    let (t, s) = (pen.theme, pen.scale);
    let Some(glass) = photo_in(canvas, pen, Photo::Wallpaper, whole(canvas), wall) else { return };
    clipped(canvas, glass, 10.0 * s, |c| fill(c, glass, 0.0, with_alpha(t.bg, 0.6)));
    let w = (glass.w * 0.62).clamp(220.0 * s, 420.0 * s);
    let pad = 18.0 * s;
    let inner = w - 2.0 * pad;
    let size = theme::sheet().text.0 * s;
    let msg_h = pen.fonts.layout(t!("welcome-admin-sample-message"), &Style::new(size * 1.05), Some(inner)).height;
    let note_h = pen.fonts.layout(t!("welcome-admin-sample-note"), &Style::new(size * 0.9), Some(inner)).height;
    let (badge, field, button) = (32.0 * s, 36.0 * s, 34.0 * s);
    let gap = 12.0 * s;
    let h = 2.0 * pad + badge + msg_h + note_h + field + button + 4.0 * gap;
    let card = Rect { x: glass.x + (glass.w - w) / 2.0, y: glass.y + (glass.h - h) / 2.0, w, h };
    fill(canvas, card, 14.0 * s, t.panel);
    let mut y = card.y + pad;
    let x = card.x + pad;
    fill(canvas, Rect { x, y, w: badge, h: badge }, 8.0 * s, t.bg);
    let icon = (badge * 0.55).round();
    let _ = pen.icons.draw(canvas, "dialog-password-symbolic", (x + (badge - icon) / 2.0).round() as i32, (y + (badge - icon) / 2.0).round() as i32, icon as u32, 1, t.fg);
    fitted(canvas, pen, t!("welcome-admin-sample-title"), (x + badge + 10.0 * s, y + badge / 2.0), (size * 1.05, 600), inner - badge - 10.0 * s, t.fg);
    y += badge + gap;
    y += written(canvas, pen, t!("welcome-admin-sample-message"), (x, y), (size * 1.05, 400), inner, t.fg) + gap;
    y += written(canvas, pen, t!("welcome-admin-sample-note"), (x, y), (size * 0.9, 400), inner, t.muted) + gap;
    let field_r = Rect { x, y, w: inner, h: field };
    fill(canvas, field_r, 8.0 * s, t.bg);
    if let Some(path) = rounded(field_r, 8.0 * s) {
        canvas.stroke_path(&path, &paint(t.accent), &Stroke { width: 1.5 * s, ..Stroke::default() }, Transform::identity(), None);
    }
    for i in 0..8 {
        circle(canvas, (x + 16.0 * s + i as f32 * 13.0 * s, y + field / 2.0), 3.5 * s, t.fg);
    }
    y += field + gap;
    let allow_w = (pen.fonts.layout(t!("welcome-admin-sample-allow"), &Style::new(size), None).width + 52.0 * s).min(inner * 0.6);
    let allow = Rect { x: card.x + w - pad - allow_w, y, w: allow_w, h: button };
    fill(canvas, allow, button / 2.0, t.accent);
    let tick = (button * 0.5).round();
    let _ = pen.icons.draw(canvas, "changes-allow-symbolic", (allow.x + 12.0 * s).round() as i32, (y + (button - tick) / 2.0).round() as i32, tick as u32, 1, t.on_accent);
    fitted(canvas, pen, t!("welcome-admin-sample-allow"), (allow.x + 16.0 * s + tick, y + button / 2.0), (size, 600), allow.w - tick - 22.0 * s, t.on_accent);
    let cancel = (allow.x - 8.0 * s - button / 2.0, y + button / 2.0);
    let square = Rect { x: cancel.0 - button / 2.0, y, w: button, h: button };
    fill(canvas, square, theme::corner_px(theme::Part::Badge, button, s), t.raised);
    let cross = (button * 0.5).round();
    let _ = pen.icons.draw(canvas, "window-close-symbolic", (cancel.0 - cross / 2.0).round() as i32, (cancel.1 - cross / 2.0).round() as i32, cross as u32, 1, t.fg);
}

/// An app's picture when it has no icon of its own: its first letter on a
/// colour picked from its name, so it is always the same one.
pub fn letter(canvas: &mut PixmapMut, pen: &Pen, name: &str) {
    let (w, h) = (canvas.width() as f32, canvas.height() as f32);
    let n = name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into()));
    let colour = theme::pair()[n as usize % 2];
    let side = w.min(h);
    let r = Rect { x: (w - side) / 2.0, y: (h - side) / 2.0, w: side, h: side };
    fill(canvas, r, side * 0.28, colour);
    let first: String = name.chars().next().map(String::from).unwrap_or_default();
    words(canvas, pen, &first, (w / 2.0, h / 2.0), side * 0.5, theme::sheet().page_title.1, theme::on_as_written(colour));
}

#[cfg(test)]
mod photo_tests {
    use super::*;

    #[test]
    fn every_screenshot_decodes_and_only_a_few_are_kept() {
        for p in [Photo::Ring, Photo::Wallpaper, Photo::Folders, Photo::Apps, Photo::Plugins, Photo::Snapshots, Photo::Report,
                  Photo::Firewall, Photo::KnowBoxes, Photo::KnowUpdates, Photo::KnowRing, Photo::KnowHelp] {
            let img = p.image().unwrap_or_else(|| panic!("{p:?} decodes"));
            assert!(img.width() >= 250 && img.height() >= 230, "{p:?} is large enough to read");
            assert!(!p.words().is_empty());
        }
        assert!(DECODED.with_borrow(|k| k.len()) <= KEPT);
    }
}
