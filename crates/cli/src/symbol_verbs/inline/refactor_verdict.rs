use refactor::{InlineParam, InlineRefusalReason, InlineVerdict};
use ting::RefusalReason;

pub(super) fn refactor_verdict(verdict: ting::InlineVerdict) -> InlineVerdict {
    match verdict {
        ting::InlineVerdict::Inlinable { body, params } => InlineVerdict::Inlinable {
            body,
            params: params.into_iter().map(|p| InlineParam { name: p.name, text: p.text }).collect(),
        },
        ting::InlineVerdict::Refused { reason } => InlineVerdict::Refused {
            reason: match reason {
                RefusalReason::Defer => InlineRefusalReason::Defer,
                RefusalReason::Spawn => InlineRefusalReason::Spawn,
                RefusalReason::Captures => InlineRefusalReason::Captures,
                RefusalReason::MultiReturn => InlineRefusalReason::MultiReturn,
                RefusalReason::SideEffectArg => InlineRefusalReason::SideEffectArg,
                RefusalReason::NotSingleStatement => InlineRefusalReason::NotSingleStatement,
                RefusalReason::Other(text) => InlineRefusalReason::Other(text),
            },
        },
    }
}
