// codechi:test zut
use crate::ccting_args::ccting_args;
use std::ffi::OsString;
use std::path::Path;

#[test]
fn ccting_args_rows() {
    let rows: [(&str, &str, &[&str], &[&str]); 2] = [
        ("changed", "/tmp/repo", &[], &["changed", "--path", "/tmp/repo", "--json"]),
        (
            "changed",
            "/tmp/repo",
            &["src/a.rs", "b.rs"],
            &["changed", "--path", "/tmp/repo", "--json", "src/a.rs", "b.rs"],
        ),
    ];
    for (command, repo, operands, expected) in rows {
        let expected: Vec<OsString> = expected.iter().map(OsString::from).collect();
        assert_eq!(ccting_args(command, Path::new(repo), operands), expected, "operands {operands:?}");
    }
}
