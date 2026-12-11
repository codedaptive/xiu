// Where one rewritten reference to a moved item is.

/// Where one rewritten reference to the moved item is: its file and that file's crate, as C1 answers them
/// (`crate_name` is none for a file outside a library's module tree).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceSite {
    pub file: String,
    pub crate_name: Option<String>,
}
