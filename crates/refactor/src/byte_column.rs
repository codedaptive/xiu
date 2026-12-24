pub fn byte_column(content: &[u8], line: usize, byte: u64) -> usize {
    let first = content.split_inclusive(|&b| b == b'\n')
        .take(line.saturating_sub(1))
        .map(<[u8]>::len)
        .sum();
    usize::try_from(byte).unwrap_or(usize::MAX).saturating_sub(first)
}
