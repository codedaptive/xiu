// codechi:test zut
use super::source_language;

#[test]
fn language_from_source_extension() {
    for (file, expected) in [
        ("src/a.rs", Ok("rust")), ("a.py", Ok("python")), ("a.pyi", Ok("python")),
        ("a.go", Err("go".into())), ("a.tsx", Err("typescript".into())),
        ("a.mjs", Err("javascript".into())), ("a.xyz", Err("xyz".into())),
        ("a.hpp", Err("cpp".into())), ("a.cs", Err("csharp".into())),
        ("Makefile", Err("files without an extension".into())),
    ] {
        assert_eq!(source_language(file), expected, "{file}");
    }
}
