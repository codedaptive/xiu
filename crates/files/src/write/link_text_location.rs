//! link_text_location: the outside-the-root judgement of a link that does not resolve, by where its text leads.
//!
//! It reads the disk, so it has no sibling unit test (rule 11): the target refusal rows and the resolve_path tests in
//! src/integration answer for it through locate and resolve_target.

use super::outside_root::outside_root;
use crate::FilesError;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Judges `link`, a link that does not resolve, by its text read beside it and not followed: outside_root on `path`
/// when the text leads out of the canonical root, else Ok, leaving the reason to the caller. A Disk error on `path`
/// when the text cannot be read.
pub(crate) fn link_text_location(
    root: &Path,
    canonical_root: &Path,
    path: &Path,
    link: &Path,
) -> Result<(), FilesError> {
    let text =
        fs::read_link(link).map_err(|source| FilesError::Disk { path: path.to_path_buf(), action: "resolve", source })?;
    // Joining keeps absolute text as it is and puts relative text where the OS reads it.
    if !leads_to(&link.parent().unwrap_or(link).join(text)).starts_with(canonical_root) {
        return Err(outside_root(root, canonical_root, path));
    }
    Ok(())
}

/// Where `text` leads without following it: its longest ancestor that canonicalises, then the rest applied by name
/// ("." skipped, ".." dropping the last part).
fn leads_to(text: &Path) -> PathBuf {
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
