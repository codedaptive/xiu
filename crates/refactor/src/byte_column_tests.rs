// codechi:test zut
#[test]
fn byte_column_rows() {
    let content: &[u8] = b"fn a() {}\nfn b() {}\n";
    for (text, line, byte, expected) in [
        (content, 1, 3, 3),
        (content, 2, 13, 3),
        (b"a\r\nbb\r\nc", 3, 9, 2),
        (content, 2, 4, 0),
        (b"ab\ncd\n", 5, 7, 1),
    ] {
        assert_eq!(crate::byte_column(text, line, byte), expected, "line {line}, byte {byte}");
    }
}
