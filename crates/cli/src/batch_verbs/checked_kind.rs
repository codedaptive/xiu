use edits::EditFileRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedKind<'a> {
    Edit(&'a edits::EditSymbolRequest),
    EditFile(&'a EditFileRequest),
    Move { destination: String, expected_hash: Option<&'a String> },
    Delete { expected_hash: Option<&'a String> },
}
