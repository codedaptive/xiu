//! hash_bytes: the SHA-256 of a byte slice as 64 lowercase hex characters.

use sha2::{Digest, Sha256};
use std::fmt::Write;

pub fn hash_bytes(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        // Writing into a String cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
