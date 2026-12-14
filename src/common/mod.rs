//! What the Welcome takes from the toolkit's shared parts, and the few pieces of Trindle's own it keeps a copy of.

pub use crate::toolkit::common::file_work::gentle;
pub use crate::toolkit::common::{files, sheet};

pub mod in_use;
pub mod reports;
pub mod run;
pub mod ui;
#[cfg(test)]
pub mod test_home;

/// The setting that says whether the desktop has the ring or the bottom bar, and the value that means the bar.
pub const STYLE: &str = "ring_style";
pub const BAR: &str = "bar";
pub const RING: &str = "ring";

pub const DRAWING: &str = "TRINDLE_DRAWING";

/// Whether things fade, ease and glide. Not when the person chose light drawing at the login screen.
pub fn moving() -> bool {
    std::env::var(DRAWING).ok().as_deref() != Some("light")
}

/// Sets one of Trindle's settings in the file it keeps them in.
pub fn set_setting(key: &str, value: &str) -> std::io::Result<()> {
    files::update_env(&files::trindle_conf(), &[(key, Some(value))])
}


/// Whether the computer has a way out to the internet.
pub fn online() -> bool {
    let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();
    way_out(&read("/proc/net/route"), &read("/proc/net/ipv6_route"))
}

/// Whether the kernel's routes, as it lists them for the old addresses and
/// for the new, have one that leads everywhere. A network that gives only
/// the new kind of address (IPv6) is a way out too. The kernel always
/// lists a route to everywhere on `lo` for the new kind, which leads
/// nowhere, so that one does not count.
fn way_out(v4: &str, v6: &str) -> bool {
    let old = v4.lines().skip(1).any(|l| l.split_whitespace().nth(1) == Some("00000000"));
    old || v6.lines().any(|l| {
        let cols: Vec<&str> = l.split_whitespace().collect();
        cols.len() >= 10 && cols[0].bytes().all(|b| b == b'0') && cols[1] == "00" && cols[9] != "lo"
    })
}

#[cfg(test)]
mod online_tests {
    use super::way_out;

    const HEAD: &str = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n";
    const LO6: &str = "00000000000000000000000000000000 00 00000000000000000000000000000000 00 00000000000000000000000000000000 ffffffff 00000001 00000000 00200200       lo\n";

    #[test]
    fn a_route_to_everywhere_of_either_kind_is_a_way_out() {
        let v4 = format!("{HEAD}wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\nwlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n");
        assert!(way_out(&v4, LO6));
        let local = format!("{HEAD}wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n");
        assert!(!way_out(&local, LO6), "a network with no way beyond itself");
        assert!(!way_out(HEAD, LO6), "the kernel's own route on lo leads nowhere");
        assert!(!way_out("", ""));
        let v6 = format!("{LO6}00000000000000000000000000000000 00 00000000000000000000000000000000 00 fe800000000000000000000000000001 00000064 00000002 00000000 00450003    wlan0\n");
        assert!(way_out(HEAD, &v6), "a network that gives only the new kind of address");
    }
}

#[cfg(test)]
pub use crate::toolkit::common::style;
#[cfg(test)]
pub mod help_pages;
