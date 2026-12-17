// codechi:test zit
use crate::inline_param::InlineParam;
use crate::inline_verdict::InlineVerdict;
use crate::raw_verdict::RawVerdict;
use crate::refusal_reason::RefusalReason;

fn raw(inlinable: bool, body: Option<&str>, params: Option<Vec<InlineParam>>, reason: Option<RefusalReason>) -> RawVerdict {
    RawVerdict { inlinable, body: body.map(str::to_string), params, reason }
}

fn x_param() -> InlineParam {
    InlineParam { name: Some("x".to_string()), text: "x: i32".to_string() }
}

#[test]
fn inline_verdict_try_from_rows() {
    // `None` expects an error.
    let rows: [(&str, RawVerdict, Option<InlineVerdict>); 5] = [
        (
            "inlinable with body and params",
            raw(true, Some("x + 1"), Some(vec![x_param()]), None),
            Some(InlineVerdict::Inlinable { body: "x + 1".to_string(), params: vec![x_param()] }),
        ),
        (
            "inlinable, params missing",
            raw(true, Some("1"), None, None),
            Some(InlineVerdict::Inlinable { body: "1".to_string(), params: vec![] }),
        ),
        ("inlinable, body missing", raw(true, None, Some(vec![]), None), None),
        (
            "refused with reason",
            raw(false, None, None, Some(RefusalReason::Defer)),
            Some(InlineVerdict::Refused { reason: RefusalReason::Defer }),
        ),
        ("refused, reason missing", raw(false, None, None, None), None),
    ];
    for (name, raw, expected) in rows {
        match (InlineVerdict::try_from(raw), expected) {
            (Ok(verdict), Some(expected)) => assert_eq!(verdict, expected, "row {name}"),
            (Err(_), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
