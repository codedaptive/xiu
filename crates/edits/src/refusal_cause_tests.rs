// codechi:test zut
use crate::RefusalCause;

#[test]
fn refusal_cause_names() {
    use RefusalCause::*;
    let causes = [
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
    ];
    for cause in causes {
        let expected = match cause {
            OldTextNotFound => "OldTextNotFound",
            OldTextEmpty => "OldTextEmpty",
            OldTextAmbiguous => "OldTextAmbiguous",
            OldSourceNotFound => "OldSourceNotFound",
            SymbolNotFound => "SymbolNotFound",
            SymbolAmbiguous => "SymbolAmbiguous",
            IndexBehind => "IndexBehind",
            SpanStale => "SpanStale",
            StaleHash => "StaleHash",
            FileExists => "FileExists",
            FileMissing => "FileMissing",
            NotUtf8 => "NotUtf8",
            ParseError => "ParseError",
            OtherFolderIndex => "OtherFolderIndex",
            TingUnavailable => "TingUnavailable",
            PathRefused => "PathRefused",
        };
        assert_eq!(format!("{cause:?}"), expected);
    }
}
