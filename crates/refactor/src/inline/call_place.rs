#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallPlace {
    pub start_byte: usize,
    pub end_byte: usize,
    pub verified: bool,
    pub side_effects: bool,
}
