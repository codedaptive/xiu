use crate::matches_whole_name::matches_whole_name;

pub(crate) fn has_word(text: &str, word: &str) -> bool {
    !word.is_empty()
        && text.match_indices(word).any(|(at, _)| matches_whole_name(text.as_bytes(), at, at + word.len(), word))
}
