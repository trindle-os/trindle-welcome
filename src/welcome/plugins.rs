//! The plugins the catalogue offers, as Trindle itself reads them. The signed index and its checks stay in `trindle-plugin`, so the Welcome never holds that code.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// One plugin on offer: its name, one line about it, and its picture if it has been fetched.
#[derive(Clone, Debug)]
pub struct Offer {
    pub name: String,
    pub summary: String,
    pub icon: Option<PathBuf>,
}

/// What `trindle-plugin offers` prints, a plugin a line: name, summary and picture, parted by tabs.
fn read(text: &str) -> Vec<Offer> {
    text.lines().filter_map(|line| {
        let mut parts = line.split('\t');
        let name = parts.next().filter(|n| !n.is_empty())?;
        let summary = parts.next().unwrap_or("");
        let icon = parts.next().filter(|p| !p.is_empty()).map(PathBuf::from).filter(|p| p.is_file());
        Some(Offer { name: name.into(), summary: summary.into(), icon })
    }).collect()
}

/// What is on offer; nothing when it cannot be read. This waits on the network, so it is run off the window's thread.
pub fn gather() -> Vec<Offer> {
    let Some(program) = crate::common::run::find("trindle-plugin") else { return Vec::new() };
    let out = Command::new(program).arg("offers").stdin(Stdio::null()).stderr(Stdio::null()).output();
    out.ok().filter(|o| o.status.success()).map(|o| read(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_line_a_plugin_and_skips_a_nameless_one() {
        let offers = super::read("One\tDoes a thing.\t\n\tno name\t\nTwo\t\t/nowhere/icon.png\n");
        assert_eq!(offers.len(), 2);
        assert_eq!((offers[0].name.as_str(), offers[0].summary.as_str()), ("One", "Does a thing."));
        assert!(offers[1].icon.is_none(), "a picture that is not there is left out");
    }
}
