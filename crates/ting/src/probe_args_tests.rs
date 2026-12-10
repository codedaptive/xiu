use crate::probe_args::probe_args;

#[test]
fn probe_args_rows() {
    let rows: [(Option<&str>, &[&str]); 2] = [
        (None, &["--version"]),
        (Some("references"), &["references", "--help"]),
    ];
    for (command, expected) in rows {
        assert_eq!(probe_args(command), expected, "command {command:?}");
    }
}
