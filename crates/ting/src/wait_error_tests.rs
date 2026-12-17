// codechi:test zit
use crate::ting_error::TingError;
use crate::wait_error::wait_error;
use std::io::Error;

#[test]
fn wait_error_rows() {
    let rows = [(
        Error::other("broken pipe"),
        TingError::Unreadable { detail: "could not collect ccting's output: broken pipe".to_string() },
    )];
    for (error, expected) in rows {
        assert_eq!(wait_error(error), expected);
    }
}
