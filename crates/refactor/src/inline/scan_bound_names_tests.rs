// codechi:test zit
use super::inline_language::InlineLanguage::{Python, Rust, TypeScript};
use super::scan_bound_names::scan;

#[test]
fn scan_rows() {
    for (language, input, expected) in [
        (Rust, "obj.x + a::b + k /* hidden */ + \"string\" // tail", Ok(vec!["obj", "k"])),
        (Rust, "k /* open", Ok(vec!["k"])),
        (Python, "'text' + obj.x + name # hidden", Ok(vec!["obj", "name"])),
        (Python, "'open", Err("an unclosed string".to_owned())),
        (TypeScript, "$input + obj.$input", Ok(vec!["$input", "obj"])),
    ] {
        let result = scan(input, language, false, |_, _, marks, _| marks.fill(true));
        assert_eq!(result, expected.map(|ids| ids.into_iter().map(str::to_owned).collect()), "{input}");
    }
}
