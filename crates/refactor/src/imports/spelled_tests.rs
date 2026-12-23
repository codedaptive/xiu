// codechi:test zut
use super::{ModulePath, spelled};

#[test]
fn spelled_rows() {
    let rows = [
        ("same crate", "crate::a", Some("lib"), Some("lib"), "crate::a"),
        ("other crate", "crate::a", Some("lib"), Some("app"), "lib::a"),
        ("unknown file crate", "crate::a", Some("lib"), None, "lib::a"),
        ("unknown module crate", "crate::a", None, Some("app"), "crate::a"),
        ("crate root", "crate", Some("lib"), Some("app"), "lib"),
        ("longer name", "crates::a", Some("lib"), Some("app"), "crates::a"),
        ("external path", "std::fmt", Some("lib"), Some("app"), "std::fmt"),
    ];
    for (name, path, module_crate, file_crate, expected) in rows {
        assert_eq!(spelled(&ModulePath(path.into()), module_crate, file_crate), expected, "{name}");
    }
}
