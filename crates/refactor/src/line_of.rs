// The 1-based line a byte offset falls on.

/// 1 plus the number of `\n` bytes before `byte`; an offset past the end counts the whole content.
pub(crate) fn line_of(content: &[u8], byte: usize) -> usize {
    1 + content[..byte.min(content.len())].iter().filter(|b| **b == b'\n').count()
}
