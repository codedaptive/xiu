// codechi:test zut
use super::relative_path::relative_path;

#[test]
fn relative_path_rows() {
    for (base, relative, expected) in [
        ("src/tsconfig.json", "./base.json", Some("src/base.json")),
        ("src/ui/a", "../new", Some("src/new")),
        ("a/b/c", "../../d", Some("d")),
        ("a", "./b//./c", Some("b/c")),
        ("src/a", "b", Some("src/b")),
        ("src/a", "..", Some("")),
        ("a", "../b", None),
        ("src/a", "../../b", None),
    ] {
        assert_eq!(relative_path(base, relative).as_deref(), expected, "{base} {relative}");
    }
}
