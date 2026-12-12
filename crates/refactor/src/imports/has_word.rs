// Whole-word search in an import's text, shared by the Rust and Python writers.

/// Whether `word` occurs in `text` with no identifier character (a letter, digit or `_`) directly before or after it.
pub(crate) fn has_word(text: &str, word: &str) -> bool {
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(word).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(ident)
            && !text[at + word.len()..].chars().next().is_some_and(ident)
    })
}
