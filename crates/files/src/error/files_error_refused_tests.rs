// codechi:test zut

use super::{FilesError, RefusedWhy};
use std::path::Path;

#[test]
fn files_error_refused() {
    let cases = [
        ("str", FilesError::refused(Path::new("in/x"), "is a folder"), "in/x", "is a folder", "in/x: is a folder"),
        (
            "string",
            FilesError::refused(Path::new("a/b.rs"), format!("outside the zone walls: {}", "a")),
            "a/b.rs",
            "outside the zone walls: a",
            "a/b.rs: outside the zone walls: a",
        ),
        (
            "default",
            FilesError::refused(Path::new("x"), "is a dangling symlink"),
            "x",
            "is a dangling symlink",
            "x: is a dangling symlink",
        ),
    ];
    for (name, error, expected_path, expected_reason, message) in cases {
        assert_eq!(error.to_string(), message, "{name}");
        assert!(
            matches!(&error, FilesError::Refused { path, reason, why: RefusedWhy::Other }
                if path == Path::new(expected_path) && reason == expected_reason),
            "{name}: {error:?}"
        );
    }
}
