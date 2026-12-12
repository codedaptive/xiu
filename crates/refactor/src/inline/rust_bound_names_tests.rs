use super::rust_bound_names::rust_bound_names;

#[test]
fn rust_bindings() {
    for (text, expected) in [
        ("items.iter().map(|i| i + n).count()", Ok(vec!["i"])),
        (
            "fn g(a: i32, (b, c): (u8, u8)) { let STEP = 2; let Some(v) = o else { return }; for (k, w) in m {} }",
            Ok(vec!["a", "b", "c", "STEP", "v", "k", "w"]),
        ),
        ("match a { Some(v) => v, None => 0, Point { x: p, .. } => p }", Ok(vec!["v", "p"])),
        ("impl Display for Foo {}", Ok(vec![])),
        ("let z = a | b;", Ok(vec!["z"])),
        ("x != 0", Ok(vec![])),
        ("// let q = 1;", Ok(vec![])),
        ("fn f<'a>(s: &'a str) { 'q' }", Ok(vec!["s"])),
        ("/* /* x */ let y = z; */ move |a, b: Map<K, V>| a", Ok(vec!["a", "b"])),
        ("match x { Ok(ref y) if check(y) => {} Err(e) => e }", Ok(vec!["y", "e"])),
        ("if let Some(mut é) = x { let é: Foo = y; }", Ok(vec!["é"])),
        ("\"let a = b;", Err("an unclosed string")),
    ] {
        assert_eq!(rust_bound_names(text), expected.map(|v| v.into_iter().map(String::from).collect())
            .map_err(String::from), "{text}");
    }
}
