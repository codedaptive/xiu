// codechi:test zut
use super::form::Form;
use super::rust_match_forms::rust_match_forms;
use super::tokenize::tokenize;
use crate::language::Language;

#[test]
fn rust_match_forms_rows() {
    for (label, arm, separator) in [
        ("Expression ends before the comma", "Some(n) if n > limit => n + 1", ","),
        ("Block ends before the next pattern", "Some(n) => { n }", ""),
        ("Labelled loop ends at its brace", "Some(n) => 'a: loop { break 'a n; }", ""),
        ("Conditional includes the else block", "Some(n) => if p { n } else { 0 }", ""),
        ("Else if chain includes its final branch", "Some(n) => if p { n } else if q { 1 } else { 0 }", ""),
        ("Nested match stays in one outer arm", "Some(n) => match n { 0 => 1, m => m }", ""),
        ("Postfix call extends the match arm", "Some(n) => match v { _ => 1 }.pow(n)", ","),
        ("Async block ends at its brace", "Some(n) => async { n }", ""),
        ("Async move block ends at its brace", "Some(n) => async move { n }", ""),
        ("Unsafe block ends at its brace", "Some(n) => unsafe { *n }", ""),
        ("Last expression excludes the match brace", "Some(n) => n", ","),
    ] {
        let text = format!("match o {{ {arm}{separator} k => k }}");
        let (tokens, spans) = tokenize(&text, Language::Rust).unwrap();
        let mut forms = Vec::new();
        rust_match_forms(&tokens, &spans, 0, &mut forms).unwrap_or_else(|e| panic!("{label}: {e}"));
        let expected = [("n", arm), ("k", "k => k")].map(|(name, needle)| {
            let start = text.find(needle).unwrap();
            Form {
                names: vec![name.into()],
                scopes: Vec::from([start..start + needle.len()]),
                call_site: false,
            }
        });
        assert_eq!(forms, expected, "{label}");
    }
    for (label, text, reason) in [
        ("Guard binding is refused", "match o { n if let Some(x) = n => x }", "an if let in a match guard"),
        ("Missing arrow is refused", "match o { n }", "a pattern name refactor cannot read"),
    ] {
        let (tokens, spans) = tokenize(text, Language::Rust).unwrap();
        assert_eq!(rust_match_forms(&tokens, &spans, 0, &mut vec![]), Err(reason.into()), "{label}");
    }
}
