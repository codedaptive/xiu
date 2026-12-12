// Whether a span of a file is exactly the old name, as a whole identifier.

/// True when [start, end) lies in `content`, its bytes equal `old` exactly, and no identifier byte touches it on
/// either side.
pub(crate) fn matches_whole_name(content: &[u8], start: usize, end: usize, old: &str) -> bool {
    start <= end
        && content.get(start..end) == Some(old.as_bytes())
        && !start.checked_sub(1).is_some_and(|before| is_identifier_byte(content[before]))
        && !content.get(end).is_some_and(|after| is_identifier_byte(*after))
}

/// ASCII alphanumerics and `_`; any byte >= 0x80 counts too, since it is part of a non-ASCII character that may
/// belong to an identifier.
fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}
