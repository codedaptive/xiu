use super::RefusalKind;
use edits::RefusalCause;

pub fn refusal_kind_from_cause(cause: RefusalCause) -> RefusalKind {
    match cause {
        RefusalCause::OldTextNotFound => RefusalKind::OldTextNotFound,
        RefusalCause::OldTextEmpty => RefusalKind::OldTextEmpty,
        RefusalCause::OldTextAmbiguous => RefusalKind::OldTextAmbiguous,
        RefusalCause::OldSourceNotFound => RefusalKind::OldSourceNotFound,
        RefusalCause::SymbolNotFound => RefusalKind::SymbolNotFound,
        RefusalCause::SymbolAmbiguous => RefusalKind::SymbolAmbiguous,
        RefusalCause::IndexBehind => RefusalKind::IndexBehind,
        RefusalCause::SpanStale => RefusalKind::SpanStale,
        RefusalCause::StaleHash => RefusalKind::StaleHash,
        RefusalCause::FileExists => RefusalKind::PathExists,
        RefusalCause::FileMissing => RefusalKind::PathMissing,
        RefusalCause::NotUtf8 => RefusalKind::NotUtf8,
        RefusalCause::ParseError => RefusalKind::ParseError,
        RefusalCause::OtherFolderIndex => RefusalKind::OtherFolderIndex,
        RefusalCause::TingUnavailable => RefusalKind::TingUnavailable,
        RefusalCause::NotIndexed => RefusalKind::NotIndexed,
        RefusalCause::PathRefused => RefusalKind::PathRefused,
    }
}
