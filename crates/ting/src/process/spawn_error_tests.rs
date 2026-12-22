// codechi:test zut
use crate::process::spawn_error;
use crate::ting_error::TingError;
use std::io::ErrorKind;

#[test]
fn spawn_error_rows() {
    for kind in [ErrorKind::NotFound, ErrorKind::PermissionDenied, ErrorKind::Other] {
        assert_eq!(spawn_error(kind.into()), TingError::NotAvailable, "{kind:?}");
    }
}
