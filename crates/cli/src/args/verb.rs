/// A ccxiu command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verb {
    /// Replace one symbol's source.
    Edit,
    /// Replace a string in one file.
    EditFile,
    /// Write one file whole.
    Write,
    /// Rename a symbol and its uses.
    Rename,
    /// Move a symbol to another file.
    Move,
    /// Inline a symbol at its uses.
    Inline,
    /// Delete a symbol.
    Delete,
    /// Write several changes as one.
    Batch,
    /// Undo a written batch.
    Undo,
    /// Sum the recorded tokens-saved estimates per repository.
    Stats,
}
