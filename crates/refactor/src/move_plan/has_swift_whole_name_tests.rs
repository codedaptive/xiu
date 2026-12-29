use crate::has_swift_whole_name;

#[test]
fn has_swift_whole_name_rows() {
    let rows = [
        ("standalone", "let a = sec", true),
        ("closed range endpoint", "1...sec", true),
        ("half-open range endpoint", "1..<sec", true),
        ("inside a longer identifier", "let secret = 1", false),
        ("after a dot", "a.sec", false),
        ("member on x", "x.sec", false),
        ("after a dot and a space", "a. sec", false),
        ("after a dot and a block comment", "a./* x */sec", false),
        ("after a dot and a line comment", "a. // x\n sec", false),
        ("standalone after a dotted use", "a.sec\nsec()", true),
        ("in string text", r#"let a = "the sec value""#, false),
        ("in a line comment", "let a = 1 // sec", false),
        ("in a block comment", "let a = /* sec */ 1", false),
    ];
    for (row, text, expected) in rows {
        assert_eq!(has_swift_whole_name(text, "sec"), expected, "row {row:?}");
    }
}
