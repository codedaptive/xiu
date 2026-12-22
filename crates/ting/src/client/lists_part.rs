use crate::client::listed_commands;

pub(crate) fn lists_part(help: Option<&str>, commands: &[&str]) -> bool {
    help.is_some_and(|help| {
        let listed = listed_commands(help);
        !commands.is_empty() && commands.iter().all(|command| listed.iter().any(|name| name == command))
    })
}
