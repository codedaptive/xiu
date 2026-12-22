// codechi:test zut
use super::InlineRefusalReason;

#[test]
fn inline_refusal_reason_display() {
    for (reason, expected) in [
        (InlineRefusalReason::Defer, "defer"),
        (InlineRefusalReason::Spawn, "spawn"),
        (InlineRefusalReason::Captures, "captures"),
        (InlineRefusalReason::MultiReturn, "multi-return"),
        (InlineRefusalReason::SideEffectArg, "side-effect-arg"),
        (InlineRefusalReason::NotSingleStatement, "not-single-statement"),
        (InlineRefusalReason::Other("new kind".into()), "new kind"),
    ] {
        assert_eq!(reason.to_string(), expected, "{reason:?}");
    }
}
