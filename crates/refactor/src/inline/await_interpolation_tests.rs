// codechi:test zut
use super::await_interpolation::await_interpolation;
use super::inline_language::InlineLanguage::{self, Go, Python, Rust, Swift, TypeScript};

#[test]
fn literal_end_and_expression_slices() {
    let rows: &[(InlineLanguage, &str, usize, &[&str])] = &[
        (Swift, r#""await x" + y"#, 9, &[]),
        (Swift, r#""a \(await b) c""#, 16, &["await b"]),
        (Swift, r##"#"a \(await b)"# + c"##, 16, &[]),
        (Swift, r##"#"a \#(await b)"# + c"##, 17, &["await b"]),
        (Swift, r###"##"a "# \#(x) \##(y)"##"###, 23, &["y"]),
        (Swift, r#""\\(a)""#, 7, &[]),
        (Swift, r#""\"\(a)\"""#, 10, &["a"]),
        (Swift, r##"#"""#"##, 5, &[]),
        (Swift, "\"\"\"\n\"a\" \\(b)\n\"\"\"", 16, &["b"]),
        (Swift, "#\"\"\"\n\\#(a)\n\"\"\"#", 15, &["a"]),
        (Swift, r#""\(f(g(1), ")")) z""#, 19, &[r#"f(g(1), ")")"#]),
        (Swift, r##""\(#")"#)""##, 10, &[r##"#")"#"##]),
        (Swift, r#""\(a /* ) /* ( */ */)""#, 22, &["a /* ) /* ( */ */"]),
        (Swift, "\"\"\"\n\\(a // )\n)\n\"\"\"", 18, &["a // )\n"]),
        (Swift, r#""\(a)-\([b: { c }])""#, 20, &["a", "[b: { c }]"]),
        (TypeScript, "`await x` + y", 9, &[]),
        (TypeScript, "`a ${await b} c`", 16, &["await b"]),
        (TypeScript, "`\\${a} $b {c}`", 14, &[]),
        (TypeScript, "`\n${a}\n${b}`", 12, &["a", "b"]),
        (TypeScript, "`${ {k: '}'}.k }`", 17, &[" {k: '}'}.k "]),
        (TypeScript, "`${`}${\"`\"}`}`", 14, &["`}${\"`\"}`"]),
        (TypeScript, "`${a /* } */ // }\n}`", 20, &["a /* } */ // }\n"]),
        (TypeScript, "`é ${ü}`", 10, &["ü"]),
        (TypeScript, "`${/[}]/.test(s) && await fetch()}`", 35, &["/[}]/.test(s) && await fetch()"]),
        (TypeScript, "`${x}${/é[}]/}`", 16, &["x", "/é[}]/"]),
        (TypeScript, "`${x => /[}]/}`", 15, &["x => /[}]/"]),
        (TypeScript, "`${typeof /[}]/}`", 17, &["typeof /[}]/"]),
        (TypeScript, "`${x ? /*a*/ /[}]/ : y}`", 24, &["x ? /*a*/ /[}]/ : y"]),
        (TypeScript, "`${a / /[}]/.test(s)}`", 22, &["a / /[}]/.test(s)"]),
        (TypeScript, "`${ü /*x*/ / y} /`", 19, &["ü /*x*/ / y"]),
        (TypeScript, "`${obj.return / y} /`", 21, &["obj.return / y"]),
        (TypeScript, "`${x++ / y} /`", 14, &["x++ / y"]),
        (TypeScript, "`${(x) / y} /`", 14, &["(x) / y"]),
        (TypeScript, "`${'x' / y} /`", 14, &["'x' / y"]),
        (TypeScript, "`${`a${/[}]/}` / y} /`", 22, &["`a${/[}]/}` / y"]),
    ];
    for &(language, text, end, slices) in rows {
        assert_eq!(await_interpolation(text, language), Some((end, slices.to_vec())), "{text}");
    }
}

#[test]
fn other_and_malformed_text_is_not_a_literal() {
    let rows: &[(InlineLanguage, &str)] = &[
        (Swift, "#available(iOS 1, *)"),
        (Swift, "`a`"),
        (Swift, r#""open"#),
        (Swift, r##"#"open""##),
        (Swift, "\"line\nbreak\""),
        (Swift, "\"a\\\nb\""),
        (Swift, r#""\(a""#),
        (Swift, r#""\(a])""#),
        (TypeScript, "\"a\""),
        (TypeScript, "`open"),
        (TypeScript, "`${a`"),
        (TypeScript, "`${a)}`"),
        (TypeScript, "`${ /* }`"),
        (TypeScript, "`a\\"),
        (Rust, "\"a\""),
        (Python, "\"a\""),
        (Go, "`a`"),
    ];
    for &(language, text) in rows {
        assert_eq!(await_interpolation(text, language), None, "{text}");
    }
}
