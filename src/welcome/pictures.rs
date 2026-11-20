//! The Welcome's pictures: real screenshots of Trindle with numbered marks
//! that match the points beside them, the ring opening on a screen, the
//! administrator password window, the in-use marks at the top of the
//! screen and a sheet of your own words. A picture that teaches a movement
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

fn written(canvas: &mut PixmapMut, pen: &Pen, text: &str, at: (f32, f32), font: (f32, u16), wide: f32, ink: Colour) -> f32 {
    let (size, weight) = font;
    let style = Style { weight, ..Style::new(size) };
    let layout = pen.fonts.layout(text, &style, Some(wide.max(1.0)));
    pen.fonts.draw(canvas, &layout, at.0.round(), at.1.round(), ink);
    layout.height
}

fn fitted(canvas: &mut PixmapMut, pen: &Pen, text: &str, at: (f32, f32), font: (f32, u16), room: f32, ink: Colour) {
    let (size, weight) = font;
    let wide = pen.fonts.layout(text, &Style { weight, ..Style::new(size) }, None).width;
    let size = if wide > room { (size * room / wide).max(8.0 * pen.scale) } else { size };
    let style = Style { weight, ..Style::new(size) };
    let layout = pen.fonts.layout(text, &style, None);
    pen.fonts.draw(canvas, &layout, at.0.round(), (at.1 - layout.height / 2.0).round(), ink);
}

fn between(t: f32, from: f32, to: f32, ease: Ease) -> f32 {
    if to <= from {
        return if t >= to { 1.0 } else { 0.0 };
    }
    ease.at((t - from) / (to - from))
}

fn opened(t: f32, open: (f32, f32), close: (f32, f32)) -> f32 {
    between(t, open.0, open.1, Ease::Out) * (1.0 - between(t, close.0, close.1, Ease::Cubic))
}

fn lerp(a: (f32, f32), b: (f32, f32), k: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}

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

pub fn number(canvas: &mut PixmapMut, pen: &Pen, n: usize, at: (f32, f32), r: f32) {
    let (t, s) = (pen.theme, pen.scale);
    let edge = 2.0 * s;
    let outer = Rect { x: at.0 - r - edge, y: at.1 - r - edge, w: 2.0 * (r + edge), h: 2.0 * (r + edge) };
    fill(canvas, outer, theme::corner_px(theme::Part::Badge, outer.w, s), t.bg);
    let inner = Rect { x: at.0 - r, y: at.1 - r, w: 2.0 * r, h: 2.0 * r };
    fill(canvas, inner, theme::corner_px(theme::Part::Badge, inner.w, s), t.accent);
    numeral(canvas, pen, n, at, r * 1.1, t.on_accent);
}

pub fn numeral(canvas: &mut PixmapMut, pen: &Pen, n: usize, at: (f32, f32), size: f32, ink: Colour) {
    words(canvas, pen, &n.to_string(), at, size, theme::sheet().heading.1, ink);
}

pub const MARK: f32 = 13.0;

pub fn shot(canvas: &mut PixmapMut, pen: &Pen, photo: Photo, marks: &[(f32, f32)], drawn: &Drawn) {
    let Some(at) = photo_in(canvas, pen, photo, whole(canvas), drawn) else { return };
    for (i, (x, y)) in marks.iter().enumerate() {
        number(canvas, pen, i + 1, (at.x + at.w * x, at.y + at.h * y), MARK * pen.scale);
    }
}

pub fn level(canvas: &mut PixmapMut, pen: &Pen, icon: &str) {
    let (t, r) = (pen.theme, whole(canvas));
    fill(canvas, r, theme::corner_px(theme::Part::Badge, r.w.min(r.h), pen.scale), t.bg);
    let whole_scale = pen.scale.ceil().max(1.0);
    let side = (r.w.min(r.h) * LEVEL_SIGN / whole_scale).floor().max(1.0);
    let px = side * whole_scale;
    let _ = pen.icons.draw(canvas, icon, ((r.w - px) / 2.0).round() as i32, ((r.h - px) / 2.0).round() as i32,
                           side as u32, whole_scale as u32, t.accent);
}

const LEVEL_SIGN: f32 = 0.6;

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

fn ripple(canvas: &mut PixmapMut, t: &Theme, at: (f32, f32), k: f32, unit: f32) {
    if k <= 0.0 || k >= 1.0 {
        return;
    }
    circle(canvas, at, unit * (4.0 + 18.0 * k), with_alpha(t.accent, 0.7 * (1.0 - k)));
}

fn key(canvas: &mut PixmapMut, pen: &Pen, r: Rect, label: &str, down: f32) {
    let (t, s) = (pen.theme, pen.scale);
    fill(canvas, r, 8.0 * s, theme::mix(t.raised, t.accent, down));
    let ink = theme::mix(t.fg, t.on_accent, down);
    words(canvas, pen, label, (r.x + r.w / 2.0, r.y + r.h / 2.0), (r.h * 0.36).min(18.0 * s), theme::sheet().heading.1, ink);
}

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

pub fn swatch(canvas: &mut PixmapMut, pen: &Pen, kind: crate::common::in_use::Kind) {
    let (w, h) = (canvas.width() as f32, canvas.height() as f32);
    let r = (w / 2.0).min(h);
    half_circle(canvas, (w / 2.0, (h - r) / 2.0), r, kind_colour(kind, pen.theme.light));
}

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
