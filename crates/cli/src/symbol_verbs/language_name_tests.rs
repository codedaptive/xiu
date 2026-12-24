// codechi:test zut
use super::language_name;

#[test]
fn language_name_rows() {
    for (file, expected) in [
        ("src/a.rs", "rust"), ("a.py", "python"),
        ("src/b.ts", "typescript"), ("c.TSX", "tsx"),
        ("d.xyz", "xyz"), ("Makefile", "files without an extension"),
    ] {
        assert_eq!(language_name(file), expected, "{file}");
    }
}
