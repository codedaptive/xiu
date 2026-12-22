// codechi:test zit
use crate::language::Language::{Python, Rust};
use crate::line_comment_start::line_comment_start;

#[test]
fn line_comment_start_rows() {
    let rows = [
        ("rust comment", "use a::b; // receipt", Rust, Ok(10)),
        ("python comment", "from m import x  # receipt", Python, Ok(17)),
        ("no comment", "use a::b;", Rust, Ok(9)),
        ("a comment only", "# receipt", Python, Ok(0)),
        ("one slash is not a rust comment", "use a::b; / x", Rust, Ok(13)),
        ("python string", "'#' # note", Python, Ok(4)),
        ("rust string", "\"//\" // note", Rust, Ok(5)),
        ("nested block", "/* /* // */ */ // note", Rust, Ok(15)),
        ("open literal", "'abc #", Python, Err(())),
        ("open block", "/* //", Rust, Err(())),
    ];
    for (name, line, language, expected) in rows {
        assert_eq!(line_comment_start(line, language), expected, "{name}");
    }
}
