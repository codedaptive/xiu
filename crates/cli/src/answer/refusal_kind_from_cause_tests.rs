// codechi:test zut
use super::{refusal_kind_from_cause, RefusalKind};
use edits::RefusalCause;

#[test]
fn refusal_kind_from_each_cause() {
    for (cause, expected) in [
        (RefusalCause::OldTextNotFound, RefusalKind::OldTextNotFound),
        (RefusalCause::OldTextEmpty, RefusalKind::OldTextEmpty),
        (RefusalCause::OldTextAmbiguous, RefusalKind::OldTextAmbiguous),
        (RefusalCause::OldSourceNotFound, RefusalKind::OldSourceNotFound),
        (RefusalCause::SymbolNotFound, RefusalKind::SymbolNotFound),
        (RefusalCause::SymbolAmbiguous, RefusalKind::SymbolAmbiguous),
        (RefusalCause::IndexBehind, RefusalKind::IndexBehind),
        (RefusalCause::SpanStale, RefusalKind::SpanStale),
        (RefusalCause::StaleHash, RefusalKind::StaleHash),
        (RefusalCause::FileExists, RefusalKind::PathExists),
        (RefusalCause::FileMissing, RefusalKind::PathMissing),
        (RefusalCause::NotUtf8, RefusalKind::NotUtf8),
        (RefusalCause::ParseError, RefusalKind::ParseError),
        (RefusalCause::OtherFolderIndex, RefusalKind::OtherFolderIndex),
        (RefusalCause::TingUnavailable, RefusalKind::TingUnavailable),
        (RefusalCause::NotIndexed, RefusalKind::NotIndexed),
        (RefusalCause::PathRefused, RefusalKind::PathRefused),
    ] {
        assert_eq!(refusal_kind_from_cause(cause), expected, "{cause:?}");
    }
}
