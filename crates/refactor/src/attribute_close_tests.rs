// codechi:test zit
use crate::attribute_close::attribute_close;

#[test]
fn attribute_close_rows() {
    let rows = [
        ("cfg(test)] x", 1, Ok(10)),
        ("\"]\"]", 1, Ok(4)),
        (r##"r#"]"#]"##, 1, Ok(7)),
        ("a[b]] c", 1, Ok(5)),
        ("a[b", 1, Err(2)),
        ("]]", 2, Ok(2)),
        ("a[\"]", 1, Err(2)),
    ];
    for (text, depth, expected) in rows {
        assert_eq!(attribute_close(text, depth), expected, "{text:?}");
    }
}
