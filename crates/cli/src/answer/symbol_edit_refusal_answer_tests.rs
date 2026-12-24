// codechi:test zut
use crate::answer::{symbol_edit_refusal_answer, Outcome, RefusalKind};
use crate::args::Verb;
use edits::{EditSymbolRefusal, RefusalCause};

#[test]
fn symbol_edit_refusal_answer_uses_the_symbol_file_only_for_not_indexed() {
    for (symbol, cause, kind, reason, next) in [
        ("lib.pyi::target", RefusalCause::NotIndexed, RefusalKind::NotIndexed,
            "lib.pyi is not in Ting's index",
            "change lib.pyi with edit-file, which needs no symbol answer"),
        ("pkg/mod.py::Class.method", RefusalCause::NotIndexed, RefusalKind::NotIndexed,
            "pkg/mod.py is not in Ting's index",
            "change pkg/mod.py with edit-file, which needs no symbol answer"),
        ("lib.pyi::target", RefusalCause::TingUnavailable, RefusalKind::TingUnavailable,
            "Ting unavailable",
            "install or update ccting so it answers what this command needs, then run it again; nothing was written"),
    ] {
        let refusal = EditSymbolRefusal::caused(cause, edits::Outcome::Unavailable, reason, vec![]);
        let answer = symbol_edit_refusal_answer(Verb::Edit, symbol, refusal);
        assert_eq!(answer.outcome, Outcome::Unavailable, "{symbol}: {cause:?}");
        assert_eq!(answer.kind, Some(kind), "{symbol}: {cause:?}");
        assert_eq!(answer.reason.as_deref(), Some(reason), "{symbol}: {cause:?}");
        assert_eq!(answer.next, next, "{symbol}: {cause:?}");
        assert!(answer.files.is_empty(), "{symbol}: {cause:?}");
    }
}
