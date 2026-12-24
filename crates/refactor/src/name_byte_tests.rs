// codechi:test zut
use crate::name_byte::name_byte;

#[test]
fn name_byte_rows() {
    for (byte, dollar, expected) in [
        (b'a', false, true),
        (b'4', false, true),
        (b'_', false, true),
        (0x80, false, true),
        (0xff, false, true),
        (b' ', false, false),
        (b'.', false, false),
        (b'$', false, false),
        (b'$', true, true),
        (b'.', true, false),
    ] {
        assert_eq!(name_byte(byte, dollar), expected, "{byte:#x}, dollar={dollar}");
    }
}
