// Reads the command names out of `ccting --help`. In its Commands table each command line is indented by exactly two
// spaces; wrapped description lines are indented far deeper, and a blank line ends the table.

/// The command names the Commands table of `help` lists; both names of an `a|b` alias count.
pub(crate) fn listed_commands(help: &str) -> Vec<String> {
    help.lines()
        .skip_while(|line| line.trim_end() != "Commands:")
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|rest| !rest.starts_with(' '))
        .filter_map(|rest| rest.split_whitespace().next())
        .flat_map(|names| names.split('|'))
        .map(str::to_string)
        .collect()
}
