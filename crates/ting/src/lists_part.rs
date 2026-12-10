// The interim rule for whether Ting answers a part, kept in this file, listed_commands.rs and probe_args.rs alone so a
// different ruling changes only them: `ccting --help` exited 0 and its Commands table lists every command of the part.
use crate::listed_commands::listed_commands;

/// True only when `help` is Some (`ccting --help` exited 0), `commands` is non-empty, and the help lists each of them.
pub(crate) fn lists_part(help: Option<&str>, commands: &[&str]) -> bool {
    help.is_some_and(|help| {
        let listed = listed_commands(help);
        !commands.is_empty() && commands.iter().all(|command| listed.iter().any(|name| name == command))
    })
}
