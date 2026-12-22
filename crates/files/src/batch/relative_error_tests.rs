// codechi:test zut
//! relative_error: paths under the root lose the root prefix and take "/" separators, the root becomes ".", other
//! relative paths take "/" unless they climb or name no file; absolute paths outside the root and the other fields
//! are kept.

use super::relative_error;
use crate::FilesError;
use std::path::{Path, PathBuf};

/// Variant name, path, and the other fields as text, since FilesError is not PartialEq.
fn project(error: &FilesError) -> (&'static str, String, String) {
    match error {
        FilesError::Disk { path, action, source } => ("Disk", show(path), format!("{action}; {source}")),
        FilesError::Exists { path, folder } => ("Exists", show(path), if *folder { "folder" } else { "" }.to_string()),
        FilesError::Missing { path } => ("Missing", show(path), String::new()),
        FilesError::Stale { path, expected, found } => ("Stale", show(path), format!("{expected:?} {found:?}")),
        FilesError::Refused { path, reason } => ("Refused", show(path), reason.clone()),
    }
}

fn show(path: &Path) -> String {
    path.display().to_string()
}

fn disk(path: &str) -> FilesError {
    FilesError::Disk { path: PathBuf::from(path), action: "write", source: std::io::Error::other("disk full") }
}

fn refused(path: &str) -> FilesError {
    FilesError::Refused { path: PathBuf::from(path), reason: "blocked".to_string() }
}

#[test]
fn relative_error_cases() {
    let cases = [
        ("disk under root", disk("/r/a/b.txt"), ("Disk", "a/b.txt", "write; disk full")),
        ("root itself", disk("/r"), ("Disk", ".", "write; disk full")),
        ("exists", FilesError::Exists { path: PathBuf::from("/r/x"), folder: false }, ("Exists", "x", "")),
        ("exists folder", FilesError::Exists { path: PathBuf::from("/r/x"), folder: true }, ("Exists", "x", "folder")),
        ("missing", FilesError::Missing { path: PathBuf::from("/r/x") }, ("Missing", "x", "")),
        (
            "stale",
            FilesError::Stale {
                path: PathBuf::from("/r/x"),
                expected: Some("aa".to_string()),
                found: Some("bb".to_string()),
            },
            ("Stale", "x", "Some(\"aa\") Some(\"bb\")"),
        ),
        ("record", refused("/r/.xiu/batches/i.json"), ("Refused", ".xiu/batches/i.json", "blocked")),
        ("already relative", refused("a.txt"), ("Refused", "a.txt", "blocked")),
        (
            "built from components under root",
            FilesError::Missing { path: ["/r", "sub", "n.txt"].iter().collect() },
            ("Missing", "sub/n.txt", ""),
        ),
        (
            "relative built from components",
            FilesError::Missing { path: ["sub", "n.txt"].iter().collect() },
            ("Missing", "sub/n.txt", ""),
        ),
        ("relative with a current folder", refused("a/./b"), ("Refused", "a/b", "blocked")),
        ("relative that climbs", refused("../x"), ("Refused", "../x", "blocked")),
        ("names no file, empty", refused(""), ("Refused", "", "blocked")),
        ("names no file, dot", refused("."), ("Refused", ".", "blocked")),
        ("outside root", refused("/etc/x"), ("Refused", "/etc/x", "blocked")),
        ("prefix by string only", refused("/rr/x"), ("Refused", "/rr/x", "blocked")),
    ];
    for (name, error, (variant, path, rest)) in cases {
        let got = project(&relative_error(Path::new("/r"), error));
        assert_eq!(got, (variant, path.to_string(), rest.to_string()), "{name}");
    }
}
