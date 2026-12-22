// codechi:test zut
use crate::inline_check_lookup::InlineCheckLookup;
use crate::lookup::Lookup;
use crate::parse::parse_inline_check;
use crate::ting_error::TingError;

const H: &str = "cb85d1c511d7115843c83db9891fad4243bd061d4ccf328248783276c1584628";

#[test]
fn parse_inline_check_rows() {
    let rows = [
        (
            "stale",
            format!(r#"{{"id":"src/lib.rs::plus_one","stale":true,"hash":"{H}","indexState":[]}}"#),
            Some(InlineCheckLookup::Stale { hash: H.to_string() }),
        ),
        (
            "unsupported struct",
            r#"{"id":"src/lib.rs::Thing","unsupported":"Thing is a struct, not a function or method.","indexState":[]}"#.to_string(),
            Some(InlineCheckLookup::Unsupported {
                id: Some("src/lib.rs::Thing".to_string()),
                reason: "Thing is a struct, not a function or method.".to_string(),
            }),
        ),
        (
            "unsupported language",
            r#"{"unsupported":"not supported for go yet","indexState":[]}"#.to_string(),
            Some(InlineCheckLookup::Unsupported { id: None, reason: "not supported for go yet".to_string() }),
        ),
        ("stale without hash", r#"{"stale":true}"#.to_string(), None),
        ("non-string unsupported", r#"{"unsupported":true}"#.to_string(), None),
        ("malformed", r#"{"id":"#.to_string(), None),
        (
            "checked",
            r#"{"id":"helper"}"#.to_string(),
            Some(InlineCheckLookup::Checked(Lookup::NotFound { message: "stand-in".into() })),
        ),
    ];
    for (name, text, expected) in rows {
        let mut received = None;
        let result = parse_inline_check(&text, |input| {
            received = Some(input.to_string());
            Ok(Lookup::NotFound { message: "stand-in".into() })
        });
        let input = matches!(expected, Some(InlineCheckLookup::Checked(_))).then_some(text);
        assert_eq!(received, input, "row {name}");
        match (result, expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
