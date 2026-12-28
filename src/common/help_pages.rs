//! Test only.

use std::path::Path;
use trindle_help::CONTENT;

pub fn page(id: &str) -> String {
    let path = Path::new(CONTENT).join(format!("{id}.md"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Help has no page {id}: {e}"))
}
