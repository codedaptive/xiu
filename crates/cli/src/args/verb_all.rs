use super::Verb;

impl Verb {
    /// Every command, in help order.
    pub const ALL: [Verb; 10] = [
        Verb::Edit,
        Verb::EditFile,
        Verb::Write,
        Verb::Rename,
        Verb::Move,
        Verb::Inline,
        Verb::Delete,
        Verb::Batch,
        Verb::Undo,
        Verb::Stats,
    ];
}
