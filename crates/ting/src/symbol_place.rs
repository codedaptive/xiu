// Where one symbol is, as Ting's A1 `symbol` answer gives it.

/// One symbol's place in A1 `symbol`: its Ting id, name, kind, file (relative to the repository), its lines
/// (1-based, inclusive), its bytes (`end_byte` exclusive) and the hash of the file those lines were read from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct SymbolPlace {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub file: String,
    pub start_line: u32,
    pub end_line: u32,
    pub start_byte: u64,
    pub end_byte: u64,
    pub hash: String,
}
