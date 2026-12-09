//! The things that can be watching or listening, as the dots in the Welcome show them. A copy of Trindle's `common/in_use.rs` kept to the kinds and their looks.

use crate::toolkit::t;

/// A colour, each part out of one.
pub type Rgb = (f64, f64, f64);

/// The sheet's name for each kind of thing in use.
const MICROPHONE_NAME: &str = "trindle-busy";
const CAMERA_NAME: &str = "trindle-good";
const SCREEN_NAME: &str = "trindle-calm";
const INPUT_NAME: &str = "trindle-use-input";
const FILES_NAME: &str = "trindle-use-files";
const NETWORK_NAME: &str = "trindle-use-network";
const USB_NAME: &str = "trindle-use-usb";

fn named_in(name: &str, light: bool) -> Rgb {
    let [r, g, b, _] = super::sheet::layers().colour(name, light).unwrap_or([0.5, 0.5, 0.5, 1.0]);
    (r as f64, g as f64, b as f64)
}

/// The things that can be watching or listening, and the mouse and keyboard
/// being in another program's hands (a plugin that was allowed "capture",
/// while the pointer is on another computer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Microphone,
    Camera,
    Screen,
    Input,
    /// A plugin allowed "copied" reading the files the person just copied.
    /// Trindle's own, kept apart from the compositor's file: it has no dot.
    Files,
    /// A plugin allowed "home-network" while its box runs: it can reach the
    /// devices of the home network (store/home_net.rs). Kept in a file of
    /// its box's own, as `Files` is.
    HomeNetwork,
    /// A plugin allowed "usb-devices" while its box runs (store/usb_devices.rs).
    Usb,
}

impl Kind {
    /// In the order the dots sit, from the corner inwards.
    pub const ALL: [Kind; 7] = [Kind::Microphone, Kind::Camera, Kind::Screen, Kind::Input, Kind::Files, Kind::HomeNetwork, Kind::Usb];


    /// The sheet's name for its colour.
    pub fn colour_name(self) -> &'static str {
        match self {
            Kind::Microphone => MICROPHONE_NAME,
            Kind::Camera => CAMERA_NAME,
            Kind::Screen => SCREEN_NAME,
            Kind::Input => INPUT_NAME,
            Kind::Files => FILES_NAME,
            Kind::HomeNetwork => NETWORK_NAME,
            Kind::Usb => USB_NAME,
        }
    }

    /// Its colour in the dark look or the light one.
    pub fn colour_in(self, light: bool) -> Rgb {
        named_in(self.colour_name(), light)
    }

    /// What a screen reader says for the dot or the row's icon.
    pub fn spoken(self, who: &[&str]) -> String {
        let names = who.join(", ");
        match (self, who.is_empty()) {
            (Kind::Microphone, true) => t!("welcome-common-in-use-microphone").into(),
            (Kind::Microphone, false) => t!("welcome-common-in-use-microphone-by", who = &names),
            (Kind::Camera, true) => t!("welcome-common-in-use-camera").into(),
            (Kind::Camera, false) => t!("welcome-common-in-use-camera-by", who = &names),
            (Kind::Screen, true) => t!("welcome-common-in-use-screen").into(),
            (Kind::Screen, false) => t!("welcome-common-in-use-screen-by", who = &names),
            (Kind::Input, true) => t!("welcome-common-in-use-input").into(),
            (Kind::Input, false) => t!("welcome-common-in-use-input-by", who = &names),
            (Kind::Files, true) => t!("welcome-common-in-use-files").into(),
            (Kind::Files, false) => t!("welcome-common-in-use-files-by", who = &names),
            (Kind::HomeNetwork, true) => t!("welcome-common-in-use-home-network").into(),
            (Kind::HomeNetwork, false) => t!("welcome-common-in-use-home-network-by", who = &names),
            (Kind::Usb, true) => t!("welcome-common-in-use-usb").into(),
            (Kind::Usb, false) => t!("welcome-common-in-use-usb-by", who = &names),
        }
    }
}

