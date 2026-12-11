//! link_text_location: where a dangling link's text leads, worked out without following the link.
//!
//! It reads the disk, so it has no sibling unit test (rule 11): the target refusal rows and the resolve_path tests in
//! src/integration answer for it through locate and resolve_target.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Where a dangling link's text leads without following it: its longest existing ancestor canonicalised, then the
/// rest applied by name ("." skipped, ".." dropping the last part). `text` is the link's text already joined to the
/// folder holding the link, so absolute text stays as it is and relative text sits where the OS reads it.
pub(crate) fn link_text_location(text: &Path) -> PathBuf {
    let (mut location, rest) = text
        .ancestors()
        .find_map(|ancestor| fs::canonicalize(ancestor).ok().map(|canonical| (canonical, ancestor)))
        .map_or((PathBuf::new(), text), |(canonical, ancestor)| {
            (canonical, text.strip_prefix(ancestor).unwrap_or(Path::new("")))
        });
    for component in rest.components() {
        match component {
            Component::Normal(part) => location.push(part),
            Component::ParentDir => {
                location.pop();
            }
            _ => {}
        }
    }
    location
}
