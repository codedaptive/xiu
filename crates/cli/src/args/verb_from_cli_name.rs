use super::Verb;

impl Verb {
    /// The command with this command-line word, if any.
    pub fn from_cli_name(name: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|verb| verb.cli_name() == name)
    }
}
