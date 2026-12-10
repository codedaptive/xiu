// One line edit an import writer answers.

/// One line edit an import writer answers. Every line number refers to the file's original content, 1-based.
/// `text` carries no line ending: the applier writes the file's own. Applying the edits is the applier's job,
/// bottom-up, so earlier edits never shift later ones. A writer answers its edits in ascending line order; on one
/// line, a `Replace` or `Delete` comes before an `InsertAfter`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportEdit {
    /// Insert a new line after line `line`; line 0 inserts before the first line.
    InsertAfter { line: usize, text: String },
    /// Replace line `line` with `text`.
    Replace { line: usize, text: String },
    /// Delete line `line`.
    Delete { line: usize },
}
