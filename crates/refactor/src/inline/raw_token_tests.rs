// codechi:test zut
use super::inline_language::InlineLanguage::{self, Swift, TypeScript};
use super::raw_token::raw_token;

#[test]
fn raw_token_rows() {
    let rows: &[(InlineLanguage, &[&str], &str, &str)] = &[
        (TypeScript, &[], "$await_2()", "$await_2"),
        (TypeScript, &["obj", "."], "#await}", "#await"),
        (Swift, &[], "éawait()", "éawait"),
        (Swift, &[], "±await", "±"),
        (TypeScript, &["return"], "/await}/g", "/await}/"),
        (TypeScript, &["x"], "/await/y", "/"),
    ];
    for &(language, tokens, rest, expected) in rows {
        assert_eq!(raw_token(rest, tokens, language), expected, "{tokens:?} {rest:?}");
    }
}
