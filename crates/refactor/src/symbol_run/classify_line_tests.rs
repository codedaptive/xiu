// codechi:test zut
use crate::language::Language::{Rust, Python, Swift, TypeScript, Go};
use super::{LineKind::*, classify_line};

#[test]
fn classify_line_rows() {
    for (case, line, lang, want) in [
        ("swift doc", " /// d", Some(Swift), Run),
        ("swift four slashes", "//// d", Some(Swift), Comment),
        ("swift attributes", "@available(iOS 15, *) @MainActor", Some(Swift), Run),
        ("swift attributed item", "@objc func g() {}", Some(Swift), Code("@objc func g() {}".into())),
        ("swift nested comment", "/* a /* b */ c */", Some(Swift), Comment),
        ("swift block tail", "b */", Some(Swift), BlockComment),
        ("swift literal", "x(\")\") // c", Some(Swift), Code("x(\")\")".into())),
        ("swift string tail doc", "/// x \"\"\"", Some(Swift), Unreadable),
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
        ("go directive", "  //go:noinline", Some(Go), Run),
        ("go comment odd backticks", "  // x `", Some(Go), Unreadable),
        ("go closed block odd backticks", "/* x ` */", Some(Go), Unreadable),
        ("go comment even backticks", "  // use `a`", Some(Go), Run),
        ("other blank", "\t", None, Blank),
        ("other marker", " @a", None, Code("@a".into())),
        ("typescript decorator", "@a.b() @c", Some(TypeScript), Run),
        ("typescript decorated item", "@a class G {}", Some(TypeScript), Code("@a class G {}".into())),
        ("typescript comment", "// c", Some(TypeScript), Comment),
        ("typescript unclosed string", "x = 'a", Some(TypeScript), Unreadable),
    ] {
        assert_eq!(classify_line(line, lang), want, "{case}");
    }
}
