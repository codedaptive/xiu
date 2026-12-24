// codechi:test zut
use super::run_range;
use crate::language::Language::{Go, Python, Rust, Swift, TypeScript};
use crate::SymbolLineRange;
use crate::SymbolLinesRefusal::{PartedRun, Unreadable};

#[test]
fn run_range_rows() {
    let rows = [
        ("Swift attributed item", &["@objc func g() {}", "func f() {}"][..], 2, 2, Some(Swift),
            Err(PartedRun { line: 1 })),
        ("Rust doc and attribute", &["/// d", "#[a]", "fn f() {}"][..], 3, 3, Some(Rust),
            Ok(SymbolLineRange { start_line: 1, end_line: 3 })),
        ("Python decorator", &["@a", "def f(): pass"], 2, 2, Some(Python),
            Ok(SymbolLineRange { start_line: 1, end_line: 2 })),
        ("TypeScript doc block jump", &["/**", " * d */", "class C {}"], 3, 3, Some(TypeScript),
            Ok(SymbolLineRange { start_line: 1, end_line: 3 })),
        ("Go doc line", &["// F", "func F() {}"], 2, 2, Some(Go),
            Ok(SymbolLineRange { start_line: 1, end_line: 2 })),
        ("Rust parted doc", &["/// d", "", "fn f() {}"], 3, 3, Some(Rust),
            Err(PartedRun { line: 1 })),
        ("TypeScript doc block odd backticks", &["/** `", " * `", " */", "class C {}"], 4, 4, Some(TypeScript),
            Err(Unreadable { line: 2 })),
        ("TypeScript decorator odd backticks", &["@a // `", "class C {}"], 2, 2, Some(TypeScript),
            Err(Unreadable { line: 1 })),
        ("Go comment odd backticks", &["  // x `", "func F() {}"], 2, 2, Some(Go),
            Err(Unreadable { line: 1 })),
        ("Go closed block odd backticks", &["/* x ` */", "func F() {}"], 2, 2, Some(Go),
            Err(Unreadable { line: 1 })),
        ("Go comment even backticks", &["  // use `a`", "func F() {}"], 2, 2, Some(Go),
            Ok(SymbolLineRange { start_line: 1, end_line: 2 })),
        ("TypeScript comment odd backticks", &["// x `", "class C {}"], 2, 2, Some(TypeScript),
            Err(Unreadable { line: 1 })),
    ];
    let failures: Vec<_> = rows.into_iter()
        .filter_map(|(name, lines, start, end, language, expected)| {
            let answer = run_range(lines, start, end, language);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
