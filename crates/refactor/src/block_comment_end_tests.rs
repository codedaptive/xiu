// codechi:test zut
use crate::block_comment_end::block_comment_end;

#[test]
fn block_comment_end_rows() {
    for (bytes, expected) in [
        (&b" x */ y"[..], Some(5)),
        (&b"*/"[..], Some(2)),
        (&b" /* a */ b */ c"[..], Some(13)),
        (&b" open"[..], None),
        (&b" /* a */"[..], None),
        (&b""[..], None),
    ] {
        assert_eq!(block_comment_end(bytes), expected, "{bytes:?}");
    }
}
