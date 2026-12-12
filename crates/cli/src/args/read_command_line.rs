use super::{CommandLine, UsageError};

/// Splits the words after the program name into the shared flags, which come before the command, the command word,
/// and every word after it untouched.
pub fn read_command_line(words: &[String]) -> Result<CommandLine, UsageError> {
    let mut line = CommandLine::default();
    let mut rest = words.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--help" | "-h" => line.flags.help = true,
            "--describe" => line.flags.describe = true,
            "--version" => line.flags.version = true,
            "--json" => line.flags.json = true,
            "--quiet" | "-q" => line.flags.quiet = true,
            "--repo" => line.flags.repo = Some(repo_value(rest.next().map(String::as_str))?),
            flag if flag.starts_with("--repo=") => line.flags.repo = Some(repo_value(flag.strip_prefix("--repo="))?),
            flag if flag.starts_with('-') => {
                return Err(UsageError { message: format!("unknown flag `{flag}`") });
            }
            verb => {
                line.verb = Some(verb.to_string());
                line.rest = rest.cloned().collect();
                break;
            }
        }
    }
    Ok(line)
}

/// The path `--repo` names; a missing or empty one is an error.
fn repo_value(value: Option<&str>) -> Result<String, UsageError> {
    match value {
        Some(path) if !path.is_empty() => Ok(path.to_string()),
        _ => Err(UsageError { message: "`--repo` needs a value".to_string() }),
    }
}
