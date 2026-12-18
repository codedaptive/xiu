// codechi:test zut
use super::trailing_word_len::trailing_word_len;

#[test]
fn trailing_word_len_rows() {
    for (bytes, expected) in [(&b"a::Foo"[..], 3), (b"x::", 0), (b"", 0), (b"9lives", 6)] {
        assert_eq!(trailing_word_len(bytes), expected, "{bytes:?}");
    }
}
