// codechi:test zut
//! to_hex: two lowercase hex digits per byte.

use super::to_hex;

#[test]
fn to_hex_cases() {
    let cases: [(&[u8], &str); 3] = [(b"", ""), (b"old\n", "6f6c640a"), (&[0x00, 0xab, 0xff], "00abff")];
    for (bytes, expected) in cases {
        assert_eq!(to_hex(bytes), expected, "{bytes:?}");
    }
}
