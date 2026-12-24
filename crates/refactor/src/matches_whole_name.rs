use crate::name_byte::name_byte;

pub(crate) fn matches_whole_name(content: &[u8], start: usize, end: usize, old: &str, dollar: bool) -> bool {
    start <= end
        && content.get(start..end) == Some(old.as_bytes())
        && !start.checked_sub(1).is_some_and(|before| name_byte(content[before], dollar))
        && !content.get(end).is_some_and(|after| name_byte(*after, dollar))
}
