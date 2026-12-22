// codechi:test zut
use crate::char_count::char_count;

#[test]
fn char_count_counts_characters_with_invalid_bytes_replaced() {
    let rows: [(&str, Option<&[u8]>, u64); 5] = [
        ("no file", None, 0),
        ("empty", Some(b""), 0),
        ("ascii", Some(b"0123456789"), 10),
        ("multi-byte", Some("héllo".as_bytes()), 5),
        ("invalid utf-8", Some(b"\xff\xfe\n"), 3),
    ];
    for (name, bytes, want) in rows {
        assert_eq!(char_count(bytes), want, "{name}");
    }
}
