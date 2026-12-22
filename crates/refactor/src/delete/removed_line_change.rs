pub fn removed_line_change(removed: &[u8], first: usize) -> Option<(usize, usize)> {
    let line = first.min(removed.split_inclusive(|b| *b == b'\n').count());
    (line > 0).then_some((line, line))
}
