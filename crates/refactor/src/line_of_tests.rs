// codechi:test zut
use crate::line_of::line_of;

#[test]
fn line_of_rows() {
    let rows: [(&[u8], usize, usize); 7] = [
        (b"", 0, 1),
        (b"abc", 2, 1),
        (b"a\nb\nc", 2, 2),
        (b"a\nb\nc", 4, 3),
        (b"a\nb", 1, 1),
        (b"a\r\nb\r\nc", 6, 3),
        (b"a\nb\n", 99, 3),
    ];
    for (content, byte, expected) in rows {
        assert_eq!(line_of(content, byte), expected, "content {content:?}, byte {byte}");
    }
}
