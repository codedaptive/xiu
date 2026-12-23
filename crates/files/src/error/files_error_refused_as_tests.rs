// codechi:test zut
use super::{FilesError, RefusedWhy};
use std::path::Path;

#[test]
fn files_error_refused_as() {
    for (name, message, cause) in [
        ("a/link", "dangling", RefusedWhy::Link),
        ("b/record", "invalid", RefusedWhy::Record),
    ] {
        let error = FilesError::refused_as(Path::new(name), message, cause);
        let FilesError::Refused { path, reason, why } = error else { panic!("{name}: {error:?}") };
        assert_eq!(path, Path::new(name), "{name}");
        assert_eq!(reason, message, "{name}");
        assert_eq!(why, cause, "{name}");
    }
}
