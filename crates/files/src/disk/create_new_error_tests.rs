// codechi:test zut
use super::create_new_error::create_new_error;
use std::io::Error;
use std::io::ErrorKind::{AlreadyExists, NotFound, Other, PermissionDenied};

#[test]
fn create_new_error_kind() {
    for (kind, exists, expected) in [
        (PermissionDenied, Ok(true), AlreadyExists),
        (PermissionDenied, Ok(false), PermissionDenied),
        (PermissionDenied, Err(Other), PermissionDenied),
        (AlreadyExists, Ok(true), AlreadyExists),
        (NotFound, Ok(true), NotFound),
        (Other, Ok(false), Other),
    ] {
        let result = create_new_error(Error::new(kind, "create failed"), exists.map_err(Error::from));
        assert_eq!(result.kind(), expected, "{kind:?}, exists={exists:?}");
        assert_eq!(result.to_string(), "create failed", "{kind:?}, exists={exists:?}");
    }
}
