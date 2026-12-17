// codechi:test zut
use crate::ccting_command::ccting_command;
use std::ffi::OsStr;
use std::path::Path;

/// command, repo, operands, piped stdin, expected arguments.
type Row = (&'static str, &'static str, &'static [&'static str], bool, &'static [&'static str]);

#[test]
fn ccting_command_rows() {
    let rows: [Row; 2] = [
        ("symbol", "sub/x", &["name"], false, &["symbol", "--path", "sub/x", "--json", "name"]),
        ("changed", "/tmp/repo", &[], true, &["changed", "--path", "/tmp/repo", "--json"]),
    ];
    for (command, repo, operands, piped_stdin, expected) in rows {
        let built = ccting_command(Path::new("/bin/ccting"), command, Path::new(repo), operands, piped_stdin);
        assert_eq!(built.get_current_dir(), None, "repo {repo}");
        assert_eq!(built.get_program(), OsStr::new("/bin/ccting"), "repo {repo}");
        let args: Vec<&OsStr> = built.get_args().collect();
        let expected: Vec<&OsStr> = expected.iter().map(OsStr::new).collect();
        assert_eq!(args, expected, "repo {repo}");
    }
}
