//! Test only: reads a Help page from the trindle-help version Cargo.toml names, for the checks that tie the Welcome's words to Help.

use std::path::Path;
use trindle_help::CONTENT;

/// A page's file, by its id.
pub fn page(id: &str) -> String {
    let path = Path::new(CONTENT).join(format!("{id}.md"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Help has no page {id}: {e}"))
}
