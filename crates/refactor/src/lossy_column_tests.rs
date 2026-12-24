// codechi:test zut
use crate::lossy_column;

#[test]
fn lossy_column_rows() {
    let rows: [(&[u8], usize, usize); 7] = [
        (b"abc", 2, 2),
        (b"\xffa", 1, 3),
        (b"\xffa", 2, 4),
        (b"a\xe2\x82\xac", 4, 4),
        (b"\xe2\x82\xac", 2, 3),
        (b"ab", 9, 2),
        (b"", 0, 0),
    ];
    for (bytes, raw, expected) in rows {
        assert_eq!(lossy_column(bytes, raw), expected, "bytes={bytes:?}, raw={raw}");
    }
}
