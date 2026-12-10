// One place to rename in a file, as a byte span.
use crate::place_kind::PlaceKind;

/// One place in a file: the byte span [start_byte, end_byte) into the file's exact bytes. Ting's B1 file/line/col
/// answer is mapped onto it by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: PlaceKind,
    /// Whether Ting verified the place; an unverified place is left untouched, except a test-name place, which is renamed.
    pub verified: bool,
}
