use super::inline_error;
use crate::answer::{Answer, Outcome, RefusalKind};
use refactor::{InlineRefusal, InlineRefusalKind};

pub(super) fn inline_refusal_answer(refusal: InlineRefusal) -> Box<Answer> {
    let outcome = match refusal.kind {
        InlineRefusalKind::UnsupportedLanguage => Outcome::Unavailable,
        InlineRefusalKind::Refused => Outcome::Refused,
    };
    let mut answer = inline_error(outcome, match (refusal.path, refusal.line) {
        (Some(path), Some(line)) => format!("{path}:{line}: {}", refusal.reason),
        (Some(path), None) => format!("{path}: {}", refusal.reason),
        (None, _) => refusal.reason,
    });
    if outcome == Outcome::Refused {
        answer.kind = Some(RefusalKind::InlineRefused);
    }
    answer
}
