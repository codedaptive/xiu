// codechi:test zut
use crate::listed_commands::listed_commands;

// An excerpt of the installed ccting's `--help`: an option table, then a Commands table with wrapped description
// lines and an alias.
const HELP: &str = "Usage: ccting [options] [command]

Options:
  -V, --version                            output the version number
  --color                                  force ANSI colors even when stdout is
                                           not a TTY

Commands:
  sync [options] [path]                    Sync changes since last index
  daemon|daemons [options]                 Show the running CodeGraph MCP server
                                           (one per machine) and optionally stop
                                           it
  symbols-in [options] <file>              Every symbol of one file with its
                                           lines and byte spans, and the file's
                                           hash (same answer as the
                                           codegraph_symbols_in MCP tool)
  module-path [options] <file> <language>  How other files name one file's items
  help [command]                           display help for command
";

#[test]
fn listed_commands_rows() {
    let rows: [(&str, &str, &[&str]); 3] = [
        ("real excerpt", HELP, &["sync", "daemon", "daemons", "symbols-in", "module-path", "help"]),
        ("no Commands table", "Usage: ccting [options]\n\nOptions:\n  -h, --help  display help\n", &[]),
        ("empty", "", &[]),
    ];
    for (case, help, expected) in rows {
        assert_eq!(listed_commands(help), expected, "{case}");
    }
}
