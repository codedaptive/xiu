// codechi:test zit
use crate::language::Language::{Python, Rust};
use super::{LineKind::*, classify_line};

#[test]
fn classify_line_rows() {
    for (case, line, lang, want) in [
        ("rust blank", " ", Some(Rust), Blank),
        ("empty block", "/**/", Some(Rust), Comment),
        ("stars", "/*** note */", Some(Rust), Comment),
        ("doc", " /// note", Some(Rust), Run),
        ("attribute", " #[a(\"]\")] // tail", Some(Rust), Run),
        ("nested brackets", "#[a([1, 2])] /* tail */", Some(Rust), Run),
        ("unclosed outer bracket", "#[a[b]", Some(Rust), Code("#[a[b]".into())),
        ("two attributes", "#[a] #[b]", Some(Rust), Run),
        ("two attributes with comments", "#[a] /* c */ #[b] // d", Some(Rust), Run),
        ("doc block", "/** d */", Some(Rust), BlockComment),
        ("rust open tail", "#[doc = \"a", Some(Rust), Unreadable),
        ("rust string tail", "b\"] // note", Some(Rust), Unreadable),
        ("python blank", "", Some(Python), Blank),
        ("hash", " # note", Some(Python), Comment),
        ("decorator", " @a", Some(Python), Run),
        ("statement", " x # note", Some(Python), Code("x".into())),
        ("open literal", "'open", Some(Python), Unreadable),
        ("python open tail", "b\")", Some(Python), Unreadable),
        ("other blank", "\t", None, Blank),
        ("other marker", " @a", None, Code("@a".into())),
    ] {
        assert_eq!(classify_line(line, lang), want, "{case}");
    }
}
