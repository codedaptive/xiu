pub(crate) fn join_notes(notes: impl IntoIterator<Item = String>) -> Option<String> {
    notes.into_iter().reduce(|mut joined, note| {
        joined.push_str("; ");
        joined.push_str(&note);
        joined
    })
}
