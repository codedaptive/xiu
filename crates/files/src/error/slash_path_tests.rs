// codechi:test zut
//! slash_path: names joined with "/" on every platform, "." for nothing, climbing and absolute paths as given.

use super::slash_path;
use std::path::{Path, PathBuf};

/// Built with the platform's own separator, so on Windows the input carries backslashes.
fn joined(parts: &[&str]) -> PathBuf {
    parts.iter().collect()
}

#[test]
fn slash_path_cases() {
    let cases = [
        ("file in a folder", joined(&["sub", "n.txt"]), "sub/n.txt"),
        ("batch record", joined(&[".xiu", "batches", "1111.json"]), ".xiu/batches/1111.json"),
        ("empty", PathBuf::new(), "."),
        ("current folder", joined(&["."]), "."),
        ("current folder inside", joined(&["a", ".", "b"]), "a/b"),
        ("climbing", PathBuf::from("../x"), "../x"),
        ("absolute", Path::new("/etc/x").to_path_buf(), "/etc/x"),
    ];
    for (name, input, expected) in cases {
        assert_eq!(slash_path(&input), expected, "{name}");
    }
}
