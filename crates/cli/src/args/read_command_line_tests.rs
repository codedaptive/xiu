// codechi:test rit
use super::{read_command_line, CommandLine, SharedFlags};

#[test]
fn read_command_line_splits_flags_verb_and_rest() {
    let rest = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    let rows: [(&[&str], Result<CommandLine, &str>); 12] = [
        (&[], Ok(CommandLine::default())),
        (
            &["--json", "-q", "rename", "a.rs::f", "g", "--json"],
            Ok(CommandLine {
                flags: SharedFlags { json: true, quiet: true, ..SharedFlags::default() },
                verb: Some("rename".to_string()),
                rest: rest(&["a.rs::f", "g", "--json"]),
            }),
        ),
        (
            &["-h", "--describe", "--version", "--quiet"],
            Ok(CommandLine {
                flags: SharedFlags { help: true, describe: true, version: true, quiet: true, ..SharedFlags::default() },
                ..CommandLine::default()
            }),
        ),
        (
            &["--help"],
            Ok(CommandLine { flags: SharedFlags { help: true, ..SharedFlags::default() }, ..CommandLine::default() }),
        ),
        (
            &["--repo", "/tmp/r", "serve", "--mcp"],
            Ok(CommandLine {
                flags: SharedFlags { repo: Some("/tmp/r".to_string()), ..SharedFlags::default() },
                verb: Some("serve".to_string()),
                rest: rest(&["--mcp"]),
            }),
        ),
        (
            &["--repo=sub/dir", "undo"],
            Ok(CommandLine {
                flags: SharedFlags { repo: Some("sub/dir".to_string()), ..SharedFlags::default() },
                verb: Some("undo".to_string()),
                rest: Vec::new(),
            }),
        ),
        (&["--dry-run", "rename"], Err("unknown flag `--dry-run`")),
        (&["-x"], Err("unknown flag `-x`")),
        (&["--repo"], Err("`--repo` needs a value")),
        (&["--repo="], Err("`--repo` needs a value")),
        (&["--json", "--repo"], Err("`--repo` needs a value")),
        (&["--jsonx", "edit"], Err("unknown flag `--jsonx`")),
    ];
    for (words, expected) in rows {
        let got = read_command_line(&rest(words)).map_err(|error| error.message);
        assert_eq!(got, expected.map_err(str::to_string), "{words:?}");
    }
}
