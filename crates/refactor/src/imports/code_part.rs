// The code of one line of an import, its trailing comment left off.

/// The part of `text` before the first `comment` marker (`//` for Rust, `#` for Python), or all of `text` when it
/// has none. The marker is searched for as is, not past string literals: the import forms the writers read hold no
/// string, and a line that does (an attribute's argument) is refused by the parser whatever its comment.
pub(crate) fn code_part<'a>(text: &'a str, comment: &str) -> &'a str {
    text.find(comment).map_or(text, |at| &text[..at])
}
