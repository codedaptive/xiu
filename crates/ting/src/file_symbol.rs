// One symbol in a file, as Ting's A2 `symbols-in` answer lists it.

/// One symbol of the file A2 `symbols-in` lists: its Ting id, name, kind, its lines (1-based, inclusive) and its
/// bytes (`end_byte` exclusive).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct FileSymbol {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub start_line: u32,
    pub end_line: u32,
    pub start_byte: u64,
    pub end_byte: u64,
}
