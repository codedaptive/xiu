// codechi:test zut
use super::temp_prefix::temp_prefix;
use std::ffi::OsStr;

#[test]
fn temp_prefix_preserves_the_file_name() {
    for (name, expected) in [("a.txt", ".a.txt.xiu-tmp-"), (".env", "..env.xiu-tmp-")] {
        assert_eq!(temp_prefix(OsStr::new(name)), OsStr::new(expected), "{name}");
    }
}
