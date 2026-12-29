// codechi:test zut
use crate::inline_param::InlineParam;
use crate::parse::RawVerdict;

fn param(name: Option<&str>, text: &str) -> InlineParam {
    InlineParam { name: name.map(str::to_string), text: text.to_string() }
}

#[test]
fn raw_verdict_rows() {
    let rows: [(&str, &str, Option<Option<Vec<InlineParam>>>); 11] = [
        ("params missing", r#"{"inlinable":true}"#, Some(None)),
        ("params null", r#"{"inlinable":true,"params":null}"#, Some(None)),
        (
            "text strings kept",
            r#"{"inlinable":true,"params":[{"name":"self","text":"self"},{"name":"x","text":"x: Int"}]}"#,
            Some(Some(vec![param(Some("self"), "self"), param(Some("x"), "x: Int")])),
        ),
        (
            "empty text strings kept",
            r#"{"inlinable":true,"params":[{"name":null,"text":""},{"name":"","text":""}]}"#,
            Some(Some(vec![param(None, ""), param(Some(""), "")])),
        ),
        ("leading text missing", r#"{"inlinable":true,"params":[{"name":"self"}]}"#, None),
        ("later text missing", r#"{"inlinable":true,"params":[{"name":"self","text":""},{"name":"x"}]}"#, None),
        (
            "later text null",
            r#"{"inlinable":true,"params":[{"name":"self","text":""},{"name":"x","text":null}]}"#,
            None,
        ),
        ("leading text null, name null", r#"{"inlinable":true,"params":[{"name":null,"text":null}]}"#, None),
        ("leading text null, name missing", r#"{"inlinable":true,"params":[{"text":null}]}"#, None),
        ("leading text null, name empty", r#"{"inlinable":true,"params":[{"name":"","text":null}]}"#, None),
        ("text not a string", r#"{"inlinable":true,"params":[{"name":"self","text":1}]}"#, None),
    ];
    for (name, json, expected) in rows {
        let params = serde_json::from_str::<RawVerdict>(json).ok().map(|raw| raw.params);
        assert_eq!(params, expected, "row {name}");
    }
}
