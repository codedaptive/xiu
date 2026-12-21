use super::RefusalKind;

impl RefusalKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::OldTextNotFound => "old_text_not_found",
            Self::OldTextEmpty => "old_text_empty",
            Self::OldTextAmbiguous => "old_text_ambiguous",
            Self::OldSourceNotFound => "old_source_not_found",
            Self::SymbolNotFound => "symbol_not_found",
            Self::SymbolAmbiguous => "symbol_ambiguous",
            Self::OutsideRepo => "outside_repo",
            Self::PathExists => "path_exists",
            Self::PathMissing => "path_missing",
            Self::PathRefused => "path_refused",
            Self::KeptRecord => "kept_record",
            Self::InlineRefused => "inline_refused",
            Self::CascadeRefused => "cascade_refused",
            Self::ImportRefused => "import_refused",
            Self::TargetRefused => "target_refused",
            Self::RewriteRefused => "rewrite_refused",
            Self::Other => "other",
        }
    }
}
