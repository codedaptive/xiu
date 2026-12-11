//! link_hash: the hash of "link:" and a symlink's own target text, as readlink gives it, so a link is matched without
//! reading through it.

use super::hash_bytes;
use std::path::Path;

/// The hash a caller passes as old_hash to delete or move a symlink, given its target text as read_link gives it.
/// The "link:" prefix keeps it apart from the hash of a file holding the same text.
pub fn link_hash(text: &Path) -> String {
    hash_bytes(&[b"link:".as_slice(), text.as_os_str().as_encoded_bytes()].concat())
}
