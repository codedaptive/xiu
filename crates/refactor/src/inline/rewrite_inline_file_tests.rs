use super::inline_body::InlineBody;
use super::language::Language;
use super::rewrite_inline_file::rewrite_inline_file;
use super::{CallPlace, InlineFile, InlineRewrite};

#[test]
fn rewrite_inline_file_rows() {
    let at = |start_byte| CallPlace { start_byte, end_byte: start_byte + 1, verified: true, side_effects: false };
    for (label, input, calls, output, lines) in [
        ("no sites", "keep\n", vec![], "keep\n", vec![]),
        ("shared line and statement value", "f(); f();", vec![at(5), at(0)], "1 + 2; 1 + 2;", vec![1]),
    ] {
        let file = InlineFile { path: "b.rs".into(), content: input.as_bytes().to_vec(), calls };
        let expected = InlineRewrite {
            path: "b.rs".into(), content: output.as_bytes().to_vec(), lines_changed: lines,
            unverified: vec![], deleted_lines: None,
        };
        let body = InlineBody::Value("1 + 2".into());
        assert_eq!(rewrite_inline_file(&file, "f", &body, &[], Language::Rust, false, None), Ok(expected), "{label}");
    }
}
