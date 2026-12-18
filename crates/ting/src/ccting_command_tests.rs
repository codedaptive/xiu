// codechi:test zut
use crate::ccting_command::ccting_command;
use std::ffi::{OsStr, OsString};
use std::path::Path;

#[test]
fn ccting_command_rows() {
    let rows = [
        ("/bin/ccting", vec!["symbol", "--path", "sub/x", "--json", "name"], false),
        ("tools/ccting", vec!["parse-check", "--path", "repo", "--json", "a.rs"], true),
    ];
    for (program, args, piped) in rows {
        let input: Vec<_> = args.iter().map(OsString::from).collect();
        let built = ccting_command(Path::new(program), &input, piped);
        assert_eq!(built.get_current_dir(), None, "{program}");
        assert_eq!(built.get_program(), OsStr::new(program));
        assert_eq!(built.get_args().collect::<Vec<_>>(), args, "{program}");
    }
}
