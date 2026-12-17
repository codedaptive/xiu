// codechi:test zit
use crate::changed_answer::ChangedAnswer;
use crate::parse_answer::parse_answer;
use crate::refused_path::RefusedPath;
use crate::ting_error::TingError;

#[test]
fn changed_answer_rows() {
    let rows: [(&str, Result<ChangedAnswer, TingError>); 2] = [
        (
            r#"{"accepted":["src/a.rs"],"refused":[{"path":"x.rs","reason":"outside the folder"}],"changed":1}"#,
            Ok(ChangedAnswer {
                accepted: vec!["src/a.rs".to_string()],
                refused: vec![RefusedPath { path: "x.rs".to_string(), reason: "outside the folder".to_string() }],
            }),
        ),
        (
            r#"{"accepted":["src/a.rs","src/b.rs"]}"#,
            Ok(ChangedAnswer { accepted: vec!["src/a.rs".to_string(), "src/b.rs".to_string()], refused: vec![] }),
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(parse_answer::<ChangedAnswer>(text), expected, "text {text}");
    }
}
