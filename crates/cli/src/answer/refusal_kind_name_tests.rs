// codechi:test zut
use super::RefusalKind;

#[test]
fn refusal_kind_names() {
    for (kind, name) in [
        (RefusalKind::OldTextNotFound, "old_text_not_found"),
        (RefusalKind::OldTextEmpty, "old_text_empty"),
        (RefusalKind::OldTextAmbiguous, "old_text_ambiguous"),
        (RefusalKind::OldSourceNotFound, "old_source_not_found"),
        (RefusalKind::SymbolNotFound, "symbol_not_found"),
        (RefusalKind::SymbolAmbiguous, "symbol_ambiguous"),
        (RefusalKind::IndexBehind, "index_behind"),
        (RefusalKind::SpanStale, "span_stale"),
        (RefusalKind::StaleHash, "stale_hash"),
        (RefusalKind::NotUtf8, "not_utf8"),
        (RefusalKind::ParseError, "parse_error"),
        (RefusalKind::OtherFolderIndex, "other_folder_index"),
        (RefusalKind::TingUnavailable, "ting_unavailable"),
        (RefusalKind::OutsideRepo, "outside_repo"),
        (RefusalKind::PathExists, "path_exists"),
        (RefusalKind::PathMissing, "path_missing"),
        (RefusalKind::PathRefused, "path_refused"),
        (RefusalKind::KeptRecord, "kept_record"),
        (RefusalKind::InlineRefused, "inline_refused"),
        (RefusalKind::CascadeRefused, "cascade_refused"),
        (RefusalKind::ImportRefused, "import_refused"),
        (RefusalKind::TargetRefused, "target_refused"),
        (RefusalKind::RewriteRefused, "rewrite_refused"),
        (RefusalKind::Other, "other"),
    ] {
        assert_eq!(kind.name(), name, "{kind:?}");
    }
}
