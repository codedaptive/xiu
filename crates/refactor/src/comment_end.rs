pub(crate) fn comment_end(rest: &[u8]) -> Option<usize> {
    rest.windows(2).position(|pair| pair == b"*/").map(|i| i + 2)
}
