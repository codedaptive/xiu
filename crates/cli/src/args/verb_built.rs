use super::Verb;

impl Verb {
    /// Whether this build runs the command. The symbol commands are built (they answer `unavailable` until Code Chi
    /// Ting is reachable); the file commands are read and checked, then answered as a usage error (exit 2) until the
    /// files crate runs them.
    pub fn is_built(self) -> bool {
        match self {
            Verb::Edit | Verb::Rename | Verb::Move | Verb::Inline | Verb::Delete => true,
            Verb::EditFile | Verb::Write | Verb::Batch | Verb::Undo => false,
        }
    }
}
