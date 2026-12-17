// codechi:test rit
use super::inline_refusal_answer;
use crate::answer::Outcome;
use crate::args::Verb;
use refactor::{InlineRefusal, InlineRefusalKind};

#[test]
fn inline_refusal_answer_preserves_reason_and_distinguishes_language() {
    for (kind, path, line, outcome, expected) in [
        (InlineRefusalKind::UnsupportedLanguage, None, None, Outcome::Unavailable, "original"),
        (InlineRefusalKind::Refused, Some("lib.rs"), None, Outcome::Refused, "lib.rs: original"),
        (InlineRefusalKind::Refused, Some("lib.rs"), Some(9), Outcome::Refused, "lib.rs:9: original"),
    ] {
        let answer = inline_refusal_answer(InlineRefusal {
            kind, path: path.map(String::from), line, reason: "original".into(),
        });
        assert_eq!(answer.verb, Verb::Inline);
        assert_eq!(answer.outcome, outcome, "{kind:?}");
        assert_eq!(answer.reason.as_deref(), Some(expected));
    }
}
