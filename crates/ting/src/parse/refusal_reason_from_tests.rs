// codechi:test zut
use crate::refusal_reason::RefusalReason;

#[test]
fn refusal_reason_from_rows() {
    let rows: [(&str, RefusalReason); 8] = [
        ("defer", RefusalReason::Defer),
        ("spawn", RefusalReason::Spawn),
        ("captures", RefusalReason::Captures),
        ("multi-return", RefusalReason::MultiReturn),
        ("side-effect-arg", RefusalReason::SideEffectArg),
        ("not-single-statement", RefusalReason::NotSingleStatement),
        ("recursive", RefusalReason::Other("recursive".to_string())),
        ("Defer", RefusalReason::Other("Defer".to_string())),
    ];
    for (text, expected) in rows {
        assert_eq!(RefusalReason::from(text.to_string()), expected, "text {text}");
    }
}
