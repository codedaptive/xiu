// codechi:test zut
use super::create_new_error::create_new_error;
use std::io::ErrorKind::{AlreadyExists, NotFound, Other, PermissionDenied};

#[test]
fn create_new_error_kind() {
    for (kind, exists, expected) in [
        (PermissionDenied, true, AlreadyExists),
        (PermissionDenied, false, PermissionDenied),
        (AlreadyExists, true, AlreadyExists),
        (NotFound, true, NotFound),
        (Other, false, Other),
    ] {
        assert_eq!(create_new_error(kind.into(), exists).kind(), expected, "{kind:?}, exists={exists}");
    }
}
