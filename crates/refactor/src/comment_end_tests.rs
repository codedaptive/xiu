// codechi:test zut
use crate::comment_end::comment_end;

#[test]
fn comment_end_rows() {
    for (rest, expected) in [("*/", Some(2)), (" x */ y", Some(5)), ("open", None), (" /* */", Some(6))] {
        assert_eq!(comment_end(rest.as_bytes()), expected, "{rest:?}");
    }
}
