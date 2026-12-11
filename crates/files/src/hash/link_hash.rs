//! link_hash: the hash of a symlink's own target text, as readlink gives it, so a link is matched without reading
//! through it.

use super::hash_bytes;
use std::path::Path;

pub(crate) fn link_hash(text: &Path) -> String {
    hash_bytes(text.as_os_str().as_encoded_bytes())
}
