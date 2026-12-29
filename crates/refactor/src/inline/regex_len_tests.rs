// codechi:test zut
use super::inline_language::InlineLanguage::{self, Swift, TypeScript};
use super::regex_len::regex_len;

#[test]
fn regex_len_rows() {
    let rows: &[(InlineLanguage, &[&str], &str, Option<usize>)] = &[
        (TypeScript, &[], "/a/g", Some(3)),
        (TypeScript, &[], "/[/]await/g", Some(10)),
        (TypeScript, &[], r"/a\/b/ + c", Some(6)),
        (TypeScript, &[], "/é/", Some(4)),
        (TypeScript, &[], "a/", None),
        (TypeScript, &[], "/abc", None),
        (TypeScript, &[], "/a\n/", None),
        (TypeScript, &[], "/a\\", None),
        (TypeScript, &["="], "/a/", Some(3)),
        (TypeScript, &["=", ">"], "/a/", Some(3)),
        (TypeScript, &["=", "!"], "/a/", Some(3)),
        (TypeScript, &["value"], "/a/", None),
        (TypeScript, &["value", "!"], "/a/", None),
        (TypeScript, &["+", "+"], "/a/", None),
        (TypeScript, &[".", "return"], "/a/", None),
        (TypeScript, &[], "/ a /", Some(5)),
        (Swift, &[], "/ a /", None),
        (Swift, &[], "/a b/", Some(5)),
    ];
    for &(language, tokens, rest, expected) in rows {
        assert_eq!(regex_len(rest, tokens, language), expected, "{tokens:?} {rest:?}");
    }
}
