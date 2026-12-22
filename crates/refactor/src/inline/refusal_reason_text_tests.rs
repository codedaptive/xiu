// codechi:test zut
use super::refusal_reason_text::refusal_reason_text;
use ting::RefusalReason;

#[test]
fn refusal_reason_text_rows() {
    for (reason, expected) in [
        (RefusalReason::Defer, "defer"),
        (RefusalReason::Spawn, "spawn"),
        (RefusalReason::Captures, "captures"),
        (RefusalReason::MultiReturn, "multi-return"),
        (RefusalReason::SideEffectArg, "side-effect-arg"),
        (RefusalReason::NotSingleStatement, "not-single-statement"),
        (RefusalReason::Other("new kind".into()), "new kind"),
    ] {
        assert_eq!(refusal_reason_text(&reason), expected, "{reason:?}");
    }
}
