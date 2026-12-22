#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalCause {
    OldTextNotFound,
    OldTextEmpty,
    OldTextAmbiguous,
    OldSourceNotFound,
    SymbolNotFound,
    SymbolAmbiguous,
    IndexBehind,
    SpanStale,
    StaleHash,
    FileExists,
    FileMissing,
    NotUtf8,
    ParseError,
    OtherFolderIndex,
    TingUnavailable,
    PathRefused,
}
