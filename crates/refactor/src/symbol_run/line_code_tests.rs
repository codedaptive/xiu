// codechi:test zit
use crate::language::Language::{Python, Rust};
use super::line_code;

#[test]
fn line_code_rows() {
    for (case, line, lang, want) in [
        ("python tail", "  café() # note", Some(Python), Some("café()")),
        ("quoted hash", " @a('#') # note", Some(Python), Some("@a('#')")),
        ("triple quote", "\"\"\"open", Some(Python), None),
        ("rust tail", " #[a] // note", Some(Rust), Some("#[a]")),
        ("rust open tail", "b\"] // note", Some(Rust), Some("b\"] // note")),
        ("other raw", "  x // note ", None, Some("x // note")),
    ] {
        assert_eq!(line_code(line, lang).as_deref(), want, "{case}");
    }
}
