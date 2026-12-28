//! The window's foot: no version in its corner, and the page's own room beneath the buttons.

use crate::toolkit::corner::KEY;
use crate::toolkit::host::host;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;

use super::*;

#[test]
fn no_page_has_a_version_and_the_foot_stands_one_page_padding_above_the_window() {
    assert_eq!(host().version(), None);
    let look = theme::welcome();
    let padding = f64::from(theme::sheet().page_padding);
    for size in [(look.least_width, look.least_height), (look.width, look.height)] {
        for scale in [1.0, 1.5, 1.75, 2.0] {
            let mut w = Welcome::new(None, false);
            w.moving = false;
            w.resized(size.0, size.1);
            let room = ((size.0 * scale).round() as u32, (size.1 * scale).round() as u32);
            for n in 0..PAGES.len() {
                w.go_to(n);
                let mut ui = Ui::new(w.view(), Theme::chosen());
                assert!(ui.places_at_scale(room, scale).iter().all(|(id, _)| !id.ends_with(KEY)), "a version on {:?}", w.here());
                let low = ui.access("").nodes.iter().filter(|(_, n)| format!("{:?}", n.role()) == "Button")
                    .filter_map(|(_, n)| n.bounds()).map(|b| b.y1).fold(0.0, f64::max);
                let under = (f64::from(room.1) - low) / f64::from(scale);
                assert!((under - padding).abs() <= 1.5, "{under} points under the foot of {:?} at {size:?} by {scale}, wanted {padding}", w.here());
            }
        }
    }
}
