use crate::args::{Param, ParamKind, Verb};

const HEAD: &str = "\
usage: ccxiu [--json] [--quiet] [--repo <path>] <command> <main arguments> [--dry-run] [--<argument> <value>]
       ccxiu serve --mcp

Every command takes --dry-run: it writes nothing and answers as a real run would.

commands:
";

const TAIL: &str = "
shared flags (before the command):
  -h, --help        this text
  --describe        one line saying what ccxiu does
  --version         ccxiu and its version
  --json            answer with one JSON object
  -q, --quiet       no warnings on stderr
  --repo <path>     the repository to change (default: the current folder)

environment:
  CODECHI_REPO      the repository, when --repo is not given
  CODECHI_FORMAT    text or json
  CODECHI_NO_COLOR  1 turns colour off

tokens saved:
  When CODETEAM_SESSION is set and a call wrote files, the text answer carries an estimate of the tokens saved
  against reading those files whole, at characters / 4; it is an upper bound.
  savings_line = false in ~/.config/ccxiu/config.toml turns the line off; tokens_saved stays in the JSON answer.
  Each counted call appends one line to ~/.local/state/ccxiu/savings.jsonl.
  state = false in the same config file stops the recording and the counting.

exit codes:
  0 done, or planned under --dry-run
  1 refused: unsafe, ambiguous, would not parse, outside the walls, or the old text was not found
  2 the command or its arguments could not be read
  3 Code Chi Ting is not available, or does not answer the question this command needs
  4 stale: a file's hash differs from the one given
  5 the disk or the file system failed; nothing is left half-written, and next says what to do

next: ccxiu --json <command> ... to get one JSON answer
";

/// The `--help` text: the usage, every command with its arguments, the shared flags, the environment and the exit
/// codes, ending with the next step.
pub fn help_text() -> String {
    let commands: String = Verb::ALL.into_iter().map(command_line).collect();
    format!("{HEAD}{commands}{TAIL}")
}

/// One command's help line: its positionals as `<name>` in order, then its other arguments as `--kebab-name`.
fn command_line(verb: Verb) -> String {
    let positionals = verb.params().iter().filter(|param| param.positional).map(|param| format!(" <{}>", param.name));
    let named = verb.params().iter().filter(|param| !param.positional).map(named_param);
    let words: String = positionals.chain(named).collect();
    let unbuilt = if verb.is_built() { "" } else { " (not in this build yet)" };
    format!("  {}{words}{unbuilt}\n", verb.cli_name())
}

fn named_param(param: &Param) -> String {
    let flag = format!("--{}", param.name.replace('_', "-"));
    let word = match param.kind {
        ParamKind::Flag => flag,
        _ => format!("{flag} <value>"),
    };
    if param.required { format!(" {word}") } else { format!(" [{word}]") }
}
