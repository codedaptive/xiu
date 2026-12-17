// codechi:test zit
use crate::parse_answer::parse_answer;
use crate::ting_error::TingError;

#[derive(Debug, PartialEq, serde::Deserialize)]
struct Sample {
    name: String,
}

#[test]
fn parse_answer_rows() {
    let rows: [(&str, Result<Sample, TingError>); 3] = [
        (r#"{"name":"a"}"#, Ok(Sample { name: "a".to_string() })),
        (
            r#"{"other":1}"#,
            Err(TingError::Unreadable { detail: "missing field `name` at line 1 column 11".to_string() }),
        ),
        ("not json", Err(TingError::Unreadable { detail: "expected ident at line 1 column 2".to_string() })),
    ];
    for (text, expected) in rows {
        assert_eq!(parse_answer::<Sample>(text), expected, "text {text:?}");
    }
}
