// codechi:test zut
use super::refactor_verdict;
use refactor::{InlineParam, InlineRefusalReason, InlineVerdict};
use ting::RefusalReason;

#[test]
fn refactor_verdict_maps_each_reason_without_losing_unknown_text() {
    for (reason, expected) in [
        (RefusalReason::Defer, InlineRefusalReason::Defer),
        (RefusalReason::Spawn, InlineRefusalReason::Spawn),
        (RefusalReason::Captures, InlineRefusalReason::Captures),
        (RefusalReason::MultiReturn, InlineRefusalReason::MultiReturn),
        (RefusalReason::SideEffectArg, InlineRefusalReason::SideEffectArg),
        (RefusalReason::NotSingleStatement, InlineRefusalReason::NotSingleStatement),
        (RefusalReason::Other("Custom-kind".into()), InlineRefusalReason::Other("Custom-kind".into())),
    ] {
        let got = refactor_verdict(ting::InlineVerdict::Refused { reason });
        assert_eq!(got, InlineVerdict::Refused { reason: expected });
    }
}

#[test]
fn refactor_verdict_preserves_body_and_parameter_order_including_patterns() {
    let got = refactor_verdict(ting::InlineVerdict::Inlinable {
        body: "x + y".into(), params: vec![
            ting::InlineParam { name: Some("x".into()), text: "x: i32".into() },
            ting::InlineParam { name: None, text: "(y, z): (i32, i32)".into() },
        ],
    });
    assert_eq!(got, InlineVerdict::Inlinable {
        body: "x + y".into(), params: vec![
            InlineParam { name: Some("x".into()), text: "x: i32".into() },
            InlineParam { name: None, text: "(y, z): (i32, i32)".into() },
        ],
    });
}
