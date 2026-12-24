// codechi:test zut
use super::source_language;

#[test]
fn language_from_source_extension() {
    for (file, expected) in [
        ("src/a.rs", Ok("rust")), ("a.py", Ok("python")), ("a.pyi", Ok("python")),
        ("a.go", Err("go".into())), ("a.tsx", Err("tsx".into())),
        ("a.ts", Err("typescript".into())), ("a.swift", Err("swift".into())),
        ("a.mjs", Err("javascript".into())), ("a.xyz", Err("xyz".into())),
        ("a.hpp", Err("cpp".into())), ("a.cs", Err("csharp".into())),
        ("a.pyw", Ok("python")), ("a.mts", Err("typescript".into())),
        ("a.cts", Err("typescript".into())), ("a.jsx", Err("jsx".into())),
        ("a.xsjs", Err("javascript".into())), ("a.hxx", Err("cpp".into())),
        ("a.m", Err("objc".into())), ("a.PY", Ok("python")), ("a.TSX", Err("tsx".into())),
        ("Makefile", Err("files without an extension".into())),
    ] {
        assert_eq!(source_language(file), expected, "{file}");
    }
}
