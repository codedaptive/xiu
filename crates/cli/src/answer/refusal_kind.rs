#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalKind {
    OldTextNotFound,
    OldTextEmpty,
    OldTextAmbiguous,
    OldSourceNotFound,
    SymbolNotFound,
    SymbolAmbiguous,
    OutsideRepo,
    PathExists,
    PathMissing,
    PathRefused,
    KeptRecord,
    InlineRefused,
    CascadeRefused,
    Other,
}
