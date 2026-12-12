use super::inline_error;
use crate::answer::{Answer, Outcome};
use refactor::{InlineRefusal, InlineRefusalKind};

pub(super) fn inline_refusal_answer(refusal: InlineRefusal) -> Box<Answer> {
    let outcome = match refusal.kind {
        InlineRefusalKind::UnsupportedLanguage => Outcome::Unavailable,
        InlineRefusalKind::Refused => Outcome::Refused,
    };
    inline_error(outcome, refusal.reason)
}
