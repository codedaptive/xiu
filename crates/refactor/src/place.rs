use ting::PlaceKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub start_byte: usize,
    pub end_byte: usize,
    pub kind: PlaceKind,
    /// Whether Ting verified the place; an unverified place is left untouched, except a test-name place, which is renamed.
    pub verified: bool,
}
