// codechi:test zut
use super::bound_at::bound_at;
use super::rust_forms::rust_forms;

fn offset(text: &str, needle: &str, nth: usize) -> usize {
    text.match_indices(needle).nth(nth).unwrap().0
}

#[test]
fn rust_forms_rows() {
    for (label, text, name, needle, nth, expected) in [
        ("closure binder", "xs.map(|i| i + n).sum() + i", "i", "i", 0, true),
        ("closure body", "xs.map(|i| i + n).sum() + i", "i", "i", 1, true),
        ("closure after", "xs.map(|i| i + n).sum() + i", "i", "i", 2, false),
        ("closure free", "xs.map(|i| i + n).sum() + i", "n", "n", 0, false),
        ("closure argument body", "f(|a| a, a)", "a", "a", 1, true),
        ("closure next argument", "f(|a| a, a)", "a", "a", 2, false),
        ("closure no parameters", "g(|| n)", "n", "n", 0, false),
        ("closure typed move", "move |a: u8| a + 1", "a", "a", 1, true),
        ("nested closure outer", "|a| |b| a + b", "a", "a + b", 0, true),
        ("nested closure inner", "|a| |b| a + b", "b", "b", 1, true),
        ("match guard", "match o { Some(v) if v > k => v, None => v }", "v", "v", 1, true),
        ("match arm", "match o { Some(v) if v > k => v, None => v }", "v", "v", 2, true),
        ("match other arm", "match o { Some(v) if v > k => v, None => v }", "v", "v", 3, false),
        ("match guard free", "match o { Some(v) if v > k => v, None => v }", "k", "k", 0, false),
        ("match scrutinee", "match v { Some(w) => w, _ => 0 }", "v", "v", 0, false),
        ("match pattern body", "match v { Some(w) => w, _ => 0 }", "w", "w", 1, true),
        ("struct renamed field", "match p { Point { x: px, y, .. } => px + y }", "px", "px + y", 0, true),
        ("struct shorthand", "match p { Point { x: px, y, .. } => px + y }", "y", "y", 1, true),
        ("struct field label", "match p { Point { x: px, y, .. } => px + y }", "x", "x:", 0, false),
        ("match at pattern", "match x { n @ 1..=5 => n, _ => 0 }", "n", "n", 1, true),
        ("match ref pattern", "match x { Some(ref r) => r, _ => 0 }", "r", "r,", 0, true),
        ("match mut pattern", "match x { Some(mut m) => m, _ => 0 }", "m", "m,", 0, true),
        ("match path not binding", "match x { Color::Red => c, _ => 0 }", "Red", "Red", 0, false),
        ("match literal alternatives", "match x { 1 | 2 => z, _ => 0 }", "z", "z", 0, false),
        ("match bool literal", "match x { true => z, _ => 0 }", "z", "z", 0, false),
        ("match block arm", "match o { Some(v) => { v } None => v }", "v", "v", 1, true),
        ("match after block arm", "match o { Some(v) => { v } None => v }", "v", "v", 2, false),
        ("match closure body", "match v { Some(n) => |a, b| a + n, None => n }", "n", "n,", 0, true),
        ("match after closure body", "match v { Some(n) => |a, b| a + n, None => n }", "n", "n }", 0, false),
        ("match turbofish argument", "match v { Some(n) => f::<A, B>(n), None => n }", "n", "n)", 0, true),
        ("match after turbofish", "match v { Some(n) => f::<A, B>(n), None => n }", "n", "n }", 0, false),
        ("match after if arm binder", "match o { Some(v) => if v { v } else { 0 }\n k => k }", "k", "k =>", 0, true),
        ("match after if arm body", "match o { Some(v) => if v { v } else { 0 }\n k => k }", "k", "k }", 0, true),
        ("match after nested match arm", "match o { Some(v) => match v { _ => v }\n k => k }", "k", "k }", 0, true),
        ("match arm postfix after block free", "match o { Some(v) => match v { _ => 1 }.pow(n), None => n }", "n", "n }", 0, false),
        ("match arm postfix after block bound", "match o { Some(v) => match v { _ => 1 }.pow(n), None => n }", "v", "v {", 0, true),
        ("match arm try after block", "match o { Some(v) => if v { a } else { b }?, None => w }", "w", "w", 0, false),
        ("labelled loop arm binder", "match o { Some(v) => 'a: loop { break 'a v; }\n k => k }", "k", "k =>", 0, true),
        ("labelled loop arm body", "match o { Some(v) => 'a: loop { break 'a v; }\n k => k }", "k", "k }", 0, true),
        ("if let double reference", "if let Some(a) = &&x { a } else { 0 }", "a", "a }", 0, true),
        ("if let binder", "if let Some(v) = v { v } else { v }", "v", "v", 0, true),
        ("if let scrutinee", "if let Some(v) = v { v } else { v }", "v", "v", 1, false),
        ("if let first block", "if let Some(v) = v { v } else { v }", "v", "v", 2, true),
        ("if let else", "if let Some(v) = v { v } else { v }", "v", "v", 3, false),
        ("nested fn parameter", "{ fn inner(n: i32) -> i32 { n } inner(a) }", "n", "n }", 0, true),
        ("nested fn name", "{ fn inner(n: i32) -> i32 { n } inner(a) }", "inner", "inner(a)", 0, true),
        ("nested fn free argument", "{ fn inner(n: i32) -> i32 { n } inner(a) }", "a", "a)", 0, false),
        ("bitwise left", "a | b", "a", "a", 0, false),
        ("bitwise right", "a | b", "b", "b", 0, false),
        ("or left", "a || b", "a", "a", 0, false),
        ("or right", "a || b", "b", "b", 0, false),
    ] {
        let forms = rust_forms(text).unwrap_or_else(|error| panic!("{label}: {error}"));
        assert_eq!(bound_at(&forms, name, offset(text, needle, nth)), expected, "{label}");
    }

    for (label, text) in [("bitwise no forms", "a | b"), ("or no forms", "a || b")] {
        assert!(rust_forms(text).unwrap().is_empty(), "{label}");
    }

    for (label, text, expected) in [
        ("bare variant", "match c { Red => 1, _ => 0 }", Err("a pattern name refactor cannot read")),
        ("bare constant", "match c { MAX => 1, _ => 0 }", Err("a pattern name refactor cannot read")),
        ("closure unknown pattern", "|Foo| 1", Err("a pattern name refactor cannot read")),
        ("if let unknown pattern", "if let A = x { 1 } else { 0 }", Err("a pattern name refactor cannot read")),
        ("two if let chain", "if let Some(a) = x && let Some(b) = y { a } else { 0 }", Err("a let chain")),
        ("condition before let", "if c && let Some(a) = x { a } else { 0 }", Err("a let chain")),
        ("if let in guard", "match x { Some(a) if let Some(b) = a => b, _ => 0 }", Err("an if let in a match guard")),
        ("unclosed string", "\"open", Err("an unclosed string")),
    ] {
        assert_eq!(rust_forms(text).map(|_| ()).as_ref().map_err(String::as_str), expected, "{label}");
    }
}
