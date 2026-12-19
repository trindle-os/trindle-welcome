//! The version in the window's corner has clear space round it.

use crate::toolkit::corner::{with_version, KEY};
use crate::toolkit::host::host;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;

use super::*;

/// The least clear space between the version and any control, in points: the gap between the page's parts.
const CLEAR: f64 = view::PART_GAP as f64;

/// The scales the window is checked at.
const SCALES: [f32; 4] = [1.0, 1.5, 1.75, 2.0];

/// What the screen reader calls the parts that can be pressed, chosen or typed in.
const CONTROLS: [&str; 6] = ["Button", "Switch", "RadioButton", "CheckBox", "TextInput", "PasswordInput"];

/// Each control nearer than `CLEAR` to the version, with the window `size` points and drawn at `scale`.
fn too_near(view: Node<Msg>, size: (f32, f32), scale: f32) -> Vec<String> {
    let room = ((size.0 * scale).round() as u32, (size.1 * scale).round() as u32);
    let mut ui = Ui::new(with_version(view, &host().version().expect("a version")), Theme::chosen());
    let corner = ui.places_at_scale(room, scale).into_iter().find(|(id, _)| id.ends_with(KEY)).expect("the version").1;
    let by = CLEAR * f64::from(scale);
    let (left, top) = (f64::from(corner.x) - by, f64::from(corner.y) - by);
    ui.access("").nodes.iter().filter(|(_, n)| CONTROLS.contains(&format!("{:?}", n.role()).as_str()))
        .filter_map(|(_, n)| n.bounds().filter(|b| b.x1 > left + 0.5 && b.y1 > top + 0.5).map(|b| format!("{:?} {b:?}", n.label().unwrap_or_default())))
        .collect()
}

#[test]
fn the_version_has_clear_space_round_it_on_every_page() {
    let look = theme::welcome();
    let mut near = Vec::new();
    for size in [(look.least_width, look.least_height), (look.width, look.height)] {
        for scale in SCALES {
            for bar in [false, true] {
                let mut w = Welcome::new(None, false);
                (w.moving, w.bar) = (false, bar);
                w.resized(size.0, size.1);
                for n in 0..PAGES.len() {
                    w.go_to(n);
                    near.extend(too_near(w.view(), size, scale).into_iter().map(|c| format!("{:?} at {size:?} by {scale}: {c}", w.here())));
                }
                (w.ended, w.connect) = (true, false);
                near.extend(too_near(w.view(), size, scale).into_iter().map(|c| format!("offline at {size:?} by {scale}: {c}")));
                w.connect = true;
                near.extend(too_near(w.view(), size, scale).into_iter().map(|c| format!("connect at {size:?} by {scale}: {c}")));
            }
        }
    }
    assert!(near.is_empty(), "nearer than {CLEAR} points to the version:\n{}", near.join("\n"));
}

/// The gap from the lowest button to the version is the page's gap, evenly, at every scale and window size.
#[test]
fn the_next_button_is_one_page_gap_above_the_version() {
    let look = theme::welcome();
    for size in [(look.least_width, look.least_height), (look.width, look.height)] {
        for scale in SCALES {
            let mut w = Welcome::new(None, false);
            w.moving = false;
            w.resized(size.0, size.1);
            let room = ((size.0 * scale).round() as u32, (size.1 * scale).round() as u32);
            let mut ui = Ui::new(with_version(w.view(), &host().version().expect("a version")), Theme::chosen());
            let top = ui.places_at_scale(room, scale).into_iter().find(|(id, _)| id.ends_with(KEY)).expect("the version").1.y;
            let low = ui.access("").nodes.iter().filter(|(_, n)| format!("{:?}", n.role()) == "Button")
                .filter_map(|(_, n)| n.bounds()).map(|b| b.y1).fold(0.0, f64::max);
            let gap = (f64::from(top) - low) / f64::from(scale);
            assert!((CLEAR - 0.5..=CLEAR + 2.0).contains(&gap), "{gap} points between Next and the version at {size:?} by {scale}, wanted {CLEAR}");
        }
    }
}

/// Pictures of the foot with the version, into the folder WELCOME_SHOTS names, for each scale and the smallest window:
/// `WELCOME_SHOTS=dir cargo test -- --ignored pictures_of_the_foot`.
#[test]
#[ignore]
fn pictures_of_the_foot() {
    let Some(dir) = std::env::var_os("WELCOME_SHOTS").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&dir);
    let look = theme::welcome();
    for (name, size) in [("least", (look.least_width, look.least_height)), ("house", (look.width, look.height))] {
        for scale in SCALES {
            let mut w = Welcome::new(None, false);
            w.moving = false;
            w.resized(size.0, size.1);
            let mut ui = Ui::new(with_version(w.view(), &host().version().expect("a version")), Theme::chosen());
            let (pw, ph) = ((size.0 * scale).round() as u32, (size.1 * scale).round() as u32);
            let mut px = tiny_skia::Pixmap::new(pw, ph).expect("pixmap");
            ui.paint(&mut px.as_mut(), scale);
            px.save_png(dir.join(format!("foot-{name}-{scale}.png"))).expect("saved");
        }
    }
}
