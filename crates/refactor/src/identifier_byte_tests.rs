// codechi:test zut
use crate::identifier_byte::identifier_byte;

#[test]
fn identifier_byte_rows() {
    for (byte, expected) in [
        (b'a', true),
        (b'Z', true),
        (b'0', true),
        (b'_', true),
        (0x80, true),
        (0xff, true),
        (b' ', false),
        (b'.', false),
        (b':', false),
        (b'-', false),
        (b'$', false),
        (0x7f, false),
    ] {
        assert_eq!(identifier_byte(byte), expected, "byte {byte:#04x}");
    }
}
