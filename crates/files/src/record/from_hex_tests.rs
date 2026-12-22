// codechi:test zut
//! from_hex: lowercase hex to bytes; odd lengths, uppercase and other characters give None; to_hex round-trips.

use super::{from_hex, to_hex};

#[test]
fn from_hex_cases() {
    let cases: [(&str, Option<&[u8]>); 6] = [
        ("", Some(b"")),
        ("6f6c640a", Some(b"old\n")),
        ("00abff", Some(&[0x00, 0xab, 0xff])),
        ("abc", None),
        ("AB", None),
        ("zz", None),
    ];
    for (text, expected) in cases {
        assert_eq!(from_hex(text).as_deref(), expected, "{text}");
    }
    let every_byte: Vec<u8> = (0..=255).collect();
    assert_eq!(from_hex(&to_hex(&every_byte)), Some(every_byte));
}
