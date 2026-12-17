// codechi:test zit
use crate::parse_answer::parse_answer;
use crate::reason_kind::ReasonKind;

#[test]
fn reason_kind_rows() {
    let rows: [(&str, ReasonKind); 7] = [
        (r#""not-indexed""#, ReasonKind::NotIndexed),
        (r#""unresolved""#, ReasonKind::Unresolved),
        (r#""name-only""#, ReasonKind::NameOnly),
        (r#""dynamic""#, ReasonKind::Dynamic),
        (r#""stale""#, ReasonKind::Stale),
        (r#""cut-short""#, ReasonKind::Other("cut-short".to_string())),
        (r#""Stale""#, ReasonKind::Other("Stale".to_string())),
    ];
    for (text, expected) in rows {
        assert_eq!(parse_answer::<ReasonKind>(text), Ok(expected), "text {text}");
    }
}
