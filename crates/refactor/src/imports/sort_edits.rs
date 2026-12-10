// The order a writer answers its edits in.

use super::ImportEdit;

/// Sorts `edits` into the order ImportEdit documents: ascending by line, and on one line a `Replace` or `Delete`
/// before an `InsertAfter`. The sort is stable, so edits of one kind on one line keep their order.
pub(crate) fn sort_edits(edits: &mut [ImportEdit]) {
    edits.sort_by_key(|edit| match edit {
        ImportEdit::Replace { line, .. } | ImportEdit::Delete { line } => (*line, 0),
        ImportEdit::InsertAfter { line, .. } => (*line, 1),
    });
}
