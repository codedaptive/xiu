use super::inline_refusal_answer;
use crate::answer::Outcome;
use crate::args::Verb;
use refactor::{InlineRefusal, InlineRefusalKind};

#[test]
fn inline_refusal_answer_preserves_reason_and_distinguishes_language() {
    for (kind, outcome) in [
        (InlineRefusalKind::UnsupportedLanguage, Outcome::Unavailable),
        (InlineRefusalKind::Refused, Outcome::Refused),
    ] {
        let answer = inline_refusal_answer(InlineRefusal {
            kind, path: Some("lib.rs".into()), line: Some(9), reason: "original".into(),
        });
        assert_eq!(answer.verb, Verb::Inline);
        assert_eq!(answer.outcome, outcome, "{kind:?}");
        assert_eq!(answer.reason.as_deref(), Some("original"));
    }
}
