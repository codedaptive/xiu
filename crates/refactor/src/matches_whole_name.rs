use crate::identifier_byte::identifier_byte;

pub(crate) fn matches_whole_name(content: &[u8], start: usize, end: usize, old: &str) -> bool {
    start <= end
        && content.get(start..end) == Some(old.as_bytes())
        && !start.checked_sub(1).is_some_and(|before| identifier_byte(content[before]))
        && !content.get(end).is_some_and(|after| identifier_byte(*after))
}
