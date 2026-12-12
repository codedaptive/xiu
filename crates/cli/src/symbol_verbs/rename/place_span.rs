pub fn place_span(content: &[u8], line: u32, col: u32, end_col: u32) -> Option<(usize, usize)> {
    let mut start = 0;
    for _ in 1..line {
        start += content[start..].iter().position(|&b| b == b'\n')? + 1;
    }
    if line == 0 || start == content.len() || col > end_col {
        return None;
    }
    let bytes = content[start..].split(|&b| b == b'\n').next()?;
    let text = std::str::from_utf8(bytes.strip_suffix(b"\r").unwrap_or(bytes)).ok()?;
    let offset = |column: u32| {
        let mut left = usize::try_from(column).ok()?;
        for (byte, ch) in text.char_indices() {
            if left == 0 {
                return Some(start + byte);
            }
            left = left.checked_sub(ch.len_utf16())?;
        }
        (left == 0).then_some(start + text.len())
    };
    Some((offset(col)?, offset(end_col)?))
}
