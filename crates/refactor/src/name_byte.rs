use crate::identifier_byte::identifier_byte;

pub(crate) fn name_byte(byte: u8, dollar: bool) -> bool {
    identifier_byte(byte) || (dollar && byte == b'$')
}
