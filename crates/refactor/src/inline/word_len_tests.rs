// codechi:test zut
use super::word_len::word_len;

#[test]
fn word_len_rows() {
    for (bytes, expected) in [(&b"abc def"[..], 3), (b"(a", 0), (b"", 0), ("été(1)".as_bytes(), 5)] {
        assert_eq!(word_len(bytes), expected, "{bytes:?}");
    }
}
