// The visibility of a new mod line, from where the references are.

use super::ReferenceSite;

/// The visibility prefix of the new `mod` line in `parent`, the least the `references` need: `"pub "` when any
/// reference's crate differs from `crate_name` (the new file's crate), else `"pub(crate) "` when any is in a file
/// other than `parent`, else `""` (every reference is in the parent file, or there is none).
pub(crate) fn mod_visibility(parent: &str, crate_name: Option<&str>, references: &[ReferenceSite]) -> &'static str {
    if references.iter().any(|site| site.crate_name.as_deref() != crate_name) {
        return "pub ";
    }
    if references.iter().any(|site| site.file != parent) {
        return "pub(crate) ";
    }
    ""
}
