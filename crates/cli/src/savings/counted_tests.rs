// codechi:test zut
use super::counted;

#[test]
fn counted_reads_required_fields_and_optional_verb() {
    for (line, expected) in [
        (
            r#"{"time":"now","folder":"a","verb":"write","baseline_tokens":11,"output_tokens":3}"#,
            Some(("now".into(), "a".into(), Some("write".into()), 8)),
        ),
        (
            r#"{"time":"then","folder":"b","baseline_tokens":9,"output_tokens":4}"#,
            Some(("then".into(), "b".into(), None, 5)),
        ),
        (
            r#"{"time":"now","folder":"c","verb":42,"baseline_tokens":7,"output_tokens":1}"#,
            Some(("now".into(), "c".into(), None, 6)),
        ),
        (
            r#"{"time":"now","folder":"d","verb":"edit","baseline_tokens":2,"output_tokens":5}"#,
            Some(("now".into(), "d".into(), Some("edit".into()), 0)),
        ),
        (r#"{"time":"now","folder":"a","verb":"write","output_tokens":3}"#, None),
        ("not json", None),
    ] {
        assert_eq!(counted(line), expected, "{line}");
    }
}
