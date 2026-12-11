use edits::EditFileRequest;

/// What a batch item whose paths passed the checks does. `expected_hash` None: the file's current hash (a link's,
/// `files::link_hash`) is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedKind<'a> {
    EditFile(&'a EditFileRequest),
    /// `destination` is relative to the repository, with forward slashes.
    Move { destination: String, expected_hash: Option<&'a String> },
    Delete { expected_hash: Option<&'a String> },
}
