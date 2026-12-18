// codechi:test zut
use crate::block_comment_close::block_comment_close;

#[test]
fn block_comment_close_rows() {
    for (bytes, depth, expected) in [
        (&b" x */ y"[..], 1, Ok(5)),
        (&b"*/"[..], 1, Ok(2)),
        (&b" /* a */ b */ c"[..], 1, Ok(13)),
        (&b" a */ b */"[..], 2, Ok(10)),
        (&b" open"[..], 1, Err(1)),
        (&b" /* a */"[..], 1, Err(1)),
        (&b""[..], 1, Err(1)),
        (&b" /* x"[..], 1, Err(2)),
        (&b" open"[..], 2, Err(2)),
        (&b" a */"[..], 2, Err(1)),
        (&b""[..], 3, Err(3)),
    ] {
        assert_eq!(block_comment_close(bytes, depth), expected, "{bytes:?} / {depth}");
    }
}
