use ting::RefusalReason;

pub(crate) fn refusal_reason_text(reason: &RefusalReason) -> &str {
    match reason {
        RefusalReason::Defer => "defer",
        RefusalReason::Spawn => "spawn",
        RefusalReason::Captures => "captures",
        RefusalReason::MultiReturn => "multi-return",
        RefusalReason::SideEffectArg => "side-effect-arg",
        RefusalReason::NotSingleStatement => "not-single-statement",
        RefusalReason::Other(text) => text,
    }
}
